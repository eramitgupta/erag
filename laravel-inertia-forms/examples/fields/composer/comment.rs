// #region example
use erag_inertia_forms::fields::Composer;
use erag_inertia_forms::prelude::*;

Composer::make("comment")
    .placeholder("Add a comment…")
    .rows(3)
    .max_length(500)
    .submit_on_enter(false)
    .send_label("Post comment")
    .required()
// #endregion example
