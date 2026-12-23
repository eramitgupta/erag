//! Names the snippets of `concepts/model-binding` use without defining them: the `Post` and
//! `Team` models, the post form and its fill struct, the settings form and the post handlers.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::TextInput;
use erag_inertia_forms::prelude::*;
use laravel::model::{Fill, model};
use laravel::time::Timestamp;
use serde::Deserialize;
use serde_json::Value;

/// A blog post.
#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The columns of a [`Post`] the post form fills.
#[derive(Deserialize, Fill)]
#[fills(Post)]
pub struct PostInput {
    pub title: String,
}

/// The post form.
#[derive(Default)]
pub struct PostForm;

impl Form for PostForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("title").default("Untitled")]
    }
}

/// A team, with its settings in a JSON column.
#[model]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub settings: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The team settings form.
#[derive(Default)]
pub struct SettingsForm;

impl Form for SettingsForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("team_name").required()]
    }
}

/// The post handlers.
pub mod posts {
    use laravel::prelude::*;

    pub async fn index(_request: Request) -> laravel::Result<Redirect> {
        unreachable!("only compiled")
    }

    pub async fn update(_request: Request) -> laravel::Result<Redirect> {
        unreachable!("only compiled")
    }
}
