// #region example
use erag_inertia_forms::fields::FileUpload;
use erag_inertia_forms::prelude::*;

FileUpload::make("resume")
    .label("CV")
    .accept(["pdf", "doc", "docx"])
    .max_size(5120)
    .placeholder("Drop your CV here")
    .required()
// #endregion example
