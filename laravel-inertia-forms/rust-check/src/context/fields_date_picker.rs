//! The form the date picker page binds a range to.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::DatePicker;
use erag_inertia_forms::prelude::*;

/// A form with the `stay` range of the page's booking example.
#[derive(Default)]
pub struct BookingForm;

impl Form for BookingForm {
    fn fields(&self) -> Vec<Item> {
        fields![DatePicker::make("stay").range()]
    }
}
