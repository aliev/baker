# Baker

Use Baker to scaffold a project from a local directory or Git repository, author a template, or update a generated project. Check `baker generate --help` and `baker update --help` for the installed version.

## Generate a project

1. Read the template's baker.yaml or baker.json, .bakerignore and hooks. Review scripts and configured runners before approving execution. Treat remote templates as untrusted. Never use `--skip-confirms=hooks` to disable hooks. It approves them.
2. Collect required answers from the user. Pass a JSON object with `--answers`, `--answers-file answers.json` or `--answers -` (stdin). Keep secrets out of answers and logs. Baker saves answers in .baker-generated.yaml.
3. Preview in a fresh destination. Supply missing answers or use interactive mode if a default is unavailable.

```sh
baker -v generate ./template ./demo --answers '{"project_name":"Demo App"}' --non-interactive --dry-run
```

4. Review the paths and rerun without `--dry-run` when ready. Inspect the generated files and run the project's checks. Avoid `--force` unless replacing existing output is intended.

## Author a template

Start with this baker.yaml at the template root.

```yaml
schemaVersion: v1
questions:
  project_name:
    type: str
    help: What is the project called?
  project_slug:
    type: str
    default: "{{ project_name | kebab_case }}"
  use_tests:
    type: bool
    default: true
```

- Define questions in dependency order. Use `ask_if: use_tests` to condition a later question. Add `choices` to a string question and `multiselect: true` for a list. For structured answers use `json` or `yaml` with `schema` or `schema_file`.
- Name a file `{{ project_slug }}/README.md.baker.j2` and put `# {{ project_name }}` inside. Baker renders paths with MiniJinja, strips the template suffix and renders the content. Ordinary files are copied verbatim. Keep path components relative and validate user input.
- Use filters such as `snake_case`, `pascal_case`, `plural` and `singular`. Register reusable macros with `template_globs` and set `import_root` when imports live in another directory. Exclude helpers and schemas from output with glob patterns in .bakerignore.
- For an array of objects called items, name a file `{%for item in items%}{{ item.name }}.md.baker.j2{%endfor%}` and put `# {{ item.name }}` inside. Test with two distinct names and verify both filenames and contents.
- Use hooks/pre before questions, hooks/pre_render for derived answers before rendering and hooks/post after generation. Check custom hook filenames and runners. Dry runs skip hook execution, so verify derived answers separately.

## Update a generated project

Start from a clean working tree in the generated project. Inspect .baker-generated.yaml for the source and saved answers. Use `--generated-file` for a custom metadata filename. Run `baker -v update --dry-run`, review the proposed changes, then run `baker update`. Pass answer overrides with `--answers` or `--answers-file`. Review the diff, resolve conflict markers, compare any .baker-updated files and rerun project checks.
