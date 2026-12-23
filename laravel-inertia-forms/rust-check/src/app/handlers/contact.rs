// pages: translations
//! A stand-in for the contact handler the translations pages' forms submit to.

use laravel::prelude::*;

pub async fn store(_request: Request) -> laravel::Result<Redirect> {
    unreachable!("only compiled")
}
