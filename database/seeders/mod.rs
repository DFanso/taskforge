use laravel::db::seeder;
use laravel::model::create;
use laravel::time::ToSpan;

use crate::models::{Comment, Priority, Project, Task, TaskStatus, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let today = laravel::time::today();

    let launch = create!(Project {
        user: &user,
        name: "Website launch",
        description: "Everything that needs to ship before the new site goes live.",
    })
    .await?;

    let tasks = create!([
        Task {
            project: &launch,
            title: "Write launch announcement",
            description: "Short post for the blog and newsletter: what's new, who it's for, and a link to sign up.",
            priority: Priority::High,
            due_on: today,
        },
        Task {
            project: &launch,
            title: "Set up uptime monitoring",
            description: "Ping the health route every minute and alert the team channel after two failures.",
            status: TaskStatus::InProgress,
            due_on: today.saturating_add(3.days()),
        },
        Task {
            project: &launch,
            title: "Pick a domain name",
            status: TaskStatus::Done,
            priority: Priority::Low,
        },
    ])
    .await?;

    create!([
        Comment {
            task: &tasks[0],
            user: &user,
            body: "Outline is done. Need a screenshot of the new dashboard."
        },
        Comment {
            task: &tasks[0],
            user: &user,
            body: "Legal asked us to mention the updated privacy policy."
        },
    ])
    .await?;

    let garden = create!(Project {
        user: &user,
        name: "Spring garden",
        description: "Beds, seeds, and the shed repair before planting season.",
    })
    .await?;

    create!([
        Task {
            project: &garden,
            title: "Order tomato and basil seeds",
            due_on: today.saturating_add(5.days())
        },
        Task {
            project: &garden,
            title: "Replace the shed door hinge",
            priority: Priority::High
        },
        Task {
            project: &garden,
            title: "Build a second raised bed",
            priority: Priority::Low
        },
    ])
    .await?;

    Ok(())
}
