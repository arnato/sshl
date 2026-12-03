use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Host {
    pub alias: String,
    pub group: Option<String>,
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub port: Option<String>,
    pub identity: Vec<String>,
    pub proxy_jump: Option<String>,
    pub extra: Vec<(String, String)>,
}

#[derive(Debug, Default)]
pub struct Config {
    pub hosts: Vec<Host>,
}

fn split_kv(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    let idx = line.find(|c: char| c.is_whitespace() || c == '=')?;
    let key = line[..idx].to_string();
    let val = line[idx..]
        .trim_start_matches(|c: char| c.is_whitespace() || c == '=')
        .trim()
        .trim_matches('"')
        .to_string();
    if val.is_empty() {
        None
    } else {
        Some((key, val))
    }
}

fn is_pattern(s: &str) -> bool {
    s.contains(['*', '?', '!'])
}

pub fn load(path: &Path) -> std::io::Result<Config> {
    let mut cfg = Config::default();
    let mut seen = HashSet::new();
    let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
    parse_file(path, &base, &mut cfg, &mut seen)?;
    Ok(cfg)
}

fn parse_file(
    path: &Path,
    base: &Path,
    cfg: &mut Config,
    seen: &mut HashSet<PathBuf>,
) -> std::io::Result<()> {
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !seen.insert(canon) {
        return Ok(());
    }
    let text = fs::read_to_string(path)?;
    let text = text.trim_start_matches('\u{feff}');
    parse_str(text, base, cfg, seen);
    Ok(())
}

pub fn parse_str(text: &str, base: &Path, cfg: &mut Config, seen: &mut HashSet<PathBuf>) {
    // indici degli host del blocco corrente (un blocco può avere più alias)
    let mut current: Vec<usize> = Vec::new();
    let mut skipping = false; // blocco con soli pattern (es. Host *)
    let mut group: Option<String> = None;
    let mut blank_before = true;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            blank_before = true;
            continue;
        }
        if let Some(c) = line.strip_prefix('#') {
            let c = c.trim();
            // un commento isolato (preceduto da riga vuota) apre un gruppo
            if blank_before && !c.is_empty() && !c.starts_with(|ch: char| ch.is_whitespace()) {
                group = Some(c.trim_start_matches('#').trim().to_string());
            }
            continue;
        }
        blank_before = false;

        let Some((key, val)) = split_kv(line) else { continue };
        let lk = key.to_ascii_lowercase();

        match lk.as_str() {
            "host" => {
                current.clear();
                skipping = true;
                for alias in val.split_whitespace() {
                    if is_pattern(alias) {
                        continue;
                    }
                    skipping = false;
                    cfg.hosts.push(Host {
                        alias: alias.to_string(),
                        group: group.clone(),
                        ..Default::default()
                    });
                    current.push(cfg.hosts.len() - 1);
                }
            }
            "match" => {
                current.clear();
                skipping = true;
            }
            "include" => {
                for pat in val.split_whitespace() {
                    let p = expand(pat, base);
                    if let Ok(paths) = glob::glob(&p.to_string_lossy()) {
                        for f in paths.flatten() {
                            let _ = parse_file(&f, base, cfg, seen);
                        }
                    }
                }
            }
            _ if skipping => {}
            _ => {
                for &i in &current {
                    let h = &mut cfg.hosts[i];
                    match lk.as_str() {
                        "hostname" => h.hostname = Some(val.clone()),
                        "user" => h.user = Some(val.clone()),
                        "port" => h.port = Some(val.clone()),
                        "identityfile" => h.identity.push(val.clone()),
                        "proxyjump" => h.proxy_jump = Some(val.clone()),
                        _ => h.extra.push((key.clone(), val.clone())),
                    }
                }
            }
        }
    }
}

fn expand(pat: &str, base: &Path) -> PathBuf {
    if let Some(rest) = pat.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    let p = Path::new(pat);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        base.join(p)
    }
}

pub fn default_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".ssh").join("config"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Config {
        let mut c = Config::default();
        parse_str(s, Path::new("."), &mut c, &mut HashSet::new());
        c
    }

    #[test]
    fn basic_with_tabs_and_group() {
        let c = parse(
            "# RAPPORTINI\nHost reports\n        HostName 10.0.1.6\n\tUser serin\n\t\tIdentityFile C:\\k\n\nHost marte\n  HostName=1.2.3.4\n  Port 2020\n  ForwardAgent yes\n",
        );
        assert_eq!(c.hosts.len(), 2);
        assert_eq!(c.hosts[0].group.as_deref(), Some("RAPPORTINI"));
        assert_eq!(c.hosts[0].user.as_deref(), Some("serin"));
        assert_eq!(c.hosts[1].port.as_deref(), Some("2020"));
        assert_eq!(c.hosts[1].extra[0].0, "ForwardAgent");
    }

    #[test]
    fn wildcards_skipped_multi_alias() {
        let c = parse("Host a b *\n  User x\nHost *\n  User y\n");
        assert_eq!(c.hosts.len(), 2);
        assert_eq!(c.hosts[1].user.as_deref(), Some("x"));
    }
}
