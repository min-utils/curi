mod cli;
mod clipboard;
mod path_utils;
mod temp;
mod uri;

use clap::{CommandFactory, Parser};
use std::io::{self, IsTerminal, Read};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

fn read_stdin_bytes() -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    io::stdin()
        .read_to_end(&mut buf)
        .map_err(|err| format!("failed to read stdin: {err}"))?;
    Ok(buf)
}

fn run_git_diff() -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("diff")
        .output()
        .map_err(|err| format!("failed to run git diff: {err}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git diff failed: {}", stderr.trim()));
    }
    Ok(output.stdout)
}

fn run() -> Result<(), String> {
    let cli = cli::Cli::parse();

    if let Some(shell) = cli.completions {
        cli::print_completions(shell, &mut cli::Cli::command());
        return Ok(());
    }

    if cli.serve {
        let bytes = read_stdin_bytes()?;
        let uri_list = String::from_utf8(bytes)
            .map_err(|err| format!("invalid UTF-8 in URI list: {err}"))?;
        return clipboard::serve_uri_list(&uri_list);
    }

    let mut resolved: Vec<PathBuf> = Vec::new();

    if cli.diff && (cli.paths.is_empty() || cli.paths == ["-"]) {
        let buf = if cli.paths.is_empty() && io::stdin().is_terminal() {
            run_git_diff()?
        } else {
            read_stdin_bytes()?
        };
        if buf.is_empty() {
            return Err("diff output is empty".to_string());
        }
        let path = temp::write_temp_file(&buf, cli.name.as_deref(), "diff")?;
        resolved.push(path);
    } else if cli.paths.is_empty() {
        return Err("no input provided; pass file paths, `-` for stdin, or `--diff`".to_string());
    } else {
        for raw in &cli.paths {
            if raw == "-" {
                let buf = read_stdin_bytes()?;
                let ext = if cli.diff { "diff" } else { "txt" };
                resolved.push(temp::write_temp_file(&buf, cli.name.as_deref(), ext)?);
            } else {
                let mut paths = path_utils::collect_paths(std::slice::from_ref(raw), cli.recursive)?;
                resolved.append(&mut paths);
            }
        }
    }

    let uri_list = uri::format_uri_list(&resolved);
    clipboard::copy_uri_list(&uri_list)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("curi: {msg}");
            ExitCode::FAILURE
        }
    }
}
