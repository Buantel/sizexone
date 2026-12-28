//! Which paths must never be offered for deletion.

/// Folders that matter to Windows or to the user's profile.
#[derive(Clone, Default)]
pub struct Protected {
    /// Protected with everything inside.
    pub trees: Vec<String>,
    /// Protected themselves; their contents are allowed.
    pub exact: Vec<String>,
}

fn norm(p: &str) -> String {
    let p = p.strip_prefix(r"\\?\").unwrap_or(p);
    p.replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

fn inside(path: &str, folder: &str) -> bool {
    path == folder || (path.starts_with(folder) && path.as_bytes().get(folder.len()) == Some(&b'\\'))
}

impl Protected {
    pub fn covers(&self, path: &str) -> bool {
        let p = norm(path);
        let parts: Vec<&str> = p.split('\\').collect();
        // Drive roots, and anything that is not on a lettered drive.
        if parts.len() < 2 || !parts[0].ends_with(':') {
            return true;
        }
        let system = |n: &str| {
            matches!(n, "windows" | "program files" | "program files (x86)" | "$recycle.bin"
                | "system volume information" | "recovery" | "boot" | "pagefile.sys"
                | "hiberfil.sys" | "swapfile.sys" | "bootmgr" | "dumpstack.log.tmp")
        };
        if system(parts[1]) {
            return true;
        }
        self.trees.iter().map(|t| norm(t)).filter(|t| !t.is_empty()).any(|t| inside(&p, &t) || inside(&t, &p))
            // A folder that contains a protected folder is protected too.
            || self.exact.iter().map(|t| norm(t)).filter(|t| !t.is_empty()).any(|t| inside(&t, &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_system_and_profile() {
        let p = Protected {
            trees: vec![r"C:\ProgramData\Microsoft".into(), r"D:\WinDir".into(), String::new()],
            exact: vec![r"C:\Users\me\AppData\Local".into(), r"C:\Users\me\Documents".into()],
        };
        for bad in [
            r"C:\", "C:", r"c:\WINDOWS\System32", r"\\?\C:\Windows", r"C:/Program Files/x", r"D:\windir\a",
            r"C:\Users", r"C:\Users\me", r"C:\Users\me\AppData", r"C:\Users\me\Documents\", r"C:\ProgramData",
            r"C:\pagefile.sys", r"\\server\share\x", "",
        ] {
            assert!(p.covers(bad), "{bad} should be protected");
        }
        for ok in [r"C:\Users\me\Documents\old", r"C:\Users\me\AppData\Local\Temp", r"C:\WindowsOld2\x", r"D:\code\node_modules"] {
            assert!(!p.covers(ok), "{ok} should be allowed");
        }
    }
}
