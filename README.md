# Blood for Zed

[Blood](https://github.com/anomalyco/blood) in [Zed](https://zed.dev), using the compiler that each project pins.

- Syntax colours, outline, indentation, brackets and Vim text objects
- Code, emphasis and links coloured in `///` comments
- `blood lsp`: errors while you type, hover, go to definition, symbols
- Run buttons beside tests and `main`
- Tasks for `blood test` (all, this file, or those that failed), `check`, `run`, `build`, `lint`, `lint --fix` and `bench`
- Debugging of `main` with CodeLLDB: breakpoints, stepping and variables
- Snippets, among them `fn`, `test`, `struct`, `match`, `ifis`, `letelse`, `catch`, `bench` and `aboutme`; [all of them](snippets/blood.json)

## Install

Needs Rust from [rustup](https://rustup.rs). Clone this repository, then run `zed: install dev extension` in Zed and choose the clone. After a change, press *Rebuild* on the extensions page.

## Which compiler is used

The language server takes the first of these:

1. `lsp.blood.binary.path` in the settings of Zed
2. `bin/blood` in the directory that is open in Zed; it has to be a script, not a binary
3. `blood` on `PATH`

Tasks and run buttons take the nearest `bin/blood` from the directory of the file up to the one that is open, and otherwise `blood` on `PATH`. So they also work if the package is somewhere below the open directory. The language server does not: Zed does not tell it which file it is for.

Nothing is downloaded, and no `bin/blood` outside the open directory is run.

## Debugging

Run `debugger: start` in the file with `main` and choose *blood debug*. It builds with `--dev --symbols` into `build/debug/` of the package, which should be in `.gitignore`, and starts the program there without arguments. Zed downloads CodeLLDB at the first use.

For arguments, write a configuration of your own into `.zed/debug.json`:

```json
[
  {
    "label": "Debug with arguments",
    "adapter": "CodeLLDB",
    "request": "launch",
    "program": "$ZED_WORKTREE_ROOT/build/debug/hello",
    "args": ["--help"],
    "build": {
      "command": "./bin/blood build --dev --symbols -o build/debug/hello",
      "cwd": "$ZED_WORKTREE_ROOT"
    }
  }
]
```

Blood describes numbers, `bool`, arrays and structs to the debugger. Strings, tuples and enums such as `Option` have no value there, and a `Vec` shows its length but not its items.

## Not there yet

- Debugging tests: `blood test` cannot build with symbols.
- Completion, rename, references and formatting: `blood lsp` does not have them.
- Tests whose names have escapes, `$` or backticks get no run button, as the name goes into a shell command.

## License

[Apache 2.0](LICENSE). The base of `highlights.scm` is from [tree-sitter-blood](https://github.com/anomalyco/tree-sitter-blood), under [MIT](LICENSE-tree-sitter-blood), as is the grammar that Zed fetches from there.
