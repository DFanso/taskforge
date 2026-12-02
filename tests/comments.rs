use app::models::{Comment, Project, Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn owned_task() -> laravel::Result<(User, Task)> {
    let user = User::factory().create().await?;
    let project = Project::factory().for_(Project::user, &user).create().await?;
    let task = Task::factory().for_(Task::project, &project).create().await?;

    Ok((user, task))
}

fn comments_url(task: &Task) -> String {
    format!("/projects/{}/tasks/{}/comments", task.project_id, task.id)
}

#[laravel::test]
async fn owners_can_comment_on_a_task(app: Application) -> laravel::Result<()> {
    let (user, task) = owned_task().await?;

    app.post(comments_url(&task))
        .acting_as(&user)
        .form([("body", "Ordered the paint.")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "comments",
        json!({ "task_id": task.id, "user_id": user.id, "body": "Ordered the paint." }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_comment_needs_a_body(app: Application) -> laravel::Result<()> {
    let (user, task) = owned_task().await?;

    app.post(comments_url(&task))
        .acting_as(&user)
        .form([("body", "")])
        .await
        .assert_invalid(&["body"]);

    app.assert_database_empty("comments").await;

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_comment(app: Application) -> laravel::Result<()> {
    let (_, task) = owned_task().await?;
    let stranger = User::factory().create().await?;

    app.post(comments_url(&task))
        .acting_as(&stranger)
        .form([("body", "Hello?")])
        .await
        .assert_not_found();

    app.assert_database_empty("comments").await;

    Ok(())
}

#[laravel::test]
async fn authors_can_delete_their_comments(app: Application) -> laravel::Result<()> {
    let (user, task) = owned_task().await?;
    let comment = create!(Comment::factory() { task: &task, user: &user }).await?;

    app.delete(format!("{}/{}", comments_url(&task), comment.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_model_missing(&comment).await;

    Ok(())
}

#[laravel::test]
async fn only_the_author_may_delete_a_comment(app: Application) -> laravel::Result<()> {
    let (user, task) = owned_task().await?;
    let comment = create!(Comment::factory() { task: &task }).await?;

    app.delete(format!("{}/{}", comments_url(&task), comment.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_model_exists(&comment).await;

    Ok(())
}
