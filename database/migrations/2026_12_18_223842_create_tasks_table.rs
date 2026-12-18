use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("notes").nullable();
            table.boolean("is_completed").default(false);
            table.timestamps();

            table.index(["user_id"]);
        })
        .await
}
