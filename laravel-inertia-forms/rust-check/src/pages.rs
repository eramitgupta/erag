//! Checks that every PHP example in the docs has its Laravel Rust version.

use std::fs;
use std::path::{Path, PathBuf};

const PHP: &str = "[Laravel (PHP)]";
const RUST: &str = "[Laravel Rust]";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn walk(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !name.starts_with('.')
                && !["public", "node_modules", "target", "rust-check"].contains(&name.as_str())
            {
                found.extend(walk(&path, extension));
            }
        } else if path.extension().is_some_and(|ext| ext == extension) {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (at, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && at > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[test]
fn every_php_example_file_has_a_rust_twin() {
    let root = root();
    let mut missing = Vec::new();
    for php in walk(&root.join("examples"), "php") {
        if php.file_name().is_some_and(|name| name == "export.php") {
            continue;
        }
        if !php.with_extension("rs").exists() {
            missing.push(
                php.strip_prefix(&root)
                    .unwrap()
                    .with_extension("rs")
                    .display()
                    .to_string(),
            );
        }
    }
    for entry in fs::read_dir(root.join("demo")).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(form) = name.strip_suffix("Form.php") {
            let rust = format!("demo/rust/{}_form.rs", snake(form));
            if !root.join(&rust).exists() {
                missing.push(rust);
            }
        }
    }
    for entry in fs::read_dir(root.join("demo/Fields")).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(field) = name.strip_suffix(".php") {
            let rust = format!("demo/rust/fields/{}.rs", snake(field));
            if !root.join(&rust).exists() {
                missing.push(rust);
            }
        }
    }
    assert!(
        missing.is_empty(),
        "These Rust examples are missing:\n{}",
        missing.join("\n")
    );
}

/// A tab of a code group: its label and where it starts.
struct Tab {
    label: String,
    line: usize,
}

#[test]
fn every_php_example_on_a_page_has_a_laravel_rust_tab() {
    let root = root();
    let mut problems = Vec::new();
    for page in walk(&root.join("docs"), "md") {
        let name = page
            .strip_prefix(root.join("docs"))
            .unwrap()
            .display()
            .to_string();
        let source = fs::read_to_string(&page).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        let mut group: Option<(usize, Vec<Tab>)> = None;
        let mut at = 0;
        while at < lines.len() {
            let line = lines[at].trim();
            if line.starts_with("::: code-group") {
                group = Some((at + 1, Vec::new()));
            } else if line == ":::"
                && let Some((start, tabs)) = group.take()
            {
                let php = tabs.iter().filter(|tab| tab.label == PHP).count();
                let rust = tabs.iter().filter(|tab| tab.label == RUST).count();
                if php != rust || php > 1 {
                    problems.push(format!(
                            "docs/{name}:{start}: a code group needs one {PHP} tab and one {RUST} tab, has {php} and {rust}"
                        ));
                }
            }

            let fence = line.strip_prefix("```").filter(|rest| !rest.is_empty());
            let import = line.strip_prefix("<<< ");
            let (language, end) = match (fence, import) {
                (Some(rest), _) => {
                    let end = (at + 1..lines.len())
                        .find(|&close| lines[close].trim() == "```")
                        .unwrap_or(at);
                    (rest.split([' ', '{']).next().unwrap_or("").to_owned(), end)
                }
                (_, Some(path)) => {
                    let file = path.split([' ', '#', '{']).next().unwrap_or("");
                    (file.rsplit('.').next().unwrap_or("").to_owned(), at)
                }
                _ => {
                    at += 1;
                    continue;
                }
            };
            let label = line
                .find('[')
                .map(|start| line[start..].to_owned())
                .unwrap_or_default();
            let body = if end > at {
                lines[at + 1..end].join("\n")
            } else {
                String::new()
            };
            let laravel = language == "php"
                || (["bash", "sh", "shell"].contains(&language.as_str())
                    && (body.contains("artisan") || body.contains("composer ")));

            match &mut group {
                Some((_, tabs)) => {
                    if laravel && label != PHP {
                        problems.push(format!(
                            "docs/{name}:{}: label the PHP example {PHP}",
                            at + 1
                        ));
                    }
                    tabs.push(Tab {
                        label,
                        line: at + 1,
                    });
                }
                None if laravel => {
                    problems.push(format!(
                        "docs/{name}:{}: PHP example outside a {PHP} / {RUST} code group",
                        at + 1
                    ));
                }
                None => {}
            }
            at = end + 1;
        }
    }
    let _ = |tab: &Tab| tab.line;
    assert!(
        problems.is_empty(),
        "{} problem(s):\n{}",
        problems.len(),
        problems.join("\n")
    );
}
