// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{ColorPicker, Combobox, Fieldset, Slider, Submit, TagsInput, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct ProductForm;

impl Form for ProductForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Product")
                .description("Three columns on large screens, two on tablets, one on phones.")
                .columns(3)
                .fields(fields![
                    TextInput::make("name").required().column_span(2),
                    TextInput::make("sku").label("SKU"),
                    TextInput::make("price").number().prefix("€").required(),
                    Combobox::make("category").options(["Shoes", "Bags", "Accessories"]),
                    ColorPicker::make("color").default("#e11d48"),
                    Textarea::make("description").rows(3).column_span(3),
                ]),
            Fieldset::make("Listing")
                .class("rounded-xl border border-zinc-200 p-4")
                .columns(2)
                .fields(fields![
                    TagsInput::make("keywords"),
                    Slider::make("discount").max(50).suffix("%"),
                ]),
            Submit::make("Save draft").secondary().intent("draft"),
            Submit::make("Publish").intent("publish"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().accent("#e11d48")
    }
}
// #endregion example
