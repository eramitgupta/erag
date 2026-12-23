use erag_inertia_forms::fields::Base;
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::validation::{FieldRules, Scope};
use laravel::validation::Rule;
use serde_json::{Map, Value, json};

/// One box per digit, like a verification code, rendered by the `CodeInput` component.
#[derive(Debug)]
pub struct CodeInput {
    base: Base,
    length: usize,
}

impl CodeInput {
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            length: 6,
        }
    }

    /// Number of digits in the code.
    #[must_use]
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.clamp(2, 10);
        self
    }
}

impl Field for CodeInput {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &str {
        "CodeInput"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(&self.base, [("digits", Rule::digits(self.length))])
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([("length".to_owned(), json!(self.length))])
    }
}
