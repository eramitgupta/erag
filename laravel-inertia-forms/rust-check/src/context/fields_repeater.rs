//! Names the Repeater page's snippets use: the form whose validated values they read.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Repeater, TextInput};
use erag_inertia_forms::prelude::*;

/// A form with the page's `links` repeater.
#[derive(Default)]
pub struct LinksForm;

impl Form for LinksForm {
    fn fields(&self) -> Vec<Item> {
        fields![Repeater::make("links").item_label("Link").fields(fields![
            TextInput::make("label").required(),
            TextInput::make("url").label("URL").url().required(),
        ])]
    }
}
