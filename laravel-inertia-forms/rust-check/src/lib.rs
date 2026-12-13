//! Checks the Laravel Rust code of the Laravel Inertia Forms docs. `build.rs` turns every Rust
//! snippet, example and demo form into a module; `cargo test` compiles them all, checks that each
//! example and demo form renders the same form as its PHP twin, and that every PHP example on a
//! page has a Laravel Rust tab beside it.

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[cfg(test)]
mod pages;

use std::path::Path;
use std::sync::Mutex;

use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{FormInstance, Icon, InertiaFormsServiceProvider};
use laravel::Application;
use laravel::axum::body::Body;
use laravel::http::Request;
use serde_json::{Map, Value};

/// What the snippets on a page may use without importing it, as the PHP snippets assume the
/// package's classes: the package's types and fields, Laravel's prelude, `Rule`, and `json!`.
pub mod snippets_prelude {
    pub use erag_inertia_forms::fields::*;
    pub use erag_inertia_forms::prelude::*;
    pub use erag_inertia_forms::*;
    pub use laravel::prelude::*;
    pub use laravel::validation::Rule;
    pub use serde_json::{Map, Value, json};
}

/// The app's models, at `crate::models` as in an app.
pub mod models {
    pub use crate::context::common::User;
}

/// The application the examples render in, with the routes of the context files.
pub fn app() -> Application {
    Application::configure()
        .for_testing(Path::new(env!("CARGO_MANIFEST_DIR")))
        .with_env("APP_URL", "http://localhost")
        .with_providers(|providers| {
            providers.add(InertiaFormsServiceProvider::new());
        })
        .with_routing(|routing, _| {
            routing.web(context_routes);
        })
        .create()
}

/// A request with nothing in it, for rendering forms outside a handler.
pub fn request() -> Request {
    Request::from_http(laravel::axum::http::Request::new(Body::empty()))
}

/// The form that holds an example's loose fields, sent to `/example` like the PHP export's.
pub struct DocsExampleForm {
    items: fn() -> laravel::Result<Vec<Item>>,
}

impl DocsExampleForm {
    pub async fn props(
        items: fn() -> laravel::Result<Vec<Item>>,
        request: &Request,
    ) -> laravel::Result<Value> {
        FormInstance::new(Self { items }).to_props(request).await
    }
}

impl Form for DocsExampleForm {
    fn fields(&self) -> Vec<Item> {
        (self.items)().expect("the example's fields build")
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/example")
    }
}

/// Examples register icons, which every example shares, so they render one at a time. Each test
/// has its own runtime, so holding the lock while an example renders can't deadlock.
static RENDERING: Mutex<()> = Mutex::new(());

