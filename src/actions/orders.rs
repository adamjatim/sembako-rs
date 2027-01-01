use std::collections::{BTreeMap, HashMap};

use laravel::auth::Authorizable;
use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::models::{
    MovementType, Order, OrderItem, OrderPolicy, OrderStatus, OrderType, Product, Return, StockMovement, User, UserRole,
};

#[derive(Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: i64,
    pub quantity: i64,
}


fn normalize_cart(cart: &[CartItem]) -> laravel::Result<Vec<CartItem>> {
    let mut quantities = BTreeMap::<i64, i64>::new();

    for item in cart {
        if item.product_id <= 0 || item.quantity <= 0 {
            invalid!(cart => "Produk dan jumlah pada keranjang harus valid.");
        }

        let current = quantities.get(&item.product_id).copied().unwrap_or(0);
        let Some(quantity) = current.checked_add(item.quantity) else {
            invalid!(cart => "Jumlah produk pada keranjang terlalu besar.");
        };

        quantities.insert(item.product_id, quantity);
    }

    Ok(quantities
        .into_iter()
        .map(|(product_id, quantity)| CartItem { product_id, quantity })
        .collect())
}

#[derive(Serialize)]
pub struct CartRow {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub price: i64,
    pub normal_price: i64,
    pub stock_etalase: i64,
    pub quantity: i64,
    pub subtotal: i64,
}

pub async fn build_cart_rows(cart: &[CartItem], member_pricing: bool) -> laravel::Result<(Vec<CartRow>, i64)> {
    let cart = normalize_cart(cart)?;
    if cart.is_empty() {
        return Ok((Vec::new(), 0));
    }

    let ids: Vec<i64> = cart.iter().map(|item| item.product_id).collect();
    let products: HashMap<i64, Product> = Product::find_many(ids)
        .await?
        .into_iter()
        .map(|product| (product.id, product))
        .collect();

    let mut rows = Vec::new();
    let mut total = 0_i64;

    for item in &cart {
        let Some(product) = products.get(&item.product_id) else {
            continue;
        };

        if !product.is_published() || item.quantity <= 0 {
            continue;
        }

        let price = if member_pricing {
            product.member_price()
        } else {
            product.price
        };
        let Some(subtotal) = price.checked_mul(item.quantity) else {
            invalid!(cart => "Nilai subtotal produk melampaui batas nominal yang didukung.");
        };
        let Some(next_total) = total.checked_add(subtotal) else {
            invalid!(cart => "Total keranjang melampaui batas nominal yang didukung.");
        };
        total = next_total;

        rows.push(CartRow {
            product_id: product.id,
            sku: product.sku.clone(),
            name: product.name.clone(),
            price,
            normal_price: product.price,
            stock_etalase: product.stock_etalase,
            quantity: item.quantity,
            subtotal,
        });
    }

    Ok((rows, total))
}

pub async fn checkout_pos(user: &User, cart: &[CartItem]) -> laravel::Result<Order> {
    checkout(user, cart, OrderType::Pos, None, None).await
}

pub async fn checkout_online(user: &User, cart: &[CartItem], address: &str, phone: &str) -> laravel::Result<Order> {
    checkout(user, cart, OrderType::Online, Some(address), Some(phone)).await
}

