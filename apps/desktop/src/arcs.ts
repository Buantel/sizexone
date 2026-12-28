import type { Segment } from "./api";

export interface Arc { seg: Segment; parent: number; ring: number; a0: number; a1: number }
export const TAU = Math.PI * 2;

/** Flatten a segment tree into arcs. Ring 0 is the center. */
export function layout(root: Segment): Arc[] {
  const arcs: Arc[] = [{ seg: root, parent: -1, ring: 0, a0: 0, a1: TAU }];
  for (let i = 0; i < arcs.length; i++) {
    const { seg, ring, a0, a1 } = arcs[i];
    let at = a0;
    for (const c of seg.children) {
      const end = at + (seg.size ? (c.size / seg.size) * (a1 - a0) : 0);
      arcs.push({ seg: c, parent: i, ring: ring + 1, a0: at, a1: end });
      at = end;
    }
  }
  return arcs;
}

/** Index of the arc at a point, given relative to the center, or -1. */
export function hit(arcs: Arc[], x: number, y: number, hole: number, band: number): number {
  const r = Math.hypot(x, y);
  if (r < hole) return 0;
  const ring = Math.floor((r - hole) / band) + 1;
  const a = (Math.atan2(y, x) + Math.PI / 2 + TAU) % TAU;
  return arcs.findIndex((s) => s.ring === ring && a >= s.a0 && a < s.a1);
}

/** Next arc for an arrow key. Up is outward, down is inward. */
export function move(arcs: Arc[], from: number, key: string): number {
  if (key === "ArrowUp") {
    const child = arcs.findIndex((a) => a.parent === from);
    return child < 0 ? from : child;
  }
  if (key === "ArrowDown") return Math.max(0, arcs[from].parent);
  const ring = arcs.flatMap((a, i) => (a.ring === Math.max(1, arcs[from].ring) ? [i] : []));
  if (!ring.length) return from;
  const at = ring.indexOf(from);
  if (at < 0) return ring[0];
  return ring[(at + (key === "ArrowRight" ? 1 : -1) + ring.length) % ring.length];
}
