import { useCallback, useEffect, useRef, useState } from "react";
import { api, type Details, type Drive, type Insights, type Item, type Recycled, type Scan, type Segment, type Snapshot, type Tick, type Diff as DiffData } from "./api";
import { age, bytes, CATEGORY, count, files, percent, signed } from "./format";
import { Orbit } from "./Orbit";

type View = "home" | "orbit" | "diff" | "queue";
const NAV: [View, string, string][] = [["home", "⌂", "Home"], ["orbit", "◎", "Orbit"], ["diff", "⇄", "Diff"], ["queue", "☰", "Queue"]];

export function App() {
  const [drives, setDrives] = useState<Drive[]>([]);
  const [scan, setScan] = useState<Scan | null>(null);
  const [tick, setTick] = useState<Tick | null>(null);
  const [target, setTarget] = useState("");
  const [view, setView] = useState<View>("home");
  const [insights, setInsights] = useState<Insights | null>(null);
  const [snapshots, setSnapshots] = useState<Snapshot[]>([]);
  const [lastDiff, setLastDiff] = useState<DiffData | null>(null);
  const [focus, setFocus] = useState(0);
  const [segment, setSegment] = useState<Segment | null>(null);
  const [selected, setSelected] = useState(0);
  const [details, setDetails] = useState<Details | null>(null);
  const [queue, setQueue] = useState<Item[]>([]);
  const [palette, setPalette] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [version, setVersion] = useState(0); // bumps after items were recycled
  const [theme, setTheme] = useState(() => localStorage.getItem("theme") ?? "dark");

  const fail = useCallback((e: unknown) => setNotice(String(e)), []);
  const loadDrives = useCallback(() => { api.drives().then(setDrives, fail); }, [fail]);

  useEffect(loadDrives, [loadDrives]);
  useEffect(() => { document.documentElement.dataset.theme = theme; localStorage.setItem("theme", theme); }, [theme]);

  useEffect(() => {
    if (!scan) return;
    let live = true;
    api.insights(scan.scanId).then((i) => live && setInsights(i), fail);
    return () => { live = false; };
  }, [scan?.scanId, version, fail]);

  useEffect(() => {
    if (!scan) return;
    let live = true;
    api.orbit(scan.scanId, focus).then((s) => live && setSegment(s), fail);
    return () => { live = false; };
  }, [scan?.scanId, focus, version, fail]);

  useEffect(() => {
    if (!scan) return;
    let live = true;
    api.details(scan.scanId, selected).then((d) => live && setDetails(d), fail);
    return () => { live = false; };
  }, [scan?.scanId, selected, version, fail]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "k") { e.preventDefault(); if (scan) setPalette((p) => !p); }
      if (e.key === "Escape") setPalette(false);
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, [scan]);

  const run = async (path: string) => {
    setNotice(null);
    setTarget(path);
    setTick({ files: 0, folders: 0, bytes: 0, denied: 0 });
    try {
      const result = await api.scan(path, setTick);
      if (result) {
        setInsights(null); setSegment(null); setDetails(null); setLastDiff(null); setSnapshots([]);
        setFocus(0); setSelected(0); setQueue([]); setView("home");
        setScan(result);
        if (result.historyError) setNotice(`The scan worked, but couldn't be saved to history: ${result.historyError}`);
        const list = await api.snapshots(result.root);
        setSnapshots(list);
        if (list.length > 1) setLastDiff(await api.diff(list[1].id, list[0].id));
      }
    } catch (e) { fail(e); } finally { setTick(null); loadDrives(); }
  };
  const opened = useRef(false);
  useEffect(() => {
    if (opened.current) return;
    opened.current = true;
    api.initialPath().then((p) => { if (p) run(p); }, fail);
  });
  const pick = () => api.pickFolder().then((p) => { if (p) run(p); }, fail);

  const go = (id: number, isDir: boolean) => {
    const parent = details?.ancestry.at(-2)?.[0] ?? 0;
    setSelected(id);
    if (isDir) setFocus(id);
    else if (details?.id === id) setFocus(parent);
    setView("orbit");
  };
  const show = async (item: Item) => {
    if (item.isDir) return go(item.id, true);
    const d = await api.details(scan!.scanId, item.id).catch(fail);
    if (!d) return;
    setFocus(d.ancestry.at(-2)?.[0] ?? 0);
    setSelected(item.id);
    setView("orbit");
  };
  const up = () => {
    if (!segment || segment.id === 0 || !scan) return;
    api.details(scan.scanId, focus).then((d) => { const p = d.ancestry.at(-2)?.[0] ?? 0; setFocus(p); setSelected(p); }, fail);
  };

  const enqueue = async (items: Item[]) => {
    const checked = await Promise.all(items.map((i) => api.details(scan!.scanId, i.id).catch(() => null)));
    const allowed = items.filter((_, n) => checked[n] && !checked[n]!.blocked);
    const refused = checked.find((c) => c?.blocked);
    if (refused) setNotice(`${refused.name} was not added. ${refused.blocked}.`);
    setQueue((q) => {
      const all = new Map([...q, ...allowed].map((i) => [i.id, i]));
      // Drop anything that sits inside another queued folder, so sizes add up.
      const dirs = [...all.values()].filter((i) => i.isDir).map((i) => i.path + "\\");
      return [...all.values()].filter((i) => !dirs.some((d) => i.path.startsWith(d)));
    });
  };

  const recycled = (r: Recycled) => {
    setScan((s) => s && { ...s, size: r.size, files: r.files });
    setQueue((q) => q.filter((i) => !r.removed.includes(i.id)));
    // The item on screen may be the one that is now gone.
    setFocus(0); setSelected(0);
    setVersion((v) => v + 1);
    loadDrives();
  };

  if (tick) return <Scanning path={target} tick={tick} onCancel={() => api.cancel()} />;
  if (!scan) return <Start drives={drives} notice={notice} onScan={run} onPick={pick} />;

  const drive = drives.find((d) => scan.root.toLowerCase().startsWith(d.path.toLowerCase()));
  const queued = queue.reduce((n, i) => n + i.size, 0);
  return (
    <div className="app">
      <header>
        <span className="brand"><i />SizeXOne</span>
        <select aria-label="Scan a drive or folder" value="" onChange={(e) => (e.target.value === "+" ? pick() : run(e.target.value))}>
          <option value="" disabled>{scan.root}</option>
          {drives.map((d) => <option key={d.path} value={d.path}>{d.path} {d.label}</option>)}
          <option value="+">Choose a folder…</option>
        </select>
        <button onClick={() => run(scan.root)}>Rescan</button>
        <span className="grow" />
        <button className="find" onClick={() => setPalette(true)}>Find a file or folder <kbd>Ctrl K</kbd></button>
        <button aria-label="Switch between light and dark" onClick={() => setTheme(theme === "dark" ? "light" : "dark")}>{theme === "dark" ? "☾" : "☀"}</button>
      </header>
      <nav aria-label="Screens">
        {NAV.map(([id, icon, label]) => (
          <button key={id} aria-current={view === id ? "page" : undefined} onClick={() => setView(id)}>
            <span aria-hidden>{icon}</span>{label}
            {id === "queue" && queue.length > 0 && <b className="badge">{queue.length}</b>}
          </button>
        ))}
      </nav>
      <main>
        {notice && <div className="notice" role="status">{notice}<button aria-label="Dismiss" onClick={() => setNotice(null)}>✕</button></div>}
        {view === "home" && (insights ? <Home scan={scan} data={insights} diff={lastDiff} since={snapshots[1]} onShow={show} onQueue={async (items) => { await enqueue(items); setView("queue"); }} onDiff={() => setView("diff")} /> : <p className="empty">Working out what's using your space…</p>)}
        {view === "orbit" && segment && (
          <>
            <Crumbs details={details} onGo={(id) => go(id, true)} />
            <Orbit data={segment} selected={selected} onSelect={setSelected} onZoom={(id) => go(id, true)} onUp={up} onQueue={() => details && enqueue([details])} />
          </>
        )}
        {view === "diff" && <Diff snapshots={snapshots} onError={fail} />}
        {view === "queue" && <Queue scanId={scan.scanId} items={queue} onRemove={(id) => setQueue((q) => q.filter((i) => i.id !== id))} onDone={recycled} />}
      </main>
      {view === "orbit" && details && (
        <Rail d={details} queued={queue.some((i) => i.id === details.id)} onShow={show} onQueue={() => enqueue([details])} onReveal={() => api.reveal(scan.scanId, details.id).catch(fail)} />
      )}
      <footer>
        <div className="strata" role="img" aria-label={insights?.categories.map((c) => `${CATEGORY[c.category].label} ${bytes(c.size)}`).join(", ")}>
          {insights?.categories.map((c) => <i key={c.category} title={`${CATEGORY[c.category].label}: ${bytes(c.size)}`} style={{ flexGrow: c.size, background: CATEGORY[c.category].color }} />)}
        </div>
        <span>{scan.root}</span>
        <span><b>{bytes(scan.size)}</b> in {files(scan.files)}</span>
        <span>scanned in {scan.seconds.toFixed(1)} s</span>
        {scan.denied > 0 && <span className="warn" title="Windows didn't let SizeXOne read these, so their size is missing from the totals.">{count(scan.denied)} unreadable</span>}
        {queued > 0 && <span className="accent">{bytes(queued)} queued</span>}
        <span className="grow" />
        {drive && <span>{drive.path} {bytes(drive.free)} free of {bytes(drive.total)}</span>}
      </footer>
      {palette && <Palette scanId={scan.scanId} onClose={() => setPalette(false)} onPick={(i) => { setPalette(false); show(i); }} />}
    </div>
  );
}

function Start({ drives, notice, onScan, onPick }: { drives: Drive[]; notice: string | null; onScan: (p: string) => void; onPick: () => void }) {
  return (
    <div className="start">
      <span className="brand big"><i />SizeXOne</span>
      <h1>What do you want to look at?</h1>
      {notice && <div className="notice" role="alert">{notice}</div>}
      <div className="drives">
        {drives.map((d) => {
          const used = d.total - d.free;
          return (
            <button key={d.path} className="drive" onClick={() => onScan(d.path)}>
              <b>{d.path} <small>{d.label || d.kind}</small></b>
              <span className="meter"><i className={used / d.total > 0.9 ? "full" : ""} style={{ width: percent(used, d.total) }} /></span>
              <span>{bytes(d.free)} free of {bytes(d.total)}</span>
            </button>
          );
        })}
        <button className="drive pick" onClick={onPick}><b>Choose a folder…</b><span>Scan just one part of a drive</span></button>
      </div>
      <p className="muted">Everything stays on this computer. Scanning only reads names, sizes and dates.</p>
    </div>
  );
}

function Scanning({ path, tick, onCancel }: { path: string; tick: Tick; onCancel: () => void }) {
  return (
    <div className="start" aria-busy="true">
      <div className="pulse" aria-hidden><i /><i /><i /></div>
      <h1>{bytes(tick.bytes)}</h1>
      <p>{count(tick.files)} files in {count(tick.folders)} folders so far</p>
      <p className="muted">{path}</p>
      <button autoFocus onClick={onCancel}>Cancel</button>
    </div>
  );
}

function Row({ item, whole, note, onClick }: { item: Item; whole: number; note?: string; onClick: () => void }) {
  return (
    <button className="row" onClick={onClick} title={item.path}>
      <i className="bar" style={{ width: `${Math.min(100, (item.size / (whole || 1)) * 100)}%`, background: CATEGORY[item.category].color }} />
      <span className="name">{item.isDir ? "▸ " : ""}{item.name}{note && <small>{note}</small>}</span>
      <span className="num">{bytes(item.size)}</span>
    </button>
  );
}

function Home({ scan, data, diff, since, onShow, onQueue, onDiff }: {
  scan: Scan; data: Insights; diff: DiffData | null; since?: Snapshot; onShow: (i: Item) => void; onQueue: (i: Item[]) => void; onDiff: () => void;
}) {
  const sum = (l: Item[]) => l.reduce((n, i) => n + i.size, 0);
  const junk = sum(data.devJunk), temp = sum(data.temp), reclaim = junk + temp;
  const total = data.categories.reduce((n, c) => n + c.size, 0);
  const parent = (i: Item) => i.path.slice(0, -i.name.length - 1).split("\\").pop();
  return (
    <div className="cards">
      <section className="card hero">
        <h2>Likely reclaimable</h2>
        <strong>{bytes(reclaim)}</strong>
        <p>{reclaim ? "Build output, package folders and old temporary files. Your tools can create most of these again. Review the list before you move anything." : "No build output, package folders or old temporary files found here."}</p>
        {reclaim > 0 && <button className="primary" onClick={() => onQueue([...data.devJunk, ...data.temp])}>Review {count(data.devJunk.length + data.temp.length)} {data.devJunk.length + data.temp.length === 1 ? "item" : "items"}</button>}
      </section>
      <section className="card">
        <h2>Since last scan</h2>
        {diff && since ? (
          <>
            <strong className={diff.delta > 0 ? "up" : diff.delta < 0 ? "down" : ""}>{diff.delta === 0 ? "No change" : signed(diff.delta)}</strong>
            <p>Compared with {new Date(since.takenAt).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}. {diff.changes[0] && <>Biggest: <b>{diff.changes[0].path.split("\\").pop()}</b> {signed(diff.changes[0].delta)}</>}</p>
            <button onClick={onDiff}>See what changed</button>
          </>
        ) : <p>This is the first scan of this location. Scan it again later to see what grew.</p>}
      </section>
      <section className="card">
        <h2>Large and untouched</h2>
        <strong>{bytes(data.staleTotal)}</strong>
        <p>Files over 100 MB, not changed in a year</p>
        {data.stale.slice(0, 3).map((i) => <Row key={i.id} item={i} whole={data.stale[0].size} note={age(i.modified)} onClick={() => onShow(i)} />)}
      </section>
      <section className="card">
        <h2>Biggest folders</h2>
        {data.topFolders.map((i) => <Row key={i.id} item={i} whole={scan.size} onClick={() => onShow(i)} />)}
        {!data.topFolders.length && <p>No folders here.</p>}
      </section>
      <section className="card">
        <h2>Largest files</h2>
        {data.largestFiles.slice(0, 6).map((i) => <Row key={i.id} item={i} whole={data.largestFiles[0].size} onClick={() => onShow(i)} />)}
      </section>
      <section className="card">
        <h2>File types</h2>
        {data.categories.slice(0, 7).map((c) => (
          <div className="row still" key={c.category}>
            <i className="bar" style={{ width: percent(c.size, total), background: CATEGORY[c.category].color }} />
            <span className="name">{CATEGORY[c.category].label}<small>{files(c.files)}</small></span>
            <span className="num">{bytes(c.size)}</span>
          </div>
        ))}
      </section>
      {data.devJunk.length > 0 && (
        <section className="card wide">
          <h2>Developer leftovers <small>{bytes(junk)}</small></h2>
          {data.devJunk.slice(0, 6).map((i) => <Row key={i.id} item={i} whole={data.devJunk[0].size} note={`${parent(i)} · ${i.reason}`} onClick={() => onShow(i)} />)}
        </section>
      )}
    </div>
  );
}

function Crumbs({ details, onGo }: { details: Details | null; onGo: (id: number) => void }) {
  return (
    <div className="crumbs">
      {details?.ancestry.map(([id, name], n, all) => (
        <span key={id}>{n > 0 && "›"}<button disabled={n === all.length - 1} onClick={() => onGo(id)}>{name}</button></span>
      ))}
    </div>
  );
}

function Rail({ d, queued, onShow, onQueue, onReveal }: { d: Details; queued: boolean; onShow: (i: Item) => void; onQueue: () => void; onReveal: () => void }) {
  return (
    <aside aria-label="Details">
      <h2>{d.name}</h2>
      <p className="path">{d.path}</p>
      <dl>
        <dt>On disk</dt><dd>{bytes(d.size)}</dd>
        <dt>{d.isDir ? "Total length" : "File length"}</dt><dd>{bytes(d.logical)}</dd>
        {d.isDir && <><dt>Files</dt><dd>{count(d.files)}</dd></>}
        <dt>Last change</dt><dd>{age(d.modified)}</dd>
        <dt>{d.isDir ? "Mostly" : "Type"}</dt><dd>{CATEGORY[d.category].label}</dd>
      </dl>
      {d.cloud && <p className="muted">Stored in the cloud, so it uses little or no space here.</p>}
      {d.denied && <p className="warn">Windows didn't let SizeXOne read this folder.</p>}
      <div className="actions">
        <button onClick={onReveal}>Show in Explorer</button>
        <button className="primary" disabled={!!d.blocked || queued} onClick={onQueue}>{queued ? "In queue" : "Add to queue"}</button>
      </div>
      {d.blocked && <p className="muted">{d.blocked}.</p>}
      {d.isDir && (
        <>
          <h3>Inside <small>{count(d.childCount)} {d.childCount === 1 ? "item" : "items"}{d.childCount > 100 && ", largest 100 shown"}</small></h3>
          <div className="list">{d.children.map((c) => <Row key={c.id} item={c} whole={d.size} onClick={() => onShow(c)} />)}</div>
        </>
      )}
    </aside>
  );
}

function Diff({ snapshots, onError }: { snapshots: Snapshot[]; onError: (e: unknown) => void }) {
  const [before, setBefore] = useState(snapshots[1]?.id ?? "");
  const [after, setAfter] = useState(snapshots[0]?.id ?? "");
  const [data, setData] = useState<DiffData | null>(null);
  const [kind, setKind] = useState("all");
  useEffect(() => {
    if (!before || !after) return;
    let live = true;
    api.diff(before, after).then((d) => live && setData(d), onError);
    return () => { live = false; };
  }, [before, after, onError]);
  if (snapshots.length < 2) return <p className="empty">You need two scans of the same location to compare. Use Rescan now or come back another day.</p>;
  const pick = (value: string, set: (v: string) => void, label: string) => (
    <label>{label} <select value={value} onChange={(e) => set(e.target.value)}>
      {snapshots.map((s) => <option key={s.id} value={s.id}>{new Date(s.takenAt).toLocaleString()} · {bytes(s.size)}</option>)}
    </select></label>
  );
  const list = data?.changes.filter((c) => kind === "all" || c.kind === kind) ?? [];
  const max = Math.max(1, ...list.map((c) => Math.abs(c.delta)));
  return (
    <div className="page">
      <div className="toolbar">{pick(before, setBefore, "From")}{pick(after, setAfter, "to")}</div>
      {data && (
        <>
          <h1 className={data.delta > 0 ? "up" : data.delta < 0 ? "down" : ""}>{data.delta === 0 ? "Same total size" : signed(data.delta)}</h1>
          <div className="switch" role="group" aria-label="Show">
            {["all", "new", "grew", "shrank", "deleted"].map((k) => <button key={k} aria-pressed={kind === k} onClick={() => setKind(k)}>{k[0].toUpperCase() + k.slice(1)}</button>)}
          </div>
          {!list.length && <p className="empty">Nothing here changed by 1 MB or more.</p>}
          <ul className="changes">
            {list.map((c, n) => (
              <li key={n}>
                <span className={`tag ${c.kind}`}>{c.kind}</span>
                <span className="path" title={c.path}>{c.path}</span>
                <span className="track"><i className={c.delta > 0 ? "up" : "down"} style={{ width: `${(Math.abs(c.delta) / max) * 100}%` }} /></span>
                <span className={`num ${c.delta > 0 ? "up" : "down"}`}>{signed(c.delta)}</span>
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

function Queue({ scanId, items, onRemove, onDone }: { scanId: number; items: Item[]; onRemove: (id: number) => void; onDone: (r: Recycled) => void }) {
  const [confirm, setConfirm] = useState(false);
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<Recycled | null>(null);
  const [error, setError] = useState<string | null>(null);
  const total = items.reduce((n, i) => n + i.size, 0);
  const start = async () => {
    setConfirm(false); setBusy(true); setError(null);
    try { const r = await api.recycle(scanId, items.map((i) => i.id)); setResult(r); onDone(r); }
    catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  return (
    <div className="page">
      <h1>Cleanup queue</h1>
      {result && (
        <div className="notice" role="status"><div>
          Moved {result.removed.length} {result.removed.length === 1 ? "item" : "items"} ({bytes(result.freed)}) to the Recycle Bin. The space is freed once you empty it.
          {result.failed.map((f) => <p key={f.id} className="warn">{f.path}: {f.reason}</p>)}
        </div></div>
      )}
      {error && <div className="notice warn" role="alert">{error}</div>}
      {!items.length && !result && <p className="empty">Nothing queued yet. Add files or folders from Home or Orbit, then move them all at once.</p>}
      {items.length > 0 && (
        <>
          <ul className="changes">
            {[...items].sort((a, b) => b.size - a.size).map((i) => (
              <li key={i.id}>
                <span className="path" title={i.path}>{i.path}</span>
                <span className="muted">{age(i.modified)}</span>
                <span className="num">{bytes(i.size)}</span>
                <button aria-label={`Remove ${i.name} from the queue`} disabled={busy} onClick={() => onRemove(i.id)}>✕</button>
              </li>
            ))}
          </ul>
          <div className="toolbar end">
            {confirm ? (
              <>
                <span>Move {items.length} {items.length === 1 ? "item" : "items"} ({bytes(total)}) to the Recycle Bin?</span>
                <button onClick={() => setConfirm(false)}>Keep them</button>
                <button className="danger" onClick={start}>Move to Recycle Bin</button>
              </>
            ) : <button className="primary" disabled={busy} onClick={() => setConfirm(true)}>{busy ? "Moving…" : `Move ${bytes(total)} to Recycle Bin…`}</button>}
          </div>
        </>
      )}
    </div>
  );
}

function Palette({ scanId, onClose, onPick }: { scanId: number; onClose: () => void; onPick: (i: Item) => void }) {
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<Item[]>([]);
  const [at, setAt] = useState(0);
  const latest = useRef(0);
  useEffect(() => {
    const mine = ++latest.current;
    const timer = setTimeout(() => {
      if (!query.trim()) return setHits([]);
      api.search(scanId, query).then((h) => { if (mine === latest.current) { setHits(h); setAt(0); } }, () => setHits([]));
    }, 120);
    return () => clearTimeout(timer);
  }, [query, scanId]);
  return (
    <div className="veil" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className="palette" role="dialog" aria-label="Find a file or folder">
        <input autoFocus placeholder="Type part of a name" value={query} onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "ArrowDown") { e.preventDefault(); setAt((a) => Math.min(a + 1, hits.length - 1)); }
            if (e.key === "ArrowUp") { e.preventDefault(); setAt((a) => Math.max(a - 1, 0)); }
            if (e.key === "Enter" && hits[at]) onPick(hits[at]);
          }} />
        <ul>
          {hits.map((h, n) => (
            <li key={h.id}><button className={n === at ? "on" : ""} onMouseEnter={() => setAt(n)} onClick={() => onPick(h)}>
              <span>{h.name}<small>{h.path}</small></span><span className="num">{bytes(h.size)}</span>
            </button></li>
          ))}
          {query.trim() && !hits.length && <li className="muted">No matches</li>}
        </ul>
      </div>
    </div>
  );
}
