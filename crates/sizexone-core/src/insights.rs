use crate::{NodeId, Tree, CATEGORIES, REMOVED};
use serde::Serialize;

const DAY: u32 = 24 * 60;
const STALE_MIN_SIZE: u64 = 100 << 20;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: NodeId,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub modified: u32,
    pub is_dir: bool,
    pub category: &'static str,
}

#[derive(Serialize, Clone, Debug)]
pub struct Junk {
    pub reason: &'static str,
    #[serde(flatten)]
    pub item: Item,
}

#[derive(Serialize, Clone, Debug)]
pub struct CategoryTotal {
    pub category: &'static str,
    pub size: u64,
    pub files: u32,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Insights {
    pub categories: Vec<CategoryTotal>,
    pub top_folders: Vec<Item>,
    pub largest_files: Vec<Item>,
    /// Build output and caches that tools can create again.
    pub dev_junk: Vec<Junk>,
    pub temp: Vec<Junk>,
    pub stale: Vec<Item>,
    pub stale_total: u64,
}

impl Tree {
    pub fn item(&self, id: NodeId) -> Item {
        Item {
            id,
            name: if id == 0 { self.root_path.clone() } else { self.name(id).into() },
            path: self.path(id),
            size: self.size(id),
            modified: self.modified(id),
            is_dir: self.is_dir(id),
            category: self.category(id),
        }
    }
}

/// Folders owned by Windows or by installed programs. Nothing inside them is
/// ever suggested for cleanup, even if it looks like build output.
fn is_managed(t: &Tree, id: NodeId) -> bool {
    const NAMES: [&str; 9] = [
        "windows", "program files", "program files (x86)", "programdata", "appdata",
        "$recycle.bin", "system volume information", "recovery", "windowsapps",
    ];
    let n = t.name(id).to_lowercase();
    // resources\app is the code of an installed Electron program.
    let shipped = n == "app" && t.parent(id).is_some_and(|p| t.name(p).eq_ignore_ascii_case("resources"));
    shipped || n.starts_with('.') || NAMES.contains(&n.as_str())
}

fn junk_reason(t: &Tree, id: NodeId) -> Option<&'static str> {
    let has_sibling = |test: &dyn Fn(&str) -> bool| {
        t.parent(id).is_some_and(|p| t.children(p).any(|c| !t.is_dir(c) && test(&t.name(c).to_lowercase())))
    };
    match t.name(id).to_lowercase().as_str() {
        "node_modules" if has_sibling(&|n| n == "package.json") => Some("npm packages"),
        "target" if has_sibling(&|n| n == "cargo.toml") => Some("Rust build output"),
        "obj" if has_sibling(&|n| n.ends_with(".csproj") || n.ends_with(".vcxproj")) => Some(".NET/C++ build output"),
        ".next" | ".nuxt" | ".turbo" | ".parcel-cache" if has_sibling(&|n| n == "package.json") => Some("web build cache"),
        "__pycache__" | ".pytest_cache" | ".mypy_cache" => Some("Python cache"),
        _ => None,
    }
}

pub fn insights(t: &Tree, now: u32) -> Insights {
    let mut cats = [(0u64, 0u32); CATEGORIES.len()];
    let (mut files, mut stale, mut junk, mut temp) = (vec![], vec![], vec![], vec![]);
    // 0 = normal, 1 = managed by the system or an app, 2 = already reported
    let mut state = vec![0u8; t.len()];
    let temp_dir = |id: NodeId| {
        let up = |n: NodeId, want: &str| t.parent(n).filter(|&p| t.name(p).eq_ignore_ascii_case(want));
        t.name(id).eq_ignore_ascii_case("temp") && up(id, "local").and_then(|l| up(l, "appdata")).is_some()
    };
    for id in 0..t.len() as u32 {
        let inherited = t.parent(id).map_or(0, |p| state[p as usize]);
        state[id as usize] = inherited;
        if t.has(id, REMOVED) {
            continue;
        }
        if t.is_dir(id) {
            if inherited == 0 && id != 0 {
                if let Some(reason) = junk_reason(t, id) {
                    junk.push(Junk { reason, item: t.item(id) });
                    state[id as usize] = 2;
                } else if is_managed(t, id) {
                    state[id as usize] = 1;
                }
            }
            if temp_dir(id) {
                for c in t.children(id).filter(|&c| t.modified(c) > 0 && t.modified(c) + 7 * DAY < now) {
                    temp.push(Junk { reason: "Temporary, unchanged for 7+ days", item: t.item(c) });
                }
            }
            continue;
        }
        let c = CATEGORIES.iter().position(|&c| c == t.category(id)).unwrap_or(8);
        cats[c].0 += t.size(id);
        cats[c].1 += 1;
        files.push(id);
        if inherited == 0 && t.size(id) >= STALE_MIN_SIZE && t.modified(id) > 0 && t.modified(id) + 365 * DAY < now {
            stale.push(id);
        }
    }
    let by_size = |v: &mut Vec<NodeId>| v.sort_unstable_by_key(|&i| std::cmp::Reverse(t.size(i)));
    if files.len() > 20 {
        files.select_nth_unstable_by_key(20, |&i| std::cmp::Reverse(t.size(i)));
        files.truncate(20);
    }
    by_size(&mut files);
    by_size(&mut stale);
    for list in [&mut junk, &mut temp] {
        list.retain(|j| j.item.size > 0);
        list.sort_by_key(|j| std::cmp::Reverse(j.item.size));
    }
    let mut categories: Vec<_> = CATEGORIES.iter().zip(cats)
        .filter(|(_, c)| c.0 > 0)
        .map(|(&category, (size, files))| CategoryTotal { category, size, files })
        .collect();
    categories.sort_by_key(|c| std::cmp::Reverse(c.size));
    Insights {
        categories,
        top_folders: t.children_by_size(0).into_iter().filter(|&c| t.is_dir(c)).take(6).map(|i| t.item(i)).collect(),
        largest_files: files.into_iter().map(|i| t.item(i)).collect(),
        dev_junk: junk,
        temp,
        stale_total: stale.iter().map(|&i| t.size(i)).sum(),
        stale: stale.into_iter().take(200).map(|i| t.item(i)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::tests::{dir, file};

    #[test]
    fn finds_project_junk_but_not_installed_apps() {
        let project = |n: &str| dir(n, vec![file("package.json", 1)], vec![dir("node_modules", vec![file("x.js", 50)], vec![dir("pkg", vec![file("package.json", 1)], vec![dir("node_modules", vec![file("y.js", 5)], vec![])])])]);
        let t = Tree::build("C:\\".into(), dir("", vec![], vec![
            project("code"),
            dir("Program Files", vec![], vec![project("someapp")]),
            dir(".vscode", vec![], vec![project("extension")]),
            dir("resources", vec![], vec![project("app")]),
            dir("notes", vec![], vec![dir("target", vec![file("goals.txt", 9)], vec![])]),
        ]));
        let i = insights(&t, 1_000_000);
        assert_eq!(i.dev_junk.len(), 1, "{:?}", i.dev_junk);
        assert_eq!(i.dev_junk[0].item.size, 56);
        assert!(i.dev_junk[0].item.path.contains("code"));
    }

    #[test]
    fn stale_skips_system_folders() {
        let t = Tree::build("C:\\".into(), dir("", vec![file("old.iso", 200 << 20)], vec![dir("Windows", vec![file("old.dll", 200 << 20)], vec![])]));
        let i = insights(&t, 10_000_000);
        assert_eq!(i.stale.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["old.iso"]);
    }
}
