use std::collections::BTreeMap;

use laravel::mail;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::mail::{DueSoonDigest, DueTask};
use crate::models::{Project, Task, User};

/// Emails every user a list of their open tasks due today or tomorrow.
#[derive(Queueable)]
pub struct SendDueSoonDigests;

#[job]
impl SendDueSoonDigests {
    pub async fn handle(self) -> laravel::Result<()> {
        let tasks = Task::query()
            .filter(Task::is_due_within(1))
            .with(Task::project.with(Project::user))
            .order_by(Task::due_on)
            .order_by(Task::id)
            .get()
            .await?;

        let mut digests: BTreeMap<i64, (User, Vec<DueTask>)> = BTreeMap::new();

        for task in &tasks {
            let owner = &task.project.user;

            digests
                .entry(owner.id)
                .or_insert_with(|| (User::clone(owner), Vec::new()))
                .1
                .push(DueTask::new(task)?);
        }

        for (user, tasks) in digests.into_values() {
            mail::to(&user).queue(DueSoonDigest::new(&user, tasks)?).await?;
        }

        Ok(())
    }
}
