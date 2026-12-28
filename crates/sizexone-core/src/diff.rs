use crate::{NodeId, Tree};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    Grew,
    Shrank,
    New,
    Deleted,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub path: String,
    pub is_dir: bool,
    pub kind: ChangeKind,
    pub before: u64,
    pub after: u64,
    pub delta: i64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Diff {
    pub before: u64,
    pub after: u64,
    pub delta: i64,
    /// Changes that never overlap: no byte is counted under two entries.
    pub changes: Vec<Change>,
}

fn delta(before: u64, after: u64) -> i64 {
    after as i64 - before as i64
}

pub fn diff(old: &Tree, new: &Tree, min: u64) -> Diff {
    let mut changes = vec![];
    let mut stack: Vec<(NodeId, NodeId)> = vec![(0, 0)];
    while let Some((o, n)) = stack.pop() {
        let mut rest = delta(old.size(o), new.size(n));
        let mut old_kids: HashMap<(String, bool), NodeId> =
            old.children(o).map(|c| ((old.name(c).to_lowercase(), old.is_dir(c)), c)).collect();
        for c in new.children(n) {
            let after = new.size(c);
            match old_kids.remove(&(new.name(c).to_lowercase(), new.is_dir(c))) {
                Some(oc) => {
                    let before = old.size(oc);
                    let d = delta(before, after);
                    if new.is_dir(c) {
                        // Large moves can cancel out, so look inside every folder.
                        stack.push((oc, c));
                        rest -= d;
                    } else if d.unsigned_abs() >= min {
                        rest -= d;
                        changes.push(change(new, c, before, after));
                    }
                }
                None if after >= min => {
                    rest -= after as i64;
                    changes.push(Change { kind: ChangeKind::New, ..change(new, c, 0, after) });
                }
                None => {}
            }
        }
        for oc in old_kids.into_values().filter(|&c| old.size(c) >= min) {
            rest += old.size(oc) as i64;
            changes.push(Change { kind: ChangeKind::Deleted, ..change(old, oc, old.size(oc), 0) });
        }
        // Whatever is left comes from many small files directly in this folder.
        if rest.unsigned_abs() >= min {
            let after = new.size(n);
            changes.push(change(new, n, (after as i64 - rest).max(0) as u64, after));
        }
    }
    changes.sort_by_key(|c| std::cmp::Reverse(c.delta.unsigned_abs()));
    let (before, after) = (old.size(0), new.size(0));
    Diff { before, after, delta: delta(before, after), changes }
}

fn change(t: &Tree, id: NodeId, before: u64, after: u64) -> Change {
    Change {
        path: t.path(id),
        is_dir: t.is_dir(id),
        kind: if after >= before { ChangeKind::Grew } else { ChangeKind::Shrank },
        before,
        after,
        delta: delta(before, after),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::tests::{dir, file};

    #[test]
    fn changes_do_not_overlap_and_add_up() {
        let old = Tree::build("r".into(), dir("", vec![file("same", 50), file("grow", 10)], vec![dir("gone", vec![file("x", 30)], vec![]), dir("Keep", vec![file("k", 5)], vec![])]));
        let new = Tree::build("r".into(), dir("", vec![file("same", 50), file("grow", 40)], vec![dir("fresh", vec![file("y", 70)], vec![]), dir("keep", vec![file("k", 25)], vec![])]));
        let d = diff(&old, &new, 1);
        assert_eq!(d.changes.iter().map(|c| c.delta).sum::<i64>(), d.delta);
        let mut got: Vec<_> = d.changes.iter().map(|c| (c.delta, c.kind)).collect();
        got.sort_by_key(|c| c.0);
        assert_eq!(got, [(-30, ChangeKind::Deleted), (20, ChangeKind::Grew), (30, ChangeKind::Grew), (70, ChangeKind::New)]);
    }

    #[test]
    fn finds_changes_that_cancel_out() {
        let old = Tree::build("r".into(), dir("", vec![], vec![dir("d", vec![file("a", 100)], vec![])]));
        let new = Tree::build("r".into(), dir("", vec![], vec![dir("d", vec![file("b", 100)], vec![])]));
        let d = diff(&old, &new, 1);
        assert_eq!((d.delta, d.changes.len()), (0, 2));
    }
}
