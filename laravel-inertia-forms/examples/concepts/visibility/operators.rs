// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{CheckboxGroup, Combobox, TextInput, Textarea, TimePicker, Toggle};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("age").number().min(1).required(),
    TextInput::make("guardian_name")
        .label("Parent or guardian")
        .required()
        .visible_when("age", Op::Lt.value(18)),
    Combobox::make("country").options([
        ("IN", "India"),
        ("US", "United States"),
        ("DE", "Germany"),
        ("GB", "United Kingdom"),
    ]),
    TextInput::make("state").visible_when("country", ["IN", "US"]),
    CheckboxGroup::make("interests").inline().options([
        ("talks", "Talks"),
        ("workshops", "Workshops"),
        ("networking", "Networking"),
    ]),
    TimePicker::make("workshop_slot")
        .minute_step(30)
        .visible_when("interests", Op::Contains.value("workshops")),
    Textarea::make("notes").rows(2),
    Toggle::make("share_notes")
        .label("Share my notes with the speakers")
        .visible_when("notes", Op::NotEmpty),
]
// #endregion example
