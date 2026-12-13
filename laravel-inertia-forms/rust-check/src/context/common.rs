//! Names every page's snippets may use without defining them, as the PHP snippets assume
//! `$user`, a `User` model and the app's routes.

use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

/// The app's users, as a new Laravel Rust app's `src/models/user.rs` defines them.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The user a snippet's `user` stands for. Snippets are compiled, never run, so it's never built.
pub fn sample_user() -> User {
    unreachable!("snippets are only compiled")
}
