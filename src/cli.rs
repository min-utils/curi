use clap::{Command, Parser};
use clap_complete::{Shell, generate};
use std::io;

#[derive(Parser, Debug)]
#[command(
    name = "curi",
    about = "Copy files to the Wayland clipboard as text/uri-list",
    version
)]
pub struct Cli {
    /// Files or directories to copy. Use `-` to read from stdin.
    pub paths: Vec<String>,

    /// Recursively collect files inside directories.
    #[arg(short, long)]
    pub recursive: bool,

    /// Package piped diff output as a `.diff` file.
    #[arg(short, long)]
    pub diff: bool,

    /// Filename to use for temp files created from stdin or `--diff`.
    #[arg(long)]
    pub name: Option<String>,

    /// Generate shell completion script and print to stdout.
    #[arg(long, value_enum)]
    pub completions: Option<Shell>,

    /// Internal flag used to keep the Wayland clipboard owner alive in a detached process.
    #[arg(long, hide = true)]
    pub serve: bool,
}

pub fn print_completions(shell: Shell, cmd: &mut Command) {
    let bin_name = cmd.get_name().to_string();
    generate(shell, cmd, bin_name, &mut io::stdout());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_paths_and_recursive_flag() {
        let cli = Cli::try_parse_from(["curi", "-r", "a.txt", "dir/"]).unwrap();
        assert!(cli.recursive);
        assert!(!cli.diff);
        assert_eq!(cli.paths, vec!["a.txt", "dir/"]);
    }

    #[test]
    fn parses_stdin_and_diff_with_name() {
        let cli = Cli::try_parse_from(["curi", "--diff", "--name", "patch.diff", "-"]).unwrap();
        assert!(cli.diff);
        assert_eq!(cli.name.as_deref(), Some("patch.diff"));
        assert_eq!(cli.paths, vec!["-"]);
    }

    #[test]
    fn parses_completions_shell() {
        let cli = Cli::try_parse_from(["curi", "--completions", "zsh"]).unwrap();
        assert_eq!(cli.completions, Some(Shell::Zsh));
    }
}
