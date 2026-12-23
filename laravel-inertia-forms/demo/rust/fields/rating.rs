use erag_inertia_forms::fields::Base;
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::validation::{FieldRules, Scope};
use laravel::validation::Rule;
use serde_json::{Map, Value, json};

/// Star rating rendered by the `Rating` frontend component.
#[derive(Debug)]
pub struct Rating {
    base: Base,
    stars: u32,
}

impl Rating {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            stars: 5,
        }
    }

    /// Number of stars to show.
    #[must_use]
    pub fn stars(mut self, stars: u32) -> Self {
        self.stars = stars.max(1);
        self
    }
}

impl Field for Rating {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &str {
        "Rating"
    }

    fn empty_value(&self) -> Value {
        Value::Null
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(
            &self.base,
            [("integer", Rule::decimal(0)), ("between", Rule::between(1, self.stars))],
        )
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([("stars".to_owned(), json!(self.stars))])
    }
}
