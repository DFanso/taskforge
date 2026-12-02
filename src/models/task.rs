use laravel::db::Condition;
use laravel::model::{BelongsTo, Changes, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{Comment, Project};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[model(hooks)]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub status: TaskStatus,
    #[default]
    pub priority: Priority,
    pub due_on: Option<Date>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub comments: HasMany<Comment>,
}

impl Task {
    pub fn is_open() -> Condition {
        Task::status.ne(TaskStatus::Done)
    }

    pub fn is_overdue() -> Condition {
        Task::is_open() & Task::due_on.lt(laravel::time::today())
    }

    pub fn is_due_within(days: i64) -> Condition {
        let today = laravel::time::today();

        Task::is_open() & Task::due_on.between(today, today.saturating_add(days.days()))
    }
}

impl Hooks for Task {
    async fn creating(task: &mut Draft<Self>) -> laravel::Result<()> {
        if task.get(Task::status).is_some_and(|status| *status == TaskStatus::Done) {
            task.set(Task::completed_at, Some(laravel::now().timestamp()));
        }

        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Task::status) {
            self.completed_at = (self.status == TaskStatus::Done).then(|| laravel::now().timestamp());
        }

        Ok(())
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            project: Project::factory(),
            title: fake.sentence(),
            description: fake.paragraph(),
        })
    }

    pub fn done(self) -> Self {
        self.state(|task, _| task.status(TaskStatus::Done))
    }

    pub fn due_in(self, days: i64) -> Self {
        self.state(move |task, _| task.due_on(laravel::time::today().saturating_add(days.days())))
    }
}
