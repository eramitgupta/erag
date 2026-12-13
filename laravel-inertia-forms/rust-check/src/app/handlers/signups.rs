// pages: concepts/wizard
//! A stand-in for the wizard page's signup handler, which its `SignupForm` sends to.

use laravel::prelude::*;

pub async fn store(_request: Request) -> laravel::Result<Redirect> {
    unreachable!("only compiled")
}
