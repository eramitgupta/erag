// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Block, Blocks, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

Blocks::make("body").label("Article outline").blocks(vec![
    Block::make("section").fields(fields![
        TextInput::make("heading").required(),
        Textarea::make("summary"),
    ]),
    Block::make("quote").fields(fields![
        Textarea::make("text").label("Quote").required(),
        TextInput::make("author"),
    ]),
])
// #endregion example
