use std::process::Command;

/// Un comando da eseguire: programma + argomenti (mai una stringa shell).
#[derive(Debug, PartialEq, Eq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
}

fn cmd(program: &str, args: &[&str]) -> Cmd {
    Cmd {
        program: program.into(),
        args: args.iter().map(|s| s.to_string()).collect(),
    }
}

/// Comandi candidati (in ordine di preferenza) per aprire un terminale con `ssh <alias>`.
pub fn candidates(alias: &str) -> Vec<Cmd> {
    #[cfg(windows)]
    {
        vec![
            cmd("wt.exe", &["ssh", alias]),
            cmd("cmd.exe", &["/c", "start", "", "cmd.exe", "/k", "ssh", alias]),
        ]
    }
    #[cfg(target_os = "macos")]
    {
        // L'alias è già validato dal chiamante; escape comunque per AppleScript.
        let a = alias.replace('\\', "\\\\").replace('"', "\\\"");
        vec![cmd(
            "osascript",
            &[
                "-e",
                &format!("tell application \"Terminal\" to do script \"ssh {a}\""),
                "-e",
                "tell application \"Terminal\" to activate",
            ],
        )]
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        vec![
            cmd("x-terminal-emulator", &["-e", "ssh", alias]),
            cmd("gnome-terminal", &["--", "ssh", alias]),
            cmd("konsole", &["-e", "ssh", alias]),
            cmd("xterm", &["-e", "ssh", alias]),
        ]
    }
}

/// Apre un terminale con `ssh <alias>`, provando i candidati finché uno parte.
pub fn open_ssh(alias: &str) -> Result<(), String> {
    let mut last = String::from("nessun terminale disponibile");
    for c in candidates(alias) {
        match Command::new(&c.program).args(&c.args).spawn() {
            Ok(_) => return Ok(()),
            Err(e) => last = format!("{}: {e}", c.program),
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alias_is_passed_as_single_argument() {
        let alias = "my host; rm -rf /";
        for c in candidates(alias) {
            // Nessun candidato deve spezzare o concatenare l'alias in una stringa shell
            // insieme ad altri argomenti, tranne il caso AppleScript (escapato).
            if c.program != "osascript" {
                assert!(c.args.iter().any(|a| a == alias), "{c:?}");
            }
        }
    }

    #[test]
    fn has_at_least_one_candidate() {
        assert!(!candidates("x").is_empty());
    }
}
