use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/greeting", async || "أهلاً من Laravel Rust");
    route.get("/users/{user}", async |user: User| user.name);

    route.fallback(async || laravel::abort(404));
}
