// #region example
use erag_inertia_forms::fields::Combobox;
use erag_inertia_forms::prelude::*;

Combobox::make("country")
    .options([("IN", "India"), ("US", "United States"), ("GB", "United Kingdom")])
    .required()
// #endregion example
