//! Names the Composer page's snippets use: the reply form whose validated values they read.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Composer;
use erag_inertia_forms::prelude::*;

/// The page's reply form.
#[derive(Default)]
pub struct ReplyForm;

impl Form for ReplyForm {
    fn fields(&self) -> Vec<Item> {
        fields![Composer::make("reply").required().accept(["pdf", "png", "jpg"]).max_files(3)]
    }
}
