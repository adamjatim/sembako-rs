use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions::reports;
use crate::config::store::Store;
use crate::models::{Order, OrderStatus, OrderType, Product, User, UserRole};

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    store: Section<Store>,
) -> laravel::Result<View> {
    let role_label = user.role.label();
    let (start, end) = reports::today_range(&store.timezone)?;

    let (primary_metric_label, primary_metric_value, secondary_metric_label, secondary_metric_value) =
        match user.role {
            UserRole::Member => {
                let active_orders = Order::query()
                    .filter(Order::user_id.eq(user.id))
                    .filter(
                        Order::status.eq(OrderStatus::Pending)
                            | Order::status.eq(OrderStatus::Shipping),
                    )
                    .count()
                    .await?;
                let completed_orders = Order::query()
                    .filter(Order::user_id.eq(user.id))
                    .filter(Order::status.eq(OrderStatus::Delivered))
                    .count()
                    .await?;
                (
                    "Pesanan Aktif",
                    active_orders.to_string(),
                    "Pesanan Selesai",
                    completed_orders.to_string(),
                )
            }
            UserRole::Kasir => {
                let summary = reports::sales_summary(start, end).await?;
                let available = Product::query()
                    .filter(Product::published_at.is_not_null())
                    .filter(Product::stock_etalase.gt(0))
                    .count()
                    .await?;
                (
                    "Transaksi POS Hari Ini",
                    summary.pos_count.to_string(),
                    "Produk Siap Jual",
                    available.to_string(),
                )
            }
            UserRole::Gudang | UserRole::PenataBarang => {
                let critical = reports::critical_stock_count(store.critical_stock_threshold).await?;
                let total_products = Product::query().count().await?;
                (
                    "Produk Etalase Kritis",
                    critical.to_string(),
                    "Total SKU Terdaftar",
                    total_products.to_string(),
                )
            }
            UserRole::Kurir => {
                let ready = Order::query()
                    .filter(Order::courier_id.eq(Some(user.id)))
                    .filter(Order::status.eq(OrderStatus::Pending))
                    .count()
                    .await?;
                let shipping = Order::query()
                    .filter(Order::courier_id.eq(Some(user.id)))
                    .filter(Order::status.eq(OrderStatus::Shipping))
                    .count()
                    .await?;
                (
                    "Menunggu Diambil",
                    ready.to_string(),
                    "Dalam Pengiriman",
                    shipping.to_string(),
                )
            }
            UserRole::Editor => {
                let published = Product::query()
                    .filter(Product::published_at.is_not_null())
                    .count()
                    .await?;
                let drafts = Product::query()
                    .filter(Product::published_at.is_null())
                    .count()
                    .await?;
                (
                    "Produk Tayang",
                    published.to_string(),
                    "Produk Draft",
                    drafts.to_string(),
                )
            }
            UserRole::Manajer | UserRole::Admin => {
                let pending_online = Order::query()
                    .filter(Order::order_type.eq(OrderType::Online))
                    .filter(Order::status.eq(OrderStatus::Pending))
                    .count()
                    .await?;
                let critical = reports::critical_stock_count(store.critical_stock_threshold).await?;
                (
                    "Pesanan Online Menunggu",
                    pending_online.to_string(),
                    "Stok Etalase Kritis",
                    critical.to_string(),
                )
            }
        };

    Ok(view(
        "dashboard.index",
        data! {
            title => "Dashboard",
            role_label,
            primary_metric_label,
            primary_metric_value,
            secondary_metric_label,
            secondary_metric_value,
        },
    ))
}