async fn checkout(
    user: &User,
    cart: &[CartItem],
    order_type: OrderType,
    address: Option<&str>,
    phone: Option<&str>,
) -> laravel::Result<Order> {
    if cart.is_empty() {
        invalid!(cart => "Keranjang masih kosong.");
    }

    let sorted_cart = normalize_cart(cart)?;

    let member_pricing = order_type == OrderType::Online;
    let initial_status = match order_type {
        OrderType::Pos => OrderStatus::Completed,
        OrderType::Online => OrderStatus::Pending,
    };

    db::transaction_with_attempts(3, async |_tx| {
        let mut lines = Vec::with_capacity(sorted_cart.len());
        let mut total = 0_i64;

        for item in &sorted_cart {
            if item.quantity <= 0 {
                invalid!(cart => "Jumlah produk tidak valid.");
            }

            let Some(product) = Product::query()
                .filter(Product::id.eq(item.product_id))
                .lock_for_update()
                .first()
                .await?
            else {
                invalid!(cart => "Salah satu produk di keranjang tidak ditemukan.");
            };

            if !product.is_published() {
                invalid!(cart => format!("{} tidak lagi tersedia untuk dijual.", product.name));
            }

            if product.stock_etalase < item.quantity {
                invalid!(
                    cart => format!(
                        "Stok etalase {} hanya tersisa {} unit.",
                        product.name, product.stock_etalase
                    )
                );
            }

            let unit_price = if member_pricing {
                product.member_price()
            } else {
                product.price
            };
            let Some(subtotal) = unit_price.checked_mul(item.quantity) else {
                invalid!(cart => "Nilai subtotal produk melampaui batas nominal yang didukung.");
            };
            let Some(next_total) = total.checked_add(subtotal) else {
                invalid!(cart => "Total transaksi melampaui batas nominal yang didukung.");
            };
            total = next_total;

            lines.push((item.quantity, product, unit_price, subtotal));
        }

        let mut order = create!(Order {
            user_id: user.id,
            order_type,
            status: initial_status,
            total,
            order_number: None::<String>,
            address,
            phone,
            shipping_at: None::<laravel::time::Timestamp>,
            delivered_at: None::<laravel::time::Timestamp>,
        })
        .await?;

        let number = match order_type {
            OrderType::Pos => format!("POS-{:06}", order.id),
            OrderType::Online => format!("ORD-{:06}", order.id),
        };
        update!(order {
            order_number: Some(&number),
        })
        .await?;

        let movement_note = match order_type {
            OrderType::Pos => format!("Penjualan POS {number}"),
            OrderType::Online => format!("Pesanan online {number}"),
        };

        for (quantity, mut product, unit_price, subtotal) in lines {
            create!(OrderItem {
                order_id: order.id,
                product_id: product.id,
                product_name: &product.name,
                price: unit_price,
                quantity,
                subtotal,
            })
            .await?;

            update!(product {
                stock_etalase -= quantity,
            })
            .await?;

            create!(StockMovement {
                product_id: product.id,
                r#type: MovementType::Sale,
                quantity,
                from_location: Some("etalase"),
                to_location: None::<String>,
                note: Some(&movement_note),
                user_id: Some(user.id),
                created_at: laravel::now(),
            })
            .await?;
        }

        Ok(order)
    })
    .await
}

pub async fn assign_courier(order_id: i64, courier_id: i64) -> laravel::Result<Order> {
    let Some(courier) = User::find(courier_id).await? else {
        invalid!(courier_id => "Akun kurir tidak ditemukan.");
    };

    if courier.role != UserRole::Kurir {
        invalid!(courier_id => "User yang dipilih bukan kurir.");
    }

    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut current) = Order::query()
            .filter(Order::id.eq(order_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        if !current.is_online() || current.status != OrderStatus::Pending {
            invalid!(courier_id => "Hanya order online berstatus menunggu yang dapat ditugaskan.");
        }

        update!(current {
            courier_id: Some(courier.id),
        })
        .await?;

        Ok(current)
    })
    .await
}

pub async fn mark_shipping(user: &User, order_id: i64) -> laravel::Result<Order> {
    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut current) = Order::query()
            .filter(Order::id.eq(order_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        user.authorize(OrderPolicy::mark_shipping, &current).await?;

        if !current.is_online() || current.status != OrderStatus::Pending {
            invalid!(status => "Hanya order online berstatus menunggu yang dapat mulai dikirim.");
        }

        update!(current {
            status: OrderStatus::Shipping,
            shipping_at: Some(laravel::now()),
        })
        .await?;

        Ok(current)
    })
    .await
}

pub async fn mark_delivered(user: &User, order_id: i64) -> laravel::Result<Order> {
    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut current) = Order::query()
            .filter(Order::id.eq(order_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        user.authorize(OrderPolicy::mark_delivered, &current).await?;

        if !current.is_online() || current.status != OrderStatus::Shipping {
            invalid!(status => "Hanya order online dalam pengiriman yang dapat ditandai diterima.");
        }

        update!(current {
            status: OrderStatus::Delivered,
            delivered_at: Some(laravel::now()),
        })
        .await?;

        Ok(current)
    })
    .await
}

pub async fn cancel_order(user: &User, order_id: i64, reason: &str) -> laravel::Result<Order> {
    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut current) = Order::query()
            .filter(Order::id.eq(order_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        user.authorize(OrderPolicy::cancel, &current).await?;

        if !current.is_online() || current.status != OrderStatus::Pending {
            invalid!(reason => "Pesanan tidak dapat dibatalkan karena sudah diproses atau selesai.");
        }

        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(current.id))
            .order_by(OrderItem::product_id.asc())
            .get()
            .await?;

        update!(current {
            status: OrderStatus::Cancelled,
            cancelled_at: Some(laravel::now()),
            cancel_reason: Some(reason),
        })
        .await?;

        let number = current.display_number();
        let note = format!("Pembatalan pesanan {number}");

        for item in items {
            let Some(mut product) = Product::query()
                .filter(Product::id.eq(item.product_id))
                .lock_for_update()
                .first()
                .await?
            else {
                laravel::abort!(404, "Produk pesanan tidak ditemukan.");
            };

            if product.stock_etalase.checked_add(item.quantity).is_none() {
                invalid!(reason => "Stok etalase tidak dapat ditambah karena batas kapasitas integer terlampaui.");
            }

            update!(product {
                stock_etalase += item.quantity,
            })
            .await?;

            create!(StockMovement {
                product_id: product.id,
                r#type: MovementType::Cancel,
                quantity: item.quantity,
                from_location: Some("order"),
                to_location: Some("etalase"),
                note: Some(&note),
                user_id: Some(user.id),
                created_at: laravel::now(),
            })
            .await?;
        }

        Ok(current)
    })
    .await
}

