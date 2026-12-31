# curi

A lightweight Wayland CLI tool for copying files to the clipboard as `text/uri-list`—just like pressing `Ctrl+C` in Dolphin, Nautilus, or Thunar.

Paste directly from your terminal into file managers, chat apps (Discord, Telegram, Slack), browsers, and email clients.

## Features

- **Multi-file & Recursive Copy:** Copy one or multiple files, or recursively copy directory contents (`-r`, `--recursive`).
- **Stdin Piping (`-`):** Pipe command output directly into `curi` to stage it as a temporary file and copy its URI.
- **Diff Packaging:** Capture `diff` / `git diff` output and copy it as a `.diff` file ready to paste and share.
- **Smart Path Resolution:** Supports tilde expansion (`~`), existence validation, and clean symlink handling.
- **Script-Friendly:** Clear `-h`/`--help` documentation, proper exit codes, and error reporting to `stderr`.

## Requirements

- A Wayland compositor supporting `wlr-data-control` or standard Wayland clipboard protocols (KDE Plasma / KWin, Sway, Hyprland, GNOME, etc.).
- Rust toolchain (`1.85+`) for building from source.

## Installation

### From Source

```bash
git clone https://github.com/min-utils/curi.git
cd curi
cargo install --path .

```

## Usage

### Copy single or multiple files

```bash
curi image.png
curi ~/Documents/report.pdf ./notes.md

```

### Copy directories recursively

```bash
curi -r ./assets
curi --recursive ./src ./docs

```

### Pipe from `stdin`

Stage piped data into a temporary file and copy it to the clipboard:

```bash
echo "hello world" | curi -
cat logs.txt | grep "ERROR" | curi -

```

### Copy `diff` output as a file

Package diff output as a `.diff` file so you can paste it directly into chat or bug trackers:

```bash
git diff | curi --diff
diff -u old.rs new.rs | curi --diff

```

## Options

| Flag | Description |
| --- | --- |
| `<PATHS>...` | One or more file or directory paths to copy. Use `-` to read from `stdin`. |
| `-r`, `--recursive` | Recursively include files inside directories. |
| `-d`, `--diff` | Package `diff` output as a `.diff` file before copying. |
| `--name <NAME>` | Filename to use for temp files created from `stdin` or `--diff`. |
| `--completions <SHELL>` | Generate shell completion script (`bash`, `zsh`, `fish`, etc.) and print to `stdout`. |
| `-h`, `--help` | Print help information. |
| `-V`, `--version` | Print version information. |

## How It Works

1. **Path Resolution:** Expands `~`, validates that targets exist, and resolves absolute paths.
2. **Staging (Stdin & Diff):** Writes piped data to a persistent temporary directory (e.g., `$XDG_RUNTIME_DIR/curi/`) so the file remains available when pasted into another application. Stale temporary files are cleaned up automatically on subsequent runs.
3. **URI Encoding:** Converts paths to percent-encoded `file://` URIs formatted as CRLF-delimited `text/uri-list`.
4. **Wayland Clipboard:** Uses `wl-clipboard-rs` to serve the `text/uri-list` MIME type to Wayland clients.

## Built With

- [clap](https://github.com/clap-rs/clap) — Command-line argument parsing
- [wl-clipboard-rs](https://github.com/YaLTeR/wl-clipboard-rs) — Wayland clipboard access

## License

MIT
