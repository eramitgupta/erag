// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, Radio, Submit, TextInput, Toggle};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct AccountForm;

impl Form for AccountForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required(),
            Radio::make("account_type")
                .buttons()
                .default("personal")
                .options([("personal", "Personal"), ("business", "Business")]),
            Fieldset::make("Company")
                .description("Only for business accounts. Cleared when you switch back.")
                .visible_when("account_type", "business")
                .columns(2)
                .fields(fields![
                    TextInput::make("company.name").required().clear_when_hidden(),
                    Combobox::make("company.country")
                        .required()
                        .clear_when_hidden()
                        .options([("DE", "Germany"), ("FR", "France"), ("IT", "Italy"), ("IN", "India")]),
                    TextInput::make("company.vat_number")
                        .label("VAT number")
                        .required()
                        .visible_when("company.country", Op::In.value(["DE", "FR", "IT"]))
                        .clear_when_hidden(),
                    Toggle::make("company.pay_by_invoice")
                        .label("Pay by invoice")
                        .column_span(2),
                    TextInput::make("company.po_number")
                        .label("PO number")
                        .visible_when("company.pay_by_invoice", true)
                        .visible_when("company.country", Op::NotEq.value("IN"))
                        .clear_when_hidden(),
                ]),
            Submit::make("Create account"),
        ]
    }
}
// #endregion example
