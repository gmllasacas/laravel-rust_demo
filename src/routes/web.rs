use laravel::auth::RedirectIfAuthenticated;
use laravel::prelude::*;

use crate::http::handlers::{auth, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.fallback(async || laravel::abort(404));
}
