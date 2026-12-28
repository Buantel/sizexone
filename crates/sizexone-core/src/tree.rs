use crate::category::{category_of, CATEGORIES};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub type NodeId = u32;

pub const DIR: u8 = 1;
/// Cloud placeholder: listed here, but (partly) stored online.
pub const CLOUD: u8 = 2;
/// Moved to the Recycle Bin after the scan.
pub const REMOVED: u8 = 4;
/// Folder that could not be read.
pub const DENIED: u8 = 8;

/// What a scanner produces, before it is flattened into a [`Tree`].
#[derive(Default)]
pub struct RawDir {
    pub name: String,
    pub modified: u32,
    pub denied: bool,
    pub files: Vec<RawFile>,
    pub dirs: Vec<RawDir>,
}

pub struct RawFile {
    pub name: String,
    /// Bytes used on disk.
    pub size: u64,
    /// Length of the file.
    pub logical: u64,
    /// Minutes since the Unix epoch.
    pub modified: u32,
    pub cloud: bool,
}

/// Flat, breadth-first tree. The children of a node are contiguous and always
/// have larger ids than their parent, so totals need one reverse pass.
#[derive(Serialize, Deserialize, Clone)]
pub struct Tree {
    pub root_path: String,
    parent: Vec<u32>,
    first_child: Vec<u32>,
    child_count: Vec<u32>,
    name_off: Vec<u32>,
    name_len: Vec<u16>,
    names: String,
    size: Vec<u64>,
    logical: Vec<u64>,
    files: Vec<u32>,
    modified: Vec<u32>,
    category: Vec<u8>,
    flags: Vec<u8>,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    /// `None` for the merged "other items" wedge.
    pub id: Option<NodeId>,
    pub name: String,
    pub size: u64,
    pub category: &'static str,
    pub modified: u32,
    pub is_dir: bool,
    pub children: Vec<Segment>,
}

impl Tree {
    pub fn build(root_path: String, root: RawDir) -> Tree {
        let mut t = Tree {
            root_path,
            parent: vec![],
            first_child: vec![],
            child_count: vec![],
            name_off: vec![],
            name_len: vec![],
            names: String::new(),
            size: vec![],
            logical: vec![],
            files: vec![],
            modified: vec![],
            category: vec![],
            flags: vec![],
        };
        t.push_dir(0, &root);
        let mut queue = VecDeque::from([(0u32, root)]);
        while let Some((id, dir)) = queue.pop_front() {
            t.first_child[id as usize] = t.len() as u32;
            t.child_count[id as usize] = (dir.files.len() + dir.dirs.len()) as u32;
            for f in dir.files {
                let flags = if f.cloud { CLOUD } else { 0 };
                t.push(id, &f.name, f.size, f.logical, 1, f.modified, category_of(&f.name), flags);
            }
            for d in dir.dirs {
                let child = t.len() as u32;
                t.push_dir(id, &d);
                queue.push_back((child, d));
            }
        }
        t.aggregate();
        t
    }

