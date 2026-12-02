use app::jobs::SendDueSoonDigests;
use app::mail::DueSoonDigest;
use app::models::{Project, Task, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn each_user_gets_one_digest_of_their_open_tasks_due_soon(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = Project::factory().for_(Project::user, &user).create().await?;
    create!(Task::factory().due_in(0) { project: &project, title: "Due today" }).await?;
    create!(Task::factory().due_in(1) { project: &project, title: "Due tomorrow" }).await?;
    create!(Task::factory().due_in(5) { project: &project, title: "Due next week" }).await?;
    create!(Task::factory().done().due_in(0) { project: &project, title: "Already done" }).await?;

    let other = Task::factory().due_in(1).create().await?;
    let other_owner = User::find_or_fail(Project::find_or_fail(other.project_id).await?.user_id).await?;

    let mail = mail::fake();

    app.job(SendDueSoonDigests).await.assert_succeeded();

    mail.assert_queued_times::<DueSoonDigest>(2);
    mail.assert_queued_where::<DueSoonDigest>(|queued| {
        let titles: Vec<&str> = queued.mailable().tasks.iter().map(|task| task.title.as_str()).collect();

        queued.has_to(&user.email) && titles == ["Due today", "Due tomorrow"]
    });
    mail.assert_queued_where::<DueSoonDigest>(|queued| {
        queued.has_to(&other_owner.email) && queued.mailable().tasks.len() == 1
    });

    Ok(())
}

#[laravel::test]
async fn nobody_is_emailed_when_nothing_is_due(app: Application) -> laravel::Result<()> {
    Task::factory().due_in(4).create().await?;
    Task::factory().create().await?;

    let mail = mail::fake();

    app.job(SendDueSoonDigests).await.assert_succeeded();

    mail.assert_nothing_sent();

    Ok(())
}
