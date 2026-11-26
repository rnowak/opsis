/**
 * parse-tsx.mjs — Shared TSX parsing utilities for opsis sync scripts.
 *
 * Uses @babel/parser + @babel/traverse to extract data-slot → class mappings
 * and cva() variant definitions from upstream shadcn/ui TSX source files.
 *
 * This replaces the fragile regex-based extraction that previously had issues
 * with JSX element boundary detection and brace-depth tracking.
 */

import { parse } from "@babel/parser";
import _traverse from "@babel/traverse";

// Handle both ESM default and CJS interop
const traverse = _traverse.default || _traverse;

/**
 * Parse a TSX file and extract all slot→classes mappings plus cva variants.
 *
 * Returns {
 *   slots: Map<slotName, classString>,
 *   cvaVariants: { groupName: { value: classString } } | null
 * }
 *
 * For each JSX element with `data-slot="X"`:
 *   - If className uses a cva variable: extracts cva() base string
 *   - If className uses cn("..."): extracts the first string literal argument
 *   - Maps slot name → extracted class string
 *
 * Also extracts cva() variant definitions (variant/size groups with their
 * class strings) for variant-level drift comparison.
 */
export function extractUpstreamSlots(tsx) {
  const ast = parse(tsx, {
    sourceType: "module",
    plugins: ["jsx", "typescript"],
  });

  const slots = new Map();
  let cvaVariants = null;

  // Phase 1: Find all cva() calls — collect variable names, base classes, and variants

  /** @type {Map<string, string>} cva variable name → base class string */
  const cvaVars = new Map();

  traverse(ast, {
    VariableDeclarator(path) {
      const init = path.node.init;
      if (!init || init.type !== "CallExpression") return;

      const callee = init.callee;
      if (callee.type !== "Identifier" || callee.name !== "cva") return;

      const varName = path.node.id.name;
      const args = init.arguments;

      // First argument: base class string
      if (args.length > 0 && args[0].type === "StringLiteral") {
        cvaVars.set(varName, normalizeClasses(args[0].value));
      }

      // Second argument: options object with `variants`
      if (args.length > 1 && args[1].type === "ObjectExpression") {
        const variantsProp = args[1].properties.find(
          (p) =>
            p.type === "ObjectProperty" &&
            p.key.type === "Identifier" &&
            p.key.name === "variants"
        );
        if (variantsProp && variantsProp.value.type === "ObjectExpression") {
          cvaVariants = extractVariantGroups(variantsProp.value);
        }
      }
    },
  });

  // Phase 2: Walk all JSX elements to find data-slot + className pairs

  traverse(ast, {
    JSXOpeningElement(path) {
      const attrs = path.node.attributes;

      // Find data-slot="X"
      const slotAttr = attrs.find(
        (a) =>
          a.type === "JSXAttribute" &&
          a.name.type === "JSXIdentifier" &&
          a.name.name === "data-slot" &&
          a.value?.type === "StringLiteral"
      );
      if (!slotAttr) return;

      const slot = slotAttr.value.value;
      if (slots.has(slot)) return; // first occurrence wins

      // Find className={...}
      const classAttr = attrs.find(
        (a) =>
          a.type === "JSXAttribute" &&
          a.name.type === "JSXIdentifier" &&
          a.name.name === "className"
      );
      if (!classAttr) return;

      const classes = resolveClassNameExpr(classAttr.value, cvaVars);
      if (classes) {
        slots.set(slot, classes);
      }
    },
  });

  // Phase 3: useRender components (base architecture) have no JSX element.
  // The slot lives in `state: { slot: "X" }` and the classes in a sibling
  // `props: mergeProps({ className: cn(...) })` of the same function.
  traverse(ast, {
    ObjectProperty(path) {
      const { key, value } = path.node;
      if (propKeyName(key) !== "slot" || value.type !== "StringLiteral") return;
      const parent = path.parentPath.parentPath?.node;
      if (parent?.type !== "ObjectProperty" || propKeyName(parent.key) !== "state") return;

      const slot = value.value;
      if (slots.has(slot)) return;

      const fn = path.getFunctionParent();
      fn?.traverse({
        ObjectProperty(inner) {
          if (slots.has(slot) || propKeyName(inner.node.key) !== "className") return;
          const classes = resolveExpr(inner.node.value, cvaVars);
          if (classes) slots.set(slot, classes);
        },
      });
    },
  });

  return { slots, cvaVariants };
}

/**
 * Resolve a className attribute value to a base class string.
 *
 * Handles these JSX patterns:
 *   className="literal"
 *   className={cn("classes", ...)}
 *   className={cvaVar({ ... })}
 *   className={cn(cvaVar({ ... }), ...)}
 */
function resolveClassNameExpr(value, cvaVars) {
  // className="literal"
  if (value.type === "StringLiteral") {
    return normalizeClasses(value.value);
  }

  // className={expression}
  if (value.type === "JSXExpressionContainer") {
    return resolveExpr(value.expression, cvaVars);
  }

  return null;
}

/**
 * Recursively resolve an expression to find the base class string.
 */
function resolveExpr(expr, cvaVars) {
  if (!expr) return null;

  // String literal: "classes"
  if (expr.type === "StringLiteral") {
    return normalizeClasses(expr.value);
  }

  // Template literal: `classes ${var}` — extract the quasi parts
  if (expr.type === "TemplateLiteral" && expr.quasis.length > 0) {
    const staticParts = expr.quasis.map((q) => q.value.raw).join(" ");
    return normalizeClasses(staticParts);
  }

  // Function call: cn(...) or cvaVar(...)
  if (expr.type === "CallExpression") {
    const callee = expr.callee;

    // cn("classes", "more classes", className) — concatenate all string args
    if (callee.type === "Identifier" && callee.name === "cn") {
      const parts = [];
      for (const arg of expr.arguments) {
        const result = resolveExpr(arg, cvaVars);
        if (result) parts.push(result);
      }
      return parts.length > 0 ? normalizeClasses(parts.join(" ")) : null;
    }

    // cvaVar({ variant, size, className }) — look up the cva base string
    if (callee.type === "Identifier" && cvaVars.has(callee.name)) {
      return cvaVars.get(callee.name);
    }

    return null;
  }

  return null;
}

/**
 * Extract variant groups from a cva() variants ObjectExpression AST node.
 *
 * Returns { groupName: { variantKey: classString } }
 * e.g. { variant: { default: "bg-primary ...", destructive: "bg-destructive ..." },
 *        size: { default: "h-9 px-4", sm: "h-8 px-3", ... } }
 */
function extractVariantGroups(variantsObj) {
  const groups = {};

  for (const groupProp of variantsObj.properties) {
    if (groupProp.type !== "ObjectProperty") continue;
    const groupName = propKeyName(groupProp.key);
    if (!groupName) continue;

    if (groupProp.value.type !== "ObjectExpression") continue;

    groups[groupName] = {};
    for (const entryProp of groupProp.value.properties) {
      if (entryProp.type !== "ObjectProperty") continue;
      const entryKey = propKeyName(entryProp.key);
      if (!entryKey) continue;

      if (entryProp.value.type === "StringLiteral") {
        groups[groupName][entryKey] = normalizeClasses(entryProp.value.value);
      }
    }
  }

  return groups;
}

/** Get the name of an object property key (Identifier or StringLiteral). */
function propKeyName(key) {
  if (key.type === "Identifier") return key.name;
  if (key.type === "StringLiteral") return key.value;
  return null;
}

/** Normalize class string: collapse whitespace. */
function normalizeClasses(s) {
  return s.replace(/\s+/g, " ").trim();
}
