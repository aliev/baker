use crate::error::Result;
use anyhow::{anyhow, Context};
use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const STUB: &str = r#"---
name: baker
description: Use Baker to author templates, generate projects, or update generated projects.
metadata:
  baker-stub: "2"
---
<!-- Installed by "baker skill setup". Remove it with "baker skill remove". -->

Run `baker skill show` for the installed version's README. For a specific topic,
request a section by title, e.g. `baker skill show --section "Questions"`.
If unavailable, consult `baker --help` and the relevant subcommand's help.

- Ask only for decisions that affect the output. Derive defaults from earlier
  answers and skip follow-up questions for disabled features.
- Keep optional files, dependencies and instructions consistent. Check generated
  paths for collisions and keep them inside the destination.
- Review hooks before execution. Keep secrets out of saved answers and logs.
- Test defaults and optional branches in fresh directories. Run the generated
  project's checks and report what you verified.
- Preserve saved answer keys and local edits during updates. Preview changes
  and review the diff for unresolved conflicts.
"#;

// Recognize the exact v1 stub without treating user edits as managed files.
const STUB_V1_SHA256: &str =
    "ab93eecbe27382b3cd0940fe16505458770391498ef75c0953713f53888a5b1d";

#[derive(Debug, Subcommand)]
pub enum SkillCommand {
    /// Print the complete README for this version of Baker.
    Show {
        /// Print a single README section by title, e.g. "Questions" or "Hooks".
        #[arg(long)]
        section: Option<String>,
    },
    /// Install the skill for detected or selected agents.
    Setup {
        #[command(flatten)]
        options: Options,
        /// Replace conflicting skill files.
        #[arg(long)]
        force: bool,
        /// Preview changes without writing files.
        #[arg(long)]
        dry_run: bool,
    },
    /// Report agent detection and installed skill files.
    Status(Options),
    /// Remove only skills installed by Baker.
    Remove {
        #[command(flatten)]
        options: Options,
        /// Preview changes without deleting files.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Args)]
pub struct Options {
    /// Select an agent, repeat to select several.
    #[arg(long, value_enum)]
    agent: Vec<Agent>,
    /// Use the current project instead of the user directory.
    #[arg(long)]
    project: bool,
    /// Print a machine-readable report.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Agent {
    id: &'static str,
    binary: Option<&'static str>,
    config: &'static str,
    user: &'static str,
    project: &'static str,
}

const PROJECT_ONLY: &str = "<project-only>";

const fn agent(
    id: &'static str,
    binary: Option<&'static str>,
    config: &'static str,
    user: &'static str,
    project: &'static str,
) -> Agent {
    Agent { id, binary, config, user, project }
}

#[rustfmt::skip]
const AGENTS: &[Agent] = &[
    // Name, executable, detection directory, user root, project root.
    agent("claude", Some("claude"), ".claude", ".claude", ".claude"),
    agent("codex", Some("codex"), ".codex", ".agents", ".agents"),
    agent("opencode", Some("opencode"), ".config/opencode", ".agents", ".agents"),
    agent("pi", Some("pi"), ".pi/agent", ".agents", ".agents"),
    agent("gemini", Some("gemini"), ".gemini", ".agents", ".agents"),
    agent("cursor", Some("cursor-agent"), ".cursor", ".cursor", ".cursor"),
    agent("copilot", Some("copilot"), ".copilot", ".copilot", ".github"),
    agent("windsurf", Some("windsurf"), ".codeium/windsurf", ".codeium/windsurf", ".windsurf"),
    agent("cline", Some("cline"), ".cline", ".cline", ".cline"),
    agent("roo", None, ".roo", ".roo", ".roo"),
    agent("kiro", Some("kiro-cli"), ".kiro", ".kiro", ".kiro"),
    agent("aider-desk", None, ".aider-desk", ".aider-desk", ".aider-desk"),
    agent("amp", Some("amp"), ".config/amp", ".config/agents", ".agents"),
    agent("replit", None, ".replit", ".config/agents", ".agents"),
    agent("universal", None, ".config/agents", ".config/agents", ".agents"),
    agent("antigravity", None, ".gemini/antigravity", ".gemini/config", ".agents"),
    agent("antigravity-cli", None, ".gemini/antigravity-cli", ".gemini/config", ".agents"),
    agent("astrbot", None, ".astrbot/data", ".astrbot/data", "data"),
    agent("autohand-code", None, ".autohand", ".autohand", ".autohand"),
    agent("augment", None, ".augment", ".augment", ".augment"),
    agent("bob", None, ".bob", ".bob", ".bob"),
    agent("openclaw", Some("openclaw"), ".openclaw", ".openclaw", ""),
    agent("dexto", Some("dexto"), ".dexto", ".agents", ".agents"),
    agent("fx", None, ".fx", ".agents", ".agents"),
    agent("kimi-code-cli", Some("kimi"), ".kimi", ".agents", ".agents"),
    agent("loaf", None, ".loaf", ".agents", ".agents"),
    agent("sarvam-code", None, ".sarvam", ".agents", ".agents"),
    agent("warp", None, ".warp", ".agents", ".agents"),
    agent("zed", Some("zed"), ".config/zed", ".agents", ".agents"),
    agent("zencoder", None, ".zencoder", ".agents", ".agents"),
    agent("codearts-agent", None, ".codeartsdoer", ".codeartsdoer", ".codeartsdoer"),
    agent("codebuddy", None, ".codebuddy", ".codebuddy", ".codebuddy"),
    agent("codemaker", None, ".codemaker", ".codemaker", ".codemaker"),
    agent("codestudio", None, ".codestudio", ".codestudio", ".codestudio"),
    agent("command-code", None, ".commandcode", ".commandcode", ".commandcode"),
    agent("continue", None, ".continue", ".continue", ".continue"),
    agent("cortex", None, ".snowflake/cortex", ".snowflake/cortex", ".cortex"),
    agent("crush", Some("crush"), ".config/crush", ".config/crush", ".crush"),
    agent("deepagents", Some("deepagents"), ".deepagents/agent", ".deepagents/agent", ".agents"),
    agent("devin", Some("devin"), ".config/devin", ".config/devin", ".devin"),
    agent("droid", Some("droid"), ".factory", ".factory", ".agents"),
    agent("eve", None, ".eve", PROJECT_ONLY, "agent"),
    agent("firebender", None, ".firebender", ".firebender", ".agents"),
    agent("forgecode", None, ".forge", ".forge", ".forge"),
    agent("goose", Some("goose"), ".config/goose", ".config/goose", ".agents"),
    agent("grok", Some("grok"), ".grok", ".grok", ".grok"),
    agent("hermes-agent", Some("hermes"), ".hermes", ".hermes", ".hermes"),
    agent("inference-sh", None, ".inferencesh", ".inferencesh", ".inferencesh"),
    agent("jazz", None, ".jazz", ".jazz", ".jazz"),
    agent("junie", Some("junie"), ".junie", ".junie", ".junie"),
    agent("iflow-cli", Some("iflow"), ".iflow", ".iflow", ".iflow"),
    agent("kilo", None, ".kilo", ".kilo", ".agents"),
    agent("kimchi", None, ".config/kimchi/harness", ".config/kimchi/harness", ".kimchi"),
    agent("kode", Some("kode"), ".kode", ".kode", ".kode"),
    agent("lingma", None, ".lingma", ".lingma", ".lingma"),
    agent("mcpjam", None, ".mcpjam", ".mcpjam", ".mcpjam"),
    agent("minimax-code", None, ".minimax", ".minimax", ".minimax"),
    agent("mistral-vibe", Some("vibe"), ".vibe", ".vibe", ".vibe"),
    agent("moxby", None, ".moxby", ".moxby", ".moxby"),
    agent("mux", None, ".mux", ".mux", ".mux"),
    agent("openhands", Some("openhands"), ".openhands", ".openhands", ".openhands"),
    agent("ona", None, ".ona", ".ona", ".ona"),
    agent("posit-assistant", None, ".posit/assistant", ".posit/assistant", ".posit/assistant"),
    agent("qoder", Some("qoder"), ".qoder", ".qoder", ".qoder"),
    agent("qoder-cn", None, ".qoder-cn", ".qoder-cn", ".qoder"),
    agent("qwen-code", Some("qwen"), ".qwen", ".qwen", ".qwen"),
    agent("reasonix", None, ".reasonix", ".reasonix", ".reasonix"),
    agent("rovodev", None, ".rovodev", ".rovodev", ".rovodev"),
    agent("tabnine-cli", None, ".tabnine/agent", ".tabnine/agent", ".tabnine/agent"),
    agent("terramind", None, ".terramind", ".terramind", ".terramind"),
    agent("tinycloud", None, ".tinycloud", ".tinycloud", ".tinycloud"),
    agent("trae", None, ".trae", ".trae", ".trae"),
    agent("trae-cn", None, ".trae-cn", ".trae-cn", ".trae"),
    agent("zcode", None, ".zcode", ".zcode", ".zcode"),
    agent("zenflow", None, ".zencoder", ".zencoder", ".zencoder"),
    agent("neovate", None, ".neovate", ".neovate", ".neovate"),
    agent("pochi", None, ".pochi", ".pochi", ".pochi"),
    agent("promptscript", None, ".promptscript", PROJECT_ONLY, ".agents"),
    agent("adal", None, ".adal", ".adal", ".adal"),
];

impl ValueEnum for Agent {
    fn value_variants<'a>() -> &'a [Self] {
        AGENTS
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        let value = clap::builder::PossibleValue::new(self.id);
        Some(match self.id {
            "claude" => value.alias("claude-code"),
            "gemini" => value.alias("gemini-cli"),
            "kiro" => value.alias("kiro-cli"),
            "copilot" => value.alias("github-copilot"),
            _ => value,
        })
    }
}

fn configured(key: &str, fallback: PathBuf) -> PathBuf {
    env::var_os(key).filter(|s| !s.is_empty()).map(PathBuf::from).unwrap_or(fallback)
}

impl Agent {
    fn config_path(self, home: &Path) -> PathBuf {
        let default = home.join(self.config);
        match self.id {
            "claude" => configured("CLAUDE_CONFIG_DIR", default),
            "codex" => configured("CODEX_HOME", default),
            "opencode" => configured(
                "OPENCODE_CONFIG_DIR",
                configured("XDG_CONFIG_HOME", home.join(".config")).join("opencode"),
            ),
            "pi" => configured("PI_CODING_AGENT_DIR", default),
            _ => default,
        }
    }

    fn detected(self, config: &Path) -> bool {
        if !self.config.is_empty() && config.is_dir() {
            return true;
        }
        let Some(name) = self.binary else {
            return false;
        };
        env::var_os("PATH").is_some_and(|paths| {
            env::split_paths(&paths).any(|dir| {
                let file = dir.join(name).with_extension(env::consts::EXE_EXTENSION);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    file.metadata().is_ok_and(|meta| {
                        meta.is_file() && meta.permissions().mode() & 0o111 != 0
                    })
                }
                #[cfg(not(unix))]
                file.is_file()
            })
        })
    }
}

#[derive(Serialize)]
struct Detection {
    id: &'static str,
    detected: bool,
}

fn targets(
    options: &Options,
    setup: bool,
    home: &Path,
    project: Option<&Path>,
) -> Result<BTreeMap<PathBuf, Vec<Detection>>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for &agent in AGENTS {
        let id = agent.id;
        let explicit = !options.agent.is_empty();
        if explicit && !options.agent.contains(&agent) {
            continue;
        }
        if project.is_none() && agent.user == PROJECT_ONLY {
            if explicit {
                return Err(anyhow!("{id} requires --project").into());
            }
            continue;
        }
        let config = agent.config_path(home);
        let detected = agent.detected(&config);
        if setup && !explicit && !detected {
            continue;
        }
        let root = match &project {
            Some(dir) => dir.join(agent.project),
            None if agent.user == agent.config => config,
            None => home.join(agent.user),
        };
        groups.entry(root).or_default().push(Detection { id, detected });
    }
    if groups.is_empty() {
        groups.insert(project.unwrap_or(home).join(".agents"), Vec::new());
    }
    Ok(groups)
}

