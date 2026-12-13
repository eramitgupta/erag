// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Block, Blocks, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

Blocks::make("body")
    .label("Article outline")
    .add_action_label("Add content block")
    .blocks(vec![
        Block::make("section")
            .icon("§")
            .description("Heading with notes")
            .title_from("heading")
            .fields(fields![
                TextInput::make("heading").required(),
                Textarea::make("summary"),
            ]),
        Block::make("quote")
            .icon("“")
            .description("Pull quote")
            .title_from("author")
            .columns(2)
            .fields(fields![
                Textarea::make("text").label("Quote").required().column_span(2),
                TextInput::make("author").required(),
                TextInput::make("source"),
            ]),
    ])
// #endregion example