/// Renders the example `id` and compares it with the PHP export,
/// `docs/.vitepress/theme/examples/<id>.json`.
#[allow(clippy::await_holding_lock)]
pub async fn assert_example<F, Fut>(id: &str, props: F)
where
    F: FnOnce(&'static Request) -> Fut,
    Fut: Future<Output = laravel::Result<Value>>,
{
    let request: &'static Request = Box::leak(Box::new(request()));
    let actual = {
        let _turn = RENDERING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Icon::flush_registered();
        let actual = props(request).await;
        Icon::flush_registered();
        actual.unwrap_or_else(|error| panic!("examples/{id}.rs doesn't render: {error}"))
    };
    compare(
        &format!("examples/{id}.rs"),
        &format!("examples/{id}.json"),
        actual,
    );
}

/// Compares a demo form with the PHP export, `docs/.vitepress/theme/demo/<key>.json`.
pub fn assert_demo(key: &str, actual: Value) {
    compare(
        &format!("the {key} demo form"),
        &format!("demo/{key}.json"),
        actual,
    );
}

/// Where the PHP forms' JSON is read from: `INERTIA_FORMS_PHP_JSON`, a folder with `examples/` and
/// `demo/` exported from the current PHP package, when it's set and has the file, else the JSON the
/// docs site ships in `docs/.vitepress/theme/`.
fn php_json(json: &str) -> std::path::PathBuf {
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/.vitepress/theme")
        .join(json);
    std::env::var_os("INERTIA_FORMS_PHP_JSON")
        .map(|dir| Path::new(&dir).join(json))
        .filter(|path| path.exists())
        .unwrap_or(shipped)
}

/// Dates the forms work out from today, such as `minDate(now())`: (PHP JSON, field, key). The PHP
/// export has the day it ran, so only the format is compared: date, date and time, and so on.
const DATED: &[(&str, &str, &str)] = &[
    (
        "examples/fields/date-picker/basic.json",
        "birthday",
        "maxDate",
    ),
    ("examples/fields/date-picker/range.json", "stay", "minDate"),
    (
        "examples/fields/date-picker/with-time.json",
        "meeting_at",
        "minDate",
    ),
    ("demo/all-fields.json", "start_date", "minDate"),
    ("demo/clinic-intake.json", "birthday", "maxDate"),
    ("demo/clinic-intake.json", "appointment_at", "minDate"),
    ("demo/editorial-calendar.json", "publish_at", "minDate"),
    ("demo/hiring-pipeline.json", "start_date", "minDate"),
    ("demo/product-launch.json", "launch_date", "minDate"),
    ("demo/project-kickoff.json", "deadline", "minDate"),
    ("demo/property-booking.json", "stay", "minDate"),
];

/// Replaces the digits of `field`'s `key` with `#`, wherever the field is in the form.
fn date_format_only(value: &mut Value, field: &str, key: &str) -> usize {
    let mut found = 0;
    if value.get("name").and_then(Value::as_str) == Some(field)
        && let Some(Value::String(date)) = value.get_mut(key)
    {
        *date = date
            .chars()
            .map(|char| if char.is_ascii_digit() { '#' } else { char })
            .collect();
        found += 1;
    }
    match value {
        Value::Object(map) => {
            map.values_mut()
                .map(|value| date_format_only(value, field, key))
                .sum::<usize>()
                + found
        }
        Value::Array(items) => {
            items
                .iter_mut()
                .map(|value| date_format_only(value, field, key))
                .sum::<usize>()
                + found
        }
        _ => found,
    }
}

fn compare(what: &str, json: &str, mut actual: Value) {
    let path = php_json(json);
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let mut expected: Value = serde_json::from_str(&expected).unwrap();
    for (_, field, key) in DATED.iter().filter(|(file, ..)| *file == json) {
        assert!(
            date_format_only(&mut expected, field, key) > 0,
            "{json}: no {key} on a field named {field}"
        );
        date_format_only(&mut actual, field, key);
    }
    let (actual, expected) = (scrub(&static_wizard(actual)), scrub(&expected));
    if actual != expected {
        panic!(
            "{what} renders a different form than the PHP one.\n{}\n--- Rust\n{}\n--- PHP\n{}",
            differences(&actual, &expected, "").join("\n"),
            serde_json::to_string_pretty(&actual).unwrap(),
            serde_json::to_string_pretty(&expected).unwrap(),
        );
    }
}

/// The docs are static, so the PHP export clears the wizard's step check.
fn static_wizard(mut props: Value) -> Value {
    if let Some(wizard) = props.get_mut("wizard").and_then(Value::as_object_mut) {
        wizard.insert("validateUrl".into(), Value::Null);
        wizard.insert("token".into(), Value::Null);
    }
    props
}

/// The value with encrypted tokens replaced, and the numbers of display fields' names, which
/// change from run to run, replaced by `N`.
fn scrub(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    let value = if key == "token" && value.is_string() {
                        "<token>".into()
                    } else {
                        scrub(value)
                    };
                    (display_name(key), value)
                })
                .collect::<Map<_, _>>(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(scrub).collect()),
        Value::String(text) => Value::String(display_name(text)),
        other => other.clone(),
    }
}

fn display_name(text: &str) -> String {
    for prefix in ["_display_", "Display "] {
        if let Some(rest) = text.strip_prefix(prefix) {
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            if digits > 0 {
                return format!("{prefix}N{}", &rest[digits..]);
            }
        }
    }
    text.to_owned()
}

/// The paths where two values differ, to find a difference in a long form quickly.
fn differences(actual: &Value, expected: &Value, path: &str) -> Vec<String> {
    match (actual, expected) {
        (Value::Object(left), Value::Object(right)) => {
            let mut found = Vec::new();
            for key in left
                .keys()
                .chain(right.keys().filter(|key| !left.contains_key(*key)))
            {
                let at = format!("{path}.{key}");
                match (left.get(key), right.get(key)) {
                    (Some(left), Some(right)) => found.extend(differences(left, right, &at)),
                    (Some(left), None) => found.push(format!("{at}: only in Rust: {left}")),
                    (None, Some(right)) => found.push(format!("{at}: only in PHP: {right}")),
                    (None, None) => {}
                }
            }
            found
        }
        (Value::Array(left), Value::Array(right)) if left.len() == right.len() => left
            .iter()
            .zip(right)
            .enumerate()
            .flat_map(|(at, (left, right))| differences(left, right, &format!("{path}[{at}]")))
            .collect(),
        (left, right) if left == right => Vec::new(),
        (left, right) => vec![format!("{path}: Rust {left}, PHP {right}")],
    }
}
