import ts from "typescript";
import { report, sourceFiles } from "./source-files.mjs";

const catalogFile = /[\\/]i18n[\\/]fa\.ts$/u;
const textAttributes = new Set([
  "alt",
  "aria-description",
  "aria-label",
  "aria-roledescription",
  "aria-valuetext",
  "description",
  "label",
  "placeholder",
  "title",
]);
const paths = Array.from(sourceFiles(), (file) => file.fileName);
const program = ts.createProgram(paths, {
  allowJs: true,
  noResolve: true,
  noLib: true,
});
const checker = program.getTypeChecker();
const keys = new Map();
const references = new Map();

function record(map, key, node) {
  if (!map.has(key)) map.set(key, node);
}

function checkText(node, seen = new Set()) {
  if (seen.has(node)) return;
  seen.add(node);
  const check = (child) => checkText(child, seen);

  if (ts.isIdentifier(node)) {
    const declaration = checker.getSymbolAtLocation(node)?.valueDeclaration;
    if (
      declaration &&
      ts.isVariableDeclaration(declaration) &&
      declaration.parent.flags & ts.NodeFlags.Const &&
      declaration.initializer
    ) {
      check(declaration.initializer);
    }
  } else if (
    ts.isJsxText(node) ||
    ts.isStringLiteralLike(node) ||
    ts.isTemplateLiteralToken(node)
  ) {
    if (/\S/u.test(node.text))
      report(node, "Use the Persian catalog for visible text.");
  } else if (ts.isTemplateExpression(node)) {
    check(node.head);
    for (const span of node.templateSpans) {
      check(span.expression);
      check(span.literal);
    }
  } else if (ts.isConditionalExpression(node)) {
    check(node.whenTrue);
    check(node.whenFalse);
  } else if (
    ts.isParenthesizedExpression(node) ||
    ts.isAsExpression(node) ||
    ts.isJsxExpression(node)
  ) {
    if (node.expression) check(node.expression);
  } else if (ts.isBinaryExpression(node)) {
    switch (node.operatorToken.kind) {
      case ts.SyntaxKind.AmpersandAmpersandToken:
        check(node.right);
        break;
      case ts.SyntaxKind.PlusToken:
      case ts.SyntaxKind.QuestionQuestionToken:
      case ts.SyntaxKind.BarBarToken:
        check(node.left);
        check(node.right);
        break;
    }
  }
}

function isButtonInputValue(attribute) {
  return (
    attribute.name.getText() === "value" &&
    attribute.parent.parent.tagName.getText() === "input" &&
    attribute.parent.properties.some(
      (prop) =>
        ts.isJsxAttribute(prop) &&
        prop.name.getText() === "type" &&
        prop.initializer &&
        ts.isStringLiteral(prop.initializer) &&
        ["button", "submit", "reset"].includes(prop.initializer.text),
    )
  );
}

function visit(node) {
  if (ts.isJsxText(node)) checkText(node);
  if (ts.isJsxExpression(node) && !ts.isJsxAttribute(node.parent))
    checkText(node);
  if (
    ts.isJsxAttribute(node) &&
    (textAttributes.has(node.name.getText()) || isButtonInputValue(node)) &&
    node.initializer
  ) {
    checkText(node.initializer);
  }

  if (
    ts.isPropertyAccessExpression(node) &&
    node.expression.getText() === "fa"
  ) {
    record(references, node.name.text, node);
  }
  if (
    ts.isElementAccessExpression(node) &&
    node.expression.getText() === "fa"
  ) {
    if (ts.isStringLiteralLike(node.argumentExpression)) {
      record(references, node.argumentExpression.text, node);
    } else {
      report(node, "Use a static Persian catalog key.");
    }
  }

  ts.forEachChild(node, visit);
}

for (const path of paths) {
  const file = program.getSourceFile(path);
  if (!catalogFile.test(file.fileName)) {
    visit(file);
    continue;
  }

  for (const statement of file.statements) {
    if (!ts.isVariableStatement(statement)) continue;
    for (const declaration of statement.declarationList.declarations) {
      if (declaration.name.getText() !== "fa") continue;
      const initializer = declaration.initializer;
      const object =
        initializer && ts.isAsExpression(initializer)
          ? initializer.expression
          : initializer;
      if (!object || !ts.isObjectLiteralExpression(object)) {
        report(
          declaration,
          "Declare the Persian catalog as an object literal.",
        );
        continue;
      }
      for (const property of object.properties) {
        if (
          !ts.isPropertyAssignment(property) ||
          !ts.isIdentifier(property.name) ||
          !ts.isStringLiteralLike(property.initializer)
        ) {
          report(
            property,
            "Use a named Persian catalog entry with a string value.",
          );
          continue;
        }
        record(keys, property.name.text, property);
        if (
          !/\p{Script=Arabic}/u.test(property.initializer.text) ||
          /\p{Script=Latin}/u.test(property.initializer.text)
        ) {
          report(property.initializer, "Catalog text must be in Persian.");
        }
      }
    }
  }
}

for (const [key, node] of references) {
  if (!keys.has(key)) report(node, `Missing Persian catalog key: ${key}`);
}
for (const [key, node] of keys) {
  if (!references.has(key)) report(node, `Unused Persian catalog key: ${key}`);
}
