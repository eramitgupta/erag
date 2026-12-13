//! Turns the docs' Rust code into modules the compiler checks:
//!
//! - every ` ```rust ` block on a page in `docs/`, with the snippet imports a page assumes;
//! - every `examples/**/*.rs` file, whose `// #region example` holds fields or a form, like the
//!   PHP file beside it;
//! - every form in `demo/rust/`, with its custom fields in `demo/rust/fields/`.
//!
//! Each generated file starts with a comment naming the source, so a compile error leads back to
//! the page or file.
//!
//! `DOCS_CHECK_ONLY` limits the check to some pages, examples and demo forms, as a comma-separated
//! list of path starts: `fields/combobox,concepts` checks `docs/fields/combobox.md`,
//! `examples/fields/combobox/*` and everything under `concepts/`; `demo` checks `demo/rust/`.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const ITEM_STARTS: [&str; 22] = [
    "use ",
    "pub ",
    "pub(",
    "fn ",
    "async fn ",
    "const ",
    "static ",
    "struct ",
    "enum ",
    "impl ",
    "impl<",
    "trait ",
    "type ",
    "mod ",
    "#[",
    "#!",
    "}",
    ")",
    "]",
    "//",
    "unsafe ",
    "macro_rules!",
];

fn main() {
    let check = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = check.parent().unwrap().to_path_buf();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let generated = out.join("gen");
    let _ = fs::remove_dir_all(&generated);
    fs::create_dir_all(&generated).unwrap();

    println!("cargo:rerun-if-env-changed=DOCS_CHECK_ONLY");

    let mut code = String::new();
    let contexts = contexts(&check.join("src/context"), &mut code);
    config(&root, &mut code);
    examples(&root, &generated, &contexts, &mut code);
    demo(&root, &generated, &mut code);
    snippets(&root, &generated, &contexts, &mut code);

    fs::write(out.join("generated.rs"), code).unwrap();
}

/// `src/context/*.rs`: names the snippets of a page use without defining, such as a `User`
/// model. `common.rs` applies to every page; `fields_text_input.rs` to `fields/text-input`.
fn contexts(dir: &Path, code: &mut String) -> Vec<String> {
    watch(dir);
    let mut names = Vec::new();
    let mut routes = Vec::new();
    for path in files(dir, "rs", false) {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        if !context_wanted(&name) {
            continue;
        }
        if fs::read_to_string(&path)
            .unwrap()
            .contains("pub fn routes(")
        {
            routes.push(name.clone());
        }
        names.push(name);
    }
    code.push_str("pub mod context {\n");
    for name in &names {
        writeln!(
            code,
            "    #[path = {:?}]\n    pub mod {name};",
            dir.join(format!("{name}.rs"))
        )
        .unwrap();
    }
    code.push_str("}\n\n/// The routes the context files register.\n#[allow(unused_variables)]\npub fn context_routes(route: &mut ::laravel::routing::Router) {\n");
    for name in routes {
        writeln!(code, "    context::{name}::routes(route);").unwrap();
    }
    code.push_str("}\n\n");
    names
}

/// The config file `laravel erag:install-inertia-forms` publishes, the crate's
/// `stubs/inertia_forms.rs`, at `crate::config::inertia_forms` as in an app.
fn config(root: &Path, code: &mut String) {
    let stub = root.join("../../laravel-rust-inertia-forms/stubs/inertia_forms.rs");
    watch(&stub);
    writeln!(
        code,
        "pub mod config {{\n    #[path = {stub:?}]\n    pub mod inertia_forms;\n}}\n"
    )
    .unwrap();
}

fn context_imports(page: &str, contexts: &[String]) -> String {
    let mut imports = String::from("#[allow(unused_imports)]\nuse crate::context::common::*;\n");
    let page = ident(page);
    if contexts.contains(&page) {
        writeln!(
            imports,
            "#[allow(unused_imports)]\nuse crate::context::{page}::*;"
        )
        .unwrap();
    }
    imports
}

