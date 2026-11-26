#!/usr/bin/env node

/**
 * sync-components.mjs — Compares opsis Rust component class constants against
 * upstream shadcn/ui TSX source to detect drift.
 *
 * Comparison is **slot-based**: each Rust constant contains a `cn-{slot}` class
 * that maps directly to an upstream `data-slot="{slot}"` in the TSX. This
 * eliminates heuristic matching — every constant is compared against exactly
 * the right upstream classes.
 *
 * Three reporting buckets per constant:
 *   + uncovered:    upstream classes missing from (Rust + defaults.css)
 *   - unexplained:  opsis extras not in upstream AND not acknowledged
 *   ✓ acknowledged: opsis extras documented in opsis-additions.json
 *
 * Usage:
 *   node scripts/sync-components.mjs              # drift report
 *   node scripts/sync-components.mjs --verbose      # show full class diffs
 *   node scripts/sync-components.mjs --commit <sha> # pin upstream to specific commit
 *
 * Respects https_proxy / http_proxy env vars for corporate proxies.
 */

import { promises as fs } from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { httpsGet, rawUrl } from "./lib/fetch.mjs";
import { extractUpstreamSlots } from "./lib/parse-tsx.mjs";
import { REPO, REF } from "./lib/upstream-config.mjs";

const require = createRequire(import.meta.url);
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const SRC_DIR = path.join(ROOT, "crates", "leptos-opsis", "src");
const ADDITIONS_JSON = path.join(ROOT, "references", "opsis-additions.json");

const UPSTREAM_BASE = "apps/v4/registry/bases/base/ui";

// ── CLI flags ────────────────────────────────────────────────────────────────

const args = process.argv.slice(2);
const VERBOSE = args.includes("--verbose");

// ── Component mapping: loaded from references/components.json ────────────────
// Key = upstream TSX basename (no ext), value = local .rs basename (no ext).

const componentsJson = require("../references/components.json");
const COMPONENT_MAP = Object.fromEntries(
  Object.entries(componentsJson.components).map(([upstream, meta]) => [
    upstream,
    meta.local.replace(/^src\//, "").replace(/\.rs$/, ""),
  ])
);

// ── Rust constant extractor ─────────────────────────────────────────────────

/**
 * Extract class constants from our Rust component file.
 * Returns { CONST_NAME: normalizedClassString }
 */
function extractRustConstants(rustSrc) {
  const consts = {};

  // Match: const NAME: &str = "..."; (possibly multi-line with \ continuation)
  const constRe = /const\s+(\w+)\s*:\s*&str\s*=\s*"((?:[^"\\]|\\[\s\S])*?)"\s*;/g;
  let m;
  while ((m = constRe.exec(rustSrc)) !== null) {
    // Unescape Rust string continuations: backslash + newline + whitespace
    const raw = m[2].replace(/\\\n\s*/g, " ");
    consts[m[1]] = normalizeClasses(raw);
  }

  return consts;
}

/**
 * Group Rust constants by their cn-* slot name.
 * Returns Map<slotName, { constName: string, extras: Set<string> }>
 *
 * Example: AVATAR_BASE = "cn-avatar group/avatar isolate"
 *   → "avatar" → { constName: "AVATAR_BASE", extras: Set("group/avatar", "isolate") }
 *
 * Constants without a cn-* class are skipped (they don't participate in
 * the defaults/CN cascade and aren't comparable to upstream slots).
 */
function extractRustSlots(consts) {
  const slots = new Map();
  for (const [name, value] of Object.entries(consts)) {
    const classes = value.split(/\s+/).filter(Boolean);
    const cnClass = classes.find((c) => c.startsWith("cn-"));
    if (cnClass) {
      const slot = cnClass.replace(/^cn-/, "");
      const extras = new Set(classes.filter((c) => !c.startsWith("cn-")));
      slots.set(slot, { constName: name, extras, hooks: new Set(classes.filter((c) => c.startsWith("cn-"))) });
    }
  }
  return slots;
}

/** Normalize class string: collapse whitespace */
function normalizeClasses(s) {
  return s.replace(/\s+/g, " ").trim();
}

/** Split classes into a Set for comparison */
function classSet(s) {
  return new Set(s.split(/\s+/).filter(Boolean));
}

/** Compare two class strings, return { added, removed, common } */
function diffClasses(upstream, local) {
  const uSet = classSet(upstream);
  const lSet = classSet(local);
  const added = [...uSet].filter((c) => !lSet.has(c));
  const removed = [...lSet].filter((c) => !uSet.has(c));
  const common = [...uSet].filter((c) => lSet.has(c));
  return { added, removed, common };
}

// ── Defaults.css reader ──────────────────────────────────────────────────────
// Reads the generated defaults.css and returns a Map of slot → Set of classes.

