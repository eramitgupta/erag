//! Names the Link page's snippets use: the form whose validated values they read.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Link;
use erag_inertia_forms::prelude::*;

/// A form with the page's structured `cta` link.
#[derive(Default)]
pub struct CtaForm;

impl Form for CtaForm {
    fn fields(&self) -> Vec<Item> {
        fields![Link::make("cta").with_label().with_target().required()]
    }
}
