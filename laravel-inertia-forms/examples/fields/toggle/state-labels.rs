// #region example
use erag_inertia_forms::fields::Toggle;
use erag_inertia_forms::prelude::*;

Toggle::make("public")
    .label("Profile visibility")
    .on_label("Visible to everyone")
    .off_label("Only you can see this")
// #endregion example
