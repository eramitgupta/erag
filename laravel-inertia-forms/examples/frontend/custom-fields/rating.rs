// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Base, Submit, Textarea};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::validation::{FieldRules, Scope};
use laravel::validation::Rule;
use serde_json::{Map, Value, json};

#[derive(Debug)]
struct Rating {
    base: Base,
    stars: u32,
}

impl Rating {
    fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            stars: 5,
        }
    }

    fn stars(mut self, stars: u32) -> Self {
        self.stars = stars;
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

#[derive(Default)]
struct ReviewForm;

impl Form for ReviewForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Rating::make("score").label("How was your stay?").stars(5).required(),
            Textarea::make("comment").rows(3),
            Submit::make("Send review"),
        ]
    }
}

ReviewForm::make()
// #endregion example
