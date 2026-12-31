// ABOUTME: Zed extension for Blood: tells Zed how to start `blood lsp` and what to debug.
// ABOUTME: The decisions are in compiler.rs and debug.rs, everything else is in languages/.
mod compiler;
mod debug;

use zed_extension_api::{
    self as zed, BuildTaskDefinition, BuildTaskDefinitionTemplatePayload, DebugRequest,
    DebugScenario, LanguageServerId, LaunchRequest, Result, TaskTemplate, Worktree,
    settings::LspSettings,
};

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

    fn dap_locator_create_scenario(
        &mut self,
        locator_name: String,
        task: TaskTemplate,
        _resolved_label: String,
        adapter: String,
    ) -> Option<DebugScenario> {
        if adapter != "CodeLLDB" {
            return None;
        }
        let command = debug::build_command(&task.command)?;
        Some(DebugScenario {
            label: "blood debug".to_string(),
            adapter,
            build: Some(BuildTaskDefinition::Template(
                BuildTaskDefinitionTemplatePayload {
                    locator_name: Some(locator_name),
                    template: TaskTemplate {
                        label: "blood build for the debugger".to_string(),
                        command,
                        ..task
                    },
                },
            )),
            // Without a request in it, Zed asks run_dap_locator after the build.
            config: "null".to_string(),
            tcp_connection: None,
        })
    }

    fn run_dap_locator(
        &mut self,
        _locator_name: String,
        build: TaskTemplate,
    ) -> Result<DebugRequest, String> {
        let directory = build.cwd.ok_or("the build has no directory")?;
        let worktree = build
            .env
            .iter()
            .find(|(name, _)| name == "ZED_WORKTREE_ROOT");
        let (_, worktree) = worktree.ok_or("no directory is open")?;
        let output = zed::process::Command::new("sh")
            .args(["-c", debug::FIND_PACKAGE, "sh", &directory, worktree])
            .output()?;
        if output.status != Some(0) {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        let package = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
        let package = package.trim_end_matches('\n');
        Ok(DebugRequest::Launch(LaunchRequest {
            program: debug::program(package),
            cwd: Some(package.to_string()),
            args: vec![],
            envs: build.env,
        }))
    }
}

zed::register_extension!(Blood);
