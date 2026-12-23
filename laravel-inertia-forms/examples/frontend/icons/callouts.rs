// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Callout, Toggle};
use erag_inertia_forms::prelude::*;

fields![
    Callout::make("New sign-ins")
        .body("We email you when someone signs in from a new device.")
        .icon("bell"),
    Callout::make("Two-factor authentication")
        .body("Required for every admin.")
        .warning()
        .icon("key"),
    Callout::make("Heads up")
        .body("An unknown icon name falls back to the default icon.")
        .icon("unicorn"),
    Toggle::make("notify").label("Email me about new sign-ins"),
]
// #endregion example
