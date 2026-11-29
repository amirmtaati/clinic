import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const app = process.argv[2];
if (app !== "clinic-app" && app !== "clinic-installer") {
  throw new Error("Choose clinic-app or clinic-installer.");
}

const root = new URL("../", import.meta.url);
const config = readFileSync(new URL("rust-toolchain.toml", root), "utf8");
const toolchain = /^\s*channel\s*=\s*"([^"]+)"/m.exec(config)?.[1];
if (!toolchain) throw new Error("Set the Rust version in rust-toolchain.toml.");

const result = spawnSync(
  "rustup",
  ["run", "--install", toolchain, "cargo", "run", "--locked", "--bin", app],
  { cwd: root, stdio: "inherit" },
);
if (result.error?.code === "ENOENT") {
  console.error(
    "Install rustup from https://rustup.rs/ and reopen your terminal.",
  );
} else if (result.error) {
  console.error(result.error.message);
}
process.exitCode = result.status ?? 1;
