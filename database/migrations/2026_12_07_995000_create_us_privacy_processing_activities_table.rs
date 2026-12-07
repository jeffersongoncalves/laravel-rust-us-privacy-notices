use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("us_privacy_processing_activities", |table| {
            table.id();
            table.string("name");
            table.text("purpose");
            table.json("consumers").nullable();
            table.json("data_categories").nullable();
            table.json("models").nullable();
            table.json("sources").nullable();
            table.json("recipients").nullable();
            table.string("retention").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await
}
