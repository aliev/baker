---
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
