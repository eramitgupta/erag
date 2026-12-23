//! Names the Key Value page's snippets use: the form whose validated values they read.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::KeyValue;
use erag_inertia_forms::prelude::*;

/// A form with the page's `invoice_metadata` field.
#[derive(Default)]
pub struct InvoiceForm;

impl Form for InvoiceForm {
    fn fields(&self) -> Vec<Item> {
        fields![KeyValue::make("invoice_metadata").max_items(8)]
    }
}
