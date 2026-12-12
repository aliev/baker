use serde_json::Value;
use std::{fs, process::Command};
use tempfile::TempDir;

fn skill(home: &TempDir) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_baker"));
    cmd.arg("skill")
        .current_dir(home.path())
        .env_clear()
        .env("HOME", home.path())
        .env("USERPROFILE", home.path());
    cmd
}

fn success(cmd: &mut Command) -> String {
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn json(cmd: &mut Command) -> Value {
    serde_json::from_str(&success(cmd.arg("--json"))).unwrap()
}

#[test]
fn shows_bundled_guide_without_an_install() {
    let home = TempDir::new().unwrap();
    let guide = success(skill(&home).arg("show"));
    for topic in ["baker generate", "baker update", "baker.yaml"] {
        assert!(guide.contains(topic));
    }
}

#[test]
fn falls_back_to_shared_skill_and_removes_without_detected_agents() {
    let home = TempDir::new().unwrap();
    let file = home.path().join(".agents/skills/baker/SKILL.md");
    json(skill(&home).arg("status"));
    json(skill(&home).args(["setup", "--dry-run"]));
    assert!(!home.path().join(".agents").exists());
    success(skill(&home).arg("setup"));
    assert_eq!(fs::read(&file).unwrap(), include_bytes!("../skills/baker/SKILL.md"));
    let report = json(skill(&home).arg("setup"));
    assert_eq!(report["targets"][0]["state"], "current");
    success(skill(&home).args(["remove", "--dry-run"]));
    assert!(file.exists());
    for _ in 0..2 {
        success(skill(&home).arg("remove"));
        assert!(!file.exists());
    }
}

#[test]
fn detects_config_overrides_and_groups_shared_paths() {
    let home = TempDir::new().unwrap();
    let config = home.path().join("custom");
    fs::create_dir(&config).unwrap();
    let report = json(skill(&home).env("CLAUDE_CONFIG_DIR", &config).arg("setup"));
    assert!(config.join("skills/baker/SKILL.md").exists());
    assert_eq!(report["targets"][0]["agents"][0]["detected"], true);
    assert!(!home.path().join(".agents").exists());

    let report = json(
        skill(&home)
            .env("CODEX_HOME", &config)
            .args(["setup", "--agent", "pi", "--agent", "codex", "--agent", "pi"]),
    );
    let targets = report["targets"].as_array().unwrap();
    assert_eq!(targets.len(), 1);
    let agents = targets[0]["agents"].as_array().unwrap();
    assert_eq!(agents.len(), 2);
    assert!(agents.iter().any(|a| a["id"] == "codex" && a["detected"] == true));
    assert!(agents.iter().any(|a| a["id"] == "pi" && a["detected"] == false));
}

#[test]
fn project_preserves_foreign_files_until_forced() {
    let home = TempDir::new().unwrap();
    let project = TempDir::new().unwrap();
    let file = project.path().join(".claude/skills/baker/SKILL.md");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"local guide").unwrap();
    let cmd = |action: &str| {
        let mut cmd = skill(&home);
        cmd.current_dir(project.path()).env("CLAUDE_CONFIG_DIR", home.path()).args([
            action,
            "--project",
            "--agent",
            "claude",
        ]);
        cmd
    };
    assert!(!cmd("setup").output().unwrap().status.success());
    success(&mut cmd("remove"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "local guide");
    success(cmd("setup").arg("--force"));
    assert_eq!(json(&mut cmd("status"))["targets"][0]["state"], "current");
    assert!(!home.path().join("skills").exists());
}

#[cfg(unix)]
#[test]
fn project_rejects_symlink_even_with_force() {
    let home = TempDir::new().unwrap();
    let project = TempDir::new().unwrap();
    std::os::unix::fs::symlink(home.path(), project.path().join(".agents")).unwrap();
    let result = skill(&home)
        .current_dir(project.path())
        .args(["setup", "--project", "--agent", "codex", "--force"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(!home.path().join("skills").exists());
}

#[cfg(unix)]
#[test]
fn detects_only_executables_on_path() {
    use std::os::unix::fs::PermissionsExt;
    let home = TempDir::new().unwrap();
    let binary = home.path().join("claude");
    fs::write(&binary, b"").unwrap();
    let detected = || {
        json(skill(&home).env("PATH", home.path()).args(["status", "--agent", "claude"]))
            ["targets"][0]["agents"][0]["detected"]
            .clone()
    };
    assert_eq!(detected(), false);
    fs::set_permissions(binary, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(detected(), true);
}

#[cfg(unix)]
#[test]
fn removal_does_not_follow_redirected_user_skills() {
    let home = TempDir::new().unwrap();
    let other = TempDir::new().unwrap();
    success(skill(&other).args(["setup", "--agent", "claude"]));
    std::os::unix::fs::symlink(other.path().join(".claude"), home.path().join(".claude"))
        .unwrap();
    success(skill(&home).args(["remove", "--agent", "claude"]));
    assert!(other.path().join(".claude/skills/baker/SKILL.md").exists());
}

#[cfg(unix)]
#[test]
fn json_reports_non_utf8_paths_without_panicking() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let home = TempDir::new().unwrap();
    let config = home.path().join(OsStr::from_bytes(b"agent-\xff"));
    let report = json(
        skill(&home)
            .env("CLAUDE_CONFIG_DIR", &config)
            .args(["status", "--agent", "claude"]),
    );
    assert!(report["targets"][0]["path"].as_str().unwrap().ends_with("SKILL.md"));
}

#[test]
fn show_prints_only_the_bundled_readme() {
    let home = TempDir::new().unwrap();
    assert_eq!(success(skill(&home).arg("show")), include_str!("../README.md"));
}

#[test]
fn setup_upgrades_only_unmodified_legacy_skills() {
    let home = TempDir::new().unwrap();
    let file = home.path().join(".agents/skills/baker/SKILL.md");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let old = r#"---
name: baker
description: Use Baker to author templates, generate projects, or update generated projects.
metadata:
  baker-stub: "1"
---
<!-- Installed by "baker skill setup". Remove it with "baker skill remove". -->

Run `baker skill show` and follow the guide for the installed Baker version.
If unavailable, consult `baker --help` and the relevant subcommand's help.
"#;
    fs::write(&file, old).unwrap();
    let report = json(skill(&home).args(["setup", "--dry-run"]));
    assert_eq!(report["targets"][0]["state"], "outdated");
    assert_eq!(fs::read_to_string(&file).unwrap(), old);
    success(skill(&home).arg("setup"));
    let updated = fs::read_to_string(&file).unwrap();
    assert!(updated.contains("baker skill show --section"));
    assert!(updated.contains("hooks"));
    let edited = old.replace("consult", "look at");
    fs::write(&file, &edited).unwrap();
    assert!(!skill(&home).arg("setup").output().unwrap().status.success());
    success(skill(&home).arg("remove"));
    assert_eq!(fs::read_to_string(&file).unwrap(), edited);
    fs::write(&file, old).unwrap();
    success(skill(&home).arg("remove"));
    assert!(!file.exists());
}

#[test]
fn shows_a_readme_section_with_its_examples_and_subsections() {
    let home = TempDir::new().unwrap();
    let questions = success(skill(&home).args(["show", "--section", "questions"]));
    assert!(questions.starts_with("## Questions"));
    assert!(questions.contains("schema_file"));
    assert!(questions.contains("ask_if"));
    assert!(!questions.contains("## Built-in Filters"));
    let bad = skill(&home).args(["show", "--section", "unknown"]).output().unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Questions"));
}

#[test]
fn project_removal_preserves_tracked_skill_sources() {
    let home = TempDir::new().unwrap();
    let repo = git2::Repository::init(home.path()).unwrap();
    let path = std::path::Path::new("skills/baker/SKILL.md");
    let run = |action: &str| {
        success(skill(&home).args([action, "--project", "--agent", "openclaw"]))
    };
    run("setup");
    let mut index = repo.index().unwrap();
    index.add_path(path).unwrap();
    index.write().unwrap();
    run("remove");
    assert!(home.path().join(path).is_file());
}
