use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{dashboard, projects, registrations, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/", welcome::show);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("register"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/dashboard", dashboard::show);

        resource!(projects);
        resource!(projects::tasks).scope_bindings();
        resource!(projects::tasks::comments).scope_bindings();
    });

    route.fallback(async || laravel::abort(404));
}
