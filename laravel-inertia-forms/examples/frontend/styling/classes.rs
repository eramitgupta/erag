// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct ProfileForm;

impl Form for ProfileForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("About you")
                .class("rounded-xl bg-zinc-50 p-4")
                .fields(fields![
                    TextInput::make("name").required(),
                    Textarea::make("bio").rows(3),
                ]),
            Submit::make("Save profile").class("justify-end"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().class("rounded-2xl border border-zinc-200 bg-white p-5 shadow-sm")
    }
}
// #endregion example
