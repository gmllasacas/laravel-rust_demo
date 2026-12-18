use app::models::{Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;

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
