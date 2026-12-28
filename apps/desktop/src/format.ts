import type { Category } from "./api";

export const CATEGORY: Record<Category, { label: string; color: string }> = {
  video: { label: "Video", color: "#E8A15C" },
  images: { label: "Images", color: "#E4C65B" },
  audio: { label: "Audio", color: "#C58BD9" },
  archives: { label: "Archives", color: "#D9705F" },
  apps: { label: "Apps", color: "#6FA8E8" },
  documents: { label: "Documents", color: "#8CC084" },
  code: { label: "Code & builds", color: "#5CB8B2" },
  system: { label: "System & data", color: "#8593A3" },
  other: { label: "Other", color: "#5A6775" },
};

/** Same 1024-based units Windows Explorer shows. */
export function bytes(n: number): string {
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let v = Math.abs(n), u = 0;
  while (v >= 1024 && u < units.length - 1) { v /= 1024; u++; }
  // 1023.9 would otherwise print as "1024"
  if (u < units.length - 1 && Number(v.toFixed(v < 100 ? 1 : 0)) >= 1024) { v /= 1024; u++; }
  return `${n < 0 ? "−" : ""}${u === 0 ? v : v.toFixed(v < 100 ? 1 : 0)} ${units[u]}`;
}
export const signed = (n: number) => (n > 0 ? "+" : "") + bytes(n);
export const count = (n: number) => n.toLocaleString();
export const files = (n: number) => `${count(n)} ${n === 1 ? "file" : "files"}`;
export const percent = (part: number, whole: number) => (whole ? `${((part / whole) * 100).toFixed(part / whole < 0.1 ? 1 : 0)}%` : "0%");

export function age(modifiedMinutes: number, now = Date.now()): string {
  if (!modifiedMinutes) return "unknown";
  const days = Math.max(0, Math.floor((now / 60000 - modifiedMinutes) / 1440));
  if (days === 0) return "today";
  if (days === 1) return "yesterday";
  if (days < 60) return `${days} days ago`;
  if (days < 730) return `${Math.round(days / 30.4)} months ago`;
  return `${Math.floor(days / 365)} years ago`;
}

const AGES: [number, string, string][] = [
  [30, "#5CB8B2", "Under 1 month"], [180, "#8CC084", "1–6 months"], [365, "#E4C65B", "6–12 months"],
  [1095, "#E8A15C", "1–3 years"], [Infinity, "#D9705F", "Over 3 years"],
];
export const AGE_LEGEND = AGES.map(([, color, label]) => ({ color, label }));
export function ageColor(modifiedMinutes: number, now = Date.now()): string {
  if (!modifiedMinutes) return CATEGORY.other.color;
  const days = (now / 60000 - modifiedMinutes) / 1440;
  return AGES.find(([max]) => days < max)![1];
}
