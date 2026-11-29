import {
  constants,
  accessSync,
  copyFileSync,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  renameSync,
  rmSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const target = resolve(root, process.env.CARGO_TARGET_DIR || "target");
const output = join(root, "bin");
const suffix = process.platform === "win32" ? ".exe" : "";
const binaries = ["clinic-app", "clinic-installer"].map((app) => app + suffix);

for (const binary of binaries) {
  accessSync(join(target, "debug", binary), constants.R_OK);
  const destination = join(output, binary);
  if (existsSync(destination) && !lstatSync(destination).isFile()) {
    throw new Error(`The destination bin/${binary} must be a regular file.`);
  }
}
mkdirSync(output, { recursive: true });
const staging = mkdtempSync(join(output, ".stage-"));
const replaced = [];
const published = [];
try {
  for (const binary of binaries) {
    copyFileSync(join(target, "debug", binary), join(staging, binary));
  }
  for (const binary of binaries) {
    const destination = join(output, binary);
    if (existsSync(destination)) {
      renameSync(destination, join(staging, `previous-${binary}`));
      replaced.push(binary);
    }
  }
  for (const binary of binaries) {
    renameSync(join(staging, binary), join(output, binary));
    published.push(binary);
  }
} catch (error) {
  for (const binary of published) {
    rmSync(join(output, binary));
  }
  for (const binary of replaced) {
    renameSync(join(staging, `previous-${binary}`), join(output, binary));
  }
  throw error;
} finally {
  rmSync(staging, { recursive: true, force: true });
}
console.log("Staged both desktop binaries in bin/.");
