//! Names the snippets of `frontend/styling` use without defining them.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::TextInput;
use erag_inertia_forms::prelude::*;

/// The contact form the accent snippet colors.
#[derive(Default)]
pub struct ContactForm;

impl Form for ContactForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("email").email().required()]
    }
}
