// #region example
use erag_inertia_forms::FormInstance;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{CheckboxGroup, DatePicker, Radio, Submit, TextInput, TimePicker, Toggle};
use erag_inertia_forms::prelude::*;
use laravel::time::civil::date;
use serde::Serialize;
use serde_json::json;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
    Archived,
}

impl Choice for PostStatus {
    fn cases() -> Vec<Self> {
        vec![Self::Draft, Self::Published, Self::Archived]
    }
}

#[derive(Default)]
pub struct EditPostForm {
    /// Set when the form edits an existing post.
    pub editing: bool,
}

impl Form for EditPostForm {
    fn fields(&self) -> Vec<Item> {
        let editing = self.editing;

        fields![
            TextInput::make("title").required(),
            Radio::make("status")
                .options(PostStatus::options())
                .buttons()
                .required(),
            DatePicker::make("published_at").with_time(),
            TimePicker::make("reminder_at").label("Daily reminder"),
            CheckboxGroup::make("tags")
                .inline()
                .options(["laravel", "inertia", "vue", "php"]),
            Toggle::make("featured"),
            Submit::make(if editing { "Save changes" } else { "Create post" }),
        ]
    }
}

FormInstance::new(EditPostForm { editing: true }).bind(&json!({
    // The values a #[model] post with these column types serializes to.
    "title": "Forms without the boilerplate",
    "status": PostStatus::Published,
    "published_at": date(2026, 9, 27).at(10, 30, 0, 0),
    "reminder_at": date(2026, 9, 27).at(8, 0, 0, 0),
    "tags": ["laravel", "inertia"],
    "featured": 1,
}))?
// #endregion example
