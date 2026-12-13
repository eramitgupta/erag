// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Base, Submit, TextInput, Toggle};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::validation::{FieldRules, Scope};
use laravel::validation::Rule;
use serde_json::{Map, Value, json};

#[derive(Debug)]
struct QuantityStepper {
    base: Base,
    min: i64,
    max: i64,
    unit: Option<String>,
}

impl QuantityStepper {
    fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            min: 0,
            max: 99,
            unit: None,
        }
    }

    fn between(mut self, min: i64, max: i64) -> Self {
        (self.min, self.max) = (min, max);
        self
    }

    fn unit(mut self, unit: impl Into<String>) -> Self {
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
            ("step".to_owned(), json!(1)),
            ("unit".to_owned(), json!(self.unit)),
        ])
    }
}

#[derive(Default)]
struct TicketForm;

impl Form for TicketForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required(),
            QuantityStepper::make("tickets")
                .between(1, 10)
                .unit("tickets")
                .required(),
            Toggle::make("bring_children").label("Bringing children?"),
            QuantityStepper::make("children")
                .between(1, 5)
                .unit("children")
                .help("Under 12 go free.")
                .visible_when("bring_children", true)
                .clear_when_hidden(),
            Submit::make("Reserve"),
        ]
    }
}

TicketForm::make()
// #endregion example
