import { useEffect, useMemo, useRef, useState } from "react";
import type { Segment } from "./api";
import { AGE_LEGEND, ageColor, bytes, CATEGORY, percent } from "./format";
import { hit, layout, move, TAU, type Arc } from "./arcs";

const RINGS = 5;

interface Props {
  data: Segment;
  selected: number | null;
  onSelect: (id: number) => void;
  onZoom: (id: number) => void;
  onUp: () => void;
  onQueue: (id: number) => void;
}

function mix(hex: string, toward: number, amount: number) {
  const n = parseInt(hex.slice(1), 16);
  const ch = (s: number) => Math.round(((n >> s) & 255) * (1 - amount) + ((toward >> s) & 255) * amount);
  return `rgb(${ch(16)},${ch(8)},${ch(0)})`;
}

export function Orbit({ data, selected, onSelect, onZoom, onUp, onQueue }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  const [mode, setMode] = useState<"type" | "age">("type");
  const [hover, setHover] = useState(-1);
  const [tip, setTip] = useState({ x: 0, y: 0 });
  const arcs = useMemo(() => layout(data), [data]);
  const previous = useRef<Arc[]>([]);
  const [t, setT] = useState(1);

  const radius = Math.max(60, Math.min(size.w, size.h) / 2 - 14);
  const hole = radius * 0.27;
  const band = (radius - hole) / RINGS;

  useEffect(() => {
    const ro = new ResizeObserver(([e]) => setSize({ w: e.contentRect.width, h: e.contentRect.height }));
    ro.observe(box.current!);
    return () => ro.disconnect();
  }, []);

  // When zooming in, grow the picture out of the arc that was clicked.
  const origin = useMemo(() => {
    const a = previous.current.find((p) => p.seg.id !== null && p.seg.id === data.id && p.ring > 0);
    previous.current = arcs;
    return a ?? null;
  }, [arcs, data.id]);

  useEffect(() => {
    setHover(-1);
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return setT(1);
    let frame = 0;
    const start = performance.now();
    const step = (now: number) => {
      const p = Math.min(1, (now - start) / 260);
      setT(1 - (1 - p) ** 3);
      if (p < 1) frame = requestAnimationFrame(step);
    };
    setT(0);
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [data]);

  const current = arcs.findIndex((a) => a.seg.id !== null && a.seg.id === selected);

  useEffect(() => {
    const c = canvas.current!;
    const g = c.getContext("2d")!;
    const dpr = devicePixelRatio || 1;
    c.width = size.w * dpr;
    c.height = size.h * dpr;
    g.scale(dpr, dpr);
    g.translate(size.w / 2, size.h / 2);
    const css = getComputedStyle(c);
    const bg = css.getPropertyValue("--bg").trim();
    const text = css.getPropertyValue("--text").trim();
    const lerp = (a: number, b: number) => a + (b - a) * t;
    g.globalAlpha = origin ? 1 : 0.25 + 0.75 * t;
    const lit = new Set<number>();
    for (let i = hover; i > 0; i = arcs[i].parent) lit.add(i);

    arcs.forEach((a, i) => {
      if (a.ring === 0 || a.ring > RINGS) return;
      let { a0, a1, ring } = a;
      if (origin) {
        const span = (origin.a1 - origin.a0) / TAU;
        a0 = lerp(origin.a0 + a0 * span, a0);
        a1 = lerp(origin.a0 + a1 * span, a1);
        ring = lerp(ring + origin.ring, ring);
      }
      if (ring > RINGS + 0.99) return;
      const r0 = hole + (ring - 1) * band + 1;
      const r1 = Math.min(radius, r0 + band - 2);
      if (r1 <= r0) return;
      const base = a.seg.id === null ? "#46525F" : mode === "type" ? CATEGORY[a.seg.category].color : ageColor(a.seg.modified);
      const on = lit.has(i) || i === current;
      g.beginPath();
      g.arc(0, 0, r1, a0 - Math.PI / 2, a1 - Math.PI / 2);
      g.arc(0, 0, r0, a1 - Math.PI / 2, a0 - Math.PI / 2, true);
      g.closePath();
      g.fillStyle = on ? mix(base, 0xffffff, 0.3) : mix(base, 0x0f1419, a.seg.isDir ? 0.08 + ring * 0.07 : 0.3);
      g.fill();
      g.strokeStyle = i === current ? text : bg;
      g.lineWidth = i === current ? 2 : 1;
      g.stroke();

      const mid = (r0 + r1) / 2;
      const room = (a1 - a0) * mid;
      if (t === 1 && ring <= 2 && band > 30 && room > 54) {
        const angle = (a0 + a1) / 2 - Math.PI / 2;
        g.save();
        g.rotate(angle);
        g.translate(mid, 0);
        g.rotate(Math.sin(angle) > 0 ? -Math.PI / 2 : Math.PI / 2);
        g.font = "600 11.5px 'Segoe UI Variable Text','Segoe UI',sans-serif";
        g.textAlign = "center";
        g.textBaseline = "middle";
        g.fillStyle = "#0F1419";
        const max = Math.floor(Math.min(room - 12, 150) / 6.4);
        const n = a.seg.name;
        g.fillText(n.length > max ? n.slice(0, max - 1) + "…" : n, 0, 0);
        g.restore();
      }
    });
  }, [arcs, size, hover, current, t, mode, origin, hole, band, radius]);

  const at = (e: React.MouseEvent) => {
    const r = canvas.current!.getBoundingClientRect();
    return hit(arcs, e.clientX - r.left - size.w / 2, e.clientY - r.top - size.h / 2, hole, band);
  };
  const open = (i: number) => {
    const s = arcs[i]?.seg;
    if (i === 0) onUp();
    else if (s?.id != null) s.isDir ? onZoom(s.id) : onSelect(s.id);
  };
  const keys = (e: React.KeyboardEvent) => {
    const from = Math.max(0, current);
    if (e.key.startsWith("Arrow")) {
      let next = move(arcs, from, e.key);
      // Skip merged wedges: there is nothing to select in them.
      for (let n = 0; arcs[next].seg.id === null && n < 3; n++) next = move(arcs, next, e.key);
      if (arcs[next].seg.id !== null) onSelect(arcs[next].seg.id!);
    } else if (e.key === "Enter" && current > 0) open(current);
    else if (e.key === "Backspace") onUp();
    else if (e.key.toLowerCase() === "q" && !e.ctrlKey && current > 0) onQueue(selected!);
    else return;
    e.preventDefault();
  };

  const h = hover > 0 ? arcs[hover] : null;
  return (
    <div className="orbit">
      <div className="orbit-bar">
        <div className="switch" role="group" aria-label="Color by">
          <button aria-pressed={mode === "type"} onClick={() => setMode("type")}>By type</button>
          <button aria-pressed={mode === "age"} onClick={() => setMode("age")}>By age</button>
        </div>
        <ul className="legend">
          {(mode === "type" ? Object.values(CATEGORY) : AGE_LEGEND).map((c) => (
            <li key={c.label}><i style={{ background: c.color }} />{c.label}</li>
          ))}
        </ul>
      </div>
      <div className="orbit-stage" ref={box}>
        <canvas
          ref={canvas} tabIndex={0} role="application"
          aria-label={`Map of ${data.name}, ${bytes(data.size)}. Use the arrow keys to move, Enter to zoom in, Backspace to go up and Q to queue. The panel on the right lists the same items.`}
          style={{ cursor: hover >= 0 ? "pointer" : "default" }}
          onMouseMove={(e) => { setHover(at(e)); const r = box.current!.getBoundingClientRect(); setTip({ x: e.clientX - r.left, y: e.clientY - r.top }); }}
          onMouseLeave={() => setHover(-1)}
          onClick={(e) => open(at(e))}
          onKeyDown={keys}
        />
        <div className="orbit-center" style={{ width: hole * 1.7 }}>
          <strong>{bytes(data.size)}</strong>
          <span>{data.name}</span>
          {data.id !== 0 && <em>click to go up</em>}
        </div>
        {h && (
          <div className="tip" style={{ left: Math.min(tip.x + 14, size.w - 250), top: Math.min(tip.y + 14, size.h - 70) }}>
            <b>{h.seg.name}</b>
            <span>{bytes(h.seg.size)} · {percent(h.seg.size, arcs[h.parent].seg.size)} of {arcs[h.parent].seg.name}</span>
          </div>
        )}
      </div>
    </div>
  );
}
