// ABOUTME: Turns the task that runs a program into one that builds it for the debugger.
// ABOUTME: Also says where that build puts the program.

/// Where the program goes, below its package.
const DIRECTORY: &str = "build/debug";

/// Prints the package of the directory `$1`, looking no higher than `$2`.
/// The manifest of the extension allows this script and no other.
pub const FIND_PACKAGE: &str = r#"cd "$1" && until [ -e package.blood ] || [ . -ef "$2" ] || [ . -ef / ]; do cd ..; done && pwd"#;

/// The command that builds what the task "blood run" runs, or nothing for any other command.
/// Both go to the package and find the compiler in the same way.
pub fn build_command(run_command: &str) -> Option<String> {
    let start = run_command.strip_suffix(" run")?;
    start
        .contains("bin/blood")
        .then(|| format!(r#"{start} build --dev --symbols -o "{DIRECTORY}/$(basename "$(pwd)")""#))
}

/// The program that the build makes in a package.
pub fn program(package: &str) -> String {
    let name = package.rsplit('/').next().unwrap_or(package);
    format!("{package}/{DIRECTORY}/{name}")
}
