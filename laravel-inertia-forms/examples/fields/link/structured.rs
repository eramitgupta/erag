// #region example
use erag_inertia_forms::fields::Link;
use erag_inertia_forms::prelude::*;

Link::make("cta")
    .label("Call to action")
    .with_label()
    .label_placeholder("Get started")
    .with_target()
    .required()
// #endregion example
