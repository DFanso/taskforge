use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.string("status").length(20).default("todo");
            table.string("priority").length(20).default("medium");
            table.date("due_on").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.index(["project_id", "status"]);
            table.index(["status", "due_on"]);
        })
        .await
}
