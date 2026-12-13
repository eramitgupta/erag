//! Names the Checkbox Group page's snippets use: the `Permission` model whose rows become
//! options.

use laravel::model::model;
use laravel::time::Timestamp;

/// The app's permissions, as `src/models/permission.rs` might define them.
#[model]
pub struct Permission {
    pub id: i64,
    pub name: String,
    pub label: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
