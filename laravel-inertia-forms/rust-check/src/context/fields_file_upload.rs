//! The form the file upload page's handler validates.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{FileUpload, TextInput};
use erag_inertia_forms::prelude::*;

/// A profile form with an avatar upload.
#[derive(Default)]
pub struct ProfileForm;

impl Form for ProfileForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required(),
            FileUpload::make("avatar").image().max_size(1024),
        ]
    }
}