/// `examples/<page>/<name>.rs`, beside `examples/<page>/<name>.php`.
fn examples(root: &Path, generated: &Path, contexts: &[String], code: &mut String) {
    let dir = root.join("examples");
    watch(&dir);
    let mut tests = String::new();
    code.push_str("pub mod examples {\n");
    for path in files(&dir, "rs", true) {
        let id = path
            .strip_prefix(&dir)
            .unwrap()
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        if !wanted(&id) {
            continue;
        }
        let module = ident(&id);
        let page = id.rsplit_once('/').map_or("", |(page, _)| page).to_owned();
        let source = fs::read_to_string(&path).unwrap();
        let body = example_module(&id, &source, &context_imports(&page, contexts));
        let file = generated.join(format!("example__{module}.rs"));
        fs::write(&file, body).unwrap();
        writeln!(code, "    #[path = {file:?}]\n    pub mod {module};").unwrap();
        writeln!(
            tests,
            "    #[::laravel::test(app = crate::app)]\n    async fn {module}(_app: ::laravel::Application) {{\n        crate::assert_example({id:?}, examples::{module}::__props).await;\n    }}\n"
        )
        .unwrap();
    }
    code.push_str("}\n\n#[cfg(test)]\nmod example_tests {\n    use super::examples;\n\n");
    code.push_str(&tests);
    code.push_str("}\n\n");
}

fn example_module(id: &str, source: &str, imports: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim() == "// #region example");
    let end = lines
        .iter()
        .position(|line| line.trim() == "// #endregion example");
    let (Some(start), Some(end)) = (start, end) else {
        panic!("examples/{id}.rs: missing `// #region example` … `// #endregion example`");
    };
    let outside = [&lines[..start], &lines[end + 1..]].concat().join("\n");
    let region = &lines[start + 1..end];

    let mut module = format!(
        "// examples/{id}.rs\n#![allow(unused, dead_code, unused_imports, unused_mut, clippy::all)]\n{imports}\n{outside}\n\n"
    );
    let last = last_expression(region);
    let text = |range: &[&str]| range.join("\n");

    if let Some(name) = form_name(&text(region)) {
        let (items, build) = match last {
            Some(at) if !region[at].starts_with('}') => (
                text(&region[..at]),
                text(&region[at..]).trim().trim_end_matches(';').to_owned(),
            ),
            _ => (
                text(region),
                format!("<{name} as ::erag_inertia_forms::Form>::make()"),
            ),
        };
        write!(
            module,
            "{items}\n\npub async fn __props(request: &::laravel::http::Request) -> ::laravel::Result<::serde_json::Value> {{\n    let form = {{\n{build}\n    }};\n    form.to_props(request).await\n}}\n"
        )
        .unwrap();
    } else {
        let at =
            last.unwrap_or_else(|| panic!("examples/{id}.rs: no fields expression in the region"));
        let statements = text(&region[..at]);
        let expression = text(&region[at..]).trim().trim_end_matches(';').to_owned();
        let items = if expression.starts_with("fields![") || expression.starts_with("vec![") {
            expression
        } else {
            format!(
                "::std::vec![::core::convert::Into::<::erag_inertia_forms::Item>::into({expression})]"
            )
        };
        write!(
            module,
            "pub fn __items() -> ::laravel::Result<::std::vec::Vec<::erag_inertia_forms::Item>> {{\n{statements}\n    ::std::result::Result::Ok({items})\n}}\n\npub async fn __props(request: &::laravel::http::Request) -> ::laravel::Result<::serde_json::Value> {{\n    crate::DocsExampleForm::props(__items, request).await\n}}\n"
        )
        .unwrap();
    }
    module
}

