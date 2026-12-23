// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Radio, Submit, Textarea};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct FeedbackForm;

impl Form for FeedbackForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Radio::make("mood")
                .label("How do you feel about the product?")
                .buttons()
                .required()
                .options([("love", "Love it"), ("fine", "It is fine"), ("meh", "Not for me")]),
            Textarea::make("comment").rows(3).max_length(500),
            Submit::make("Send feedback"),
        ]
    }
}

FeedbackForm::make()
    .url("/api/feedback")
    .put()
    .reset_on_success(true)
    .accent("#0f766e")
// #endregion example
