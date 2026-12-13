// #region example
use erag_inertia_forms::fields::OtpInput;
use erag_inertia_forms::prelude::*;

OtpInput::make("code")
    .label("Two-factor code")
    .length(6)
    .group_size(3)
    .auto_submit()
    .help("Enter the code from your authenticator app.")
    .required()
// #endregion example
