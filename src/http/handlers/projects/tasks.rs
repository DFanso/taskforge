pub mod comments;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::http::handlers::projects;
use crate::models::{Comment, Priority, Project, ProjectPolicy, Task, TaskStatus, User};

#[laravel::input(fills = Task)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct NewTask {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    pub priority: Sometimes<Priority>,
    pub due_on: Option<Date>,
}

#[laravel::input(fills = Task)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct EditTask {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(5000))]
    pub description: Sometimes<Option<String>>,
    pub status: Sometimes<TaskStatus>,
    pub priority: Sometimes<Priority>,
    pub due_on: Sometimes<Option<Date>>,
}

pub async fn store(project: Project, Valid(input): Valid<NewTask>) -> laravel::Result<Redirect> {
    create!(project.tasks() { ..input }).await?;

    inertia::flash("toast", "Task added.")?;

    Ok(redirect!(projects::show, &project))
}

pub async fn show(user: Authenticated<User>, project: Project, task: Task) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let comments = task
        .comments()
        .with(Comment::user)
        .order_by(Comment::created_at)
        .order_by(Comment::id)
        .get()
        .await?;

    Ok(inertia::render("Tasks/Show", props! { project, task, comments }))
}

pub async fn update(mut task: Task, Valid(input): Valid<EditTask>) -> laravel::Result<Redirect> {
    update!(task { ..input }).await?;

    inertia::flash("toast", "Task updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, project: Project, task: Task) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::update, &project).await?;

    task.delete().await?;

    inertia::flash("toast", "Task deleted.")?;

    Ok(redirect!(projects::show, &project))
}
