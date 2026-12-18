use app::models::{Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_only_see_their_own_tasks(app: Application) -> laravel::Result<()> {
    let user_a = User::factory().create().await?;
    let user_b = User::factory().create().await?;

    create!(Task::factory() { user: &user_a, title: "User A first task" }).await?;
    create!(Task::factory() { user: &user_a, title: "User A second task" }).await?;
    create!(Task::factory() { user: &user_b, title: "User B secret task" }).await?;

    let response = app.get("/tasks").acting_as(&user_a).await;

    response.assert_ok();

    response
        .assert_inertia()
        .component("Tasks/Index")
        .equals("filter", "all")
        .equals("counts.all", 2)
        .equals("counts.active", 2)
        .equals("counts.completed", 0)
        .has_count("tasks", 2);

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_filtered_by_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Task::factory() { user: &user, title: "Active task" }).await?;
    create!(Task::factory().completed() { user: &user, title: "Done task" }).await?;

    app.get("/tasks?filter=active")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filter", "active")
        .equals("counts.all", 2)
        .equals("counts.active", 1)
        .equals("counts.completed", 1)
        .has_count("tasks", 1);

    app.get("/tasks?filter=completed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filter", "completed")
        .has_count("tasks", 1);

    app.get("/tasks?filter=unknown")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filter", "all")
        .has_count("tasks", 2);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/tasks")
        .acting_as(&user)
        .form([("title", "Buy milk"), ("notes", "2%")])
        .await;

    response.assert_redirect_to("/tasks");

    let task = Task::query()
        .filter(Task::user_id.eq(user.id))
        .first_or_fail()
        .await?;

    assert_eq!(task.title, "Buy milk");
    assert_eq!(task.notes.as_deref(), Some("2%"));
    assert!(!task.is_completed);

    Ok(())
}

#[laravel::test]
async fn creating_a_task_requires_a_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/tasks")
        .acting_as(&user)
        .form([("title", "   "), ("notes", "Orphan notes")])
        .await;

    response.assert_invalid(&["title"]);

    assert_eq!(Task::query().filter(Task::user_id.eq(user.id)).count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_create_tasks(app: Application) {
    app.post("/tasks")
        .form([("title", "Unauthorized task")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_update_their_own_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        title: "Original title",
        notes: Some("Original notes".to_string()),
    })
    .await?;

    let response = app
        .patch(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([("title", "Updated title"), ("notes", "Updated notes")])
        .await;

    response.assert_redirect_to("/tasks");

    let updated = Task::find_or_fail(task.id).await?;
    assert_eq!(updated.title, "Updated title");
    assert_eq!(updated.notes.as_deref(), Some("Updated notes"));
    assert!(!updated.is_completed);

    Ok(())
}

#[laravel::test]
async fn updating_a_task_rejects_empty_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user, title: "Keep me" }).await?;

    let response = app
        .patch(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([("title", "   ")])
        .await;

    response.assert_invalid(&["title"]);

    let unchanged = Task::find_or_fail(task.id).await?;
    assert_eq!(unchanged.title, "Keep me");

    Ok(())
}

#[laravel::test]
async fn users_cannot_update_another_users_task(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &owner, title: "Owner task" }).await?;

    let response = app
        .patch(format!("/tasks/{}", task.id))
        .acting_as(&other_user)
        .form([("title", "Hacked title")])
        .await;

    response.assert_forbidden();

    let unchanged = Task::find_or_fail(task.id).await?;
    assert_eq!(unchanged.title, "Owner task");

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_toggle_task_completion(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user, title: "Toggle me" }).await?;

    app.patch(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .json(json!({ "is_completed": true }))
        .await
        .assert_redirect_to("/tasks");

    let completed = Task::find_or_fail(task.id).await?;
    assert!(completed.is_completed);
    assert_eq!(completed.title, "Toggle me");

    app.patch(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .json(json!({ "is_completed": false }))
        .await
        .assert_redirect_to("/tasks");

    let active = Task::find_or_fail(task.id).await?;
    assert!(!active.is_completed);

    Ok(())
}

#[laravel::test]
async fn users_cannot_toggle_another_users_task(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &owner, title: "Private task" }).await?;

    app.patch(format!("/tasks/{}", task.id))
        .acting_as(&other_user)
        .json(json!({ "is_completed": true }))
        .await
        .assert_forbidden();

    let unchanged = Task::find_or_fail(task.id).await?;
    assert!(!unchanged.is_completed);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_delete_their_own_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user, title: "Delete me" }).await?;

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/tasks");

    assert!(Task::find(task.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_another_users_task(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &owner, title: "Keep me" }).await?;

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&other_user)
        .await
        .assert_forbidden();

    assert!(Task::find(task.id).await?.is_some());

    Ok(())
}
