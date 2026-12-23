//! The models the combobox page's option snippets load options from.

use laravel::model::model;

/// A post category, as `src/models/category.rs` would define it.
#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
}

/// A tag, as `src/models/tag.rs` would define it.
#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
}
