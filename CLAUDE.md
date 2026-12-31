# zed-blood

A Zed extension for Blood. `README.md` says what it does and which compiler it picks.

## Commands

Set `BLOOD` to the absolute path of a real compiler, unless `blood` is on `PATH`.

- `cargo test`: unit tests, queries against the pinned grammar, and the commands of `tasks.json` with the real compiler
- `python3 tests/e2e.py`: the built extension in the real Zed; run `cargo test` first, which fetches the grammar. A window opens for a few seconds, beside a Zed that is already open.

## Good to know

- `src/compiler.rs` decides on the compiler, `languages/blood/` holds the rest.
- Zed uses the last pattern of `highlights.scm` that captures a node, so members come before functions. The official file has them the other way round, which colours method calls as properties.
- To update the grammar, change `rev` in `extension.toml` and run the tests.
- Zed puts task variables into the text of a shell command. `runnables.scm` keeps out names that are unsafe there.
