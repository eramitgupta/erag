// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Repeater, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

Repeater::make("faq")
    .label("FAQ")
    .item_label("Question")
    .title_from("question")
    .max_items(5)
    .fields(fields![
        TextInput::make("question").required(),
        Textarea::make("answer").rows(2).required(),
    ])
// #endregion example
