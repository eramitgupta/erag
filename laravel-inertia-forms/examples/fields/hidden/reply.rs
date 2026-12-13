// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Hidden, Textarea};
use erag_inertia_forms::prelude::*;
use laravel::validation::{DatabaseRules, Rule};
use serde_json::json;

#[derive(Default)]
pub struct ReplyForm;

impl Form for ReplyForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Hidden::make("post_id")
                .required()
                .rule(Rule::exists_in::<i64>("posts", "id").into()),
            Hidden::make("parent_id").rule(Rule::exists_in::<i64>("comments", "id").into()),
            Textarea::make("body").label("Your reply").required().rows(3),
        ]
    }
}

ReplyForm::make().bind(&json!({"post_id": 42, "parent_id": 7}))?
// #endregion example
