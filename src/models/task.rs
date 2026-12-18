use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub notes: Option<String>,
    #[default]
    pub is_completed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub fn update(user: &User, task: &Task) -> bool {
        user.id == task.user_id
    }

    pub fn delete(user: &User, task: &Task) -> bool {
        user.id == task.user_id
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            user: User::factory(),
            title: fake.sentence(),
            notes: None::<String>,
            is_completed: false,
        })
    }

    pub fn completed(self) -> Self {
        self.state(|task, _| task.is_completed(true))
    }
}
