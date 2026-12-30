//! Finds out whether another program has a file open.
//!
//! Grist keeps a document in memory, so it would not see our changes, and overwrite them later.

use std::{io, path::Path};

/// Whether another program has the file open.
#[cfg(target_os = "linux")]
pub(crate) fn is_open_elsewhere(path: &Path) -> io::Result<bool> {
    use std::{fs, os::unix::fs::MetadataExt as _, process};

    let file = fs::metadata(path)?;
    for process in fs::read_dir("/proc")?.flatten() {
        let name = process.file_name();
        // There is more than processes, such as "self", which is another name for this one.
        let id: Option<u32> = name.to_str().and_then(|name| name.parse().ok());
        if id.is_none_or(|id| id == process::id()) {
            continue;
        }
        // Fails for processes of other people.
        let Ok(handles) = fs::read_dir(process.path().join("fd")) else {
            continue;
        };
        for handle in handles.flatten() {
            // Asking about every open file could wait for one on a server that is gone. A program in
            // a sandbox may see the file in another folder, but never under another name.
            let is_candidate = fs::read_link(handle.path())
                .is_ok_and(|target| target.file_name() == path.file_name());
            if is_candidate
                && fs::metadata(handle.path())
                    .is_ok_and(|other| (other.dev(), other.ino()) == (file.dev(), file.ino()))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether another program has the file open.
#[cfg(target_os = "macos")]
pub(crate) fn is_open_elsewhere(path: &Path) -> io::Result<bool> {
    lists_another_process(path)
}

/// Asks `lsof`, which comes with macOS. Tested on Linux too, where it may be missing.
#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
fn lists_another_process(path: &Path) -> io::Result<bool> {
    use std::process::{self, Command};

    // It fails if it finds nothing, so only the list counts.
    let output = Command::new("lsof")
        .args(["-n", "-P", "-t", "--"])
        .arg(path)
        .output()?;
    let own = process::id().to_string();
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .any(|process| process != own))
}

/// Whether another program has the file open.
#[cfg(windows)]
pub(crate) fn is_open_elsewhere(path: &Path) -> io::Result<bool> {
    use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt as _};

    /// `ERROR_SHARING_VIOLATION`
    const IN_USE: i32 = 32;
    // Asks for the file for ourselves alone.
    match OpenOptions::new().read(true).share_mode(0).open(path) {
        Ok(_) => Ok(false),
        Err(error) if error.raw_os_error() == Some(IN_USE) => Ok(true),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    #[test]
    fn finds_another_program_but_not_itself() {
        let file = tempfile::NamedTempFile::new().unwrap();
        for is_open in [is_open_elsewhere, lists_another_process] {
            assert!(!is_open(file.path()).unwrap());
            let mut other = Command::new("sleep")
                .arg("60")
                .stdin(Stdio::from(file.reopen().unwrap()))
                .spawn()
                .unwrap();
            let found = is_open(file.path()).unwrap();
            other.kill().unwrap();
            other.wait().unwrap();
            assert!(found);
            assert!(!is_open(file.path()).unwrap());
        }
    }
}
