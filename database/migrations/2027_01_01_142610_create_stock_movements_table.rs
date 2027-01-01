use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.string("type");
            table.integer("quantity");
            table.string("from_location").nullable();
            table.string("to_location").nullable();
            table.text("note").nullable();
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.timestamp("created_at");
        })
        .await
}