// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Submit;

fields![
    Submit::make("Primary"),
    Submit::make("Secondary").secondary(),
    Submit::make("Outline").outline(),
    Submit::make("Ghost").ghost(),
    Submit::make("Link").link(),
    Submit::make("Danger").danger(),
]
// #endregion example
