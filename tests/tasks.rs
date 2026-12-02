use app::models::{Comment, Priority, Project, Task, TaskStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn owned_project() -> laravel::Result<(User, Project)> {
    let user = User::factory().create().await?;
    let project = Project::factory().for_(Project::user, &user).create().await?;

    Ok((user, project))
}

#[laravel::test]
async fn owners_can_add_tasks_with_a_default_priority(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&user)
        .form([("title", "Buy lumber"), ("due_on", "2027-03-01")])
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    let task = Task::first_where(Task::project_id.eq(project.id))
        .await?
        .expect("task was created");
    assert_eq!(task.title, "Buy lumber");
    assert_eq!(task.status, TaskStatus::Todo);
    assert_eq!(task.priority, Priority::Medium);
    assert_eq!(task.due_on.map(|date| date.to_string()).as_deref(), Some("2027-03-01"));

    Ok(())
}

#[laravel::test]
async fn new_tasks_are_validated(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&user)
        .from(&format!("/projects/{}", project.id))
        .form([("title", ""), ("priority", "urgent"), ("due_on", "not-a-date")])
        .await
        .assert_redirect_back_with_errors(&["title", "priority", "due_on"]);

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_add_tasks_to_a_project(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&stranger)
        .form([("title", "Sneaky")])
        .await
        .assert_not_found();

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn a_task_is_only_reachable_through_its_own_project(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;
    let elsewhere = Task::factory().create().await?;

    app.get(format!("/projects/{}/tasks/{}", project.id, elsewhere.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_task_page_shows_its_comments(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;
    let task = Task::factory().for_(Task::project, &project).create().await?;
    create!(Comment::factory() { task: &task, user: &user, body: "Looks good" }).await?;

    app.get(format!("/projects/{}/tasks/{}", project.id, task.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Show")
        .equals("task.id", task.id)
        .has_count("comments", 1)
        .first("comments", |comment| {
            comment
                .equals("body", "Looks good")
                .equals("user.name", user.name.as_str())
                .missing("user.password")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn finishing_a_task_records_when_and_reopening_clears_it(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;
    let task = create!(Task::factory() { project: &project, title: "Paint fence" }).await?;
    let url = format!("/projects/{}/tasks/{}", project.id, task.id);

    app.patch(&url)
        .acting_as(&user)
        .form([("status", "done")])
        .await
        .assert_redirect();

    let finished = Task::find_or_fail(task.id).await?;
    assert_eq!(finished.status, TaskStatus::Done);
    assert_eq!(finished.title, "Paint fence");
    assert!(finished.completed_at.is_some());

    app.patch(&url)
        .acting_as(&user)
        .form([("status", "in_progress")])
        .await
        .assert_redirect();

    let reopened = Task::find_or_fail(task.id).await?;
    assert_eq!(reopened.status, TaskStatus::InProgress);
    assert!(reopened.completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn owners_can_edit_task_details(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;
    let task = Task::factory().due_in(3).for_(Task::project, &project).create().await?;

    app.patch(format!("/projects/{}/tasks/{}", project.id, task.id))
        .acting_as(&user)
        .form([
            ("title", "Paint fence twice"),
            ("description", ""),
            ("priority", "high"),
            ("due_on", ""),
        ])
        .await
        .assert_redirect();

    let task = Task::find_or_fail(task.id).await?;
    assert_eq!(task.title, "Paint fence twice");
    assert_eq!(task.description, None);
    assert_eq!(task.priority, Priority::High);
    assert_eq!(task.due_on, None);

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_change_or_delete_tasks(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let stranger = User::factory().create().await?;
    let url = format!("/projects/{}/tasks/{}", task.project_id, task.id);

    app.patch(&url)
        .acting_as(&stranger)
        .form([("status", "done")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&stranger).await.assert_not_found();

    let task = Task::find_or_fail(task.id).await?;
    assert_eq!(task.status, TaskStatus::Todo);

    Ok(())
}

#[laravel::test]
async fn owners_can_delete_a_task(app: Application) -> laravel::Result<()> {
    let (user, project) = owned_project().await?;
    let task = Task::factory().for_(Task::project, &project).create().await?;

    app.delete(format!("/projects/{}/tasks/{}", project.id, task.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    app.assert_model_missing(&task).await;

    Ok(())
}
