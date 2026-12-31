# zed-blood

A Zed extension for Blood. `README.md` says what it does and which compiler it picks.

## Commands

Set `BLOOD` to the absolute path of a real compiler, unless `blood` is on `PATH`.

- `cargo test`: unit tests, queries against the pinned grammar, and every task and snippet with the real compiler
- `python3 tests/e2e.py`: the built extension in the real Zed; run `cargo test` first, which fetches the grammar. A window opens for a few seconds, beside a Zed that is already open.

## Good to know

- `src/compiler.rs` decides on the compiler of the language server, `src/debug.rs` on what is debugged, `languages/blood/` holds the rest.
- Zed uses the last pattern of `highlights.scm` that captures a node, so members come before functions. The official file has them the other way round, which colours method calls as properties.
- To update the grammar, change `rev` in `extension.toml` and run the tests.
- Zed puts task variables into the text of a shell command. `runnables.scm` keeps out names that are unsafe there.
- The commands in `tasks.json` all begin with the same search for `bin/blood`, as a task cannot refer to a script of the extension. Change it in all of them.
- `blood build` writes to the current directory, so its task goes to the package first. The other commands find the package themselves.
- The defaults of a snippet have to compile. `tests/snippets.rs` lists those that are statements.
- "blood debug" is made from the command of the task "blood run": `src/debug.rs` swaps its last word for a build. Zed runs that build, then asks the extension for the program.
- The extension may run one script, which finds the package. It is in `src/debug.rs` and, word for word, in `extension.toml`.
- GitHub runs all of this on a Mac for every change, and daily with the newest Blood. zizmor audits the workflow: pin actions to commits, give jobs only the rights they need, and use no cache or secrets. Check changes with `uvx zizmor --persona pedantic .`.
- The version of Blood that changes are tested with is in `.github/install-blood.sh`, with its checksum.
- Doc comments are injected as `markdown-inline`, which Zed ignores for editing as it is hidden. `markdown` is not, and would stop Enter from continuing a `///` comment.
