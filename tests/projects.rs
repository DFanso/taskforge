use app::models::{Project, Task, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_see_only_their_own_projects_with_open_task_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = Project::factory().for_(Project::user, &user).create().await?;
    Task::factory().count(2).for_(Task::project, &project).create().await?;
    Task::factory().done().for_(Task::project, &project).create().await?;
    Project::factory().create().await?;

    app.get("/projects")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 1)
        .first("projects", |row| {
            row.equals("id", project.id).equals("tasks_count", 2).etc()
        });

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .form([("name", "Garden shed"), ("description", "")])
        .await
        .assert_redirect();

    let project = Project::first_where(Project::user_id.eq(user.id))
        .await?
        .expect("project was created");
    assert_eq!(project.name, "Garden shed");
    assert_eq!(project.description, None);

    Ok(())
}

#[laravel::test]
async fn a_project_needs_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .from("/projects/create")
        .form([("name", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_empty("projects").await;

    Ok(())
}

#[laravel::test]
async fn owners_see_their_board(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let owner = User::find_or_fail(project.user_id).await?;
    Task::factory().count(3).for_(Task::project, &project).create().await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Show")
        .equals("project.id", project.id)
        .has_count("tasks", 3);

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_tell_a_project_exists(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let stranger = User::factory().create().await?;
    let url = format!("/projects/{}", project.id);

    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.get(format!("{url}/edit"))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.patch(&url)
        .acting_as(&stranger)
        .form([("name", "Mine now")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&stranger).await.assert_not_found();

    app.assert_model_exists(&project).await;

    Ok(())
}

#[laravel::test]
async fn owners_can_rename_a_project(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let owner = User::find_or_fail(project.user_id).await?;

    app.patch(format!("/projects/{}", project.id))
        .acting_as(&owner)
        .form([("name", "Renamed"), ("description", "New plan")])
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    let project = Project::find_or_fail(project.id).await?;
    assert_eq!(project.name, "Renamed");
    assert_eq!(project.description.as_deref(), Some("New plan"));

    Ok(())
}

#[laravel::test]
async fn deleting_a_project_deletes_its_tasks(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let owner = User::find_or_fail(project.user_id).await?;
    let task = Task::factory().for_(Task::project, &project).create().await?;

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/projects");

    app.assert_model_missing(&project).await;
    app.assert_model_missing(&task).await;

    Ok(())
}
