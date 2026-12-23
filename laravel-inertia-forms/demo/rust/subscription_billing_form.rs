use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, Combobox, Fieldset, KeyValue, Radio, Slider, Submit, TextInput, Toggle};
use erag_inertia_forms::prelude::*;
use laravel::validation::Rule;
use serde_json::json;

/// Choose a plan: EU countries ask for a VAT number.
#[derive(Default)]
pub struct SubscriptionBillingForm;

impl Form for SubscriptionBillingForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Plan").columns(2).fields(fields![
                Radio::make("plan")
                    .options([
                        SelectOption::new("starter", "Starter").description("$9 per seat, up to 5 seats"),
                        SelectOption::new("growth", "Growth").description("$19 per seat, priority support"),
                        SelectOption::new("scale", "Scale").description("$39 per seat, SSO and audit log"),
                    ])
                    .default("growth")
                    .columns(3)
                    .column_span(2),
                Radio::make("cycle")
                    .label("Billing cycle")
                    .options([("monthly", "Monthly"), ("yearly", "Yearly")])
                    .buttons()
                    .default("yearly")
                    .help("Yearly billing gets two months free."),
                Slider::make("seats").min(1).max(100).default(5),
                TextInput::make("coupon").placeholder("LAUNCH20").clearable(),
            ]),
            Fieldset::make("Billing details").columns(2).fields(fields![
                TextInput::make("billing_email").email().required(),
                Combobox::make("country").searchable().required().options([
                    ("IN", "India"),
                    ("US", "United States"),
                    ("GB", "United Kingdom"),
                    ("DE", "Germany"),
                    ("FR", "France"),
                    ("NL", "Netherlands"),
                ]),
                TextInput::make("vat_number")
                    .label("VAT number")
                    .required()
                    .placeholder("DE123456789")
                    .visible_when("country", Op::In.value(["DE", "FR", "NL"]))
                    .clear_when_hidden()
                    .column_span(2),
                KeyValue::make("invoice_metadata")
                    .key_placeholder("region")
                    .value_placeholder("EMEA")
                    .add_action_label("Add metadata")
                    .max_items(8)
                    .default(json!({"region": "EMEA", "cost_center": "OPS-204"}))
                    .help("Shown on every invoice.")
                    .column_span(2),
                Toggle::make("auto_renew").on_label("On").off_label("Off").default(true),
                Checkbox::make("terms")
                    .label("I agree to the subscription terms")
                    .rule(Rule::accepted()),
            ]),
            Submit::make("Subscribe").processing_label("Subscribing…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/subscription-billing")
    }
}
