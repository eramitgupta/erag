// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Heading, Separator, Spacing, Text, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    Heading::make("Billing details").level(2),
    Text::make("Use the legal name of your company, as it appears on invoices."),
    TextInput::make("company").required(),
    TextInput::make("vat_number").label("VAT number"),
    Separator::make().spacing(Spacing::Lg),
    Heading::make("Invoice email"),
    TextInput::make("billing_email").email(),
]
// #endregion example
