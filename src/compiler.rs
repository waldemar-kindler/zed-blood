// ABOUTME: Chooses which Blood compiler serves a project.
// ABOUTME: A path from the settings wins, then the project's own bin/blood, then PATH.

/// Where a project keeps the script that runs its pinned compiler.
pub const OWN_COMPILER: &str = "bin/blood";

pub fn choose(
    from_settings: Option<String>,
    project_root: &str,
    has_own_compiler: bool,
    on_path: Option<String>,
) -> Result<String, String> {
    let own = format!("{project_root}/{OWN_COMPILER}");
    from_settings
        .or_else(|| has_own_compiler.then(|| own.clone()))
        .or(on_path)
        .ok_or_else(|| format!("no Blood compiler: lsp.blood.binary.path is not set, {own} does not exist and blood is not on PATH"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(path: &str) -> Option<String> {
        Some(path.to_string())
    }

    #[test]
    fn settings_win_over_everything() {
        let chosen = choose(
            some("/opt/blood"),
            "/work/cad",
            true,
            some("/usr/bin/blood"),
        );
        assert_eq!(chosen.unwrap(), "/opt/blood");
    }

    #[test]
    fn own_compiler_of_the_project_wins_over_path() {
        let chosen = choose(None, "/work/cad", true, some("/usr/bin/blood"));
        assert_eq!(chosen.unwrap(), "/work/cad/bin/blood");
    }

    #[test]
    fn path_is_used_without_an_own_compiler() {
        let chosen = choose(None, "/work/cad", false, some("/usr/bin/blood"));
        assert_eq!(chosen.unwrap(), "/usr/bin/blood");
    }

    #[test]
    fn a_missing_compiler_says_where_it_was_looked_for() {
        let error = choose(None, "/work/cad", false, None).unwrap_err();
        for place in ["lsp.blood.binary.path", "/work/cad/bin/blood", "PATH"] {
            assert!(error.contains(place), "{error:?} does not name {place}");
        }
    }
}
