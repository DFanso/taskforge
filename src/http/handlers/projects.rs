pub mod tasks;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Priority, Project, ProjectPolicy, Task, User};

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct NewProject {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
}

#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct EditProject {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let projects = user
        .projects()
        .with_count(Project::tasks.query(|tasks| tasks.filter(Task::is_open())))
        .order_by(Project::name)
        .order_by(Project::id)
        .get()
        .await?;

    Ok(inertia::render("Projects/Index", props! { projects }))
}

pub async fn create() -> Page {
    inertia::render("Projects/Create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewProject>,
) -> laravel::Result<Redirect> {
    let project = create!(Project { user: &user, ..input }).await?;

    inertia::flash("toast", "Project created.")?;

    Ok(redirect!(show, &project))
}

pub async fn show(user: Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let tasks = project
        .tasks()
        .with_count(Task::comments)
        .in_order_of(Task::priority, [Priority::High, Priority::Medium, Priority::Low])
        .order_by(Task::id)
        .get()
        .await?;

    Ok(inertia::render("Projects/Show", props! { project, tasks }))
}

pub async fn edit(user: Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::update, &project).await?;

    Ok(inertia::render("Projects/Edit", props! { project }))
}

pub async fn update(mut project: Project, Valid(input): Valid<EditProject>) -> laravel::Result<Redirect> {
    update!(project { ..input }).await?;

    inertia::flash("toast", "Project updated.")?;

    Ok(redirect!(show, &project))
}

pub async fn destroy(user: Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::delete, &project).await?;

    project.delete().await?;

    inertia::flash("toast", "Project deleted.")?;

    Ok(redirect!(index))
}
