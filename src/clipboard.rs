use std::io::Write;
use std::process::{Command, Stdio};
use wl_clipboard_rs::copy::{MimeType, Options, Source};

pub fn serve_uri_list(uri_list: &str) -> Result<(), String> {
    let mut opts = Options::new();
    opts.foreground(true);
    opts.copy(
        Source::Bytes(uri_list.as_bytes().into()),
        MimeType::Specific("text/uri-list".into()),
    )
    .map_err(|err| format!("failed to copy to Wayland clipboard: {err}"))
}

pub fn copy_uri_list(uri_list: &str) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|err| format!("failed to locate current executable: {err}"))?;
    let mut child = Command::new(exe)
        .arg("--serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("failed to spawn clipboard daemon: {err}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(uri_list.as_bytes())
            .map_err(|err| format!("failed to send URI list to clipboard daemon: {err}"))?;
    }

    Ok(())
}
