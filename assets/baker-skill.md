# Working with Baker

Use the README below as the reference for this version of Baker. Consult the relevant examples before writing a template. If the output is truncated, request a section by title, for example `baker skill show --section "Questions"`.

## Design the template around its users

- Start with the smallest useful generated project. Sketch how its files and dependencies should change when users enable optional features.
- Ask only for decisions that affect the result. Derive predictable values from earlier answers and choose defaults that work together. Let users override a derived value when they have a reason to do so.
- Ask follow-up questions only when they apply. If a user disables tests, skip the framework question and omit the test directory, dependencies and test instructions together.
- Check names used in paths for empty values, path separators and collisions after normalization. Keep generated files inside the intended destination.
- When changing an existing template, preserve answer keys used by saved projects and CI. If a change breaks compatibility, explain how to migrate.

## Protect the user's work

- Inspect the template and destination before writing. Preview changes and preserve local edits when updating a project.
- Prefer template logic for derived values. Review hook scripts and their runners before allowing execution. Never bypass confirmation for an untrusted hook.
- Keep secrets out of saved answers, generated examples and logs.

## Verify the result

- Generate the default configuration, the smallest configuration and each optional branch in fresh temporary directories.
- Compare the resulting files and contents with the expected project. Look for leaked template helpers, missing imports and references to disabled features.
- Run the generated project's checks. For updates, review the diff and report unresolved conflicts. Give the user a reproducible example and state which configurations you tested.
