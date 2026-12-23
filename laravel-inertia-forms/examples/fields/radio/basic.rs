// #region example
use erag_inertia_forms::fields::Radio;
use erag_inertia_forms::prelude::*;

Radio::make("contact_method")
    .options([("email", "Email"), ("phone", "Phone"), ("none", "Don’t contact me")])
    .inline()
    .required()
// #endregion example
