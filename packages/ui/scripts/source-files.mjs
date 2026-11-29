import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const ignored = new Set([
  "node_modules",
  "out",
  "dist",
  "tests",
  "coverage",
  "src-tauri",
]);

function* readSources(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.name.startsWith(".") || ignored.has(entry.name)) continue;
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      yield* readSources(path);
    } else if (
      /\.(tsx?|jsx?)$/u.test(entry.name) &&
      !/\.(test|spec|d)\.[jt]sx?$/u.test(entry.name)
    ) {
      yield ts.createSourceFile(
        path,
        readFileSync(path, "utf8"),
        ts.ScriptTarget.Latest,
        true,
      );
    }
  }
}

export function* sourceFiles() {
  yield* readSources(join(root, "packages", "ui", "src"));
  const apps = join(root, "apps");
  if (existsSync(apps)) yield* readSources(apps);
}

export function report(node, message) {
  const file = node.getSourceFile();
  const { line, character } = file.getLineAndCharacterOfPosition(
    node.getStart(),
  );
  console.error(
    `${relative(root, file.fileName)}:${line + 1}:${character + 1}: ${message}`,
  );
  process.exitCode = 1;
}
