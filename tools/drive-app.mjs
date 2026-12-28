// Runs the real release build on demo data, clicks through it, checks what
// happens and takes the README screenshots.
// Usage: node tools/drive-app.mjs <demo folder> <work folder> <screenshot folder> [program]
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
const { chromium } = createRequire(new URL("../apps/desktop/package.json", import.meta.url))("playwright-core");

const [demo, work, shots, exe = "target/release/sizexone.exe"] = process.argv.slice(2).map((p) => path.resolve(p));
fs.mkdirSync(work, { recursive: true });
fs.mkdirSync(shots, { recursive: true });
const app = spawn(exe, [demo], {
  stdio: "inherit",
  // A separate profile keeps test scans out of the user's own history.
  env: { ...process.env, LOCALAPPDATA: work, WEBVIEW2_USER_DATA_FOLDER: path.join(work, "webview"), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=9333" },
});
let browser;
try {
  for (let i = 0; !browser && i < 60; i++) {
    browser = await chromium.connectOverCDP("http://127.0.0.1:9333").catch(() => new Promise((r) => setTimeout(r, 250)));
  }
  assert(browser, "could not connect to the app window");
  const page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(10000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  const shot = async (name) => { await page.waitForTimeout(400); await page.screenshot({ path: path.join(shots, `${name}.png`) }); };
  const nav = (name) => page.locator("nav button", { hasText: name }).click();
  const ok = (what) => console.log("ok  ", what);

  await page.getByText("Likely reclaimable").waitFor();
  assert(await page.getByText("This is the first scan of this location").isVisible());
  ok("first scan opens on Home");

  execFileSync("node", ["tools/demo-data.mjs", demo, "--grow"]);
  await page.getByRole("button", { name: "Rescan" }).click();
  await page.getByText("Compared with").waitFor();
  await shot("home");
  ok("second scan is compared with the first");

  await nav("Orbit");
  await page.locator(".orbit-center strong").waitFor();
  await shot("orbit");
  await page.locator("aside .row", { hasText: "Projects" }).click();
  await page.locator("aside h2", { hasText: "Projects" }).waitFor();
  await page.locator("aside .row", { hasText: "shop-frontend" }).waitFor();
  ok("Orbit zooms into a folder");
  await page.locator("canvas").focus();
  await page.keyboard.press("Backspace");
  await page.waitForFunction(() => document.querySelectorAll(".crumbs button").length === 1);
  await page.waitForTimeout(400);
  await page.keyboard.press("ArrowUp");
  await page.waitForFunction(() => document.querySelectorAll(".crumbs button").length === 2);
  ok("Orbit works from the keyboard");
  await page.getByRole("button", { name: "By age" }).click();
  await shot("orbit-age");

  await nav("Diff");
  await page.locator(".changes li").first().waitFor();
  const text = await page.locator(".changes").innerText();
  for (const s of ["old-backup.zip", "ubuntu-dev.vhdx", "lisbon-day-4.mp4", "−420 MB"]) assert(text.includes(s), `Diff should list ${s}\n${text}`);
  await shot("diff");
  ok("Diff lists what grew, appeared and disappeared");

  await page.keyboard.press("Control+k");
  await page.getByPlaceholder("Type part of a name").fill("poster");
  await page.locator(".palette li button").nth(1).waitFor();
  await page.keyboard.press("Enter");
  await page.locator("aside h2", { hasText: "poster-final.psd" }).waitFor();
  ok("search jumps to a file");
  await page.getByRole("button", { name: "Add to queue" }).click();
  await page.getByRole("button", { name: "In queue" }).waitFor();

  await nav("Home");
  await page.getByRole("button", { name: /^Review \d+ items/ }).click();
  await page.locator(".changes li").nth(4).waitFor();
  await shot("queue");
  const queued = await page.locator(".changes li").count();
  await page.getByRole("button", { name: /to Recycle Bin/ }).click();
  await page.getByRole("button", { name: "Keep them" }).click();
  assert(fs.existsSync(path.join(demo, "Pictures/Edits/poster-final.psd")), "cancelling must not move anything");
  // Only recycle the small folders, to go easy on the real Recycle Bin.
  while (await page.locator(".changes li").count() > 1) await page.locator(".changes li button").first().click();
  const last = await page.locator(".changes .path").innerText();
  await page.getByRole("button", { name: /to Recycle Bin/ }).click();
  await page.getByRole("button", { name: "Move to Recycle Bin", exact: true }).click();
  await page.getByText("Moved 1 item").waitFor({ timeout: 20000 });
  assert(!fs.existsSync(last), `${last} should be gone`);
  assert(fs.existsSync(path.join(demo, "Pictures/Edits/poster-final.psd")), "items taken off the queue must stay");
  ok(`queued ${queued} items, moved one to the Recycle Bin: ${last}`);

  await page.getByRole("button", { name: /light and dark/ }).click();
  await nav("Home");
  await shot("home-light");
  await page.setViewportSize({ width: 940, height: 620 });
  await nav("Orbit");
  await shot("small-window");
  assert.deepEqual(errors, []);
  ok("no errors in the window");
} finally {
  await browser?.close().catch(() => {});
  app.kill();
}
