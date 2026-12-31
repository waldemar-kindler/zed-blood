# Blood for Zed

[Blood](https://github.com/anomalyco/blood) in [Zed](https://zed.dev), using the compiler that each project pins.

- Syntax colours, outline, indentation, brackets and Vim text objects
- `blood lsp`: errors while you type, hover, go to definition, symbols
- Run buttons beside tests and `main`, and tasks for `blood check` and the tests of a file

## Install

Needs Rust from [rustup](https://rustup.rs). Clone this repository, then run `zed: install dev extension` in Zed and choose the clone. After a change, press *Rebuild* on the extensions page.

## Which compiler is used

1. `lsp.blood.binary.path` in the settings of Zed (language server only)
2. `bin/blood` in the directory that is open in Zed; it has to be a script, not a binary
3. `blood` on `PATH`

Open the directory of the package itself. From a directory above it, `bin/blood` is not found. Nothing is downloaded.

## Not there yet

- Completion, rename, references and formatting: `blood lsp` does not have them.
- Tests whose names have escapes, `$` or backticks get no run button, as the name goes into a shell command.

## License

[Apache 2.0](LICENSE). The base of `highlights.scm` is from [tree-sitter-blood](https://github.com/anomalyco/tree-sitter-blood), under [MIT](LICENSE-tree-sitter-blood), as is the grammar that Zed fetches from there.
