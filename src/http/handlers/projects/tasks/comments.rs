use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Comment, CommentPolicy, Project, ProjectPolicy, Task, User};

#[laravel::input(fills = Comment)]
#[validate(authorize(ProjectPolicy::view, route("project")))]
pub struct NewComment {
    #[validate(required, max_length(5000))]
    pub body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewComment>,
) -> laravel::Result<Redirect> {
    create!(task.comments() { user: &user, ..input }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, project: Project, comment: Comment) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::view, &project).await?;
    user.authorize(CommentPolicy::delete, &comment).await?;

    comment.delete().await?;

    inertia::flash("toast", "Comment deleted.")?;

    Ok(Redirect::back())
}