/// The line where the region's last top-level expression starts: a line at the left edge, after
/// a blank line (and any comments below it), that doesn't start an item.
fn last_expression(region: &[&str]) -> Option<usize> {
    (0..region.len()).rfind(|&at| {
        let line = region[at];
        let above = region[..at]
            .iter()
            .rev()
            .find(|line| !line.starts_with("//"));
        !line.trim().is_empty()
            && !line.starts_with(char::is_whitespace)
            && above.is_none_or(|line| line.trim().is_empty())
            && !ITEM_STARTS.iter().any(|start| line.starts_with(start))
    })
}

fn form_name(text: &str) -> Option<String> {
    let rest = &text[text.find("impl Form for ")? + "impl Form for ".len()..];
    Some(
        rest.split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()?
            .to_owned(),
    )
}

/// `demo/rust/<name>_form.rs` and the custom fields in `demo/rust/fields/`, as `crate::forms`,
/// with the handler and routes the docs show for each, from `demo/rust/templates/`.
fn demo(root: &Path, generated: &Path, code: &mut String) {
    let dir = root.join("demo/rust");
    watch(&dir);
    watch(&dir.join("fields"));
    watch(&dir.join("templates"));
    let handler = fs::read_to_string(dir.join("templates/handler.rs")).unwrap();
    let web = fs::read_to_string(dir.join("templates/web.rs")).unwrap();
    let mut tests = String::new();
    let mut handlers = String::new();
    let mut routes = String::new();
    let forms: Vec<PathBuf> = files(&dir, "rs", false)
        .into_iter()
        .filter(|path| {
            wanted(&format!(
                "demo/{}",
                path.file_stem().unwrap().to_string_lossy()
            ))
        })
        .collect();
    // The custom fields are compiled for every page: `docs/frontend/custom-fields.md` uses them too.
    let fields = files(&dir.join("fields"), "rs", false);
    code.push_str("pub mod forms {\n    pub mod fields {\n");
    for path in fields {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        writeln!(
            code,
            "        #[path = {path:?}]\n        pub mod {name};\n        pub use {name}::*;"
        )
        .unwrap();
    }
    code.push_str("    }\n\n");
    // Stand-ins for the app's own forms and handlers that page snippets refer to by path, such as
    // `crate::forms::create_user_form::CreateUserForm`.
    let app = root.join("rust-check/src/app");
    watch(&app.join("forms"));
    watch(&app.join("handlers"));
    for path in files(&app.join("forms"), "rs", false)
        .into_iter()
        .filter(|path| app_file_wanted(path))
    {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        writeln!(code, "    #[path = {path:?}]\n    pub mod {name};").unwrap();
    }
    for path in files(&app.join("handlers"), "rs", false)
        .into_iter()
        .filter(|path| app_file_wanted(path))
    {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        writeln!(
            handlers,
            "        #[path = {path:?}]\n        pub mod {name};"
        )
        .unwrap();
    }
    for path in forms {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let source = fs::read_to_string(&path).unwrap();
        let form = form_name(&source)
            .unwrap_or_else(|| panic!("demo/rust/{name}.rs: no `impl Form for …`"));
        let title = form.trim_end_matches("Form");
        let key = kebab(title);
        let module = name.trim_end_matches("_form");
        let url = source
            .split(".url(\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .map_or_else(|| format!("/{key}"), str::to_owned);
        let instance = |template: &str| demo_template(template, &form, &name, title, &url, module);

        writeln!(code, "    #[path = {path:?}]\n    pub mod {name};").unwrap();
        let file = generated.join(format!("demo_handler__{module}.rs"));
        fs::write(
            &file,
            format!(
                "// demo/rust/templates/handler.rs for {form}\n#![allow(unused_variables)]\n{}",
                instance(&handler)
            ),
        )
        .unwrap();
        writeln!(
            handlers,
            "        #[path = {file:?}]\n        pub mod {module};"
        )
        .unwrap();
        let file = generated.join(format!("demo_routes__{module}.rs"));
        fs::write(
            &file,
            format!(
                "// demo/rust/templates/web.rs for {form}\n{}",
                instance(&web)
            ),
        )
        .unwrap();
        writeln!(routes, "    #[path = {file:?}]\n    pub mod {module};").unwrap();
        writeln!(
            tests,
            "    #[::laravel::test(app = crate::app)]\n    async fn {name}(_app: ::laravel::Application) {{\n        let props = <crate::forms::{name}::{form} as ::erag_inertia_forms::Form>::make().to_props(&crate::request()).await.unwrap();\n        crate::assert_demo({key:?}, props);\n    }}\n"
        )
        .unwrap();
    }
    code.push_str("}\n\npub mod http {\n    pub mod handlers {\n");
    code.push_str(&handlers);
    code.push_str("    }\n}\n\npub mod demo_routes {\n");
    code.push_str(&routes);
    code.push_str("}\n\n#[cfg(test)]\nmod demo_tests {\n");
    code.push_str(&tests);
    code.push_str("}\n\n");
}

/// A template of `demo/rust/templates/` for one demo form. The docs' loader,
/// `docs/.vitepress/theme/demo-code.data.mts`, fills them in the same way.
fn demo_template(
    template: &str,
    form: &str,
    file: &str,
    title: &str,
    url: &str,
    module: &str,
) -> String {
    let filled = template
        .replace("ExampleForm", form)
        .replace("example_form", file)
        .replace("\"Example\"", &format!("{title:?}"))
        .replace("\"/example\"", "\"\u{0}\"");
    let mut out = String::new();
    let mut rest = filled.as_str();
    while let Some(at) = rest.find("example") {
        let before = rest[..at].chars().last();
        let after = rest[at + "example".len()..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        out.push_str(&rest[..at]);
        out.push_str(if word(before) || word(after) {
            "example"
        } else {
            module
        });
        rest = &rest[at + "example".len()..];
    }
    out.push_str(rest);
    out.replace('\u{0}', url)
}

/// Every ` ```rust ` block on the pages in `docs/`.
fn snippets(root: &Path, generated: &Path, contexts: &[String], code: &mut String) {
    let dir = root.join("docs");
    code.push_str("pub mod snippets {\n");
    for path in pages(&dir) {
        watch(&path);
        let page = path
            .strip_prefix(&dir)
            .unwrap()
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        if !wanted(&page) {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        let mut at = 0;
        while at < lines.len() {
            if !lines[at].trim_start().starts_with("```rust") {
                at += 1;
                continue;
            }
            let start = at + 1;
            let indent = lines[at].len() - lines[at].trim_start().len();
            let end = (start..lines.len())
                .find(|&line| lines[line].trim() == "```")
                .unwrap_or_else(|| panic!("docs/{page}.md:{}: unclosed rust block", at + 1));
            let block: Vec<&str> = lines[start..end]
                .iter()
                .map(|line| line.get(indent..).unwrap_or("").trim_end())
                .collect();
            let module = format!("{}_line_{}", ident(&page), at + 1);
            let body = snippet_module(&page, at + 1, &block, &context_imports(&page, contexts));
            let file = generated.join(format!("snippet__{module}.rs"));
            fs::write(&file, body).unwrap();
            writeln!(code, "    #[path = {file:?}]\n    pub mod {module};").unwrap();
            at = end + 1;
        }
    }
    code.push_str("}\n");
}

fn snippet_module(page: &str, line: usize, block: &[&str], imports: &str) -> String {
    let text = block.join("\n");
    let header = format!(
        "// docs/{page}.md:{line}\n#![allow(unused, dead_code, unused_imports, unused_mut, unused_must_use, unreachable_code, clippy::all)]\n#[allow(unused_imports)]\nuse crate::snippets_prelude::*;\n{imports}\n"
    );
    let items_only = block.iter().all(|line| {
        line.trim().is_empty()
            || line.starts_with(char::is_whitespace)
            || ITEM_STARTS.iter().any(|start| line.starts_with(start))
    });
    let top: Vec<&str> = block
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty() && !line.starts_with(char::is_whitespace))
        .filter(|line| {
            !["#[", "//", "}", ")", "]"]
                .iter()
                .any(|start| line.starts_with(start))
        })
        .collect();
    let methods = items_only
        && top
            .iter()
            .any(|line| !line.starts_with("use ") && line.contains("self"))
        && top.iter().all(|line| {
            line.starts_with("use ")
                || ["fn ", "async fn ", "pub fn ", "pub async fn "]
                    .iter()
                    .any(|start| line.starts_with(start))
        });
    if methods {
        // Methods shown on their own, as in `fn settings(&self) -> Settings { … }`: they go in a
        // stand-in type, so they compile without the rest of the form.
        let (uses, rest): (Vec<&str>, Vec<&str>) = block
            .iter()
            .partition(|line| line.starts_with("use ") && !line.starts_with(char::is_whitespace));
        format!(
            "{header}{}\n\n#[derive(Default)]\npub struct __Fragment;\n\nimpl __Fragment {{\n{}\n}}\n",
            uses.join("\n"),
            rest.join("\n")
        )
    } else if items_only {
        format!("{header}{text}\n")
    } else {
        format!(
            "{header}pub async fn __snippet() -> ::laravel::Result<()> {{\n    #[allow(unused_mut)]\n    let mut request = crate::request();\n    let user = crate::context::common::sample_user();\n    let _ = {{\n{text}\n    }};\n    ::std::result::Result::Ok(())\n}}\n"
        )
    }
}

fn pages(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !name.starts_with('.') && name != "public" && name != "node_modules" {
                watch(&path);
                found.extend(pages(&path));
            }
        } else if name.ends_with(".md") {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// The `extension` files in `dir`, and in its folders when `recurse` is set, sorted.
fn files(dir: &Path, extension: &str, recurse: bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if recurse && entry.file_name() != "target" {
                watch(&path);
                found.extend(files(&path, extension, recurse));
            }
        } else if path.extension().is_some_and(|ext| ext == extension) {
            watch(&path);
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Whether a stand-in app file is compiled: always, unless its first line names the pages it's
/// for, as in `// pages: guide/quick-start`.
fn app_file_wanted(path: &Path) -> bool {
    let source = fs::read_to_string(path).unwrap();
    match source
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("// pages:"))
    {
        Some(pages) => pages.split(',').map(str::trim).any(wanted),
        None => true,
    }
}

/// The path starts `DOCS_CHECK_ONLY` lists, or `None` to check everything.
fn only() -> Option<Vec<String>> {
    let list = env::var("DOCS_CHECK_ONLY").ok()?;
    let starts: Vec<String> = list
        .split(',')
        .map(str::trim)
        .filter(|start| !start.is_empty())
        .map(str::to_owned)
        .collect();
    (!starts.is_empty()).then_some(starts)
}

/// Whether the page, example or demo form at `path` is checked.
fn wanted(path: &str) -> bool {
    only().is_none_or(|starts| starts.iter().any(|start| path.starts_with(start.as_str())))
}

/// Whether the context file `name` is compiled: `common`, and the contexts of the checked pages.
fn context_wanted(name: &str) -> bool {
    name == "common"
        || only().is_none_or(|starts| {
            starts
                .iter()
                .map(|start| ident(start))
                .any(|start| name.starts_with(&start) || start.starts_with(name))
        })
}

fn watch(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

/// `fields/text-input/basic` as `fields_text_input_basic`.
fn ident(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

/// `AllFields` as `all-fields`.
fn kebab(text: &str) -> String {
    let mut out = String::new();
    for (at, c) in text.chars().enumerate() {
        if c.is_ascii_uppercase() && at > 0 {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}
