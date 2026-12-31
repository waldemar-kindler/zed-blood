// ABOUTME: Checks that every snippet, left as it is inserted, compiles with a real Blood compiler.
// ABOUTME: Statements go into a function that has the names they mention.
mod common;

use common::{Scratch, cache, compiler, package};
use std::process::Command;

const SNIPPETS: &str = include_str!("../snippets/blood.json");
const STATEMENTS: [&str; 6] = ["for", "ifis", "letelse", "match", "while", "catch"];

/// The text of a snippet with the defaults of its placeholders, which are not nested.
fn inserted(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(inside) = rest.strip_prefix('{') {
            let (placeholder, after) = inside.split_once('}').unwrap();
            out.push_str(placeholder.split_once(':').unwrap().1);
            rest = after;
        } else {
            rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        }
    }
    out + rest
}

#[test]
fn every_snippet_compiles_as_inserted() {
    let snippets: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(SNIPPETS).unwrap();
    let mut prefixes = vec![];
    for (name, snippet) in &snippets {
        let prefix = snippet["prefix"].as_str().unwrap();
        prefixes.push(prefix);
        let lines = snippet["body"].as_array().unwrap();
        let lines: Vec<_> = lines.iter().map(|line| line.as_str().unwrap()).collect();
        let text = inserted(&lines.join("\n"));
        let source = if STATEMENTS.contains(&prefix) {
            format!(
                "fn risky() -> u64 fails {{ Broken }} {{ fail Broken {{ code: 1 }} }}\n\n\
                 @derive(Copy, Show) struct Broken {{ code: u64 }}\n\n\
                 fn around(value: Option<u64>, items: [u64], ready: bool) {{\n{text}\n}}\n"
            )
        } else {
            format!("{text}\n")
        };
        let scratch = Scratch::new(&format!("snippet-{prefix}"));
        let checked_file = package(&scratch.0, &source);
        let check = Command::new(compiler())
            .arg("check")
            .current_dir(checked_file.parent().unwrap())
            .env("BLOOD_CACHE_DIR", cache())
            .output()
            .unwrap();
        let output = [check.stdout, check.stderr].concat();
        let output = String::from_utf8_lossy(&output);
        assert!(check.status.success(), "{name}:\n{source}\n{output}");
        assert!(!text.contains('\t'), "{name} has tabs");
    }
    for prefix in STATEMENTS {
        assert!(prefixes.contains(&prefix), "no snippet {prefix:?}");
    }
    prefixes.sort();
    prefixes.dedup();
    assert_eq!(
        prefixes.len(),
        snippets.len(),
        "two snippets share a prefix"
    );
}
