use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn convert_path(path: &str) -> Result<String, &'static str> {
    let normalized = path.replace('\\', "/");

    // UNC path: //server/share/... -> /mnt/server/share/...
    if normalized.starts_with("//") {
        let rest = normalized.trim_start_matches('/');
        if rest.is_empty() {
            return Err("empty UNC path");
        }
        return Ok(format!("/mnt/{}", rest));
    }

    // Drive letter path: C:/... -> /mnt/c/...
    let bytes = normalized.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = &normalized[2..];
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        if rest.is_empty() {
            return Ok(format!("/mnt/{}", drive));
        }
        let rest = rest.trim_end_matches('/');
        return Ok(format!("/mnt/{}/{}", drive, rest));
    }

    // Already a Unix path — pass through
    if normalized.starts_with('/') {
        return Ok(normalized);
    }

    Err("not a recognized Windows path (expected drive letter like C:\\ or UNC like \\\\server\\share)")
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    // Filter out recognized flags (-a, -u are compatible with wslpath)
    let paths: Vec<&String> = args.iter().filter(|a| !matches!(a.as_str(), "-a" | "-u")).collect();

    if paths.is_empty() {
        eprintln!("Usage: mywslpath [-a] [-u] <windows-path> [windows-path ...]");
        return ExitCode::from(1);
    }

    let mut had_error = false;
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for arg in &paths {
        match convert_path(arg) {
            Ok(wsl_path) => {
                if writeln!(out, "{}", wsl_path).is_err() {
                    return ExitCode::SUCCESS; // broken pipe — exit silently
                }
            }
            Err(e) => {
                eprintln!("mywslpath: {}: {}", arg, e);
                had_error = true;
            }
        }
    }

    if had_error {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_letter_uppercase() {
        assert_eq!(convert_path(r"C:\Program Files").unwrap(), "/mnt/c/Program Files");
    }

    #[test]
    fn drive_letter_lowercase() {
        assert_eq!(convert_path(r"c:\files").unwrap(), "/mnt/c/files");
    }

    #[test]
    fn drive_root_only() {
        assert_eq!(convert_path(r"D:\").unwrap(), "/mnt/d");
    }

    #[test]
    fn drive_no_slash() {
        assert_eq!(convert_path("C:").unwrap(), "/mnt/c");
    }

    #[test]
    fn unc_path() {
        assert_eq!(convert_path(r"\\server\share\dir").unwrap(), "/mnt/server/share/dir");
    }

    #[test]
    fn passthrough_unix() {
        assert_eq!(convert_path("/mnt/c/foo").unwrap(), "/mnt/c/foo");
    }

    #[test]
    fn relative_path_rejected() {
        assert!(convert_path("relative/path").is_err());
    }

    #[test]
    fn mixed_separators() {
        assert_eq!(convert_path(r"C:\foo/bar\baz").unwrap(), "/mnt/c/foo/bar/baz");
    }
}