async function readDefaults() {
  const defaultsPath = path.join(ROOT, "crates", "leptos-opsis", "style", "defaults.css");
  let css;
  try {
    css = await fs.readFile(defaultsPath, "utf-8");
  } catch {
    return new Map();
  }

  const map = new Map();
  // Match: .cn-{slot} { @apply classes; }
  const blockRe = /\.cn-([\w-]+)\s*\{\s*@apply\s+([^;]+);/g;
  let m;
  while ((m = blockRe.exec(css)) !== null) {
    const slot = m[1];
    const classes = new Set(m[2].trim().split(/\s+/).filter(Boolean));
    map.set(slot, classes);
  }

  return map;
}

// ── Acknowledged additions manifest reader ───────────────────────────────────
// Reads references/opsis-additions.json — intentional opsis extras with reasons.
// Returns Map<upstreamName, Map<constName, { classes: Set, reason: string }>>

async function readAdditions() {
  let raw;
  try {
    raw = await fs.readFile(ADDITIONS_JSON, "utf-8");
  } catch {
    return new Map();
  }
  const json = JSON.parse(raw);
  const map = new Map();
  for (const [component, consts] of Object.entries(json)) {
    if (component.startsWith("$")) continue; // skip $schema
    const constMap = new Map();
    for (const [constName, entry] of Object.entries(consts)) {
      constMap.set(constName, {
        classes: new Set(entry.classes),
        reason: entry.reason,
      });
    }
    map.set(component, constMap);
  }
  return map;
}

// ── Main ─────────────────────────────────────────────────────────────────────

async function main() {
  console.log(`🔍 Component drift report — opsis vs upstream shadcn/ui (ref: ${REF})\n`);

  const defaults = await readDefaults();
  if (defaults.size > 0) {
    console.log(`  📄 Loaded ${defaults.size} CN class defaults from crates/leptos-opsis/style/defaults.css`);
  }

  const additions = await readAdditions();
  if (additions.size > 0) {
    const totalAck = [...additions.values()].reduce((sum, m) => sum + m.size, 0);
    console.log(`  📋 Loaded ${totalAck} acknowledged additions from opsis-additions.json`);
  }
  console.log();

  const components = Object.entries(COMPONENT_MAP);
  let totalDrift = 0;
  let totalAcknowledged = 0;
  let totalChecked = 0;
  const results = [];

  for (const [upstreamName, localName] of components) {
    const tsxUrl = rawUrl(REPO, REF, `${UPSTREAM_BASE}/${upstreamName}.tsx`);
    const rustPath = path.join(SRC_DIR, `${localName}.rs`);

    // Read local Rust file
    let rustSrc;
    try {
      rustSrc = await fs.readFile(rustPath, "utf-8");
    } catch {
      console.log(`  ⚠ ${localName}.rs not found, skipping`);
      continue;
    }

    // Fetch upstream TSX
    let tsx;
    try {
      tsx = await httpsGet(tsxUrl);
    } catch (e) {
      console.log(`  ⚠ ${upstreamName}.tsx fetch failed: ${e.message}`);
      continue;
    }

    totalChecked++;
    const upstream = extractUpstreamSlots(tsx);
    const localConsts = extractRustConstants(rustSrc);
    const localSlots = extractRustSlots(localConsts);

    let hasDrift = false;
    let hasAcknowledged = false;
    const driftDetails = [];

    // Get acknowledged additions for this component
    const componentAdditions = additions.get(upstreamName) || new Map();

    // ── Slot-based comparison ────────────────────────────────────────────
    // For each Rust constant with a cn-* class, find the matching upstream
    // slot and compare. No heuristic needed — the cn-* class IS the key.

    for (const [slot, { constName, extras, hooks }] of localSlots) {
      const upstreamClasses = upstream.slots.get(slot);
      if (!upstreamClasses) continue; // no upstream match for this slot

      const defaultClasses = defaults.get(slot) || new Set();

      // Get acknowledged classes for this constant
      const ack = componentAdditions.get(constName);
      const ackClasses = ack ? ack.classes : new Set();

      // Merge Rust extras + defaults.css for coverage comparison
      const mergedCoverage = new Set([...extras, ...hooks, ...defaultClasses]);

      const uSet = classSet(upstreamClasses);
      const uncovered = [...uSet].filter((c) => !mergedCoverage.has(c));

      // Opsis extras: in Rust but not in upstream and not from defaults
      const opsisExtras = [...extras].filter(
        (c) => !uSet.has(c) && !defaultClasses.has(c)
      );
      const acknowledged = opsisExtras.filter((c) => ackClasses.has(c));
      const unexplained = opsisExtras.filter((c) => !ackClasses.has(c));

      if (uncovered.length > 0 || unexplained.length > 0) {
        hasDrift = true;
      }
      if (acknowledged.length > 0) {
        hasAcknowledged = true;
      }

      if (uncovered.length > 0 || opsisExtras.length > 0) {
        driftDetails.push({
          type: "base",
          constName,
          slot,
          added: uncovered,
          acknowledged,
          unexplained,
          ackReason: ack ? ack.reason : null,
          inDefaults: [...uSet].filter(
            (c) => defaultClasses.has(c) && !extras.has(c)
          ).length,
        });
      }
    }

    // ── Variant comparison ───────────────────────────────────────────────
    // Match cva variants against Rust *_VARIANT_* constants by name.

    if (upstream.cvaVariants?.variant) {
      for (const [variantKey, upstreamClasses] of Object.entries(
        upstream.cvaVariants.variant
      )) {
        const variantConstName = Object.keys(localConsts).find((k) => {
          const kLower = k.toLowerCase();
          return (
            kLower.includes("variant") &&
            kLower.includes(variantKey.toLowerCase())
          );
        });

        if (variantConstName && localConsts[variantConstName]) {
          const localFiltered = localConsts[variantConstName]
            .split(/\s+/)
            .filter((c) => !c.startsWith("cn-"))
            .join(" ");
          const diff = diffClasses(upstreamClasses, localFiltered);

          // Get acknowledged classes for this variant constant
          const ack = componentAdditions.get(variantConstName);
          const ackClasses = ack ? ack.classes : new Set();
          const acknowledged = diff.removed.filter((c) => ackClasses.has(c));
          const unexplained = diff.removed.filter((c) => !ackClasses.has(c));

          if (diff.added.length > 0 || unexplained.length > 0) {
            hasDrift = true;
          }
          if (acknowledged.length > 0) {
            hasAcknowledged = true;
          }

          if (diff.added.length > 0 || diff.removed.length > 0) {
            driftDetails.push({
              type: "variant",
              variant: variantKey,
              constName: variantConstName,
              added: diff.added,
              acknowledged,
              unexplained,
              ackReason: ack ? ack.reason : null,
            });
          }
        }
      }
    }

    // ── Report ───────────────────────────────────────────────────────────

    if (hasDrift) {
      totalDrift++;
      console.log(`  ⚡ ${upstreamName} → ${localName}.rs — DRIFT`);
    } else if (hasAcknowledged && driftDetails.length > 0) {
      totalAcknowledged++;
      console.log(
        `  ✓ ${upstreamName} → ${localName}.rs (acknowledged additions)`
      );
    } else {
      console.log(`  ✓ ${upstreamName} → ${localName}.rs`);
    }

    for (const d of driftDetails) {
      if (d.type === "base") {
        const label = d.inDefaults ? ` (${d.inDefaults} in defaults.css)` : "";
        console.log(`     ${d.constName} [cn-${d.slot}]${label}:`);
      } else {
        console.log(`     ${d.constName} (variant: ${d.variant}):`);
      }
      if (d.added.length > 0) {
        console.log(`       + uncovered:     ${d.added.join(" ")}`);
      }
      if (d.unexplained.length > 0) {
        console.log(`       - unexplained:   ${d.unexplained.join(" ")}`);
      }
      if (d.acknowledged.length > 0) {
        console.log(`       ✓ acknowledged:  ${d.acknowledged.join(" ")}`);
        if (VERBOSE && d.ackReason) {
          console.log(`         reason: ${d.ackReason}`);
        }
      }
    }

    if (VERBOSE) {
      for (const [slot, classes] of upstream.slots) {
        const rustSlot = localSlots.get(slot);
        if (rustSlot) {
          console.log(`     [cn-${slot}] upstream: "${classes}"`);
          console.log(
            `     [cn-${slot}] ${rustSlot.constName}: "${localConsts[rustSlot.constName]}"`
          );
        }
      }
    }

    results.push({
      upstream: upstreamName,
      local: localName,
      hasDrift,
      hasAcknowledged,
      details: driftDetails,
      upstreamSlots: upstream.slots,
      localConsts,
    });
  }

  // Summary
  console.log(`\n${"─".repeat(60)}`);
  console.log(
    `  Checked: ${totalChecked} | ` +
      `Drift: ${totalDrift} | ` +
      `Acknowledged: ${totalAcknowledged} | ` +
      `Clean: ${totalChecked - totalDrift - totalAcknowledged}`
  );
  console.log(`${"─".repeat(60)}`);

  if (totalDrift > 0) {
    console.log(`\n⚡ ${totalDrift} component(s) have unexplained drift.`);
    console.log(`   Review with: node scripts/sync-components.mjs --verbose`);
  } else {
    console.log(
      `\n✅ All ported components match upstream (${totalAcknowledged} with acknowledged additions).`
    );
  }
}

main().catch((e) => {
  console.error(`\n❌ Error: ${e.message}`);
  process.exit(1);
});
