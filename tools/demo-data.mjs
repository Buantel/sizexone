// Creates a folder of realistic-looking but empty demo files, for testing and
// screenshots. Usage: node tools/demo-data.mjs <new folder> [--grow]
import fs from "node:fs";
import path from "node:path";

const [root, grow] = process.argv.slice(2);
if (!root) throw new Error("Usage: node tools/demo-data.mjs <new folder> [--grow]");
const DAY = 864e5, MB = 1 << 20;

function put(file, mb, daysOld = 20) {
  const full = path.join(root, file);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  const fd = fs.openSync(full, "w");
  fs.ftruncateSync(fd, Math.round(mb * MB)); // reserves the space without writing data
  fs.closeSync(fd);
  const when = new Date(Date.now() - daysOld * DAY);
  fs.utimesSync(full, when, when);
}

if (grow) {
  put("Videos/Trips/lisbon-day-4.mp4", 310, 0);
  put("Projects/shop-frontend/node_modules/.cache/bundle.pack", 145, 0);
  put("Virtual machines/ubuntu-dev.vhdx", 1210, 0);
  fs.rmSync(path.join(root, "Downloads/old-backup.zip"));
} else {
  if (fs.existsSync(root)) throw new Error(`${root} already exists`);
  for (let i = 1; i <= 9; i++) put(`Videos/Trips/lisbon-${i}.mp4`, 60 + i * 17, 90 + i);
  for (let i = 1; i <= 5; i++) put(`Videos/Screen recordings/demo-${i}.mkv`, 40 + i * 22, 30 * i);
  put("Videos/family-archive-2019.mov", 640, 1900);
  for (const [y, n] of [[2021, 40], [2023, 70], [2025, 55]])
    for (let i = 0; i < n; i++) put(`Pictures/${y}/IMG_${1000 + i}.jpg`, 3 + (i % 6), (2026 - y) * 330 + i);
  put("Pictures/Edits/poster-final.psd", 210, 45);
  put("Pictures/Edits/poster-v2.psd", 180, 60);
  for (let i = 1; i <= 24; i++) put(`Music/Albums/Album ${1 + (i % 4)}/track ${i}.flac`, 18 + (i % 9), 700);
  put("Downloads/old-backup.zip", 420, 800);
  put("Downloads/linux-desktop.iso", 560, 510);
  put("Downloads/design-tool-setup.exe", 190, 130);
  for (let i = 1; i <= 12; i++) put(`Downloads/invoice-${i}.pdf`, 1 + (i % 3), i * 25);
  put("Virtual machines/ubuntu-dev.vhdx", 980, 3);
  for (const app of ["shop-frontend", "admin-panel", "landing-page"]) {
    put(`Projects/${app}/package.json`, 0.002, 12);
    for (let i = 0; i < 60; i++) put(`Projects/${app}/node_modules/lib-${i}/dist/index.js`, 0.4 + (i % 7) * 0.5, 40);
    for (let i = 0; i < 25; i++) put(`Projects/${app}/src/view-${i}.tsx`, 0.02, 12);
  }
  put("Projects/scanner/Cargo.toml", 0.001, 6);
  for (let i = 0; i < 40; i++) put(`Projects/scanner/target/debug/deps/lib${i}.rlib`, 4 + (i % 11), 6);
  put("Documents/Thesis/figures.pptx", 74, 420);
  for (let i = 0; i < 30; i++) put(`Documents/Reports/report-${i}.docx`, 1.4, i * 20);
}
console.log(`Ready: ${root}`);
