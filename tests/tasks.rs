// ABOUTME: Runs the commands of tasks.json as Zed would, with a real Blood compiler.
// ABOUTME: Set BLOOD to the path of a compiler, or have blood on PATH.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const TASKS: &str = include_str!("../languages/blood/tasks.json");
const FILE: &str = "src/main.blood";

/// The absolute path of the compiler under test.
fn compiler() -> PathBuf {
    let named = env::var_os("BLOOD").map(PathBuf::from);
    let on_path = || {
        env::split_paths(&env::var_os("PATH").unwrap())
            .map(|dir| dir.join("blood"))
            .find(|path| path.exists())
    };
    let found = named
        .or_else(on_path)
        .expect("set BLOOD to the path of a Blood compiler");
    found.canonicalize().unwrap()
}

/// A package with the fixture as its only file.
fn project(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("zed-blood-{}-{name}", std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    let version = Command::new(compiler())
        .arg("--version")
        .output()
        .unwrap()
        .stdout;
    let version = String::from_utf8(version)
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .to_string();
    let manifest = format!(
        "Package {{\n    name: \"shapes\"\n    entry: \"shapes.main\"\n    toolchain: \"{version}\"\n}}\n"
    );
    fs::write(root.join("package.blood"), manifest).unwrap();
    let source = format!(
        "namespace shapes\n\n{}",
        include_str!("fixtures/shapes.blood")
    );
    fs::write(root.join(FILE), source).unwrap();
    root
}

/// Runs the task with this label in a project and returns its success and output.
fn run(label: &str, root: &Path, path: &str) -> (bool, String) {
    let tasks: serde_json::Value = serde_json::from_str(TASKS).unwrap();
    let task = tasks
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["label"] == label)
        .unwrap();
    // Zed puts the values into the text of the command before the shell sees it.
    let command = task["command"]
        .as_str()
        .unwrap()
        .replace("$ZED_RELATIVE_FILE", FILE)
        .replace("$ZED_CUSTOM_name", "a square's area");
    let cache = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/blood-cache");
    let shell = Command::new("/bin/zsh")
        .args(["-f", "-c", &command])
        .current_dir(root)
        .env("PATH", path)
        .env("BLOOD_CACHE_DIR", cache)
        .output()
        .unwrap();
    (
        shell.status.success(),
        String::from_utf8_lossy(&[shell.stdout, shell.stderr].concat()).into_owned(),
    )
}

#[test]
fn tasks_work_with_the_compiler_of_the_project() {
    let root = project("own");
    fs::create_dir(root.join("bin")).unwrap();
    fs::write(
        root.join("bin/blood"),
        format!("#!/bin/sh\nexec '{}' \"$@\"\n", compiler().display()),
    )
    .unwrap();
    run_ok(Command::new("chmod").arg("+x").arg(root.join("bin/blood")));

    let (ok, output) = run("blood test: $ZED_CUSTOM_name", &root, "/usr/bin:/bin");
    assert!(
        ok && output.contains("picked=1") && output.contains("passed=1"),
        "{output}"
    );
    let (ok, output) = run("blood test $ZED_RELATIVE_FILE", &root, "/usr/bin:/bin");
    assert!(ok && output.contains("passed=3"), "{output}");
    for label in ["blood check", "blood run"] {
        let (ok, output) = run(label, &root, "/usr/bin:/bin");
        assert!(ok, "{label}: {output}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tasks_fall_back_to_path() {
    let root = project("path");
    let bin = root.join("elsewhere");
    fs::create_dir(&bin).unwrap();
    fs::write(
        bin.join("blood"),
        format!("#!/bin/sh\nexec '{}' \"$@\"\n", compiler().display()),
    )
    .unwrap();
    run_ok(Command::new("chmod").arg("+x").arg(bin.join("blood")));
    let (ok, output) = run(
        "blood check",
        &root,
        &format!("{}:/usr/bin:/bin", bin.display()),
    );
    assert!(ok, "{output}");
    fs::remove_dir_all(root).unwrap();
}

fn run_ok(command: &mut Command) {
    assert!(command.status().unwrap().success(), "{command:?} failed");
}
