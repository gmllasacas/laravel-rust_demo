use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{Task, TaskPolicy, User};

#[laravel::query]
pub struct TaskFilters {
    pub filter: Option<String>,
}

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct StoreTask {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}

#[laravel::input(fills = Task)]
#[validate(authorize(TaskPolicy::update, route))]
pub struct UpdateTask {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(2000))]
    pub notes: Sometimes<Option<String>>,
    pub is_completed: Sometimes<bool>,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TaskFilters>,
) -> laravel::Result<Page> {
    let filter = match query.filter.as_deref() {
        Some("active") => "active",
        Some("completed") => "completed",
        _ => "all",
    };

    let all_tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .latest(Task::id)
        .get()
        .await?;

    let all_count = all_tasks.len();
    let completed_count = all_tasks.iter().filter(|task| task.is_completed).count();
    let active_count = all_count - completed_count;

    let tasks: Vec<Task> = all_tasks
        .into_iter()
        .filter(|task| match filter {
            "active" => !task.is_completed,
            "completed" => task.is_completed,
            _ => true,
        })
        .collect();

    Ok(inertia::render(
        "Tasks/Index",
        props! {
            tasks => tasks,
            filter => filter,
            counts => props! {
                all => all_count,
                active => active_count,
                completed => completed_count,
            },
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreTask>,
) -> laravel::Result<Redirect> {
    create!(Task {
        user: &user,
        ..form
    })
    .await?;

    Ok(Redirect::to("/tasks"))
}

pub async fn update(
    mut task: Task,
    Valid(form): Valid<UpdateTask>,
) -> laravel::Result<Redirect> {
    update!(task { ..form }).await?;

    Ok(Redirect::to("/tasks"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    task: Task,
) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::delete, &task).await?;
    task.delete().await?;

    Ok(Redirect::to("/tasks"))
}
