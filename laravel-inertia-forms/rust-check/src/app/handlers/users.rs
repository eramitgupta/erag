// pages: guide/quick-start
//! Stand-ins for the quick start's handlers, so its routes snippet compiles. The handlers the
//! page shows are compiled on their own.

use laravel::inertia::Page;
use laravel::prelude::*;

pub async fn index() -> laravel::Result<Page> {
    unreachable!("only compiled")
}

pub async fn create(_request: Request) -> laravel::Result<Page> {
    unreachable!("only compiled")
}

pub async fn store(_request: Request) -> laravel::Result<Redirect> {
    unreachable!("only compiled")
}
