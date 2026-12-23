//! Names the snippets of `frontend/form-component` use without defining them.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;

/// The profile form the page renders.
#[derive(Default)]
pub struct ProfileForm;

impl Form for ProfileForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("name").required(), Submit::make("Save")]
    }
}
