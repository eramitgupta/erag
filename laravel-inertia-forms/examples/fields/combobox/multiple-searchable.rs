// #region example
use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Combobox;
use erag_inertia_forms::prelude::*;

fields![
    Combobox::make("timezone").searchable().clearable().options([
        ("Asia/Kolkata", "Asia/Kolkata (UTC+05:30)"),
        ("Europe/London", "Europe/London (UTC+00:00)"),
        ("Europe/Berlin", "Europe/Berlin (UTC+01:00)"),
        ("America/New_York", "America/New_York (UTC−05:00)"),
        ("America/Los_Angeles", "America/Los_Angeles (UTC−08:00)"),
        ("Asia/Tokyo", "Asia/Tokyo (UTC+09:00)"),
    ]),
    Combobox::make("skills")
        .multiple()
        .searchable()
        .required()
        .placeholder("Search skills…")
        .options([
            SelectOption::new("laravel", "Laravel").description("PHP framework"),
            SelectOption::new("inertia", "Inertia").description("Server-driven SPAs"),
            SelectOption::new("vue", "Vue"),
            SelectOption::new("react", "React"),
            SelectOption::new("svelte", "Svelte"),
            SelectOption::new("tailwind", "Tailwind CSS"),
        ]),
]
// #endregion example
