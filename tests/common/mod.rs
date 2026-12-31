// ABOUTME: Finds the real Blood compiler and makes packages for the tests to run it in.
// ABOUTME: Set BLOOD to the path of a compiler, or have blood on PATH.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The absolute path of the compiler under test.
pub fn compiler() -> PathBuf {
    let named = env::var_os("BLOOD").map(PathBuf::from);
    let on_path = || {
        let path = env::var_os("PATH").unwrap();
        env::split_paths(&path)
            .map(|dir| dir.join("blood"))
            .find(|path| path.exists())
    };
    let found = named
        .or_else(on_path)
        .expect("set BLOOD to the path of a Blood compiler");
    found.canonicalize().unwrap()
}

/// Where the compiler under test keeps its cache, outside the packages.
pub fn cache() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/blood-cache")
}

/// A directory of its own for one test, removed when dropped.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let dir = env::temp_dir().join(format!("zed-blood-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir.canonicalize().unwrap())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes a package called "shapes" with this source, and returns the file it is in.
pub fn package(root: &Path, source: &str) -> PathBuf {
    fs::create_dir_all(root.join("src")).unwrap();
    let version = Command::new(compiler()).arg("--version").output().unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    let version = version.split(' ').nth(1).unwrap();
    let manifest = format!(
        "Package {{\n    name: \"shapes\"\n    entry: \"shapes.main\"\n    toolchain: \"{version}\"\n}}\n"
    );
    fs::write(root.join("package.blood"), manifest).unwrap();
    let file = root.join("src/main.blood");
    fs::write(&file, format!("namespace shapes\n\n{source}")).unwrap();
    file
}
