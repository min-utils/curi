use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn validate_filename(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
    {
        return Err(format!("invalid filename for --name: '{name}'"));
    }
    Ok(())
}

pub fn write_temp_file(
    content: &[u8],
    name: Option<&str>,
    default_ext: &str,
) -> Result<PathBuf, String> {
    let filename = match name {
        Some(n) => {
            validate_filename(n)?;
            n.to_string()
        }
        None => format!("stdin.{default_ext}"),
    };

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| format!("system clock error: {err}"))?
        .as_nanos();
    let dir = env::temp_dir()
        .join("curi")
        .join(format!("{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)
        .map_err(|err| format!("failed to create temp dir '{}': {err}", dir.display()))?;

    let path = dir.join(filename);
    fs::write(&path, content)
        .map_err(|err| format!("failed to write temp file '{}': {err}", path.display()))?;

    fs::canonicalize(&path)
        .map_err(|err| format!("failed to canonicalize temp file '{}': {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_named_temp_file_and_persists() {
        let path = write_temp_file(b"hello", Some("note.txt"), "txt").unwrap();
        assert_eq!(path.file_name().unwrap(), "note.txt");
        assert_eq!(fs::read(&path).unwrap(), b"hello");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn writes_default_diff_extension() {
        let path = write_temp_file(b"diff --git a b", None, "diff").unwrap();
        assert_eq!(path.extension().unwrap(), "diff");
        assert_eq!(fs::read(&path).unwrap(), b"diff --git a b");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn rejects_path_separators_in_name() {
        assert!(write_temp_file(b"x", Some("../evil.txt"), "txt").is_err());
        assert!(write_temp_file(b"x", Some("a/b.txt"), "txt").is_err());
        assert!(write_temp_file(b"x", Some("a\\b.txt"), "txt").is_err());
    }
}
