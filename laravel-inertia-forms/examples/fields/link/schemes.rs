// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Link;
use erag_inertia_forms::prelude::*;

fields![
    Link::make("docs_url")
        .label("Documentation")
        .require_scheme()
        .allowed_schemes(["https"])
        .placeholder("https://docs.example.test"),
    Link::make("support")
        .label("Support link")
        .with_label()
        .label_placeholder("Contact us")
        .allowed_schemes(["https", "mailto"])
        .placeholder("mailto:help@example.test")
        .help("A web page or a mailto: address."),
]
// #endregion example
