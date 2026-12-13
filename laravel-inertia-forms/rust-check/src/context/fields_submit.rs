//! The names the submit page's handler uses: the page form, a `Page` model and the pages index.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{IconPosition, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;
use laravel::model::model;
use laravel::time::Timestamp;

/// A page form with "Save draft" and "Publish" buttons.
#[derive(Default)]
pub struct PageForm;

impl Form for PageForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("title").required(),
            Textarea::make("body"),
            Submit::make("Save draft").secondary().intent("draft"),
            Submit::make("Publish")
                .icon("send")
                .icon_position(IconPosition::Right)
                .intent("publish"),
        ]
    }
}

/// A page, as `src/models/page.rs` would define it.
#[model]
pub struct Page {
    pub id: i64,
    pub title: String,
    pub body: Option<String>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Page {
    /// Publishes the page. A stand-in: snippets are only compiled.
    pub async fn publish(&mut self) -> laravel::Result<()> {
        unreachable!("only compiled")
    }
}

/// The pages index the handler redirects to. A stand-in: snippets are only compiled.
pub async fn index() -> laravel::Result<laravel::inertia::Page> {
    unreachable!("only compiled")
}
