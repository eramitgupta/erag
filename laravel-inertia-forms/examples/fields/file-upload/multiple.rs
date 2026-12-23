// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{FileUpload, Textarea};
use erag_inertia_forms::prelude::*;

fields![
    Textarea::make("description").label("What happened?").rows(3).required(),
    FileUpload::make("photos")
        .label("Photos of the damage")
        .multiple()
        .image()
        .accept(["jpg", "png", "webp"])
        .max_files(4)
        .max_size(4096)
        .required(),
    FileUpload::make("receipts")
        .multiple()
        .accept(["pdf"])
        .max_files(3)
        .max_size(2048)
        .help("Optional. Invoices or repair quotes."),
]
// #endregion example
