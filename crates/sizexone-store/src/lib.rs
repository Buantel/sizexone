//! Scan history: one compressed file per scan, with a small readable header.
use serde::{Deserialize, Serialize};
use sizexone_core::Tree;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

const MAGIC: &[u8; 4] = b"SXS1";
const KEEP_PER_ROOT: usize = 10;
/// Smaller files are only kept as part of their folder's total.
pub const MIN_FILE: u64 = 1 << 20;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotMeta {
    pub id: String,
    pub root: String,
    /// Milliseconds since the Unix epoch.
    pub taken_at: u64,
    pub size: u64,
    pub files: u32,
    pub denied: u64,
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn open(dir: PathBuf) -> io::Result<Store> {
        fs::create_dir_all(&dir)?;
        Ok(Store { dir })
    }

    fn file(&self, id: &str) -> io::Result<PathBuf> {
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "bad snapshot id"));
        }
        Ok(self.dir.join(format!("{id}.sxsnap")))
    }

    pub fn save(&self, tree: &Tree, taken_at: u64, denied: u64) -> io::Result<SnapshotMeta> {
        let meta = SnapshotMeta {
            id: taken_at.to_string(),
            root: tree.root_path.clone(),
            taken_at,
            size: tree.size(0),
            files: tree.files(0),
            denied,
        };
        let path = self.file(&meta.id)?;
        let partial = path.with_extension("partial");
        let header = serde_json::to_vec(&meta)?;
        let mut out = BufWriter::new(File::create(&partial)?);
        out.write_all(MAGIC)?;
        out.write_all(&(header.len() as u32).to_le_bytes())?;
        out.write_all(&header)?;
        let mut z = zstd::Encoder::new(out, 3)?;
        z.include_checksum(true)?;
        z.write_all(&postcard::to_stdvec(&tree.pruned(MIN_FILE)).map_err(io::Error::other)?)?;
        z.finish()?.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        fs::rename(&partial, &path)?;
        for old in self.list(&meta.root)?.into_iter().skip(KEEP_PER_ROOT) {
            fs::remove_file(self.file(&old.id)?)?;
        }
        Ok(meta)
    }

    fn header(r: &mut impl Read) -> io::Result<SnapshotMeta> {
        let mut head = [0u8; 8];
        r.read_exact(&mut head)?;
        let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        if &head[..4] != MAGIC || len > 1 << 20 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "not a SizeXOne snapshot"));
        }
        let mut json = vec![0; len as usize];
        r.read_exact(&mut json)?;
        Ok(serde_json::from_slice(&json)?)
    }

    /// Snapshots of one root, newest first. Unreadable files are skipped.
    pub fn list(&self, root: &str) -> io::Result<Vec<SnapshotMeta>> {
        let mut all: Vec<_> = fs::read_dir(&self.dir)?
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "sxsnap"))
            .filter_map(|e| Self::header(&mut BufReader::new(File::open(e.path()).ok()?)).ok())
            .filter(|m| m.root.to_lowercase() == root.to_lowercase())
            .collect();
        all.sort_by_key(|m| std::cmp::Reverse(m.taken_at));
        Ok(all)
    }

    pub fn load(&self, id: &str) -> io::Result<Tree> {
        let mut r = BufReader::new(File::open(self.file(id)?)?);
        Self::header(&mut r)?;
        postcard::from_bytes(&zstd::decode_all(r)?).map_err(io::Error::other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sizexone_core::{RawDir, RawFile};

    fn tree(root: &str) -> Tree {
        let file = |name: &str, size| RawFile { name: name.into(), size, logical: size, modified: 1, cloud: false };
        Tree::build(root.into(), RawDir { files: vec![file("big", 5 << 20), file("small", 10)], ..Default::default() })
    }

    #[test]
    fn round_trip_retention_and_ids() {
        let tmp = tempfile::tempdir().unwrap();
        let s = Store::open(tmp.path().into()).unwrap();
        s.save(&tree("D:\\"), 1, 0).unwrap();
        for i in 100..115 {
            s.save(&tree("C:\\"), i, 2).unwrap();
        }
        let list = s.list("c:\\").unwrap();
        assert_eq!((list.len(), list[0].taken_at, list[9].taken_at), (10, 114, 105));
        assert_eq!(s.list("D:\\").unwrap().len(), 1);
        let t = s.load(&list[0].id).unwrap();
        assert_eq!((t.size(0), t.len()), ((5 << 20) + 10, 2));
        assert!(s.load("..\\x").is_err());
    }

    #[test]
    fn damaged_snapshot_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let s = Store::open(tmp.path().into()).unwrap();
        s.save(&tree("C:\\"), 7, 0).unwrap();
        let p = tmp.path().join("7.sxsnap");
        let mut b = fs::read(&p).unwrap();
        let n = b.len();
        b[n - 6] ^= 0xff;
        fs::write(&p, b).unwrap();
        assert!(s.load("7").is_err());
    }
}
