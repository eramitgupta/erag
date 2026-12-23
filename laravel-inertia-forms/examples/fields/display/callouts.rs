// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Callout;

fields![
    Callout::make("Heads up").body("Changes apply to new invoices only."),
    Callout::make("Two-factor authentication is on").success(),
    Callout::make("Publishing is final")
        .body("Published pages are visible to everyone right away.")
        .warning(),
    Callout::make("Payment failed")
        .body("Update your card to keep the project active.")
        .danger(),
    Callout::make("Admins only")
        .body("Only workspace admins can see these settings.")
        .icon("lock"),
]
// #endregion example
