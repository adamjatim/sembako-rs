use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("sku").unique();
            table.string("name");
            table.string("category").nullable();
            table.integer("price");
            table.integer("member_discount").default(0);
            table.integer("stock").default(0);
            table.integer("stock_etalase").default(0);
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await
}