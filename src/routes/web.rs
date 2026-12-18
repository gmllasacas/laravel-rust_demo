use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, tasks};

pub fn routes(route: &mut Router) {
    route.get("/", auth::home);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/tasks", tasks::index);
        route.post("/tasks", tasks::store);
        route.patch("/tasks/{task}", tasks::update);
        route.delete("/tasks/{task}", tasks::destroy);
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
