use std::process::Command;

#[test]
fn generates_baker_completions_for_each_shell() {
    for (shell, marker) in [
        ("bash", "complete -"),
        ("zsh", "#compdef baker"),
        ("fish", "complete -c baker"),
        ("powershell", "Register-ArgumentCompleter"),
        ("nushell", "export extern"),
        ("nu", "export extern"),
        ("elvish", "arg-completer"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_baker"))
            .args(["completion", shell])
            .output()
            .unwrap();
        assert!(output.status.success(), "{shell}: {output:?}");
        assert!(output.stderr.is_empty(), "{shell}: {output:?}");
        let script = String::from_utf8(output.stdout).unwrap();
        for word in [marker, "baker", "generate", "update", "skill", "completion"] {
            assert!(script.contains(word), "{shell} missing {word}");
        }
    }
}

#[test]
fn rejects_unknown_shell_and_complete_alias() {
    for args in [["completion", "unknown"], ["complete", "bash"]] {
        let output =
            Command::new(env!("CARGO_BIN_EXE_baker")).args(args).output().unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}
