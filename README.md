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
| `sshl -w`, `sshl --web` | Opens the web interface (a native window) instead of the CLI |
| `sshl -h`, `sshl -V` | Help and version |

### Web interface

`sshl -w` opens a window (Vue frontend inside the OS webview: WebView2 on Windows, WebKitGTK on Linux, WKWebView on macOS) with the same host table, plus filtering, sorting and an **Open terminal** button that launches `ssh <alias>` in your terminal. `-w` cannot be combined with `-l`, `--raw` or an alias; `-c <file>` works.

On Linux the WebKitGTK runtime library is required (e.g. `libwebkit2gtk-4.1` on Debian/Ubuntu).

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

Requirements: [Rust](https://rustup.rs) (stable) and [Node.js](https://nodejs.org) 20+ (only to build the web frontend). On Windows, the Visual Studio Build Tools with the C++ workload are also required. On Linux, install `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` and `libxdo-dev`.

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Build the frontend first (it is embedded into the executable), then build and test:

```
cd web && npm ci && npm run build && cd ..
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
- `src/web.rs`: native window and the API served to the frontend
- `src/terminal.rs`: opens a terminal with `ssh <alias>` (per OS)
- `web/`: Vue 3 + Vite frontend (output in `web/dist`, embedded at compile time)
