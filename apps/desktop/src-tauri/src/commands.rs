use crate::system::{self, Drive};
use serde::Serialize;
use sizexone_core::{diff, insights, Diff, Insights, Item, NodeId, Segment, Tree, CLOUD, DENIED, REMOVED};
use sizexone_scan::{scan, Progress};
use sizexone_store::{SnapshotMeta, Store};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::ipc::Channel;
use tauri::{AppHandle, State, Window};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type Res<T> = Result<T, String>;

struct Loaded {
    /// Node ids are only valid for the scan they came from.
    scan_id: u64,
    tree: Tree,
}

pub struct AppState {
    current: RwLock<Option<Loaded>>,
    running: Mutex<Option<Arc<Progress>>>,
}

impl AppState {
    pub fn new() -> Self {
        AppState { current: RwLock::new(None), running: Mutex::new(None) }
    }

    fn read<T>(&self, scan_id: u64, f: impl FnOnce(&Tree) -> Res<T>) -> Res<T> {
        let guard = self.current.read().map_err(text)?;
        match guard.as_ref() {
            Some(l) if l.scan_id == scan_id => f(&l.tree),
            _ => Err("That scan is no longer loaded".into()),
        }
    }
}

fn text(e: impl ToString) -> String {
    e.to_string()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn store() -> Res<Store> {
    Store::open(system::data_dir().join("snapshots")).map_err(text)
}

fn live(t: &Tree, id: NodeId) -> Res<NodeId> {
    if t.contains(id) && !t.has(id, REMOVED) { Ok(id) } else { Err("That item is gone".into()) }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScanTick {
    files: u64,
    folders: u64,
    bytes: u64,
    denied: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    scan_id: u64,
    root: String,
    size: u64,
    files: u32,
    denied: u64,
    seconds: f64,
    /// Set when the scan worked but could not be added to the history.
    history_error: Option<String>,
}

#[tauri::command(async)]
pub fn list_drives() -> Vec<Drive> {
    system::drives()
}

/// Folder given on the command line: `sizexone.exe D:\Photos`.
#[tauri::command]
pub fn initial_path() -> Option<String> {
    std::env::args().nth(1).filter(|p| Path::new(p).is_dir())
}

#[tauri::command(async)]
pub fn pick_folder(app: AppHandle) -> Option<String> {
    let folder = app.dialog().file().blocking_pick_folder()?;
    Some(folder.into_path().ok()?.to_string_lossy().into_owned())
}

/// Returns `None` when the scan was cancelled.
#[tauri::command(async)]
pub fn start_scan(state: State<AppState>, path: String, on_tick: Channel<ScanTick>) -> Res<Option<ScanResult>> {
    let progress = Arc::new(Progress::default());
    {
        let mut running = state.running.lock().map_err(text)?;
        if running.is_some() {
            return Err("A scan is already running".into());
        }
        *running = Some(progress.clone());
    }
    let start = std::time::Instant::now();
    let done = std::thread::scope(|s| {
        let job = s.spawn(|| scan(Path::new(&path), &progress));
        while !job.is_finished() {
            let _ = on_tick.send(ScanTick {
                files: progress.files.load(Relaxed),
                folders: progress.folders.load(Relaxed),
                bytes: progress.bytes.load(Relaxed),
                denied: progress.denied.load(Relaxed),
            });
            std::thread::sleep(Duration::from_millis(80));
        }
        job.join()
    });
    *state.running.lock().map_err(text)? = None;
    let tree = match done.map_err(|_| "The scan crashed".to_string())? {
        Ok(Some(t)) => t,
        Ok(None) => return Ok(None),
        Err(e) => return Err(format!("Cannot scan {path}: {e}")),
    };
    let (scan_id, denied) = (now_ms(), progress.denied.load(Relaxed));
    let seconds = start.elapsed().as_secs_f64();
    let history_error = store().and_then(|s| s.save(&tree, scan_id, denied).map_err(text)).err();
    let result = ScanResult { scan_id, root: tree.root_path.clone(), size: tree.size(0), files: tree.files(0), denied, seconds, history_error };
    *state.current.write().map_err(text)? = Some(Loaded { scan_id, tree });
    Ok(Some(result))
}

#[tauri::command]
pub fn cancel_scan(state: State<AppState>) {
    if let Ok(Some(p)) = state.running.lock().as_deref() {
        p.cancel.store(true, Relaxed);
    }
}

#[tauri::command(async)]
pub fn get_insights(state: State<AppState>, scan_id: u64) -> Res<Insights> {
    state.read(scan_id, |t| Ok(insights(t, (now_ms() / 60_000) as u32)))
}

#[tauri::command(async)]
pub fn get_orbit(state: State<AppState>, scan_id: u64, id: NodeId) -> Res<Segment> {
    state.read(scan_id, |t| Ok(t.orbit(live(t, id)?, 5)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    #[serde(flatten)]
    item: Item,
    logical: u64,
    files: u32,
    cloud: bool,
    denied: bool,
    /// Why this item can't be queued for cleanup, if it can't.
    blocked: Option<&'static str>,
    ancestry: Vec<(NodeId, String)>,
    children: Vec<Item>,
    child_count: usize,
}

fn blocked(t: &Tree, id: NodeId, p: &sizexone_core::protect::Protected) -> Option<&'static str> {
    let path = PathBuf::from(t.path(id));
    if id == 0 {
        Some("This is the folder you scanned")
    } else if system::is_protected(p, &path) {
        Some("Protected: Windows or your profile needs this")
    } else if !system::has_recycle_bin(&path) {
        Some("This drive has no Recycle Bin")
    } else {
        None
    }
}

#[tauri::command(async)]
pub fn get_details(state: State<AppState>, scan_id: u64, id: NodeId) -> Res<Details> {
    state.read(scan_id, |t| {
        live(t, id)?;
        let kids = t.children_by_size(id);
        Ok(Details {
            item: t.item(id),
            logical: t.logical(id),
            files: t.files(id),
            cloud: t.has(id, CLOUD),
            denied: t.has(id, DENIED),
            blocked: blocked(t, id, &system::protected()),
            ancestry: t.ancestry(id).into_iter().map(|a| (a, if a == 0 { t.root_path.clone() } else { t.name(a).into() })).collect(),
            child_count: kids.len(),
            children: kids.into_iter().take(100).map(|c| t.item(c)).collect(),
        })
    })
}

#[tauri::command(async)]
pub fn search(state: State<AppState>, scan_id: u64, query: String) -> Res<Vec<Item>> {
    state.read(scan_id, |t| Ok(t.search(&query, 40).into_iter().map(|i| t.item(i)).collect()))
}

#[tauri::command(async)]
pub fn list_snapshots(root: String) -> Res<Vec<SnapshotMeta>> {
    store()?.list(&root).map_err(text)
}

#[tauri::command(async)]
pub fn get_diff(before: String, after: String) -> Res<Diff> {
    let s = store()?;
    let mut d = diff(&s.load(&before).map_err(text)?, &s.load(&after).map_err(text)?, sizexone_store::MIN_FILE);
    d.changes.truncate(300);
    Ok(d)
}

#[tauri::command(async)]
pub fn reveal(app: AppHandle, state: State<AppState>, scan_id: u64, id: NodeId) -> Res<()> {
    let path = state.read(scan_id, |t| Ok(t.path(live(t, id)?)))?;
    app.opener().reveal_item_in_dir(path).map_err(text)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recycled {
    removed: Vec<NodeId>,
    freed: u64,
    failed: Vec<Failure>,
    size: u64,
    files: u32,
}

#[derive(Serialize)]
pub struct Failure {
    id: NodeId,
    path: String,
    reason: String,
}

/// The UI sends ids, never paths: only items from the loaded scan can be moved,
/// and every one is checked again here.
#[tauri::command(async)]
pub fn recycle(window: Window, state: State<AppState>, scan_id: u64, ids: Vec<NodeId>) -> Res<Recycled> {
    let protected = system::protected();
    let mut failed = vec![];
    let picked: Vec<(NodeId, PathBuf)> = state.read(scan_id, |t| {
        let mut ok = vec![];
        for &id in &ids {
            if live(t, id).is_err() || t.ancestry(id).iter().any(|a| *a != id && ids.contains(a)) {
                continue; // already covered by a parent folder in the list
            }
            let path = PathBuf::from(t.path(id));
            let reason = blocked(t, id, &protected).map(String::from).or_else(|| match path.symlink_metadata() {
                Ok(m) if m.is_symlink() || m.is_dir() != t.is_dir(id) => Some("It changed since the scan".into()),
                Ok(_) => None,
                Err(e) => Some(e.to_string()),
            });
            match reason {
                Some(reason) => failed.push(Failure { id, path: t.path(id), reason }),
                None => ok.push((id, path)),
            }
        }
        Ok(ok)
    })?;
    if !picked.is_empty() {
        let owner = window.hwnd().map_or(0, |h| h.0 as isize);
        let outcome = system::recycle(picked.iter().map(|p| p.1.clone()).collect(), owner);
        let why = outcome.err().unwrap_or_else(|| "Windows left it in place; it may be in use".into());
        let mut guard = state.current.write().map_err(text)?;
        let tree = match guard.as_mut() {
            Some(l) if l.scan_id == scan_id => &mut l.tree,
            _ => return Err("A new scan replaced this one. Check the Recycle Bin for the items you moved.".into()),
        };
        let (mut removed, mut freed) = (vec![], 0);
        for (id, path) in picked {
            if path.symlink_metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                freed += tree.size(id);
                tree.remove(id);
                removed.push(id);
            } else {
                failed.push(Failure { id, path: tree.path(id), reason: why.clone() });
            }
        }
        return Ok(Recycled { removed, freed, failed, size: tree.size(0), files: tree.files(0) });
    }
    state.read(scan_id, |t| Ok(Recycled { removed: vec![], freed: 0, failed, size: t.size(0), files: t.files(0) }))
}
