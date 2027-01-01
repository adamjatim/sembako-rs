use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("returns", |table| {
            table.id();
            table.foreign_id("order_id").constrained();
            table.foreign_id("product_id").constrained();
            table.integer("quantity");
            table.string("reason");
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.timestamp("created_at");
        })
        .await
}