// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct ContactForm;

impl Form for ContactForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("email").label("Work email").email().required(),
            Textarea::make("message")
                .min_length(20)
                .max_length(1000)
                .show_character_count()
                .required(),
            Checkbox::make("terms")
                .label("I agree to the privacy policy")
                .required(),
            Submit::make("Send message"),
        ]
    }

    fn messages(&self) -> Vec<(String, String)> {
        vec![
            ("email.required".into(), "We need your email to reply.".into()),
            (
                "message.min_length".into(),
                "Tell us a bit more (at least :min characters).".into(),
            ),
            (
                "terms.accepted".into(),
                "Please accept the privacy policy to continue.".into(),
            ),
        ]
    }

    fn attributes(&self) -> Vec<(String, String)> {
        vec![("email".into(), "email address".into())]
    }
}
// #endregion example
