// ABOUTME: Stands in for Zed: fills in the variables of tasks.json and runs its commands.
// ABOUTME: Also installs the script that a project keeps in bin/blood.
use crate::common::{cache, compiler};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

const TASKS: &str = include_str!("../../languages/blood/tasks.json");
pub const NO_BLOOD: &str = "/usr/bin:/bin";

pub fn tasks() -> Vec<serde_json::Value> {
    serde_json::from_str(TASKS).unwrap()
}

/// The task with this label, which has to start in the directory of the file.
pub fn task(label: &str) -> serde_json::Value {
    let task = tasks().into_iter().find(|task| task["label"] == label);
    let task = task.unwrap_or_else(|| panic!("no task {label:?}"));
    assert_eq!(task["cwd"], "$ZED_DIRNAME", "{label}");
    task
}

/// Puts a script that runs the real compiler into a directory.
pub fn install(bin: &Path) {
    fs::create_dir_all(bin).unwrap();
    let script = bin.join("blood");
    let text = format!("#!/bin/sh\nexec '{}' \"$@\"\n", compiler().display());
    fs::write(&script, text).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
}

/// An open directory and a file in it.
pub struct Editor {
    pub worktree: PathBuf,
    pub file: PathBuf,
    pub path: String,
}

impl Editor {
    pub fn new(worktree: &Path, file: PathBuf) -> Self {
        Editor {
            worktree: worktree.to_path_buf(),
            file,
            path: NO_BLOOD.to_string(),
        }
    }

    /// Puts the values of the variables into a text, in the way of Zed.
    pub fn fill(&self, text: &str) -> String {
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
    pub fn run(&self, label: &str) -> (bool, String) {
        let task = task(label);
        self.shell(task["command"].as_str().unwrap())
    }

    /// Runs a command of a task in the directory of the file.
    pub fn shell(&self, command: &str) -> (bool, String) {
        let shell = Command::new("/bin/zsh")
            .args(["-f", "-c", &self.fill(command)])
            .current_dir(self.fill("$ZED_DIRNAME"))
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

    pub fn passes(&self, label: &str, expected: &str) {
        let (ok, output) = self.run(label);
        assert!(ok && output.contains(expected), "{label}: {output}");
    }
}
