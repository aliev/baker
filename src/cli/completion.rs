use super::Args;
use crate::error::Result;
use clap::{CommandFactory, ValueEnum};
use clap_complete::{generate, shells};
use clap_complete_nushell::Nushell;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    #[value(alias = "nu")]
    Nushell,
    Elvish,
}

pub fn run_completion(shell: Shell) -> Result<()> {
    let mut command = Args::command();
    let mut script = Vec::new();
    match shell {
        Shell::Bash => generate(shells::Bash, &mut command, "baker", &mut script),
        Shell::Zsh => generate(shells::Zsh, &mut command, "baker", &mut script),
        Shell::Fish => generate(shells::Fish, &mut command, "baker", &mut script),
        Shell::PowerShell => {
            generate(shells::PowerShell, &mut command, "baker", &mut script)
        }
        Shell::Nushell => generate(Nushell, &mut command, "baker", &mut script),
        Shell::Elvish => generate(shells::Elvish, &mut command, "baker", &mut script),
    }
    io::stdout().lock().write_all(&script)?;
    Ok(())
}
