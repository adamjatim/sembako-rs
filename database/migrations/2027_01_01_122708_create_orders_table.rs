use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.string("order_type").default("pos");
            table.string("status").default("completed");
            table.integer("total");
            table.string("order_number").nullable();
            table.string("address").nullable();
            table.string("phone").nullable();
            table.foreign_id("courier_id").nullable().references("users").null_on_delete();
            table.timestamp("shipping_at").nullable();
            table.timestamp("delivered_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.string("cancel_reason").nullable();
            table.timestamps();
        })
        .await
}