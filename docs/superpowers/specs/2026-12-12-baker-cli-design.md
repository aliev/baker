# Baker agent skills and shell completions

Help agents author and use Baker templates and let users load shell completions from the installed binary.

## Approaches

We chose the Rex workflow. Baker manages its skill files and prints shell scripts on demand. Automatic shell setup would save a manual step but would require managing shell profiles and load paths. Shipping a complete static skill would work offline without Baker but could drift from the installed version.

## CLI behaviour

- `baker skill show` prints the embedded guide covering generation, updates, answers, configuration, MiniJinja paths and contents, loops, imports, filters, ignore rules and hooks. Include examples and precautions for untrusted templates.
- `baker skill setup` installs a small marked SKILL.md that directs agents to the guide. Detect installed agents, respect configuration overrides, deduplicate shared paths and fall back to ~/.agents/skills/baker. Cover Claude Code, Codex, OpenCode and Pi plus other agents with documented SKILL.md discovery paths. Document the supported list and paths.
- `status` reports detection and file state without writing. `remove` checks known locations even for absent agents and deletes only Baker-managed files. Support repeated --agent, --project and --json on all three commands, --dry-run on mutations and --force on setup for conflicting files. Repeat runs are safe. Leave unrelated files and agent hooks alone.
- `baker completion <shell>` writes only the generated script to stdout for Bash, Zsh, Fish, PowerShell, Nushell and Elvish. No complete alias or shell configuration edits.

## Implementation and verification

Extend the existing clap commands and main dispatch with focused src/cli modules. Generate completions from Args::command(). Keep rendering and update behaviour unchanged. Document usage in README. Test parsing, guide output, isolated installation and cleanup, conflicts, overrides, shared paths and each generator. Check available shells, cargo test, formatting and Clippy.
