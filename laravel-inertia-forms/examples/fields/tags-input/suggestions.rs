// #region example
use erag_inertia_forms::fields::TagsInput;
use erag_inertia_forms::prelude::*;

TagsInput::make("skills")
    .suggestions(["laravel", "inertia", "vue", "react", "svelte", "tailwind"])
    .max_tags(5)
    .max_tag_length(20)
    .placeholder("Add a skill")
    .help("Up to 5. Pick a suggestion or type your own.")
// #endregion example
