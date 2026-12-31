// ABOUTME: Runs the commands of tasks.json as Zed would, with a real Blood compiler.
// ABOUTME: Covers packages below the directory that is open, and where their compiler may be.
mod common;
#[path = "common/editor.rs"]
mod editor;

use common::{Scratch, package};
use editor::{Editor, NO_BLOOD, install, tasks};

const SHAPES: &str = include_str!("fixtures/shapes.blood");
/// A benchmark, and a clone that `blood lint --fix` takes out.
const EXTRAS: &str = "
pub fn bench_count(mut b: std.perf.Bencher) -> u64 {
    let n: u64 = 0
    while b.step() { n = n.wrapping_add(1) }
    n
}

fn copied(text: str) -> str { text.clone().clone() }
";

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

#[test]
fn a_program_runs_in_its_package() {
    let scratch = Scratch::new("cwd");
    let source = "pub fn main() -> u8 {
    provide { std.sys.Host } {
        if std.sys.Fs.exists(\"package.blood\") ?? false { 0 } else { 3 }
    }
}
";
    let editor = Editor::new(&scratch.0, package(&scratch.0.join("shapes"), source));
    install(&scratch.0.join("bin"));
    editor.passes("blood run", "");
}