    fn push_dir(&mut self, parent: u32, d: &RawDir) {
        let flags = DIR | if d.denied { DENIED } else { 0 };
        self.push(parent, &d.name, 0, 0, 0, d.modified, 8, flags);
    }

    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, parent: u32, name: &str, size: u64, logical: u64, files: u32, modified: u32, category: u8, flags: u8) {
        self.parent.push(parent);
        self.first_child.push(0);
        self.child_count.push(0);
        self.name_off.push(u32::try_from(self.names.len()).expect("name arena over 4 GB"));
        self.name_len.push(name.len() as u16);
        self.names.push_str(name);
        self.size.push(size);
        self.logical.push(logical);
        self.files.push(files);
        self.modified.push(modified);
        self.category.push(category);
        self.flags.push(flags);
    }

    /// Roll sizes, counts, latest change and dominant category up to the root.
    fn aggregate(&mut self) {
        let mut slot = vec![0u32; self.len()];
        let mut totals: Vec<[u64; CATEGORIES.len()]> = vec![];
        for (i, s) in slot.iter_mut().enumerate() {
            if self.flags[i] & DIR != 0 {
                *s = totals.len() as u32;
                totals.push([0; CATEGORIES.len()]);
            }
        }
        // A folder is as old as the newest file in it. Its own date also changes
        // when it is copied or tidied, so that only counts for empty folders.
        let own_dates = self.modified.clone();
        for i in 0..self.len() {
            if self.flags[i] & DIR != 0 {
                self.modified[i] = 0;
            }
        }
        for i in (0..self.len()).rev() {
            if self.files[i] == 0 {
                self.modified[i] = own_dates[i];
            }
            let own = if self.flags[i] & DIR != 0 {
                let by_cat = totals[slot[i] as usize];
                let top = (0..CATEGORIES.len()).rev().max_by_key(|&c| by_cat[c]).unwrap_or(8);
                self.category[i] = if self.size[i] == 0 { 8 } else { top as u8 };
                by_cat
            } else {
                let mut one = [0; CATEGORIES.len()];
                one[self.category[i] as usize] = self.size[i];
                one
            };
            if i == 0 {
                break;
            }
            let p = self.parent[i] as usize;
            self.size[p] += self.size[i];
            self.logical[p] += self.logical[i];
            self.files[p] += self.files[i];
            if self.files[i] > 0 {
                self.modified[p] = self.modified[p].max(self.modified[i]);
            }
            let into = &mut totals[slot[p] as usize];
            for c in 0..own.len() {
                into[c] += own[c];
            }
        }
    }

    pub fn len(&self) -> usize {
        self.parent.len()
    }
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }
    pub fn contains(&self, id: NodeId) -> bool {
        (id as usize) < self.len()
    }
    pub fn name(&self, id: NodeId) -> &str {
        let o = self.name_off[id as usize] as usize;
        &self.names[o..o + self.name_len[id as usize] as usize]
    }
    pub fn size(&self, id: NodeId) -> u64 {
        self.size[id as usize]
    }
    pub fn logical(&self, id: NodeId) -> u64 {
        self.logical[id as usize]
    }
    pub fn files(&self, id: NodeId) -> u32 {
        self.files[id as usize]
    }
    pub fn modified(&self, id: NodeId) -> u32 {
        self.modified[id as usize]
    }
    pub fn category(&self, id: NodeId) -> &'static str {
        CATEGORIES[self.category[id as usize] as usize]
    }
    pub fn has(&self, id: NodeId, flag: u8) -> bool {
        self.flags[id as usize] & flag != 0
    }
    pub fn is_dir(&self, id: NodeId) -> bool {
        self.has(id, DIR)
    }
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        (id != 0).then(|| self.parent[id as usize])
    }
    pub fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let first = self.first_child[id as usize];
        (first..first + self.child_count[id as usize]).filter(|&c| !self.has(c, REMOVED))
    }
    pub fn children_by_size(&self, id: NodeId) -> Vec<NodeId> {
        let mut v: Vec<_> = self.children(id).collect();
        v.sort_by_key(|&c| std::cmp::Reverse(self.size(c)));
        v
    }

    /// Ids from the root down to `id`, inclusive.
    pub fn ancestry(&self, id: NodeId) -> Vec<NodeId> {
        let mut v = vec![id];
        while let Some(p) = self.parent(v[v.len() - 1]) {
            v.push(p);
        }
        v.reverse();
        v
    }

    pub fn path(&self, id: NodeId) -> String {
        let mut p = self.root_path.clone();
        for n in self.ancestry(id).into_iter().skip(1) {
            if !p.ends_with(['\\', '/']) {
                p.push(std::path::MAIN_SEPARATOR);
            }
            p.push_str(self.name(n));
        }
        p
    }

    /// Drop a node from all totals, for example after it went to the Recycle Bin.
    pub fn remove(&mut self, id: NodeId) {
        if id == 0 || self.has(id, REMOVED) {
            return;
        }
        let i = id as usize;
        let (size, logical, files) = (self.size[i], self.logical[i], self.files[i]);
        let mut at = id;
        while let Some(p) = self.parent(at) {
            self.size[p as usize] -= size;
            self.logical[p as usize] -= logical;
            self.files[p as usize] -= files;
            at = p;
        }
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            stack.extend(self.children(n));
            self.flags[n as usize] |= REMOVED;
        }
    }

    /// The part of the tree that is worth drawing around `id`.
    pub fn orbit(&self, id: NodeId, depth: u32) -> Segment {
        let min = (self.size(id) / 400).max(1);
        self.segment(id, depth, min)
    }

    fn segment(&self, id: NodeId, depth: u32, min: u64) -> Segment {
        let mut children = vec![];
        if depth > 0 {
            let (mut rest, mut hidden) = (0u64, 0u32);
            for c in self.children_by_size(id) {
                if self.size(c) >= min {
                    children.push(self.segment(c, depth - 1, min));
                } else {
                    rest += self.size(c);
                    hidden += 1;
                }
            }
            if rest >= min {
                children.push(Segment {
                    id: None,
                    name: format!("{hidden} smaller items"),
                    size: rest,
                    category: "other",
                    modified: 0,
                    is_dir: false,
                    children: vec![],
                });
            }
        }
        Segment {
            id: Some(id),
            name: if id == 0 { self.root_path.clone() } else { self.name(id).to_string() },
            size: self.size(id),
            category: self.category(id),
            modified: self.modified(id),
            is_dir: self.is_dir(id),
            children,
        }
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<NodeId> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return vec![];
        }
        let mut hits: Vec<NodeId> = (1..self.len() as u32)
            .filter(|&i| !self.has(i, REMOVED) && self.name(i).to_lowercase().contains(&q))
            .collect();
        hits.sort_by_key(|&i| std::cmp::Reverse(self.size(i)));
        hits.truncate(limit);
        hits
    }

    /// Copy that keeps folders and files of at least `min_file` bytes. Folder
    /// totals still include what was left out.
    pub fn pruned(&self, min_file: u64) -> Tree {
        let mut t = Tree { root_path: self.root_path.clone(), ..Tree::build(String::new(), RawDir::default()) };
        t.copy_node(0, self, 0);
        let mut queue = VecDeque::from([(0u32, 0u32)]);
        while let Some((new, old)) = queue.pop_front() {
            let first = t.len() as u32;
            for c in self.children(old).filter(|&c| self.is_dir(c) || self.size(c) >= min_file) {
                let id = t.len() as u32;
                t.push(new, self.name(c), 0, 0, 0, 0, 8, 0);
                t.copy_node(id, self, c);
                if self.is_dir(c) {
                    queue.push_back((id, c));
                }
            }
            t.first_child[new as usize] = first;
            t.child_count[new as usize] = t.len() as u32 - first;
        }
        t
    }

    fn copy_node(&mut self, id: NodeId, from: &Tree, old: NodeId) {
        let (i, o) = (id as usize, old as usize);
        self.size[i] = from.size[o];
        self.logical[i] = from.logical[o];
        self.files[i] = from.files[o];
        self.modified[i] = from.modified[o];
        self.category[i] = from.category[o];
        self.flags[i] = from.flags[o];
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn file(name: &str, size: u64) -> RawFile {
        RawFile { name: name.into(), size, logical: size, modified: 100, cloud: false }
    }
    pub fn dir(name: &str, files: Vec<RawFile>, dirs: Vec<RawDir>) -> RawDir {
        RawDir { name: name.into(), files, dirs, ..Default::default() }
    }
    fn sample() -> Tree {
        Tree::build(
            "C:\\r".into(),
            dir("", vec![file("a.mp4", 100)], vec![dir("sub", vec![file("b.zip", 40), file("c.txt", 2)], vec![dir("deep", vec![file("d.rs", 8)], vec![])])]),
        )
    }
    fn find(t: &Tree, name: &str) -> NodeId {
        (0..t.len() as u32).find(|&i| t.name(i) == name).unwrap()
    }

    #[test]
    fn totals_roll_up() {
        let t = sample();
        assert_eq!((t.size(0), t.files(0)), (150, 4));
        assert_eq!(t.size(find(&t, "sub")), 50);
        assert_eq!(t.category(0), "video");
        assert_eq!(t.category(find(&t, "sub")), "archives");
        assert_eq!(t.modified(0), 100);
    }

    #[test]
    fn folder_age_comes_from_its_files() {
        let at = |d: RawDir| RawDir { modified: 900, ..d };
        let t = Tree::build("r".into(), at(dir("", vec![], vec![at(dir("full", vec![file("f", 1)], vec![])), at(dir("empty", vec![], vec![]))])));
        assert_eq!((t.modified(0), t.modified(find(&t, "full")), t.modified(find(&t, "empty"))), (100, 100, 900));
    }

    #[test]
    fn remove_updates_ancestors_once() {
        let mut t = sample();
        let (deep, sub) = (find(&t, "deep"), find(&t, "sub"));
        t.remove(deep);
        t.remove(deep);
        assert_eq!((t.size(sub), t.size(0), t.files(0)), (42, 142, 3));
        t.remove(sub);
        assert_eq!((t.size(0), t.files(0)), (100, 1));
        assert!(t.search("b.zip", 5).is_empty());
    }

    #[test]
    fn pruning_keeps_folder_totals() {
        let p = sample().pruned(10);
        assert_eq!((p.size(0), p.files(0)), (150, 4));
        assert_eq!(p.size(find(&p, "deep")), 8);
        assert!(p.search("c.txt", 5).is_empty());
        assert_eq!(p.children(find(&p, "sub")).count(), 2);
    }

    #[test]
    fn orbit_merges_small_items_without_losing_bytes() {
        let files = (0..1000).map(|i| file(&format!("{i}"), 1)).chain([file("big", 9000)]).collect();
        let o = Tree::build("r".into(), dir("", files, vec![])).orbit(0, 3);
        assert_eq!(o.children.len(), 2);
        assert_eq!(o.children[1].id, None);
        assert_eq!(o.children.iter().map(|c| c.size).sum::<u64>(), 10000);
    }
}
