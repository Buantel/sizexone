import { expect, test } from "vitest";
import type { Segment } from "./api";
import { age, bytes, percent, signed } from "./format";
import { hit, layout, move, TAU } from "./arcs";

const seg = (name: string, size: number, children: Segment[] = []): Segment =>
  ({ id: 1, name, size, category: "other", modified: 0, isDir: true, children });

test("formats sizes and ages", () => {
  expect(bytes(0)).toBe("0 B");
  expect(bytes(1536)).toBe("1.5 KB");
  expect(bytes(1024 ** 3 - 1)).toBe("1.0 GB");
  expect(signed(-2048)).toBe("−2.0 KB");
  expect(signed(2048)).toBe("+2.0 KB");
  expect(percent(1, 0)).toBe("0%");
  const now = 1e12;
  expect(age(now / 60000 - 1440 * 400, now)).toBe("13 months ago");
  expect(age(0)).toBe("unknown");
});

test("lays out, hit-tests and moves between arcs", () => {
  const arcs = layout(seg("root", 100, [seg("a", 50, [seg("deep", 25)]), seg("b", 25)]));
  expect(arcs.map((a) => [a.seg.name, a.ring])).toEqual([["root", 0], ["a", 1], ["b", 1], ["deep", 2]]);
  expect(arcs[1].a1).toBeCloseTo(TAU / 2);
  expect(hit(arcs, 0, 0, 10, 10)).toBe(0);
  expect(hit(arcs, 15, 0, 10, 10)).toBe(1); // 3 o'clock is a quarter turn
  expect(hit(arcs, -15, 1, 10, 10)).toBe(2);
  expect(hit(arcs, -5, -14, 10, 10)).toBe(-1); // files too small to draw
  expect(move(arcs, 0, "ArrowUp")).toBe(1);
  expect(move(arcs, 1, "ArrowRight")).toBe(2);
  expect(move(arcs, 2, "ArrowRight")).toBe(1);
  expect(move(arcs, 3, "ArrowDown")).toBe(1);
});
