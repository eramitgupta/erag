use erag_inertia_forms::fields::Base;
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::validation::{FieldRules, Scope};
use laravel::validation::Rule;
use serde_json::{Map, Value, json};

/// A number with minus and plus buttons, rendered by the `QuantityStepper` component.
#[derive(Debug)]
pub struct QuantityStepper {
    base: Base,
    min: i64,
    max: i64,
    step: i64,
    unit: Option<String>,
}

impl QuantityStepper {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            min: 0,
            max: 99,
            step: 1,
            unit: None,
        }
    }

    #[must_use]
    pub fn min(mut self, min: i64) -> Self {
        self.min = min;
        self
    }

    #[must_use]
    pub fn max(mut self, max: i64) -> Self {
        self.max = max;
        self
    }

    #[must_use]
    pub fn step(mut self, step: i64) -> Self {
        self.step = step.max(1);
        self
    }

    /// Text shown after the number, like "tickets".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }
}

impl Field for QuantityStepper {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &str {
        "QuantityStepper"
    }

    fn empty_value(&self) -> Value {
        json!(self.min)
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(
            &self.base,
            [
                ("integer", Rule::decimal(0)),
                ("between", Rule::between(self.min, self.max)),
            ],
        )
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("min".to_owned(), json!(self.min)),
            ("max".to_owned(), json!(self.max)),
            ("step".to_owned(), json!(self.step)),
            ("unit".to_owned(), json!(self.unit)),
        ])
    }
}
