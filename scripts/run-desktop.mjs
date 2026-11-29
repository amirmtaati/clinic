import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const app = process.argv[2];
const build = app === "build";
if (!build && app !== "clinic-app" && app !== "clinic-installer") {
  throw new Error("Choose clinic-app, clinic-installer, or build.");
}

const root = new URL("../", import.meta.url);
const config = readFileSync(new URL("rust-toolchain.toml", root), "utf8");
const toolchain = /^\s*channel\s*=\s*"([^"]+)"/m.exec(config)?.[1];
if (!toolchain) throw new Error("Set the Rust version in rust-toolchain.toml.");

const rustup = process.platform === "win32" ? "rustup.exe" : "rustup";
const defaultCargoHome = join(homedir(), ".cargo");
const candidates = new Set([
  rustup,
  join(process.env.CARGO_HOME || defaultCargoHome, "bin", rustup),
  join(defaultCargoHome, "bin", rustup),
]);
const cargoArgs = build
  ? ["build", "--locked", "--bin", "clinic-app", "--bin", "clinic-installer"]
  : ["run", "--locked", "--bin", app];
const args = ["run", "--install", toolchain, "cargo", ...cargoArgs];

process.exitCode = 1;
let found = false;
for (const command of candidates) {
  const result = spawnSync(command, args, { cwd: root, stdio: "inherit" });
  if (result.error?.code === "ENOENT") continue;
  found = true;
  if (result.error) console.error(result.error.message);
  process.exitCode = result.status ?? 1;
  break;
}

if (!found) {
  console.error(
    "Rustup was not found. Install it from https://rustup.rs/ to build from source.",
  );
  if (!build) {
    const preview =
      app === "clinic-app" ? "preview:clinic" : "preview:installer";
    console.error(
      `For a browser preview without Rust, run pnpm run ${preview}.`,
    );
  }
}
