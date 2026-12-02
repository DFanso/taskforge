use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::models::{Project, Task, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let owned = || Task::project_id.is_in(user.projects().select_column(Project::id));

    let (projects, open, overdue, upcoming) = task::try_join!(
        user.projects().count(),
        Task::query().filter(owned() & Task::is_open()).count(),
        Task::query().filter(owned() & Task::is_overdue()).count(),
        Task::query()
            .filter(owned() & Task::is_due_within(7))
            .with(Task::project)
            .order_by(Task::due_on)
            .order_by(Task::id)
            .limit(10)
            .get(),
    )?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats => json!({ "projects": projects, "open": open, "overdue": overdue }),
            upcoming,
        },
    ))
}
