//! Names the snippets of `frontend/standalone` use without defining them.

use erag_inertia_forms::Choice;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

/// The orders the page lists.
#[model]
pub struct Order {
    pub id: i64,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An order's status, as the PHP page's `OrderStatus` enum.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Shipped,
    Delivered,
}

impl Choice for OrderStatus {
    fn cases() -> Vec<Self> {
        vec![Self::Pending, Self::Shipped, Self::Delivered]
    }
}
