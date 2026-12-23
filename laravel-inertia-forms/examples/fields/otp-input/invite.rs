// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::OtpInput;
use erag_inertia_forms::prelude::*;

fields![
    OtpInput::make("invite_code")
        .length(8)
        .group_size(4)
        .alphanumeric()
        .help("Letters and digits, like AB12-CD34. Pasting works too.")
        .required(),
    OtpInput::make("pin")
        .label("Parental control PIN")
        .length(4)
        .password()
        .required(),
]
// #endregion example
