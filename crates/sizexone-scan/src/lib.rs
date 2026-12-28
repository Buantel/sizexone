//! Parallel directory walk. It works without admin rights, on any file system.
use rayon::prelude::*;
use sizexone_core::{RawDir, RawFile, Tree};
use std::fs::{self, Metadata};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::UNIX_EPOCH;

#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub folders: AtomicU64,
    pub bytes: AtomicU64,
    /// Folders and files that could not be read.
    pub denied: AtomicU64,
    pub cancel: AtomicBool,
}

/// Scan `root`. Returns `Ok(None)` if it was cancelled.
pub fn scan(root: &Path, progress: &Progress) -> io::Result<Option<Tree>> {
    let root = std::path::absolute(root)?;
    // Fail early when the starting folder itself cannot be opened.
    fs::read_dir(&root)?;
    let threads = std::thread::available_parallelism().map_or(8, |n| n.get() * 2).clamp(4, 32);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .stack_size(16 << 20)
        .build()
        .map_err(io::Error::other)?;
    let raw = pool.install(|| walk(&root, String::new(), 0, progress));
    if progress.cancel.load(Relaxed) {
        return Ok(None);
    }
    Ok(Some(Tree::build(root.to_string_lossy().into_owned(), raw)))
}

fn walk(path: &Path, name: String, modified: u32, p: &Progress) -> RawDir {
    let mut dir = RawDir { name, modified, ..Default::default() };
    if p.cancel.load(Relaxed) {
        return dir;
    }
    p.folders.fetch_add(1, Relaxed);
    let Ok(entries) = fs::read_dir(path) else {
        p.denied.fetch_add(1, Relaxed);
        dir.denied = true;
        return dir;
    };
    let mut subdirs = vec![];
    for entry in entries {
        let Ok((entry, meta)) = entry.and_then(|e| e.metadata().map(|m| (e, m))) else {
            p.denied.fetch_add(1, Relaxed);
            continue;
        };
        // Links and junctions point at data that is counted where it lives.
        if meta.file_type().is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let modified = minutes(&meta);
        if meta.is_dir() {
            subdirs.push((entry.path(), name, modified));
        } else {
            let (size, cloud) = disk_usage(&entry.path(), &meta);
            p.files.fetch_add(1, Relaxed);
            p.bytes.fetch_add(size, Relaxed);
            dir.files.push(RawFile { name, size, logical: meta.len(), modified, cloud });
        }
    }
    dir.dirs = subdirs.into_par_iter().map(|(path, name, m)| walk(&path, name, m, p)).collect();
    dir
}

fn minutes(meta: &Metadata) -> u32 {
    meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| (d.as_secs() / 60) as u32)
}

fn round_up(len: u64) -> u64 {
    len.div_ceil(4096) * 4096
}

/// Bytes used on disk, and whether the file is a cloud placeholder.
#[cfg(windows)]
fn disk_usage(path: &Path, meta: &Metadata) -> (u64, bool) {
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Storage::FileSystem::*;
    let attrs = meta.file_attributes();
    let cloud = attrs & (FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_RECALL_ON_OPEN.0 | FILE_ATTRIBUTE_OFFLINE.0) != 0;
    if !cloud && attrs & (FILE_ATTRIBUTE_SPARSE_FILE.0 | FILE_ATTRIBUTE_COMPRESSED.0) == 0 {
        return (round_up(meta.len()), false);
    }
    // For these the length says little about the space used, so ask Windows.
    (compressed_size(path).unwrap_or(if cloud { 0 } else { meta.len() }), cloud)
}

#[cfg(windows)]
fn compressed_size(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{GetLastError, SetLastError, NO_ERROR};
    use windows::Win32::Storage::FileSystem::GetCompressedFileSizeW;
    let text = path.as_os_str();
    let prefix = if text.to_string_lossy().starts_with(r"\\") { "" } else { r"\\?\" };
    let wide: Vec<u16> = prefix.encode_utf16().chain(text.encode_wide()).chain([0]).collect();
    let mut high = 0u32;
    // SAFETY: `wide` is NUL-terminated and, like `high`, outlives the call.
    let (low, error) = unsafe {
        SetLastError(NO_ERROR);
        let low = GetCompressedFileSizeW(PCWSTR(wide.as_ptr()), Some(&mut high));
        (low, GetLastError())
    };
    (low != u32::MAX || error == NO_ERROR).then_some((high as u64) << 32 | low as u64)
}

#[cfg(not(windows))]
fn disk_usage(_: &Path, meta: &Metadata) -> (u64, bool) {
    (round_up(meta.len()), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_real_files() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("a/b")).unwrap();
        fs::write(tmp.path().join("one.txt"), vec![1u8; 5000]).unwrap();
        fs::write(tmp.path().join("a/b/two.bin"), vec![1u8; 4096]).unwrap();
        fs::write(tmp.path().join("a/empty"), b"").unwrap();
        let p = Progress::default();
        let t = scan(tmp.path(), &p).unwrap().unwrap();
        assert_eq!((t.size(0), t.logical(0), t.files(0)), (8192 + 4096, 9096, 3));
        assert_eq!(p.bytes.load(Relaxed), t.size(0));
        let id = t.search("two.bin", 1)[0];
        assert_eq!(fs::read(t.path(id)).unwrap().len(), 4096);
    }

    #[cfg(windows)]
    #[test]
    fn does_not_follow_junctions() {
        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().join("real");
        fs::create_dir(&real).unwrap();
        fs::write(real.join("f"), vec![1u8; 4096]).unwrap();
        let ok = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(tmp.path().join("link")).arg(&real).output().unwrap();
        assert!(ok.status.success());
        assert_eq!(scan(tmp.path(), &Progress::default()).unwrap().unwrap().files(0), 1);
    }

    #[test]
    fn cancel_and_missing_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let p = Progress::default();
        p.cancel.store(true, Relaxed);
        assert!(scan(tmp.path(), &p).unwrap().is_none());
        assert!(scan(&tmp.path().join("nope"), &Progress::default()).is_err());
    }
}
