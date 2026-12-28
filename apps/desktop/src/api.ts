import { Channel, invoke } from "@tauri-apps/api/core";

// These mirror the Rust types in src-tauri/src/commands.rs and sizexone-core.
export type Category = "video" | "images" | "audio" | "archives" | "apps" | "documents" | "code" | "system" | "other";
export interface Drive { path: string; label: string; kind: "local" | "removable" | "network"; total: number; free: number }
export interface Item { id: number; name: string; path: string; size: number; modified: number; isDir: boolean; category: Category }
export interface Junk extends Item { reason: string }
export interface Insights {
  categories: { category: Category; size: number; files: number }[];
  topFolders: Item[]; largestFiles: Item[]; devJunk: Junk[]; temp: Junk[]; stale: Item[]; staleTotal: number;
}
export interface Segment { id: number | null; name: string; size: number; category: Category; modified: number; isDir: boolean; children: Segment[] }
export interface Details extends Item {
  logical: number; files: number; cloud: boolean; denied: boolean; blocked: string | null;
  ancestry: [number, string][]; children: Item[]; childCount: number;
}
export interface Tick { files: number; folders: number; bytes: number; denied: number }
export interface Scan { scanId: number; root: string; size: number; files: number; denied: number; seconds: number; historyError: string | null }
export interface Snapshot { id: string; root: string; takenAt: number; size: number; files: number; denied: number }
export interface Change { path: string; isDir: boolean; kind: "grew" | "shrank" | "new" | "deleted"; before: number; after: number; delta: number }
export interface Diff { before: number; after: number; delta: number; changes: Change[] }
export interface Recycled { removed: number[]; freed: number; failed: { id: number; path: string; reason: string }[]; size: number; files: number }

export const api = {
  drives: () => invoke<Drive[]>("list_drives"),
  initialPath: () => invoke<string | null>("initial_path"),
  pickFolder: () => invoke<string | null>("pick_folder"),
  scan: (path: string, tick: (t: Tick) => void) => {
    const onTick = new Channel<Tick>();
    onTick.onmessage = tick;
    return invoke<Scan | null>("start_scan", { path, onTick });
  },
  cancel: () => invoke<void>("cancel_scan"),
  insights: (scanId: number) => invoke<Insights>("get_insights", { scanId }),
  orbit: (scanId: number, id: number) => invoke<Segment>("get_orbit", { scanId, id }),
  details: (scanId: number, id: number) => invoke<Details>("get_details", { scanId, id }),
  search: (scanId: number, query: string) => invoke<Item[]>("search", { scanId, query }),
  snapshots: (root: string) => invoke<Snapshot[]>("list_snapshots", { root }),
  diff: (before: string, after: string) => invoke<Diff>("get_diff", { before, after }),
  reveal: (scanId: number, id: number) => invoke<void>("reveal", { scanId, id }),
  recycle: (scanId: number, ids: number[]) => invoke<Recycled>("recycle", { scanId, ids }),
};
