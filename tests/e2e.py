# ABOUTME: Opens a Blood project in the real Zed, with a profile of its own, and checks what the language server says.
# ABOUTME: Usage: BLOOD=/path/to/blood python3 tests/e2e.py (a Zed window opens for a few seconds)
import os, pathlib, pty, shlex, shutil, subprocess, sys, tempfile, threading, time, tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
ZED = os.environ.get("ZED", "/Applications/Zed.app/Contents/MacOS/zed")
TIMEOUT = 45


def build(extension: pathlib.Path):
    """Puts the built extension where Zed looks for installed ones."""
    rev = tomllib.loads((ROOT / "extension.toml").read_text())["grammars"]["blood"]["rev"]
    grammar = ROOT / "target/grammar" / rev
    if not (grammar / "src/parser.c").exists():
        sys.exit("run `cargo test --test queries` first: it fetches the grammar")
    if not (grammar / "blood.wasm").exists():
        subprocess.run(["bunx", "tree-sitter-cli@0.27.3", "build", "--wasm", "-o", "blood.wasm", "."], cwd=grammar, check=True)
    subprocess.run(["cargo", "build", "-q", "--release", "--target", "wasm32-wasip2", "--target-dir", "target/wasm"], cwd=ROOT, check=True)
    shutil.copytree(ROOT / "languages", extension / "languages")
    shutil.copytree(ROOT / "snippets", extension / "snippets")
    shutil.copy(ROOT / "extension.toml", extension)
    shutil.copy(ROOT / "target/wasm/wasm32-wasip2/release/zed_blood.wasm", extension / "extension.wasm")
    (extension / "grammars").mkdir()
    shutil.copy(grammar / "blood.wasm", extension / "grammars")


def make_project(project: pathlib.Path, blood: str):
    """A package with a type error, whose bin/blood records what the server answers."""
    (project / "src").mkdir(parents=True)
    (project / "bin").mkdir()
    version = subprocess.run([blood, "--version"], capture_output=True, text=True, check=True).stdout.split()[1]
    (project / "package.blood").write_text(f'Package {{\n    name: "e2e"\n    entry: "e2e.main"\n    toolchain: "{version}"\n}}\n')
    (project / "src/main.blood").write_text('namespace e2e\n\npub fn main() -> u8 {\n    "not a number"\n}\n')
    own = project / "bin/blood"
    own.write_text(f'#!/bin/sh\nexport BLOOD_CACHE_DIR={shlex.quote(str(ROOT / "target/blood-cache"))}\n{shlex.quote(blood)} "$@" | tee {shlex.quote(str(project / "answers"))}\n')
    own.chmod(0o755)


def collect(terminal: int, log: list[str]):
    """Appends what is written to a terminal until it is closed."""
    try:
        while data := os.read(terminal, 65536):
            log.append(data.decode(errors="replace"))
    except OSError:
        pass


def main():
    blood = os.environ.get("BLOOD") or shutil.which("blood") or sys.exit("set BLOOD to the path of a Blood compiler")
    blood = str(pathlib.Path(blood).resolve())
    with tempfile.TemporaryDirectory(prefix="zed-blood-", ignore_cleanup_errors=True) as temporary:
        temporary = pathlib.Path(temporary).resolve()
        profile, project = temporary / "profile", temporary / "project"
        extension = profile / "extensions/installed/blood"
        extension.mkdir(parents=True)
        build(extension)
        make_project(project, blood)
        (profile / "config").mkdir()
        (profile / "config/settings.json").write_text('{"session": {"trust_all_worktrees": true}, "telemetry": {"diagnostics": false, "metrics": false}, "auto_update": false}')
        answers, log = project / "answers", []
        answered = lambda: answers.read_text(errors="replace") if answers.exists() else ""
        started = f'starting language server process. binary path: "{project}/bin/blood"'
        # Zed writes its log to a terminal if it has one, and otherwise to the log file of the user.
        terminal, inside = pty.openpty()
        # Stateless, Zed runs beside one that is already open.
        zed = subprocess.Popen([ZED, "--user-data-dir", str(profile), str(project), str(project / "src/main.blood")], stdout=inside, stderr=inside, env={**os.environ, "ZED_STATELESS": "1"})
        os.close(inside)
        reader = threading.Thread(target=collect, args=(terminal, log), daemon=True)
        reader.start()
        try:
            end = time.time() + TIMEOUT
            while time.time() < end and zed.poll() is None:
                if started in "".join(log) and '"severity"' in answered():
                    break
                time.sleep(0.2)
        finally:
            zed.terminate()
            try:
                zed.wait(10)
            except subprocess.TimeoutExpired:
                zed.kill()
        reader.join(5)
        written = "".join(log)
        complaints = [line for line in written.splitlines() if "blood" in line.lower() and ("ERROR" in line or "WARN" in line or "unrecognized capture" in line)]
        checks = {
            "Zed starts the project's own bin/blood": started in written,
            "the server reports the type error": '"severity"' in answered(),
            "Zed has no complaint about the extension": not complaints,
        }
        for name, passed in checks.items():
            print("ok  " if passed else "FAIL", name)
        if not all(checks.values()):
            print(*complaints, "--- log", written[-5000:], "--- answers", answered()[-1500:], sep="\n")
            sys.exit(1)


main()
