use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub fn expand_tilde(input: &str) -> Result<PathBuf, String> {
    if input == "~" {
        let home = env::var_os("HOME").ok_or_else(|| "HOME environment variable is not set".to_string())?;
        return Ok(PathBuf::from(home));
    }
    if let Some(rest) = input.strip_prefix("~/") {
        let home = env::var_os("HOME").ok_or_else(|| "HOME environment variable is not set".to_string())?;
        return Ok(PathBuf::from(home).join(rest));
    }
    Ok(PathBuf::from(input))
}

fn resolve_existing_path(raw: &str) -> Result<PathBuf, String> {
    let expanded = expand_tilde(raw)?;
    match fs::canonicalize(&expanded) {
        Ok(canon) => Ok(canon),
        Err(err) => {
            if let Ok(meta) = fs::symlink_metadata(&expanded)
                && meta.file_type().is_symlink()
            {
                return Err(format!("broken symlink: '{raw}' ({err})"));
            }
            Err(format!("path does not exist or cannot be accessed: '{raw}' ({err})"))
        }
    }
}

fn walk_dir(
    dir: &Path,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if !visited.insert(dir.to_path_buf()) {
        return Ok(());
    }

    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|err| format!("failed to read directory '{}': {err}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("failed to read entry in '{}': {err}", dir.display()))?
        .into_iter()
        .map(|entry| entry.path())
        .collect();
    entries.sort();

    for entry in entries {
        let canon = match fs::canonicalize(&entry) {
            Ok(c) => c,
            Err(err) => {
                if let Ok(meta) = fs::symlink_metadata(&entry)
                    && meta.file_type().is_symlink()
                {
                    return Err(format!("broken symlink: '{}' ({err})", entry.display()));
                }
                return Err(format!("cannot access '{}': {err}", entry.display()));
            }
        };

        if canon.is_dir() {
            walk_dir(&canon, visited, out)?;
        } else {
            out.push(canon);
        }
    }

    Ok(())
}

pub fn collect_paths(inputs: &[String], recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut visited = HashSet::new();
    let mut out = Vec::new();

    for raw in inputs {
        let canon = resolve_existing_path(raw)?;
        if canon.is_dir() {
            if !recursive {
                return Err(format!(
                    "'{raw}' is a directory; pass -r/--recursive to copy its contents"
                ));
            }
            walk_dir(&canon, &mut visited, &mut out)?;
        } else {
            out.push(canon);
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("curi-test-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn expand_tilde_leaves_absolute_paths_untouched() {
        assert_eq!(expand_tilde("/abs/path").unwrap(), PathBuf::from("/abs/path"));
        if let Some(home) = env::var_os("HOME") {
            assert_eq!(
                expand_tilde("~/docs/a.txt").unwrap(),
                PathBuf::from(home).join("docs/a.txt")
            );
        }
    }

    #[test]
    fn collect_paths_errors_on_missing_and_broken_symlink() {
        let dir = unique_test_dir("broken");
        let missing = dir.join("nope.txt");
        assert!(collect_paths(&[missing.to_string_lossy().into()], false).is_err());

        let broken = dir.join("dangling");
        symlink(dir.join("target-missing"), &broken).unwrap();
        let err = collect_paths(&[broken.to_string_lossy().into()], false).unwrap_err();
        assert!(err.contains("broken symlink"), "unexpected error: {err}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn collect_paths_errors_on_dir_without_recursive() {
        let dir = unique_test_dir("dir-no-r");
        let err = collect_paths(&[dir.to_string_lossy().into()], false).unwrap_err();
        assert!(err.contains("-r/--recursive"), "unexpected error: {err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn collect_paths_recursive_handles_symlink_cycles() {
        let dir = unique_test_dir("cycle");
        let file = dir.join("a.txt");
        fs::write(&file, b"hi").unwrap();
        let sub = dir.join("sub");
        fs::create_dir_all(&sub).unwrap();
        let nested = sub.join("b.txt");
        fs::write(&nested, b"there").unwrap();
        symlink(&dir, sub.join("loop")).unwrap();

        let result = collect_paths(&[dir.to_string_lossy().into()], true).unwrap();
        assert_eq!(
            result,
            vec![fs::canonicalize(&file).unwrap(), fs::canonicalize(&nested).unwrap()]
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
