mod config;
mod terminal;
mod web;

use std::io::IsTerminal;
use std::process::{Command, ExitCode};

use clap::Parser;
use comfy_table::{ContentLineStyle, LineStyle, TableStyle};
use comfy_table::{Attribute, Cell, Color, ContentArrangement, Table};
use config::{Config, Host};

#[derive(Parser)]
#[command(name = "sshl", version, about = "Riepilogo host di ~/.ssh/config e connessione rapida")]
struct Args {
    /// Alias dell'host a cui collegarsi direttamente
    alias: Option<String>,
    /// Mostra solo la tabella, senza selettore
    #[arg(short, long)]
    list: bool,
    /// Stampa il file config invariato
    #[arg(long)]
    raw: bool,
    /// Percorso alternativo del file config
    #[arg(short, long)]
    config: Option<std::path::PathBuf>,
    /// Apre l'interfaccia web (finestra grafica) invece della CLI
    #[arg(short, long, conflicts_with_all = ["list", "raw", "alias"])]
    web: bool,
}

fn short_path(p: &str) -> String {
    let norm = p.replace('\\', "/");
    if let Some(home) = dirs::home_dir() {
        let h = home.to_string_lossy().replace('\\', "/");
        if let Some(rest) = norm.strip_prefix(&h) {
            return format!("~{rest}");
        }
    }
    norm
}

fn dash(o: &Option<String>) -> String {
    o.clone().unwrap_or_else(|| "–".into())
}

fn print_table(cfg: &Config, path: &std::path::Path) {
    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let mut t = Table::new();
    t.load_style(style())
        .set_content_arrangement(ContentArrangement::Dynamic);
    if !color {
        t.force_no_tty();
    }
    let head = |s: &str| {
        let c = Cell::new(s).add_attribute(Attribute::Bold);
        if color { c.fg(Color::DarkGrey) } else { c }
    };
    t.set_header(vec![
        head("#"), head("HOST"), head("INDIRIZZO"), head("UTENTE"),
        head("PORTA"), head("CHIAVE"),
    ]);

    for (i, h) in cfg.hosts.iter().enumerate() {
        let key = h.identity.iter().map(|k| short_path(k)).collect::<Vec<_>>().join("
");
        let name = Cell::new(&h.alias).add_attribute(Attribute::Bold);
        let name = if color { name.fg(Color::Cyan) } else { name };
        t.add_row(vec![
            Cell::new(i + 1),
            name,
            Cell::new(dash(&h.hostname)),
            Cell::new(dash(&h.user)),
            Cell::new(h.port.clone().unwrap_or_else(|| "22".into())),
            Cell::new(if key.is_empty() { "–".into() } else { key }),
        ]);
    }

    println!();
    let loc = short_path(&path.to_string_lossy());
    if color {
        println!("  \x1b[1mSSH hosts\x1b[0m \x1b[90m· {} host · {loc}\x1b[0m", cfg.hosts.len());
    } else {
        println!("  SSH hosts - {} host - {loc}", cfg.hosts.len());
    }
    println!("{t}");
}

fn connect(alias: &str) -> ExitCode {
    match Command::new("ssh").arg(alias).status() {
        Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
        Err(e) => {
            eprintln!("impossibile eseguire ssh: {e}");
            ExitCode::FAILURE
        }
    }
}

fn pick(hosts: &[Host]) -> Option<String> {
    let labels: Vec<String> = hosts
        .iter()
        .map(|h| {
            format!(
                "{:<16} {}@{}",
                h.alias,
                h.user.as_deref().unwrap_or("?"),
                h.hostname.as_deref().unwrap_or(&h.alias)
            )
        })
        .collect();
    let sel = inquire::Select::new("Connetti a (digita per filtrare, Esc per uscire):", labels.clone())
        .with_page_size(12)
        .prompt()
        .ok()?;
    let idx = labels.iter().position(|l| *l == sel)?;
    Some(hosts[idx].alias.clone())
}

fn main() -> ExitCode {
    let args = Args::parse();
    let Some(path) = args.config.or_else(config::default_path) else {
        eprintln!("home directory non trovata");
        return ExitCode::FAILURE;
    };

    if args.raw {
        return match std::fs::read_to_string(&path) {
            Ok(s) => {
                print!("{s}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                ExitCode::FAILURE
            }
        };
    }
    if let Some(a) = &args.alias {
        return connect(a);
    }

    let cfg = match config::load(&path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    };
    if args.web {
        // Su Windows la console serve solo alla CLI: rilasciarla evita una finestra nera dietro la GUI.
        #[cfg(windows)]
        unsafe {
            windows_sys::Win32::System::Console::FreeConsole();
        }
        web::run(cfg, &path);
    }
    if std::env::args().len() == 1 {
        banner(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    }
    print_table(&cfg, &path);

    if args.list || !std::io::stdin().is_terminal() || cfg.hosts.is_empty() {
        return ExitCode::SUCCESS;
    }
    match pick(&cfg.hosts) {
        Some(alias) => connect(&alias),
        None => ExitCode::SUCCESS,
    }
}

fn style() -> TableStyle {
    TableStyle::new()
        .top_border(LineStyle::new('╭', '─', '┬', '╮'))
        .header_lines(ContentLineStyle::new('│', '│', '│'))
        .header_separator(LineStyle::new('├', '─', '┼', '┤'))
        .content_lines(ContentLineStyle::new('│', '│', '│'))
        .bottom_border(LineStyle::new('╰', '─', '┴', '╯'))
}

fn banner(color: bool) {
    const ART: [&str; 6] = [
        "███████╗███████╗██╗  ██╗██╗     ",
        "██╔════╝██╔════╝██║  ██║██║     ",
        "███████╗███████╗███████║██║     ",
        "╚════██║╚════██║██╔══██║██║     ",
        "███████║███████║██║  ██║███████╗",
        "╚══════╝╚══════╝╚═╝  ╚═╝╚══════╝",
    ];
    // gradiente neon: magenta -> ciano
    let (from, to) = ((255.0f32, 0.0f32, 200.0f32), (0.0f32, 240.0f32, 255.0f32));
    println!();
    for (i, line) in ART.iter().enumerate() {
        if color {
            let t = i as f32 / (ART.len() - 1) as f32;
            let c = |a: f32, b: f32| (a + (b - a) * t) as u8;
            println!("  \x1b[1;38;2;{};{};{}m{line}\x1b[0m", c(from.0, to.0), c(from.1, to.1), c(from.2, to.2));
        } else {
            println!("  {line}");
        }
    }
    if color {
        println!("  \x1b[38;2;180;60;255m▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀\x1b[0m");
        println!("  \x1b[38;2;0;240;255m:: SECURE SHELL LAUNCHER ::\x1b[0m");
    } else {
        println!("  :: SECURE SHELL LAUNCHER ::");
    }
}
