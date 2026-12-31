// ABOUTME: Runs the commands of tasks.json as Zed would, with a real Blood compiler.
// ABOUTME: Covers packages below the directory that is open, and where their compiler may be.
mod common;

use common::{Scratch, cache, compiler, package};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

const TASKS: &str = include_str!("../languages/blood/tasks.json");
const SHAPES: &str = include_str!("fixtures/shapes.blood");
const NO_BLOOD: &str = "/usr/bin:/bin";
/// A benchmark, and a clone that `blood lint --fix` takes out.
const EXTRAS: &str = "
pub fn bench_count(mut b: std.perf.Bencher) -> u64 {
    let n: u64 = 0
    while b.step() { n = n.wrapping_add(1) }
    n
}

fn copied(text: str) -> str { text.clone().clone() }
";

fn tasks() -> Vec<serde_json::Value> {
    serde_json::from_str(TASKS).unwrap()
}

/// Puts a script that runs the real compiler into a directory.
fn install(bin: &Path) {
    fs::create_dir_all(bin).unwrap();
    let script = bin.join("blood");
    let text = format!("#!/bin/sh\nexec '{}' \"$@\"\n", compiler().display());
    fs::write(&script, text).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
}

/// An open directory and a file in it.
struct Editor {
    worktree: PathBuf,
    file: PathBuf,
    path: String,
}

impl Editor {
    fn new(worktree: &Path, file: PathBuf) -> Self {
        Editor {
            worktree: worktree.to_path_buf(),
            file,
            path: NO_BLOOD.to_string(),
        }
    }

    /// Puts the values of the variables into a text, in the way of Zed.
    fn fill(&self, text: &str) -> String {
        let value = |name: &str| match name {
            "ZED_FILE" => Ok(Some(self.file.display().to_string())),
            "ZED_DIRNAME" => Ok(Some(self.file.parent().unwrap().display().to_string())),
            "ZED_WORKTREE_ROOT" => Ok(Some(self.worktree.display().to_string())),
            "ZED_CUSTOM_name" => Ok(Some("a square's area".to_string())),
            zed if zed.starts_with("ZED_") => Err(format!("{zed} is not known to this test")),
            _ => Ok(None),
        };
        shellexpand::env_with_context(text, value)
            .unwrap()
            .into_owned()
    }

    /// Runs the task with this label and returns its success and output.
    fn run(&self, label: &str) -> (bool, String) {
        let tasks = tasks();
        let task = tasks.iter().find(|task| task["label"] == label);
        let task = task.unwrap_or_else(|| panic!("no task {label:?}"));
        let shell = Command::new("/bin/zsh")
            .args(["-f", "-c", &self.fill(task["command"].as_str().unwrap())])
            .current_dir(self.fill(task["cwd"].as_str().unwrap()))
            .env("PATH", &self.path)
            .env("BLOOD_CACHE_DIR", cache())
            .output()
            .unwrap();
        let output = [shell.stdout, shell.stderr].concat();
        (
            shell.status.success(),
            String::from_utf8_lossy(&output).into_owned(),
        )
    }

    fn passes(&self, label: &str, expected: &str) {
        let (ok, output) = self.run(label);
        assert!(ok && output.contains(expected), "{label}: {output}");
    }
}

#[test]
fn every_task_works_in_a_package_below_the_open_directory() {
    let scratch = Scratch::new("nested");
    let root = scratch.0.join("my packages/shapes");
    let editor = Editor::new(&scratch.0, package(&root, &format!("{SHAPES}{EXTRAS}")));
    install(&root.join("bin"));

    editor.passes("blood test: $ZED_CUSTOM_name", "picked=1");
    editor.passes("blood test this file", "passed=3");
    editor.passes("blood test", "passed=3");
    editor.passes("blood check", "ok: check");
    editor.passes("blood run", "");
    editor.passes("blood bench", "bench_count");
    editor.passes("blood build", "ok: built");
    assert!(root.join("shapes").is_file(), "not built in the package");
    assert!(!root.join("src/shapes").exists(), "built beside the source");

    let (_, output) = editor.run("blood lint");
    assert!(output.contains("needless_clone"), "{output}");
    editor.run("blood lint --fix");
    let (_, output) = editor.run("blood lint");
    assert!(!output.contains("needless_clone"), "{output}");
}

#[test]
fn failed_tests_run_again() {
    let scratch = Scratch::new("failed");
    let source = "test \"right\" { assert true }\n\ntest \"wrong\" { assert 1u64 + 1 == 3 }\n";
    let editor = Editor::new(&scratch.0, package(&scratch.0, source));
    install(&scratch.0.join("bin"));
    assert!(!editor.run("blood test").0);
    let (ok, output) = editor.run("blood test --failed");
    assert!(!ok && output.contains("picked=1"), "{output}");
}

#[test]
fn a_compiler_above_the_package_is_found() {
    let scratch = Scratch::new("above");
    let editor = Editor::new(&scratch.0, package(&scratch.0.join("shapes"), SHAPES));
    install(&scratch.0.join("bin"));
    editor.passes("blood check", "ok: check");
}

#[test]
fn a_compiler_outside_the_open_directory_is_not_run() {
    let scratch = Scratch::new("outside");
    let root = scratch.0.join("shapes");
    let mut editor = Editor::new(&root, package(&root, SHAPES));
    install(&scratch.0.join("bin"));
    let (ok, output) = editor.run("blood check");
    assert!(!ok && output.contains("not found"), "{output}");

    install(&scratch.0.join("elsewhere"));
    editor.path = format!("{}:{NO_BLOOD}", scratch.0.join("elsewhere").display());
    editor.passes("blood check", "ok: check");
}

#[test]
fn a_file_outside_the_open_directory_neither_hangs_nor_brings_a_compiler() {
    let scratch = Scratch::new("stray");
    let editor = Editor::new(
        &scratch.0.join("nowhere"),
        package(&scratch.0.join("shapes"), SHAPES),
    );
    install(&scratch.0.join("bin"));
    for label in ["blood check", "blood build"] {
        let (ok, output) = editor.run(label);
        assert!(!ok && output.contains("not found"), "{label}: {output}");
    }
}

#[test]
fn every_run_button_has_a_task() {
    let runnables = include_str!("../languages/blood/runnables.scm");
    let tags: Vec<_> = tasks()
        .iter()
        .filter_map(|task| task["tags"][0].as_str().map(str::to_string))
        .collect();
    for line in runnables.lines().filter(|line| line.contains("#set! tag")) {
        assert!(tags.iter().any(|tag| line.contains(tag)), "{line}");
    }
}
