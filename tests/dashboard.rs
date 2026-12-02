use app::models::{Project, Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_summarises_only_the_users_own_work(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = Project::factory().for_(Project::user, &user).create().await?;

    let due_soon = create!(Task::factory().due_in(2) { project: &project, title: "Ship it" }).await?;
    Task::factory()
        .due_in(-3)
        .for_(Task::project, &project)
        .create()
        .await?;
    Task::factory()
        .done()
        .due_in(1)
        .for_(Task::project, &project)
        .create()
        .await?;
    Task::factory().for_(Task::project, &project).create().await?;

    Task::factory().due_in(1).create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats", json!({ "projects": 1, "open": 3, "overdue": 1 }))
        .has_count("upcoming", 1)
        .first("upcoming", |task| {
            task.equals("id", due_soon.id)
                .equals("project.name", project.name.as_str())
                .etc()
        });

    Ok(())
}
