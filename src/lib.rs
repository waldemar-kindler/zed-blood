// ABOUTME: Zed extension for Blood: tells Zed how to start `blood lsp`.
// ABOUTME: The choice of compiler is in compiler.rs, everything else is in languages/.
mod compiler;

use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree, settings::LspSettings};

struct Blood;

impl zed::Extension for Blood {
    fn new() -> Self {
        Blood
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)?.binary;
        let (path, arguments, env) = match binary {
            Some(binary) => (binary.path, binary.arguments, binary.env),
            None => (None, None, None),
        };
        let has_own_compiler = worktree.read_text_file(compiler::OWN_COMPILER).is_ok();
        let mut all_env = worktree.shell_env();
        all_env.extend(env.unwrap_or_default());
        Ok(zed::Command {
            command: compiler::choose(
                path,
                &worktree.root_path(),
                has_own_compiler,
                worktree.which("blood"),
            )?,
            args: arguments.unwrap_or_else(|| vec!["lsp".to_string()]),
            env: all_env,
        })
    }
}

zed::register_extension!(Blood);