#[derive(Serialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum State {
    Missing,
    Current,
    Outdated,
    Conflict,
    Unsafe,
}

fn inspect(path: &Path, base: &Path) -> io::Result<State> {
    // Refuse redirected paths even when setup is forced.
    let mut prefix = base.to_owned();
    for component in path.strip_prefix(base).expect("path belongs to target root") {
        prefix.push(component);
        let part = prefix.as_path();
        match fs::symlink_metadata(part) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(State::Missing),
            Err(e) => return Err(e),
            Ok(meta) if part == path && meta.is_file() => {
                if meta.len() > STUB.len() as u64 {
                    return Ok(State::Conflict);
                }
                let contents = fs::read(path)?;
                return Ok(if contents == STUB.as_bytes() {
                    State::Current
                } else if hex::encode(Sha256::digest(&contents)) == STUB_V1_SHA256 {
                    State::Outdated
                } else {
                    State::Conflict
                });
            }
            Ok(meta) if meta.is_dir() && part != path => (),
            _ => return Ok(State::Unsafe),
        }
    }
    Ok(State::Unsafe)
}

#[derive(Serialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum Action {
    Install,
    Replace,
    Remove,
    Blocked,
    Skip,
}

#[derive(Serialize)]
struct Target {
    agents: Vec<Detection>,
    #[serde(serialize_with = "display_path")]
    path: PathBuf,
    state: State,
    action: Action,
}

