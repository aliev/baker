# Agent directories

Run `baker skill status` for resolved paths or add `--project` for the current directory.
Append `skills/baker/SKILL.md` to each root below. User roots are relative to the
home directory. Project roots are relative to the working directory.

Baker checks configuration directories and known CLI names on PATH. Use
`baker skill setup --agent NAME` when automatic detection misses an agent.
Claude Code respects `CLAUDE_CONFIG_DIR` for detection and installation.
`CODEX_HOME`, `OPENCODE_CONFIG_DIR`, `XDG_CONFIG_HOME` (for OpenCode) and
`PI_CODING_AGENT_DIR` affect detection. These agents use the shared skill file
as in Rex. Repeat the same overrides when checking or removing an installation.

The directory list follows [agent skill conventions](https://github.com/vercel-labs/skills/blob/main/docs/agents.md)
with shared paths for Rex-compatible agents. The aliases `claude-code`,
`github-copilot`, `gemini-cli` and `kiro-cli` are also accepted.

| Agent IDs | User root | Project root |
| --- | --- | --- |
| `adal` | `.adal` | `.adal` |
| `aider-desk` | `.aider-desk` | `.aider-desk` |
| `amp`, `replit`, `universal` | `.config/agents` | `.agents` |
| `antigravity`, `antigravity-cli` | `.gemini/config` | `.agents` |
| `astrbot` | `.astrbot/data` | `data` |
| `augment` | `.augment` | `.augment` |
| `autohand-code` | `.autohand` | `.autohand` |
| `bob` | `.bob` | `.bob` |
| `claude` | `.claude` | `.claude` |
| `cline` | `.cline` | `.cline` |
| `codearts-agent` | `.codeartsdoer` | `.codeartsdoer` |
| `codebuddy` | `.codebuddy` | `.codebuddy` |
| `codemaker` | `.codemaker` | `.codemaker` |
| `codestudio` | `.codestudio` | `.codestudio` |
| `codex`, `opencode`, `pi`, `gemini`, `dexto`, `fx`, `kimi-code-cli`, `loaf`, `sarvam-code`, `warp`, `zed`, `zencoder` | `.agents` | `.agents` |
| `command-code` | `.commandcode` | `.commandcode` |
| `continue` | `.continue` | `.continue` |
| `copilot` | `.copilot` | `.github` |
| `cortex` | `.snowflake/cortex` | `.cortex` |
| `crush` | `.config/crush` | `.crush` |
| `cursor` | `.cursor` | `.cursor` |
| `deepagents` | `.deepagents/agent` | `.agents` |
| `devin` | `.config/devin` | `.devin` |
| `droid` | `.factory` | `.agents` |
| `eve` | — | `agent` |
| `firebender` | `.firebender` | `.agents` |
| `forgecode` | `.forge` | `.forge` |
| `goose` | `.config/goose` | `.agents` |
| `grok` | `.grok` | `.grok` |
| `hermes-agent` | `.hermes` | `.hermes` |
| `iflow-cli` | `.iflow` | `.iflow` |
| `inference-sh` | `.inferencesh` | `.inferencesh` |
| `jazz` | `.jazz` | `.jazz` |
| `junie` | `.junie` | `.junie` |
| `kilo` | `.kilo` | `.agents` |
| `kimchi` | `.config/kimchi/harness` | `.kimchi` |
| `kiro` | `.kiro` | `.kiro` |
| `kode` | `.kode` | `.kode` |
| `lingma` | `.lingma` | `.lingma` |
| `mcpjam` | `.mcpjam` | `.mcpjam` |
| `minimax-code` | `.minimax` | `.minimax` |
| `mistral-vibe` | `.vibe` | `.vibe` |
| `moxby` | `.moxby` | `.moxby` |
| `mux` | `.mux` | `.mux` |
| `neovate` | `.neovate` | `.neovate` |
| `ona` | `.ona` | `.ona` |
| `openclaw` | `.openclaw` | `.` |
| `openhands` | `.openhands` | `.openhands` |
| `pochi` | `.pochi` | `.pochi` |
| `posit-assistant` | `.posit/assistant` | `.posit/assistant` |
| `promptscript` | — | `.agents` |
| `qoder` | `.qoder` | `.qoder` |
| `qoder-cn` | `.qoder-cn` | `.qoder` |
| `qwen-code` | `.qwen` | `.qwen` |
| `reasonix` | `.reasonix` | `.reasonix` |
| `roo` | `.roo` | `.roo` |
| `rovodev` | `.rovodev` | `.rovodev` |
| `tabnine-cli` | `.tabnine/agent` | `.tabnine/agent` |
| `terramind` | `.terramind` | `.terramind` |
| `tinycloud` | `.tinycloud` | `.tinycloud` |
| `trae` | `.trae` | `.trae` |
| `trae-cn` | `.trae-cn` | `.trae` |
| `windsurf` | `.codeium/windsurf` | `.windsurf` |
| `zcode` | `.zcode` | `.zcode` |
| `zenflow` | `.zencoder` | `.zencoder` |
