//! Names the snippets of `concepts/form-class` use without defining them: the forms they build,
//! the `Post`, `Team` and `Role` models, and the handlers their routes point at.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Radio, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::common::User;

/// The page's newsletter form.
#[derive(Default)]
pub struct NewsletterForm;

impl Form for NewsletterForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("email").email().required(), Submit::make("Subscribe")]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/newsletter")
    }
}

/// The page's feedback form.
#[derive(Default)]
pub struct FeedbackForm;

impl Form for FeedbackForm {
    fn fields(&self) -> Vec<Item> {
        fields![Radio::make("mood").options(["love", "fine", "meh"]), Textarea::make("comment")]
    }
}

/// A form to edit a post.
#[derive(Default)]
pub struct EditPostForm;

impl Form for EditPostForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("title").required()]
    }
}

/// A contact form.
#[derive(Default)]
pub struct ContactForm;

impl Form for ContactForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("name").required(), TextInput::make("email").email().required()]
    }
}

/// A profile form.
#[derive(Default)]
pub struct ProfileForm;

impl Form for ProfileForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("name").required()]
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

/// A team, with the roles its members can have.
#[model]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub roles: HasMany<Role>,
}

/// A role of a team.
#[model]
pub struct Role {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
}

/// The roles the snippets read from a user, as `$user->isAdmin()` reads them in PHP.
pub trait Roles {
    fn is_admin(&self) -> bool;
}

impl Roles for User {
    fn is_admin(&self) -> bool {
        self.email.ends_with("@admin.test")
    }
}

/// The newsletter handlers.
pub mod newsletter {
    use laravel::prelude::*;

    pub async fn subscribe(_request: Request) -> laravel::Result<Redirect> {
        unreachable!("only compiled")
    }
}

/// The post handlers.
pub mod posts {
    use laravel::prelude::*;

    pub async fn store(_request: Request) -> laravel::Result<Redirect> {
        unreachable!("only compiled")
    }

    pub async fn update(_request: Request) -> laravel::Result<Redirect> {
        unreachable!("only compiled")
    }
}
