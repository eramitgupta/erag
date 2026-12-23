// #region example
use erag_inertia_forms::fields::Composer;
use erag_inertia_forms::prelude::*;

Composer::make("reply")
    .label("Reply to customer")
    .placeholder("Write a reply…")
    .accept(["pdf", "png", "jpg"])
    .max_files(3)
    .max_size(5120)
    .max_length(2000)
    .quick_replies([
        "Thanks, looking into it now.",
        "Could you send a screenshot?",
        "This is fixed in the latest release.",
    ])
    .required()
// #endregion example