pub async fn record_return(
    user: &User,
    order_id: i64,
    product_id: i64,
    quantity: i64,
    reason: &str,
) -> laravel::Result<Return> {
    if quantity <= 0 {
        invalid!(quantity => "Jumlah retur harus lebih dari nol.");
    }

    db::transaction_with_attempts(3, async |_tx| {
        let Some(order) = Order::query()
            .filter(Order::id.eq(order_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404, "Pesanan tidak ditemukan.");
        };

        user.authorize(OrderPolicy::record_return, &order).await?;

        let return_eligible = matches!(
            (order.order_type, order.status),
            (OrderType::Pos, OrderStatus::Completed) | (OrderType::Online, OrderStatus::Delivered)
        );
        if !return_eligible {
            invalid!(quantity => "Hanya order POS completed atau online delivered yang dapat diretur.");
        }

        let Some(order_item) = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .filter(OrderItem::product_id.eq(product_id))
            .first()
            .await?
        else {
            invalid!(product_id => "Produk tidak tercatat pada pesanan ini.");
        };

        let already_returned = Return::query()
            .filter(Return::order_id.eq(order.id))
            .filter(Return::product_id.eq(product_id))
            .sum(Return::quantity)
            .await?
            .unwrap_or(0);

        let remaining = order_item.quantity.saturating_sub(already_returned);
        if quantity > remaining {
            invalid!(
                quantity => format!(
                    "Maksimum jumlah yang masih dapat diretur untuk produk ini adalah {} unit.",
                    remaining.max(0)
                )
            );
        }

        let Some(mut product) = Product::query()
            .filter(Product::id.eq(product_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404, "Produk tidak ditemukan.");
        };

        if product.stock_gudang.checked_add(quantity).is_none() {
            invalid!(quantity => "Stok gudang tidak dapat ditambah karena batas kapasitas integer terlampaui.");
        }

        let record = create!(Return {
            order_id: order.id,
            product_id: product.id,
            quantity,
            reason,
            user_id: Some(user.id),
            created_at: laravel::now(),
        })
        .await?;

        update!(product {
            stock_gudang += quantity,
        })
        .await?;

        let number = order.display_number();
        create!(StockMovement {
            product_id: product.id,
            r#type: MovementType::Return,
            quantity,
            from_location: Some("customer"),
            to_location: Some("gudang"),
            note: Some(format!("Retur pesanan {number}")),
            user_id: Some(user.id),
            created_at: laravel::now(),
        })
        .await?;

        Ok(record)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::{CartItem, normalize_cart};

    #[test]
    fn normalize_cart_merges_duplicate_product_ids_and_sorts_them() {
        let cart = [
            CartItem {
                product_id: 9,
                quantity: 2,
            },
            CartItem {
                product_id: 4,
                quantity: 1,
            },
            CartItem {
                product_id: 9,
                quantity: 3,
            },
        ];

        let normalized = normalize_cart(&cart).expect("valid cart should normalize");

        assert_eq!(normalized.len(), 2);
        assert_eq!(normalized[0].product_id, 4);
        assert_eq!(normalized[0].quantity, 1);
        assert_eq!(normalized[1].product_id, 9);
        assert_eq!(normalized[1].quantity, 5);
    }

    #[test]
    fn normalize_cart_rejects_non_positive_values() {
        let zero_quantity = [CartItem {
            product_id: 1,
            quantity: 0,
        }];
        let negative_product = [CartItem {
            product_id: -1,
            quantity: 1,
        }];

        assert!(normalize_cart(&zero_quantity).is_err());
        assert!(normalize_cart(&negative_product).is_err());
    }

    #[test]
    fn normalize_cart_rejects_quantity_overflow() {
        let cart = [
            CartItem {
                product_id: 7,
                quantity: i64::MAX,
            },
            CartItem {
                product_id: 7,
                quantity: 1,
            },
        ];

        assert!(normalize_cart(&cart).is_err());
    }
}
