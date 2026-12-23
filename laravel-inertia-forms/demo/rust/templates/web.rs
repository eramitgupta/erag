use laravel::prelude::*;

use crate::http::handlers::example;

pub fn routes(route: &mut Router) {
    route.get("/example", example::create);
    route.post("/example", example::store);
}
