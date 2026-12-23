// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{CheckboxGroup, DatePicker, Radio, Submit, Toggle};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct BookingForm;

impl Form for BookingForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Radio::make("room").buttons().default("double").options([
                ("single", "Single"),
                ("double", "Double"),
                ("suite", "Suite"),
            ]),
            DatePicker::make("stay").range().required(),
            CheckboxGroup::make("extras").inline().default(["breakfast"]).options([
                ("breakfast", "Breakfast"),
                ("parking", "Parking"),
                ("late_checkout", "Late checkout"),
            ]),
            Toggle::make("newsletter").default(true),
            Submit::make("Book room"),
        ]
    }
}

BookingForm::make().accent("#0f766e")
// #endregion example
