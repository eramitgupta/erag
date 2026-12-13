// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Block, Blocks, Combobox, TextInput, Textarea};
use erag_inertia_forms::prelude::*;
use serde_json::json;

Blocks::make("sections")
    .label("Landing page")
    .add_action_label("Add section")
    .min_items(1)
    .max_items(6)
    .collapsed()
    .default(json!([
        {"type": "hero", "data": {"title": "Forms in one PHP class", "button_label": "Get started"}},
        {"type": "cta", "data": {"text": "Ready to ship your next form?"}},
    ]))
    .blocks(vec![
        Block::make("hero")
            .icon("H")
            .description("Big title with a button")
            .title_from("title")
            .columns(2)
            .fields(fields![
                TextInput::make("title").required().column_span(2),
                Textarea::make("subtitle").rows(2).column_span(2),
                TextInput::make("button_label").default("Learn more"),
                TextInput::make("button_url").label("Button URL").url().default("/docs"),
            ]),
        Block::make("features")
            .icon("F")
            .description("Three short selling points")
            .title_from("heading")
            .columns(3)
            .fields(fields![
                TextInput::make("heading").required().column_span(3),
                TextInput::make("first").required(),
                TextInput::make("second"),
                TextInput::make("third"),
            ]),
        Block::make("cta")
            .label("Call to action")
            .icon("→")
            .description("Closing banner")
            .title_from("text")
            .fields(fields![
                TextInput::make("text").required(),
                Combobox::make("style")
                    .options([("accent", "Accent background"), ("plain", "Plain")])
                    .default("accent"),
            ]),
    ])
// #endregion example
