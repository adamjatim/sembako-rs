use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.rename_column("stock", "stock_gudang");
            table.index(["published_at", "category"]);
            table.index(["stock_etalase"]);
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.unique(["order_number"]);
            table.index(["order_type", "status", "created_at"]);
            table.index(["user_id", "created_at"]);
            table.index(["courier_id", "status"]);
        })
        .await?;

    tx.schema()
        .alter("stock_movements", |table| {
            table.index(["product_id", "created_at"]);
        })
        .await
}
