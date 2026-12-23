//! Names the snippets of `concepts/validation` use without defining them: the forms they
//! validate, the `Post` and `Message` models with their fill structs, and `Coupon`.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Select, TextInput};
use erag_inertia_forms::prelude::*;
use laravel::model::{Fill, model};
use laravel::time::Timestamp;
use serde::Deserialize;

/// The contact form whose rules the page inspects.
#[derive(Default)]
pub struct ContactForm;

impl Form for ContactForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required().max_length(50),
            TextInput::make("email").email().required(),
            Select::make("plan").options([("free", "Free"), ("team", "Team")]),
        ]
    }
}

/// A message sent with the contact form.
#[model]
pub struct Message {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub plan: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The columns of a new [`Message`] the contact form fills.
#[derive(Deserialize, Fill)]
#[fills(Message)]
pub struct NewMessage {
    pub name: String,
    pub email: String,
    pub plan: Option<String>,
}

/// A form to edit a post.
#[derive(Default)]
pub struct EditPostForm;

impl Form for EditPostForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("title").required()]
    }
}

/// A blog post.
#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The columns of a [`Post`] the edit form fills.
#[derive(Deserialize, Fill)]
#[fills(Post)]
pub struct PostInput {
    pub title: String,
}

/// The shop's coupons.
pub struct Coupon;

impl Coupon {
    /// Whether `code` is a coupon that hasn't expired.
    pub fn valid(code: &str) -> bool {
        code == "WELCOME10"
    }
}
