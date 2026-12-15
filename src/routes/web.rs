use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{users, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    resource!(users);

    route.fallback(async || laravel::abort(404));
}
