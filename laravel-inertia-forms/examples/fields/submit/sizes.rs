// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Submit;

fields![
    Submit::make("Small").small(),
    Submit::make("Medium"),
    Submit::make("Large").large(),
]
// #endregion example
