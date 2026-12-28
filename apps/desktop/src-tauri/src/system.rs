//! Windows calls: drives and the Recycle Bin.
use serde::Serialize;
use sizexone_core::protect::Protected;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub path: String,
    pub label: String,
    pub kind: &'static str,
    pub total: u64,
    pub free: u64,
}

/// Same folder as the app's web data. Not `SizeXone`: the installer puts the
/// program itself there.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    let dir = base.join("com.buantel.sizexone");
    // Builds before 0.1.0 kept the history in the other folder.
    let (old, new) = (base.join("SizeXone").join("snapshots"), dir.join("snapshots"));
    if old.is_dir() && !new.exists() && std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::rename(old, new);
    }
    dir
}

pub fn protected() -> Protected {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let mut trees: Vec<String> = ["WINDIR", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"].iter().map(|n| var(n)).collect();
    if !var("ProgramData").is_empty() {
        trees.push(var("ProgramData") + r"\Microsoft");
    }
    trees.push(data_dir().to_string_lossy().into_owned());
    trees.extend(std::env::current_exe().ok().map(|p| p.to_string_lossy().into_owned()));
    let home = var("USERPROFILE");
    let exact = if home.is_empty() {
        vec![]
    } else {
        ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos", "OneDrive", r"AppData\Local", r"AppData\LocalLow",
         r"AppData\Roaming", r"AppData\Local\Temp", r"AppData\Local\Microsoft", r"AppData\Roaming\Microsoft"]
            .iter()
            .map(|d| format!(r"{home}\{d}"))
            .collect()
    };
    Protected { trees, exact }
}

/// Checks the path as shown and, with links resolved, the place it really is.
pub fn is_protected(p: &Protected, path: &Path) -> bool {
    if p.covers(&path.to_string_lossy()) {
        return true;
    }
    match (path.parent().map(Path::canonicalize), path.file_name()) {
        (Some(Ok(parent)), Some(name)) => p.covers(&parent.join(name).to_string_lossy()),
        _ => true,
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Storage::FileSystem::*;
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::*;

    fn wide(p: &std::ffi::OsStr) -> Vec<u16> {
        p.encode_wide().chain([0]).collect()
    }

    const FIXED: u32 = 3;

    fn drive_type(root: &str) -> u32 {
        let w = wide(root.as_ref());
        // SAFETY: `w` is NUL-terminated and outlives the call.
        unsafe { GetDriveTypeW(PCWSTR(w.as_ptr())) }
    }

    pub fn drives() -> Vec<Drive> {
        // SAFETY: takes no arguments.
        let mask = unsafe { GetLogicalDrives() };
        (0..26u8).filter(|i| mask >> i & 1 == 1).filter_map(|i| {
            let path = format!("{}:\\", (b'A' + i) as char);
            let kind = match drive_type(&path) {
                2 => "removable",
                FIXED => "local",
                4 => "network",
                _ => return None,
            };
            let w = wide(path.as_ref());
            let (mut total, mut free, mut label) = (0u64, 0u64, [0u16; 261]);
            // SAFETY: every pointer is to a live local; `w` is NUL-terminated.
            unsafe {
                GetDiskFreeSpaceExW(PCWSTR(w.as_ptr()), None, Some(&mut total), Some(&mut free)).ok()?;
                let _ = GetVolumeInformationW(PCWSTR(w.as_ptr()), Some(&mut label), None, None, None, None);
            }
            let end = label.iter().position(|&c| c == 0).unwrap_or(0);
            Some(Drive { path, label: String::from_utf16_lossy(&label[..end]), kind, total, free })
        }).collect()
    }

    /// Only fixed local drives have a Recycle Bin we can rely on.
    pub fn has_recycle_bin(path: &Path) -> bool {
        path.to_string_lossy().get(..3).is_some_and(|r| r.ends_with(":\\") && drive_type(r) == FIXED)
    }

    /// Move to the Recycle Bin. If Windows can't recycle an item it asks the
    /// user itself, so nothing is erased silently.
    pub fn recycle(paths: Vec<PathBuf>, owner: isize) -> Result<(), String> {
        std::thread::spawn(move || {
            // SAFETY: COM is initialised and released on this thread only, and
            // all interfaces are dropped inside `run` before CoUninitialize.
            unsafe {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
                let result = run(&paths, HWND(owner as *mut _));
                CoUninitialize();
                result
            }
        })
        .join()
        .map_err(|_| "The Recycle Bin operation crashed".to_string())?
        .map_err(|e: windows::core::Error| e.message())
    }

    unsafe fn run(paths: &[PathBuf], owner: HWND) -> windows::core::Result<()> {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOwnerWindow(owner)?;
        op.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOFX_ADDUNDORECORD | FOFX_RECYCLEONDELETE)?;
        for p in paths {
            let w = wide(p.as_os_str());
            let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None)?;
            op.DeleteItem(&item.cast::<IShellItem>()?, None)?;
        }
        op.PerformOperations()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn drives() -> Vec<Drive> {
        vec![]
    }
    pub fn has_recycle_bin(_: &Path) -> bool {
        false
    }
    pub fn recycle(_: Vec<PathBuf>, _: isize) -> Result<(), String> {
        Err("Only available on Windows for now".into())
    }
}

pub use imp::{drives, has_recycle_bin, recycle};

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn protects_real_system_folders() {
        let p = protected();
        for path in [r"C:\", r"C:\Windows\System32", r"C:\Program Files\x", r"C:\Users"] {
            assert!(is_protected(&p, Path::new(path)), "{path}");
        }
        for var in ["USERPROFILE", "LOCALAPPDATA", "APPDATA", "WINDIR"] {
            assert!(is_protected(&p, Path::new(&std::env::var(var).unwrap())), "{var}");
        }
        let tmp = tempfile::tempdir().unwrap();
        assert!(!is_protected(&p, tmp.path()));
    }

    #[test]
    fn sees_through_junctions() {
        let tmp = tempfile::tempdir().unwrap();
        let link = tmp.path().join("w");
        std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(r"C:\Windows").output().unwrap();
        assert!(is_protected(&protected(), &link.join("System32")));
        std::fs::remove_dir(link).unwrap();
    }

    #[test]
    fn recycles_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("sizexone-test.txt");
        std::fs::write(&f, "x").unwrap();
        recycle(vec![f.clone()], 0).unwrap();
        assert!(!f.exists());
    }

    #[test]
    fn lists_the_system_drive() {
        assert!(drives().iter().any(|d| d.path == r"C:\" && d.total > d.free));
    }
}
