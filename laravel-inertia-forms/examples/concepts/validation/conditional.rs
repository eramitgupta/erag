// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{DatePicker, Fieldset, Radio, Submit, TextInput};
use erag_inertia_forms::prelude::*;
use laravel::validation::{Field, Rule, RuleError, ValidationRule};

#[derive(Default)]
pub struct PaymentForm;

impl Form for PaymentForm {
    fn fields(&self) -> Vec<Item> {
        let iban = Rule::regex(r"^[A-Z]{2}[0-9]{2}[A-Z0-9]{11,30}$").expect("a valid pattern");

        fields![
            Radio::make("method")
                .label("Pay with")
                .buttons()
                .default("card")
                .required()
                .options([("card", "Card"), ("bank", "Bank transfer")]),
            Fieldset::make("Card")
                .visible_when("method", "card")
                .columns(2)
                .fields(fields![
                    TextInput::make("card.holder")
                        .label("Name on card")
                        .required()
                        .column_span(2),
                    TextInput::make("card.number")
                        .label("Card number")
                        .required()
                        .rules([Rule::digits_between(12, 19)]),
                    DatePicker::make("card.expires").label("Expiry date").required(),
                ]),
            Fieldset::make("Bank transfer")
                .visible_when("method", "bank")
                .fields(fields![
                    TextInput::make("bank.iban").label("IBAN").required().rule(iban),
                ]),
            TextInput::make("coupon").rule(Rule::custom(WelcomeCoupon)),
            Submit::make("Pay now"),
        ]
    }
}

/// The coupon rule. Like a closure rule in PHP, it only runs when a value is given.
pub struct WelcomeCoupon;

impl ValidationRule for WelcomeCoupon {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(code) if code.to_uppercase() != "WELCOME10" => Err(field.reject("This coupon is not valid.")),
            _ => Ok(()),
        }
    }
}
// #endregion example
