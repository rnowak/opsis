#!/usr/bin/env node

/**
 * add-icon.mjs — Add Lucide icons to crates/leptos-opsis/src/icons.rs
 *
 * Usage:
 *   node scripts/add-icon.mjs chevron-down circle-check loader-2
 *
 * Fetches each SVG from the Lucide GitHub repo, extracts inner elements,
 * converts the name to PascalCase + "Icon", and inserts an icon!() macro
 * call alphabetically into crates/leptos-opsis/src/icons.rs.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { parseFragment } from "parse5";
import { httpsGet } from "./lib/fetch.mjs";

const __dirname = dirname(fileURLToPath(import.meta.url));
const ICONS_RS = resolve(__dirname, "../crates/leptos-opsis/src/icons.rs");
const LUCIDE_BASE = "https://raw.githubusercontent.com/lucide-icons/lucide/main/icons";

// kebab-case → PascalCase + "Icon"
function toComponentName(kebab) {
  return (
    kebab
      .split("-")
      .map((s) => s.charAt(0).toUpperCase() + s.slice(1))
      .join("") + "Icon"
  );
}

// Serialize a parse5 element node to a self-closing Leptos view! tag
function serializeElement(node) {
  const attrs = (node.attrs || []).map((a) => `${a.name}="${a.value}"`).join(" ");
  return `<${node.tagName}${attrs ? " " + attrs : ""} />`;
}

// Parse SVG and extract inner elements as indented Leptos markup
function extractInner(svg) {
  const doc = parseFragment(svg, { sourceCodeLocationInfo: false });
  // Find the <svg> element (parse5 may wrap in a document fragment)
  const svgEl = doc.childNodes.find((n) => n.tagName === "svg");
  if (!svgEl) return "";

  return svgEl.childNodes
    .filter((n) => n.tagName) // skip text nodes
    .map((n) => `    ${serializeElement(n)}`)
    .join("\n");
}

// Build the icon!() macro block
function buildIconBlock(componentName, innerLines) {
  return `icon!(${componentName} {\n${innerLines}\n});`;
}

// Find alphabetical insertion point among existing icon!() calls
function findInsertionPoint(source, componentName) {
  const iconRegex = /^icon!\((\w+)\s*\{/gm;
  let lastMatchEnd = -1;
  let match;
  const lowerNew = componentName.toLowerCase();

  while ((match = iconRegex.exec(source)) !== null) {
    const existing = match[1].toLowerCase();
    if (existing > lowerNew) {
      // Insert before this icon — find start of line
      const lineStart = source.lastIndexOf("\n", match.index) + 1;
      return lineStart;
    }
    // Track end of this icon block (find the closing `});`)
    const blockEnd = source.indexOf("});", match.index);
    if (blockEnd !== -1) {
      lastMatchEnd = blockEnd + 3;
    }
  }

  // Insert after last icon
  if (lastMatchEnd !== -1) {
    return lastMatchEnd;
  }

  // No icons exist — insert at end of file
  return source.length;
}

async function main() {
  const names = process.argv.slice(2).filter((a) => !a.startsWith("-"));
  if (names.length === 0) {
    console.error("Usage: node scripts/add-icon.mjs <icon-name> [icon-name...]");
    console.error('  e.g. node scripts/add-icon.mjs chevron-down circle-check loader-2');
    process.exit(1);
  }

  let source = readFileSync(ICONS_RS, "utf-8");
  let added = 0;
  let skipped = 0;

  for (const name of names) {
    const componentName = toComponentName(name);

    // Check if already exists
    if (source.includes(`icon!(${componentName}`)) {
      console.log(`  ⏭ ${componentName} already exists — skipping`);
      skipped++;
      continue;
    }

    // Fetch SVG
    const url = `${LUCIDE_BASE}/${name}.svg`;
    console.log(`  ↓ Fetching ${name}.svg...`);
    let svg;
    try {
      svg = await httpsGet(url);
    } catch (err) {
      console.error(`  ✗ Failed to fetch ${name}: ${err.message}`);
      continue;
    }

    const inner = extractInner(svg);
    if (!inner.trim()) {
      console.error(`  ✗ No inner elements found in ${name}.svg`);
      continue;
    }

    const block = buildIconBlock(componentName, inner);
    const insertAt = findInsertionPoint(source, componentName);

    // Insert with surrounding newlines
    const before = source.slice(0, insertAt);
    const after = source.slice(insertAt);
    const needsLeadingNewline = before.length > 0 && !before.endsWith("\n\n");
    const needsTrailingNewline = after.length > 0 && !after.startsWith("\n");

    source =
      before +
      (needsLeadingNewline ? "\n" : "") +
      "\n" +
      block +
      (needsTrailingNewline ? "\n" : "") +
      after;

    console.log(`  ✓ ${componentName} added`);
    added++;
  }

  if (added > 0) {
    writeFileSync(ICONS_RS, source, "utf-8");
    console.log(`\n✅ ${added} icon(s) added to crates/leptos-opsis/src/icons.rs`);
    if (skipped > 0) console.log(`   ${skipped} already existed`);
    console.log("   Run: cargo check -p leptos-opsis");
  } else if (skipped > 0) {
    console.log(`\n✅ All ${skipped} icon(s) already exist`);
  } else {
    console.log("\n⚠ No icons were added");
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
