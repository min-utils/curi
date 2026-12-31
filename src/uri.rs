use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

fn is_unreserved_or_slash(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/')
}

pub fn path_to_file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if is_unreserved_or_slash(byte) {
            uri.push(byte as char);
        } else {
            uri.push('%');
            uri.push(HEX_UPPER[(byte >> 4) as usize] as char);
            uri.push(HEX_UPPER[(byte & 0x0f) as usize] as char);
        }
    }
    uri
}

const HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";

pub fn format_uri_list(paths: &[PathBuf]) -> String {
    if paths.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for path in paths {
        out.push_str(&path_to_file_uri(path));
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_simple_absolute_path() {
        assert_eq!(
            path_to_file_uri(Path::new("/home/user/file.txt")),
            "file:///home/user/file.txt"
        );
    }

    #[test]
    fn percent_encodes_spaces_reserved_and_utf8() {
        assert_eq!(
            path_to_file_uri(Path::new("/tmp/a b#c?d%e/tiếng.txt")),
            "file:///tmp/a%20b%23c%3Fd%25e/ti%E1%BA%BFng.txt"
        );
    }

    #[test]
    fn joins_uri_list_with_crlf() {
        let list = format_uri_list(&[
            PathBuf::from("/tmp/one.txt"),
            PathBuf::from("/tmp/two.txt"),
        ]);
        assert_eq!(list, "file:///tmp/one.txt\r\nfile:///tmp/two.txt\r\n");
    }
}