fn display_path<S: serde::Serializer>(
    path: &Path,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_str(&path.display())
}

fn install(path: &Path, replace: bool) -> anyhow::Result<()> {
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(STUB.as_bytes())?;
    if replace {
        file.persist(path)?;
    } else {
        file.persist_noclobber(path)?;
    }
    Ok(())
}

fn show_readme(section: Option<&str>) -> Result<()> {
    const README: &str = include_str!("../../README.md");
    let mut output = io::stdout().lock();
    let Some(title) = section else {
        output.write_all(README.as_bytes())?;
        return Ok(());
    };

    // Keep headings and examples in sync with the README shipped in this build.
    let mut titles = Vec::new();
    for body in README.split("\n## ").skip(1) {
        let heading = body.lines().next().unwrap_or_default();
        if heading.eq_ignore_ascii_case(title.trim()) {
            writeln!(output, "## {}", body.trim_end())?;
            return Ok(());
        }
        titles.push(heading);
    }
    Err(anyhow!(
        "Unknown README section '{title}'. Available sections: {}",
        titles.join(", ")
    )
    .into())
}

pub fn run_skill(command: SkillCommand) -> Result<()> {
    let setup = matches!(command, SkillCommand::Setup { .. });
    let remove = matches!(command, SkillCommand::Remove { .. });
    let (options, force, dry_run) = match command {
        SkillCommand::Show { section } => return show_readme(section.as_deref()),
        SkillCommand::Setup { options, force, dry_run } => (options, force, dry_run),
        SkillCommand::Remove { options, dry_run } => (options, false, dry_run),
        SkillCommand::Status(options) => (options, false, false),
    };
    let mut reports = Vec::new();
    let mut blocked = false;
    let home = env::home_dir().ok_or_else(|| anyhow!("Cannot locate home directory"))?;
    let project = options.project.then(env::current_dir).transpose()?;
    for (root, agents) in targets(&options, setup, &home, project.as_deref())? {
        // Explicit config overrides may live outside the home directory.
        let base = project.as_deref().unwrap_or_else(|| {
            if root.starts_with(&home) {
                &home
            } else {
                root.parent().unwrap_or(&root)
            }
        });
        let path = root.join("skills/baker/SKILL.md");
        let state = inspect(&path, base)
            .with_context(|| format!("Cannot inspect {}", path.display()))?;
        let action = match state {
            State::Missing if setup => Action::Install,
            State::Conflict if setup && force => Action::Replace,
            State::Outdated if setup => Action::Replace,
            State::Current | State::Outdated if remove => Action::Remove,
            State::Conflict | State::Unsafe if setup => {
                blocked = true;
                Action::Blocked
            }
            _ => Action::Skip,
        };
        reports.push(Target { agents, path, state, action });
    }
    if !dry_run && !blocked {
        for target in &reports {
            let path = &target.path;
            match target.action {
                Action::Install | Action::Replace => {
                    install(path, target.action == Action::Replace)
                        .with_context(|| format!("Cannot install {}", path.display()))?
                }
                Action::Remove => fs::remove_file(path)
                    .with_context(|| format!("Cannot remove {}", path.display()))?,
                _ => (),
            }
        }
    }
    if options.json {
        let scope = if options.project { "project" } else { "user" };
        println!(
            "{}",
            serde_json::json!({"scope":scope,"dry_run":dry_run,"targets":reports})
        );
    } else {
        for report in reports {
            for agent in report.agents {
                println!("{} detected={}", agent.id, agent.detected);
            }
            println!(
                "{}{} {} (state={})",
                if dry_run || blocked { "preview " } else { "" },
                format!("{:?}", report.action).to_lowercase(),
                report.path.display(),
                format!("{:?}", report.state).to_lowercase()
            );
        }
    }
    if blocked {
        return Err(anyhow!(
            "Setup blocked. Use --force for conflicting files or resolve unsafe paths."
        )
        .into());
    }
    Ok(())
}
