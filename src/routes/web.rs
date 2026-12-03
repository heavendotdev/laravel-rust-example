use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{site_checks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/checks", site_checks::index);
    route.post("/checks", site_checks::store);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
