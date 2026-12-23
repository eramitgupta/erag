// pages: fields/composer
//! A stand-in for the reply handlers of the Composer page, so its form's route compiles.

use laravel::prelude::*;

pub async fn store(_request: Request) -> laravel::Result<Redirect> {
    unreachable!("only compiled")
}
