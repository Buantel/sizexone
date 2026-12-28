# ADR 0003 — Insights-first home + Orbit radial explorer

- **Status:** Accepted · 2026-12-20
- **Implementation:** built in 0.1.0; see the [screenshots](../../README.md#see-it)

## Context
The product must look and feel clearly different from TreeSize (a tree plus a grid). Options considered: radial explorer, spatial treemap, insights dashboard, timeline/"storage story".

## Decision
Combine three screens: **Home (insight cards)** → **Orbit (zoomable sunburst + detail rail)** → **Diff (scan-to-scan changes)**, plus a **Cleanup Queue** for batch actions. See [UI-CONCEPT.md](../UI-CONCEPT.md).

## Consequences
- ➕ Useful on the very first scan and on every repeat visit; clearly its own look.
- ➖ Sunbursts distort small segments → "other" wedges, a detail-rail list as the exact-numbers view, and a list alternative for accessibility.
