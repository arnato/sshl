# sshl

Summarizes the hosts in `~/.ssh/config` as a readable table, with an interactive picker to connect quickly. Written in Rust, cross-platform (Windows, Linux, macOS).

100% vibecoded with Claude.

## Usage

| Command | Effect |
|---|---|
| `sshl` | Banner, host table and interactive picker |
| `sshl -l`, `sshl --list` | Table only (pipe-friendly) |
| `sshl <alias>` | Connects directly to `<alias>` (runs `ssh <alias>`) |
| `sshl --raw` | Prints the config file unchanged |
| `sshl -c <file>`, `--config <file>` | Uses a config file other than `~/.ssh/config` |
| `sshl -h`, `sshl -V` | Help and version |

### Interactive picker

- Up/down arrows to move
- Type to filter hosts
- Enter to connect, Esc to quit

The picker only appears when the input is a terminal. With piped output or with `-l`, only the table is printed.

### Table

Columns: number, host, address (`HostName`), user, port (22 if not specified), key (`IdentityFile`, with the path shortened to `~`).

- Hosts with wildcards (`Host *`, `?`, `!`) and `Match` blocks are ignored.
- `Include` is supported.
- Colors are disabled with the `NO_COLOR` variable or when the output is not a terminal.
- The banner's neon colors use 24-bit color: a terminal that supports it is required (e.g. Windows Terminal).

## Build

Requirements: [Rust](https://rustup.rs) (stable). On Windows, the Visual Studio Build Tools with the C++ workload are also required.

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Build and test:

```
cargo test
cargo build --release
```

The executable is at `target/release/sshl` (`sshl.exe` on Windows).

## Installation

Copy the executable to a folder included in your `PATH`.

Windows (PowerShell):

```powershell
Copy-Item target\release\sshl.exe $env:USERPROFILE\.local\bin\sshl.exe -Force
```

Linux / macOS:

```
install -Dm755 target/release/sshl ~/.local/bin/sshl
```

On Windows the copy fails if an `sshl.exe` is still running (for example a picker left open): close it first.

## Structure

- `src/main.rs`: arguments, banner, table, picker and connection
- `src/config.rs`: `~/.ssh/config` parser (with unit tests)
