use std::{fs, process::Command};
use tempfile::TempDir;

#[test]
fn supports_shared_and_agent_specific_locations_in_both_scopes() {
    for project in [false, true] {
        let home = TempDir::new().unwrap();
        let repo = home.path().join("repo");
        fs::create_dir(&repo).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_baker"));
        cmd.current_dir(&repo)
            .env_clear()
            .env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .args(["skill", "setup"]);
        if project {
            cmd.arg("--project");
        }
        for id in ["zed", "continue", "goose", "openclaw", "qwen-code"] {
            cmd.args(["--agent", id]);
        }
        let output = cmd.output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let base = if project { repo.as_path() } else { home.path() };
        for root in [
            ".agents",
            ".continue",
            ".qwen",
            if project { "" } else { ".openclaw" },
            if project { ".agents" } else { ".config/goose" },
        ] {
            assert!(base.join(root).join("skills/baker/SKILL.md").is_file(), "{root}");
        }
    }
}
