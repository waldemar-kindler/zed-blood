// ABOUTME: Builds a program in the way of the debug button and stops it at a breakpoint in LLDB.
// ABOUTME: Zed hands the same program to CodeLLDB, which is built on LLDB.
mod common;
#[path = "../src/debug.rs"]
mod debug;
#[path = "common/editor.rs"]
mod editor;

use common::{Scratch, package};
use editor::{Editor, install, task, tasks};
use std::{path::Path, process::Command};

const SOURCE: &str = "fn double(n: u64) -> u64 {
    let twice = n * 2
    twice
}

pub fn main() -> u8 {
    if double(21) == 42 { 0 } else { 1 }
}
";

/// The package that the extension finds for a file.
fn found(directory: &Path, worktree: &Path) -> String {
    let output = Command::new("sh")
        .args(["-c", debug::FIND_PACKAGE, "sh"])
        .args([directory, worktree])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim_end().into()
}

#[test]
fn the_debugger_stops_at_a_line_and_shows_a_variable() {
    let scratch = Scratch::new("debug");
    let root = scratch.0.join("my packages/shapes");
    let editor = Editor::new(&scratch.0, package(&root, SOURCE));
    install(&root.join("bin"));

    editor.passes("blood run", "");
    let run = task("blood run");
    let build = debug::build_command(run["command"].as_str().unwrap()).unwrap();
    let (ok, output) = editor.shell(&build);
    assert!(ok, "{output}");

    let package = found(&root.join("src"), &scratch.0);
    assert_eq!(Path::new(&package), root);
    let program = debug::program(&package);
    assert_eq!(program, format!("{package}/build/debug/shapes"));

    // The source starts below the namespace, at line 3 of the file.
    let lldb = Command::new("xcrun")
        .args(["lldb", "--batch", "--no-lldbinit"])
        .args(["-o", "breakpoint set --file main.blood --line 5"])
        .args(["-o", "run", "-o", "frame variable", "-o", "kill"])
        .arg(&program)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&lldb.stdout);
    assert!(said.contains("stop reason = breakpoint"), "{said}");
    assert!(said.contains("n = 21"), "{said}");
    assert!(said.contains("twice = 42"), "{said}");
}

#[test]
fn only_the_task_that_runs_a_program_can_be_debugged() {
    let debuggable: Vec<_> = tasks()
        .into_iter()
        .filter(|task| debug::build_command(task["command"].as_str().unwrap()).is_some())
        .map(|task| task["label"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(debuggable, ["blood run"]);
    for other in ["cargo run", "npm run", "blood run"] {
        assert_eq!(debug::build_command(other), None, "{other}");
    }
}

#[test]
fn the_manifest_allows_just_the_search_for_the_package() {
    let manifest: toml::Table = include_str!("../extension.toml").parse().unwrap();
    let capabilities = manifest["capabilities"].as_array().unwrap();
    assert_eq!(capabilities.len(), 1);
    assert_eq!(capabilities[0]["kind"].as_str(), Some("process:exec"));
    assert_eq!(capabilities[0]["command"].as_str(), Some("sh"));
    let args = capabilities[0]["args"].as_array().unwrap();
    let args: Vec<_> = args.iter().map(|arg| arg.as_str().unwrap()).collect();
    assert_eq!(args, ["-c", debug::FIND_PACKAGE, "sh", "*", "*"]);
}
