use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Task, User};

#[model]
pub struct Project {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub tasks: HasMany<Task>,
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub fn view(user: &User, project: &Project) -> Access {
        Self::owner_only(user, project)
    }

    pub fn update(user: &User, project: &Project) -> Access {
        Self::owner_only(user, project)
    }

    pub fn delete(user: &User, project: &Project) -> Access {
        Self::owner_only(user, project)
    }
}

impl ProjectPolicy {
    // Other users' projects answer 404 so their existence isn't revealed...
    fn owner_only(user: &User, project: &Project) -> Access {
        if user.id == project.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            user: User::factory(),
            name: fake.company(),
            description: fake.sentence(),
        })
    }
}
