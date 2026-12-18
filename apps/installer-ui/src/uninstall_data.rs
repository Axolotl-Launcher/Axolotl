// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{self, Write},
    os::windows::{
        ffi::OsStringExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use windows::Win32::{
    Storage::FileSystem::{
        DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
    },
    UI::Shell::{CSIDL_APPDATA, CSIDL_LOCAL_APPDATA, SHGetFolderPathW},
};

pub(crate) fn dispatch(
    mut args: impl Iterator<Item = OsString>,
) -> Option<Result<(), String>> {
    if args.next()? != "--remove-app-data" {
        return None;
    }
    Some((|| {
        // The NSIS stub selects a product, never an arbitrary deletion path.
        let bundle = args.next().ok_or("Missing application ID")?;
        if !matches!(
            bundle.to_str(),
            Some("red.ghs.axolotl" | "red.ghs.axolotl.uninstall-fixture")
        ) || args.next().is_some()
        {
            return Err("Unexpected application ID".into());
        }
        for folder in [CSIDL_APPDATA, CSIDL_LOCAL_APPDATA] {
            let mut buffer = [0; 260];
            unsafe {
                SHGetFolderPathW(None, folder as i32, None, 0, &mut buffer)
            }
            .map_err(|error| error.to_string())?;
            let length = buffer
                .iter()
                .position(|unit| *unit == 0)
                .ok_or("Invalid AppData path")?;
            let parent = PathBuf::from(OsString::from_wide(&buffer[..length]));
            if !parent.is_absolute() || parent.parent().is_none() {
                return Err("Invalid application data folder".into());
            }
            remove_tree(&parent.join(&bundle), Duration::from_secs(2))?;
        }
        Ok(())
    })())
}

/// NSIS reads one UTF-16 line in its private plugin directory.
pub(crate) fn report(message: &str) {
    if let Ok(executable) = std::env::current_exe()
        && let Ok(mut output) =
            fs::File::create_new(executable.with_extension("error"))
    {
        let bytes: Vec<_> =
            message.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let _ = output.write_all(&bytes);
    }
}

fn remove_tree(root: &Path, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        // Rust's Windows implementation uses handle-relative deletion, skips
        // reparse targets and supports long paths and read-only cache files.
        let result = fs::remove_dir_all(root);
        match fs::symlink_metadata(root) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(());
            }
            Err(error) => return Err(format!("{} ({error})", root.display())),
            Ok(_) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(100))
            }
            Ok(_) => {
                let error = result.err().unwrap_or_else(|| {
                    io::Error::other("Directory still present")
                });
                let (path, error) = blocked_entry(root)
                    .unwrap_or_else(|| (root.to_owned(), error));
                return Err(format!("{} ({error})", path.display()));
            }
        }
    }
}

/// remove_dir_all reports only the OS error. Probe delete access without
/// changing ACLs, traversing junctions or trying to remove external files.
fn blocked_entry(root: &Path) -> Option<(PathBuf, io::Error)> {
    let mut pending = vec![root.to_owned()];
    while let Some(path) = pending.pop() {
        let file = match OpenOptions::new()
            .access_mode(DELETE.0 | FILE_READ_ATTRIBUTES.0)
            .custom_flags(
                FILE_FLAG_OPEN_REPARSE_POINT.0 | FILE_FLAG_BACKUP_SEMANTICS.0,
            )
            .open(&path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Some((path, error)),
        };
        let metadata = file.metadata().ok()?;
        if metadata.is_dir()
            && metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0
        {
            match fs::read_dir(&path) {
                Ok(entries) => {
                    pending.extend(entries.flatten().map(|entry| entry.path()))
                }
                Err(error) => return Some((path, error)),
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_rejects_caller_supplied_paths() {
        let args = ["--remove-app-data", "../another-product"]
            .into_iter()
            .map(OsString::from);
        assert!(dispatch(args).unwrap().is_err());
    }

    #[test]
    fn reports_the_locked_leaf_and_allows_retry() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("被占用的文件");
        let lock = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let message = remove_tree(root.path(), Duration::ZERO).unwrap_err();
        assert!(message.contains(&path.display().to_string()), "{message}");
        drop(lock);
        remove_tree(root.path(), Duration::ZERO).unwrap();
        remove_tree(root.path(), Duration::ZERO).unwrap();
    }

    #[test]
    fn removes_read_only_caches_beyond_max_path() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("A".repeat(160)).join("B".repeat(160));
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join("cache.bin");
        fs::write(&path, b"cache").unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(path, permissions).unwrap();
        remove_tree(root.path(), Duration::ZERO).unwrap();
        assert!(!root.path().exists());
    }
}
