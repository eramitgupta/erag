// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::CheckboxGroup;
use erag_inertia_forms::prelude::*;
use laravel::validation::Rule;

fields![
    CheckboxGroup::make("workdays")
        .options([
            ("mon", "Mon"),
            ("tue", "Tue"),
            ("wed", "Wed"),
            ("thu", "Thu"),
            ("fri", "Fri"),
            ("sat", "Sat"),
            ("sun", "Sun"),
        ])
        .default(["mon", "tue", "wed", "thu", "fri"])
        .buttons()
        .required(),
    CheckboxGroup::make("interests")
        .options(["Design", "Frontend", "Backend", "DevOps", "Testing", "Security"])
        .buttons()
        .rule(Rule::max_items(3))
        .help("Pick up to three."),
]
// #endregion example
