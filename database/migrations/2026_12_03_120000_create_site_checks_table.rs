use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("site_checks", |table| {
            table.id();
            table.string("url");
            table.integer("status_code").nullable();
            table.integer("response_ms").nullable();
            table.string("error").nullable();
            table.timestamp("checked_at").nullable();
            table.timestamps();
        })
        .await
}
