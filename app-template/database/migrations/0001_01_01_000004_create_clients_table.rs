use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("clients", |table| {
            table.id();
            table.string("name");
            table.string("email").nullable();
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await
}
