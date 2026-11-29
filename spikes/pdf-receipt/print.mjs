import { chromium } from "playwright-core";
import { readdirSync, existsSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = join(homedir(), ".cache", "ms-playwright");
let executablePath;
for (const d of readdirSync(root).filter((x) => /^chromium-\d+$/.test(x)).sort()) {
  const base = join(root, d);
  for (const sub of readdirSync(base).filter((s) => s.startsWith("chrome-linux"))) {
    const p = join(base, sub, "chrome");
    if (!executablePath && existsSync(p)) executablePath = p;
  }
}
if (!executablePath) throw new Error("no chromium found");
mkdirSync("out", { recursive: true });
const browser = await chromium.launch({ executablePath });
const page = await browser.newPage();
await page.goto(pathToFileURL(resolve("receipt.html")).href, { waitUntil: "load" });
await page.evaluate(() => document.fonts.ready);
await page.pdf({ path: "out/receipt.pdf", preferCSSPageSize: true, printBackground: true });
await browser.close();
console.log("ok", executablePath);
