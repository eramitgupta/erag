// #region example
use erag_inertia_forms::fields::FileUpload;
use erag_inertia_forms::prelude::*;

FileUpload::make("avatar").label("Profile photo").image().max_size(2048)
// #endregion example
