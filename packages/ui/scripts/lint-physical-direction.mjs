import ts from "typescript";
import { PHYSICAL_DIRECTION_PATTERN } from "./physical-direction.mjs";
import { report, sourceFiles } from "./source-files.mjs";

function visit(node) {
  if (
    (ts.isStringLiteralLike(node) || ts.isTemplateLiteralToken(node)) &&
    PHYSICAL_DIRECTION_PATTERN.test(node.text)
  ) {
    report(node, "Use logical Tailwind directions.");
  }
  ts.forEachChild(node, visit);
}

for (const file of sourceFiles()) visit(file);
