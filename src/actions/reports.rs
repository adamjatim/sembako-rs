use laravel::db::{self, col};
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::Serialize;

use crate::models::{Order, Product};

#[derive(Debug, Serialize)]
pub struct SalesSummary {
    pub pos_revenue: i64,
    pub pos_count: u64,
    pub online_revenue: i64,
    pub online_count: u64,
    pub total_revenue: i64,
    pub total_orders: u64,
}

#[derive(Debug, db::FromRow, Serialize)]
pub struct ProductSales {
    pub product_id: i64,
    pub product_name: String,
    pub quantity_sold: i64,
    pub gross_sales: i64,
}

pub fn today_range(timezone: &str) -> laravel::Result<(Timestamp, Timestamp)> {
    let local_now = laravel::now()
        .in_tz(timezone)
        .unwrap_or_else(|_| laravel::now());
    let start = local_now.start_of_day()?;
    let end = start.plus(1.day());

    Ok((start.timestamp(), end.timestamp()))
}

pub fn rolling_days_range(timezone: &str, days: i64) -> laravel::Result<(Timestamp, Timestamp)> {
    let local_now = laravel::now()
        .in_tz(timezone)
        .unwrap_or_else(|_| laravel::now());
    let end = local_now.start_of_day()?.plus(1.day());
    let start = end.minus(days.days());

    Ok((start.timestamp(), end.timestamp()))
}

pub fn month_range(timezone: &str) -> laravel::Result<(Timestamp, Timestamp)> {
    let local_now = laravel::now()
        .in_tz(timezone)
        .unwrap_or_else(|_| laravel::now());
    let start = local_now.first_of_month()?.start_of_day()?;
    let end = local_now.start_of_day()?.plus(1.day());

    Ok((start.timestamp(), end.timestamp()))
}

pub async fn sales_summary(
    start_at: Timestamp,
    end_at: Timestamp,
) -> laravel::Result<SalesSummary> {
    let pos = db::table("orders").filter(
        col("order_type").eq("pos")
            & col("status").eq("completed")
            & col("created_at").ge(start_at)
            & col("created_at").lt(end_at),
    );

    let pos_revenue = pos.sum::<i64>("total").await?.unwrap_or(0);
    let pos_count = pos.count().await?;

    let online = db::table("orders").filter(
        col("order_type").eq("online")
            & col("status").eq("delivered")
            & col("created_at").ge(start_at)
            & col("created_at").lt(end_at),
    );

    let online_revenue = online.sum::<i64>("total").await?.unwrap_or(0);
    let online_count = online.count().await?;

    Ok(SalesSummary {
        pos_revenue,
        pos_count,
        online_revenue,
        online_count,
        total_revenue: pos_revenue + online_revenue,
        total_orders: pos_count + online_count,
    })
}

pub async fn top_products(
    start_at: Timestamp,
    end_at: Timestamp,
    limit: u64,
) -> laravel::Result<Vec<ProductSales>> {
    db::table("order_items as oi")
        .join("orders as o", col("o.id").eq(col("oi.order_id")))
        .filter(
            (col("o.order_type").eq("pos") & col("o.status").eq("completed"))
                | (col("o.order_type").eq("online") & col("o.status").eq("delivered")),
        )
        .filter(col("o.created_at").ge(start_at) & col("o.created_at").lt(end_at))
        .select((
            "oi.product_id",
            "oi.product_name",
            col("oi.quantity").sum().alias("quantity_sold"),
            col("oi.subtotal").sum().alias("gross_sales"),
        ))
        .group_by(["oi.product_id", "oi.product_name"])
        .order_by(col("quantity_sold").desc())
        .order_by(col("oi.product_id").asc())
        .limit(limit)
        .get()
        .await
}

pub async fn recent_settled_orders(
    start_at: Timestamp,
    end_at: Timestamp,
    limit: u64,
) -> laravel::Result<Vec<Order>> {
    Order::query()
        .filter(
            (col("order_type").eq("pos") & col("status").eq("completed"))
                | (col("order_type").eq("online") & col("status").eq("delivered")),
        )
        .filter(Order::created_at.ge(start_at) & Order::created_at.lt(end_at))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .limit(limit)
        .get()
        .await
}

pub async fn critical_stock_count(threshold: i64) -> laravel::Result<u64> {
    Product::query()
        .filter(Product::stock_etalase.le(threshold))
        .count()
        .await
}

pub async fn stock_overview(threshold: i64, critical_only: bool) -> laravel::Result<Vec<Product>> {
    let mut query = Product::query()
        .order_by(Product::stock_etalase.asc())
        .order_by(Product::name.asc());

    if critical_only {
        query = query.filter(Product::stock_etalase.le(threshold));
    }

    query.get().await
}
