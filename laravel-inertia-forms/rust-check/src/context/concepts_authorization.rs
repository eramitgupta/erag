//! Names the snippets of `concepts/authorization` use without defining them: the policies they
//! check, the roles they read from a user, the `Plan` enum and the billing form.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::TextInput;
use erag_inertia_forms::prelude::*;
use laravel::auth::policy;
use serde::Serialize;

use super::common::User;

/// The roles the snippets read from a user, as `$user->isAdmin()` reads them in PHP.
pub trait Roles {
    fn is_admin(&self) -> bool;
    fn is_staff(&self) -> bool;
    fn is_guest(&self) -> bool;
}

impl Roles for User {
    fn is_admin(&self) -> bool {
        self.email.ends_with("@admin.test")
    }

    fn is_staff(&self) -> bool {
        self.email.ends_with(".test")
    }

    fn is_guest(&self) -> bool {
        self.email_verified_at.is_none()
    }
}

/// Who may see and change salaries.
pub struct SalaryPolicy;

#[policy]
impl SalaryPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_admin()
    }
}

/// What a user may do with posts.
pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn reassign(user: &User) -> bool {
        user.is_admin()
    }

    pub fn pin(user: &User) -> bool {
        user.is_staff()
    }
}

/// Who may change the billing settings.
pub struct BillingPolicy;

#[policy]
impl BillingPolicy {
    pub fn update(user: &User) -> bool {
        user.is_admin()
    }
}

/// The plans a team can be on.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Pro,
}

impl Choice for Plan {
    fn cases() -> Vec<Self> {
        vec![Self::Free, Self::Pro]
    }
}

/// The billing settings form.
#[derive(Default)]
pub struct BillingForm;

impl Form for BillingForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("company").required()]
    }
}
