#!/usr/bin/env node

/**
 * generate-defaults.mjs — Generates crates/leptos-opsis/style/defaults.css from upstream shadcn/ui
 * TSX source. This file provides upstream base classes as fallback defaults for
 * all components, imported in @layer base BEFORE style-specific CN classes.
 *
 * Usage:
 *   node scripts/generate-defaults.mjs              # generate defaults.css
 *   node scripts/generate-defaults.mjs --check      # dry-run (exit 1 if changed)
 *   node scripts/generate-defaults.mjs --commit <sha>  # pin upstream commit
 *
 * Respects https_proxy / http_proxy env vars for corporate proxies.
 */

import { promises as fs } from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { httpsGet, rawUrl } from "./lib/fetch.mjs";
import { extractUpstreamSlots } from "./lib/parse-tsx.mjs";
import { REPO, REF, CHECK_ONLY as CHECK } from "./lib/upstream-config.mjs";

const require = createRequire(import.meta.url);
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const DEFAULTS_CSS = path.join(ROOT, "crates", "leptos-opsis", "style", "defaults.css");

const UPSTREAM_BASE = "apps/v4/registry/bases/base/ui";

// ── Component mapping: loaded from references/components.json ────────────────
// Key = upstream TSX basename, value = same (used as TSX fetch key).

const componentsJson = require("../references/components.json");
const COMPONENT_MAP = Object.fromEntries(
  Object.keys(componentsJson.components).map((name) => [name, name])
);

// ── Class filtering ─────────────────────────────────────────────────────────

/**
 * Filter out classes that can't be used in @apply directives.
 * These are HTML-only markers that don't generate CSS properties:
 * - group, group/name — group markers
 * - peer, peer/name — peer markers
 * - cn-* — style hook classes (plain rules in style CSS)
 * Returns { applyClasses, htmlOnlyClasses }
 */
function splitClasses(classStr, slot) {
  // Base TSX starts with its own hook class (`cn-card`), which is the selector itself.
  const all = classStr.split(/\s+/).filter((c) => c && c !== `cn-${slot}`);
  const htmlOnly = [];
  const applyable = [];

  for (const cls of all) {
    // cn-* hooks are style-CSS rules, not utilities, so @apply can't take them.
    if (/^(?:group|peer)(?:\/\S+)?$/.test(cls) || cls.startsWith("cn-")) {
      htmlOnly.push(cls);
    } else {
      applyable.push(cls);
    }
  }

  return {
    applyClasses: applyable.join(" "),
    htmlOnlyClasses: htmlOnly,
  };
}

// ── CSS generation ──────────────────────────────────────────────────────────

function generateCss(allEntries) {
  const lines = [
    "/*",
    " * Auto-generated from upstream shadcn/ui TSX — do not edit manually.",
    ` * Source: github.com/${REPO} (ref: ${REF})`,
    " * Re-generate with: npm run sync:defaults",
    " *",
    " * These provide upstream TSX base classes as fallback defaults.",
    " * Style CSS (.style-nova .cn-X) overrides via higher specificity within @layer base.",
    " *",
    " * NOTE: group/name and peer/name markers are excluded — they are HTML-only",
    " * class markers that must remain in Rust *_BASE constants.",
    " */",
    "",
  ];

  for (const { component, entries } of allEntries) {
    if (entries.length === 0) continue;

    lines.push(`/* ${component}.tsx */`);
    for (const { slot, classes } of entries) {
      const { applyClasses, htmlOnlyClasses } = splitClasses(classes, slot);
      if (!applyClasses) continue;

      const selector = `.cn-${slot}`;
      if (htmlOnlyClasses.length > 0) {
        lines.push(`/* HTML-only markers kept in Rust: ${htmlOnlyClasses.join(" ")} */`);
      }
      lines.push(`${selector} {`);
      lines.push(`  @apply ${applyClasses};`);
      lines.push("}");
    }
    lines.push("");
  }

  return lines.join("\n");
}

// ── Main ─────────────────────────────────────────────────────────────────────

async function main() {
  const mode = CHECK ? "Checking" : "Generating";
  console.log(`🔄 ${mode} defaults.css from upstream shadcn/ui (ref: ${REF})\n`);

  const components = Object.entries(COMPONENT_MAP);
  const allEntries = [];
  let totalSlots = 0;

  for (const [upstreamName] of components) {
    const tsxUrl = rawUrl(REPO, REF, `${UPSTREAM_BASE}/${upstreamName}.tsx`);

    let tsx;
    try {
      tsx = await httpsGet(tsxUrl);
    } catch (err) {
      console.log(`  ⚠ Could not fetch ${upstreamName}.tsx: ${err.message}`);
      continue;
    }

    const { slots } = extractUpstreamSlots(tsx);
    const entries = [...slots].map(([slot, classes]) => ({ slot, classes }));

    if (entries.length > 0) {
      allEntries.push({ component: upstreamName, entries });
      totalSlots += entries.length;
      const slotNames = entries.map((e) => e.slot).join(", ");
      console.log(`  ✓ ${upstreamName}.tsx → ${entries.length} slot(s): ${slotNames}`);
    } else {
      console.log(`  - ${upstreamName}.tsx → no extractable classes`);
    }
  }

  console.log(`\n  Total: ${totalSlots} slot defaults from ${allEntries.length} components\n`);

  const css = generateCss(allEntries);

  if (CHECK) {
    let existing = "";
    try {
      existing = await fs.readFile(DEFAULTS_CSS, "utf-8");
    } catch {
      // File doesn't exist yet
    }
    if (existing === css) {
      console.log("✅ defaults.css is up to date.");
      process.exit(0);
    } else {
      console.log("⚠  defaults.css is outdated — run: npm run sync:defaults");
      process.exit(1);
    }
  }

  await fs.writeFile(DEFAULTS_CSS, css, "utf-8");
  console.log(`✅ Written ${DEFAULTS_CSS}`);
}

main().catch((err) => {
  console.error("❌ Error:", err.message);
  process.exit(1);
});
