use laravel::mail::Mailable;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::http::handlers::{dashboard, projects};
use crate::models::{Task, User};

#[derive(Mailable)]
#[mail(subject = "Your tasks due soon")]
pub struct DueSoonDigest {
    pub name: String,
    pub tasks: Vec<DueTask>,
    pub dashboard_url: String,
}

impl DueSoonDigest {
    pub fn new(user: &User, tasks: Vec<DueTask>) -> laravel::Result<Self> {
        Ok(Self {
            name: user.name.clone(),
            tasks,
            dashboard_url: route!(dashboard::show)?,
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DueTask {
    pub title: String,
    pub project: String,
    pub due_on: Option<Date>,
    pub url: String,
}

impl DueTask {
    /// Builds a digest row from a task whose `project` relationship is loaded.
    pub fn new(task: &Task) -> laravel::Result<Self> {
        Ok(Self {
            title: task.title.clone(),
            project: task.project.name.clone(),
            due_on: task.due_on,
            url: route!(projects::tasks::show, &*task.project, task)?,
        })
    }
}
