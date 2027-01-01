use laravel::config::Section;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::reports;
use crate::config::store::Store;

#[laravel::query]
#[derive(Serialize)]
pub struct PeriodFilter {
    #[default = "7d".to_owned()]
    #[validate(one_of(["today", "7d", "30d"]))]
    pub period: String,
}

#[laravel::query]
#[derive(Serialize)]
pub struct StockReportFilter {
    #[serde(default)]
    pub critical_only: bool,
}

fn range_for_period(
    timezone: &str,
    period: &str,
) -> laravel::Result<(laravel::time::Timestamp, laravel::time::Timestamp)> {
    match period {
        "today" => reports::today_range(timezone),
        "30d" => reports::rolling_days_range(timezone, 30),
        _ => reports::rolling_days_range(timezone, 7),
    }
}

pub async fn index(store: Section<Store>) -> laravel::Result<View> {
    let (today_start, today_end) = reports::today_range(&store.timezone)?;
    let (week_start, week_end) = reports::rolling_days_range(&store.timezone, 7)?;
    let (month_start, month_end) = reports::month_range(&store.timezone)?;

    let today = reports::sales_summary(today_start, today_end).await?;
    let week = reports::sales_summary(week_start, week_end).await?;
    let month = reports::sales_summary(month_start, month_end).await?;
    let top_products = reports::top_products(week_start, week_end, 10).await?;
    let critical_stock_count =
        reports::critical_stock_count(store.critical_stock_threshold).await?;

    Ok(view(
        "manager.index",
        data! {
            title => "Laporan Manajer",
            today,
            week,
            month,
            top_products,
            critical_stock_count,
            critical_threshold => store.critical_stock_threshold,
        },
    ))
}

pub async fn sales(
    store: Section<Store>,
    Query(filters): Query<PeriodFilter>,
) -> laravel::Result<View> {
    let (start_at, end_at) = range_for_period(&store.timezone, &filters.period)?;
    let summary = reports::sales_summary(start_at, end_at).await?;
    let orders = reports::recent_settled_orders(start_at, end_at, 50).await?;

    Ok(view(
        "manager.sales",
        data! {
            title => "Laporan Penjualan",
            filters,
            summary,
            orders,
        },
    ))
}

pub async fn top_products(
    store: Section<Store>,
    Query(filters): Query<PeriodFilter>,
) -> laravel::Result<View> {
    let (start_at, end_at) = range_for_period(&store.timezone, &filters.period)?;
    let products = reports::top_products(start_at, end_at, 25).await?;

    Ok(view(
        "manager.top_products",
        data! {
            title => "Produk Terlaris",
            filters,
            products,
        },
    ))
}

pub async fn stock(
    store: Section<Store>,
    Query(filters): Query<StockReportFilter>,
) -> laravel::Result<View> {
    let products =
        reports::stock_overview(store.critical_stock_threshold, filters.critical_only).await?;
    let critical_count = reports::critical_stock_count(store.critical_stock_threshold).await?;

    Ok(view(
        "manager.stock",
        data! {
            title => "Laporan Kondisi Stok",
            products,
            filters,
            threshold => store.critical_stock_threshold,
            critical_count,
        },
    ))
}
