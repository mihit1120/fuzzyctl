use std::fs;
use std::io::{self, Read};
use std::path::Path;

/// Never read more than this many bytes when building a preview.
const MAX_PREVIEW_BYTES: u64 = 64 * 1024;

/// Render a short, line-numbered preview of a file.
///
/// Binary files (detected by a NUL byte in the first kilobyte) and files larger
/// than `MAX_PREVIEW_BYTES` are truncated with a note instead of being printed
/// in full.
pub fn render(path: &Path, max_lines: usize) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    let file = fs::File::open(path)?;

    let mut buf = Vec::new();
    file.take(MAX_PREVIEW_BYTES).read_to_end(&mut buf)?;

    let mut out = String::new();
    out.push_str(&format!("{} ({} bytes)\n", path.display(), metadata.len()));

    if buf.iter().take(1024).any(|&byte| byte == 0) {
        out.push_str("  [binary file]\n");
        return Ok(out);
    }

    let text = String::from_utf8_lossy(&buf);
    let total_lines = text.lines().count();

    for (index, line) in text.lines().take(max_lines).enumerate() {
        out.push_str(&format!("{:>4} | {}\n", index + 1, line));
    }

    if total_lines > max_lines {
        out.push_str(&format!("  ... {} more lines not shown\n", total_lines - max_lines));
    }
    if metadata.len() > MAX_PREVIEW_BYTES {
        out.push_str("  ... preview limited to first 64 KiB\n");
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::render;
    use std::fs;
    use std::path::PathBuf;

    fn temp_file(name: &str, bytes: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn numbers_lines_and_truncates() {
        let path = temp_file("fuzzyctl_preview_test.txt", b"one\ntwo\nthree\nfour\n");
        let rendered = render(&path, 2).unwrap();
        let _ = fs::remove_file(&path);

        assert!(rendered.contains("   1 | one"));
        assert!(rendered.contains("   2 | two"));
        assert!(!rendered.contains("three"));
        assert!(rendered.contains("2 more lines not shown"));
    }

    #[test]
    fn flags_binary_files() {
        let path = temp_file("fuzzyctl_preview_test.bin", b"abc\0def");
        let rendered = render(&path, 5).unwrap();
        let _ = fs::remove_file(&path);

        assert!(rendered.contains("[binary file]"));
    }
}
