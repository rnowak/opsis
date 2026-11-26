#!/usr/bin/env node

/**
 * sync-upstream.mjs — Fetches shadcn/ui theme definitions and style CSS from
 * the upstream GitHub repository and generates opsis CSS files.
 *
 * Usage:
 *   node scripts/sync-upstream.mjs            # fetch + generate
 *   node scripts/sync-upstream.mjs --check    # dry-run, report if files differ
 *   node scripts/sync-upstream.mjs --commit <sha>  # pin to a specific commit
 *
 * Respects https_proxy / http_proxy env vars for corporate proxies.
 */

import { promises as fs } from "node:fs";
import http from "node:http";
import https from "node:https";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { REPO, REF, CHECK_ONLY } from "./lib/upstream-config.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const STYLE_DIR = path.join(ROOT, "crates", "leptos-opsis", "style", "vendored");

// ── Proxy-aware HTTPS fetching ───────────────────────────────────────────────
// Node's native fetch doesn't respect http_proxy. We use HTTP CONNECT tunneling.

const PROXY_URL = process.env.https_proxy || process.env.HTTPS_PROXY ||
                  process.env.http_proxy || process.env.HTTP_PROXY || null;

function httpsGet(url) {
  return new Promise((resolve, reject) => {
    const target = new URL(url);

    function doRequest(options) {
      https.get(options, (res) => {
        if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
          // Follow redirect
          httpsGet(res.headers.location).then(resolve, reject);
          return;
        }
        if (res.statusCode !== 200) {
          reject(new Error(`HTTP ${res.statusCode} fetching ${url}`));
          return;
        }
        let data = "";
        res.on("data", (chunk) => (data += chunk));
        res.on("end", () => resolve(data));
        res.on("error", reject);
      }).on("error", reject);
    }

    if (PROXY_URL) {
      const proxy = new URL(PROXY_URL);
      const connectReq = http.request({
        host: proxy.hostname,
        port: proxy.port || 8080,
        method: "CONNECT",
        path: `${target.hostname}:443`,
      });
      connectReq.on("connect", (_res, socket) => {
        doRequest({
          hostname: target.hostname,
          path: target.pathname + target.search,
          agent: new https.Agent({ socket }),
          headers: url.includes("api.github.com")
            ? { Accept: "application/vnd.github.v3+json", "User-Agent": "opsis-sync" }
            : { "User-Agent": "opsis-sync" },
        });
      });
      connectReq.on("error", reject);
      connectReq.end();
    } else {
      doRequest({
        hostname: target.hostname,
        path: target.pathname + target.search,
        headers: url.includes("api.github.com")
          ? { Accept: "application/vnd.github.v3+json", "User-Agent": "opsis-sync" }
          : { "User-Agent": "opsis-sync" },
      });
    }
  });
}

// ── Extra vars from upstream globals.css (not in per-theme data) ─────────────
// These go in the neutral default (:root / .dark) block only.

const EXTRA_VARS_LIGHT = {
  "destructive-foreground": "oklch(0.97 0.01 17)",
  surface: "oklch(0.98 0 0)",
  "surface-foreground": "var(--foreground)",
  code: "var(--surface)",
  "code-foreground": "var(--surface-foreground)",
  "code-highlight": "oklch(0.96 0 0)",
  "code-number": "oklch(0.56 0 0)",
  selection: "oklch(0.145 0 0)",
  "selection-foreground": "oklch(1 0 0)",
};

const EXTRA_VARS_DARK = {
  "destructive-foreground": "oklch(0.58 0.22 27)",
  surface: "oklch(0.2 0 0)",
  "surface-foreground": "oklch(0.708 0 0)",
  code: "var(--surface)",
  "code-foreground": "var(--surface-foreground)",
  "code-highlight": "oklch(0.27 0 0)",
  "code-number": "oklch(0.72 0 0)",
  selection: "oklch(0.922 0 0)",
  "selection-foreground": "oklch(0.205 0 0)",
};

// ── Helpers ──────────────────────────────────────────────────────────────────

function rawUrl(filePath) {
  return `https://raw.githubusercontent.com/${REPO}/${REF}/${filePath}`;
}

function apiUrl(dirPath) {
  return `https://api.github.com/repos/${REPO}/contents/${dirPath}?ref=${REF}`;
}

async function fetchText(url) {
  return httpsGet(url);
}

async function fetchJson(url) {
  const text = await httpsGet(url);
  return JSON.parse(text);
}

// ── Parse themes.ts ──────────────────────────────────────────────────────────
// The file is structured TS but the data is simple object literals.
// We parse it with regex rather than importing ts-morph.

function parseThemes(tsSource) {
  const themes = [];

  // Remove the import line and export wrapper, leaving just the array contents
  const arrayContent = tsSource
    .replace(/^import.*$/gm, "")
    .replace(/^export const THEMES.*=\s*\[/m, "")
    .replace(/\]\s*;?\s*$/, "");

  // Split into theme blocks by finding top-level `{` `}` pairs
  const blocks = splitTopLevelObjects(arrayContent);

  for (const block of blocks) {
    const nameMatch = block.match(/name:\s*"([^"]+)"/);
    const titleMatch = block.match(/title:\s*"([^"]+)"/);
    if (!nameMatch || !titleMatch) continue;

    const name = nameMatch[1];
    const title = titleMatch[1];

    const light = extractVarsFromBlock(block, "light");
    const dark = extractVarsFromBlock(block, "dark");

    themes.push({ name, title, light, dark });
  }

  return themes;
}

/** Split text into top-level `{ ... }` blocks (brace-counting). */
function splitTopLevelObjects(text) {
  const blocks = [];
  let depth = 0;
  let start = -1;

  for (let i = 0; i < text.length; i++) {
    if (text[i] === "{") {
      if (depth === 0) start = i;
      depth++;
    } else if (text[i] === "}") {
      depth--;
      if (depth === 0 && start !== -1) {
        blocks.push(text.slice(start, i + 1));
        start = -1;
      }
    }
  }

  return blocks;
}

/** Extract a `light: { ... }` or `dark: { ... }` sub-object from a theme block. */
function extractVarsFromBlock(block, mode) {
  // Find `light:` or `dark:` then brace-count to extract the object
  const modeIdx = block.indexOf(`${mode}:`);
  if (modeIdx === -1) return {};

  const braceStart = block.indexOf("{", modeIdx);
  if (braceStart === -1) return {};

  let depth = 0;
  let end = braceStart;
  for (let i = braceStart; i < block.length; i++) {
    if (block[i] === "{") depth++;
    else if (block[i] === "}") {
      depth--;
      if (depth === 0) {
        end = i;
        break;
      }
    }
  }

  const inner = block.slice(braceStart + 1, end);

  const vars = {};
  // Match both quoted and unquoted keys: key: "value" or "key-name": "value"
  const varRegex = /(?:"([^"]+)"|(\w[\w-]*))\s*:\s*"([^"]+)"/g;
  let varMatch;
  while ((varMatch = varRegex.exec(inner)) !== null) {
    const key = varMatch[1] || varMatch[2];
    vars[key] = varMatch[3];
  }
  return vars;
}

function parseBaseColorNames(tsSource) {
  // Extract the array of names from: ["neutral", "stone", ...]
  const match = tsSource.match(/\[([^\]]+)\]/);
  if (!match) return [];
  return [...match[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
}

// ── Generate themes.css ─────────────────────────────────────────────────────

function varsToCSS(vars, indent = "  ") {
  return Object.entries(vars)
    .map(([key, value]) => `${indent}--${key}: ${value};`)
    .join("\n");
}

function generateThemesCSS(themes, baseColorNames, commitSha) {
  const lines = [];
  const baseSet = new Set(baseColorNames);

  lines.push(`/* ══════════════════════════════════════════════════════════════`);
  lines.push(`   Opsis Theme Variables — AUTO-GENERATED by sync-upstream.mjs`);
  lines.push(`   Source: github.com/${REPO} (ref: ${REF})`);
  lines.push(`   Upstream commit: ${commitSha}`);
  lines.push(``);
  lines.push(`   DO NOT EDIT — run \`npm run sync\` to regenerate.`);
  lines.push(`   ══════════════════════════════════════════════════════════════ */`);
  lines.push(``);

  // Find the neutral/default theme
  const neutralTheme = themes.find((t) => t.name === "neutral");
  if (!neutralTheme) throw new Error("No 'neutral' theme found in upstream");

  // ── Default (Neutral) — :root / .dark ──────────────────────────
  lines.push(`/* ── Default (Neutral) theme ──────────────────────────────── */`);
  lines.push(`:root {`);
  lines.push(varsToCSS(neutralTheme.light));
  lines.push(varsToCSS(EXTRA_VARS_LIGHT));
  lines.push(`}`);
  lines.push(``);
  lines.push(`.dark {`);
  lines.push(varsToCSS(neutralTheme.dark));
  lines.push(varsToCSS(EXTRA_VARS_DARK));
  lines.push(`}`);
  lines.push(``);

  // ── Other base colors ─────────────────────────────────────────
  const otherBases = themes.filter(
    (t) => baseSet.has(t.name) && t.name !== "neutral"
  );

  if (otherBases.length > 0) {
    lines.push(`/* ══════════════════════════════════════════════════════════════`);
    lines.push(`   Base color themes — set ALL variables.`);
    lines.push(`   Applied via .theme-{name} class on <html>.`);
    lines.push(`   ══════════════════════════════════════════════════════════════ */`);
    lines.push(``);
  }

  for (const theme of otherBases) {
    lines.push(`/* ── ${theme.title} ──${pad(theme.title)} */`);
    lines.push(`.theme-${theme.name} {`);
    lines.push(varsToCSS(theme.light));
    lines.push(`}`);
    lines.push(`.theme-${theme.name}.dark {`);
    lines.push(varsToCSS(theme.dark));
    lines.push(`}`);
    lines.push(``);
  }

  // ── Accent/theme colors ───────────────────────────────────────
  const accents = themes.filter((t) => !baseSet.has(t.name));

  if (accents.length > 0) {
    lines.push(`/* ══════════════════════════════════════════════════════════════`);
    lines.push(`   Accent color themes — override primary / secondary / chart.`);
    lines.push(`   Layer ON TOP of a base color via .accent-{name} on <html>.`);
    lines.push(`   ══════════════════════════════════════════════════════════════ */`);
    lines.push(``);
  }

  for (const theme of accents) {
    lines.push(`/* ── ${theme.title} accent ──${pad(theme.title + " accent")} */`);
    lines.push(`.accent-${theme.name} {`);
    lines.push(varsToCSS(theme.light));
    lines.push(`}`);
    lines.push(`.accent-${theme.name}.dark {`);
    lines.push(varsToCSS(theme.dark));
    lines.push(`}`);
    lines.push(``);
  }

  return lines.join("\n");
}

function pad(label) {
  // Pad with ─ chars to make a nice header comment
  const targetLen = 56;
  const remaining = Math.max(1, targetLen - label.length - 5);
  return "─".repeat(remaining);
}

// ── Fetch and write style CSS files ─────────────────────────────────────────

async function syncStyles() {
  console.log("📦 Fetching available styles from GitHub API...");

  let styleFiles;
  try {
    const entries = await fetchJson(
      apiUrl("apps/v4/registry/styles")
    );
    styleFiles = entries
      .filter((e) => e.name.startsWith("style-") && e.name.endsWith(".css"))
      .map((e) => e.name);
  } catch (err) {
    // Fallback: if API rate-limited, use known styles
    console.warn(`  ⚠ GitHub API failed (${err.message}), using known style list`);
    styleFiles = [
      "style-luma.css",
      "style-lyra.css",
      "style-maia.css",
      "style-mira.css",
      "style-nova.css",
      "style-rhea.css",
      "style-sera.css",
      "style-vega.css",
    ];
  }

  console.log(`  Found ${styleFiles.length} styles: ${styleFiles.map((f) => f.replace("style-", "").replace(".css", "")).join(", ")}`);

  const results = [];
  for (const file of styleFiles) {
    const url = rawUrl(`apps/v4/registry/styles/${file}`);
    const dest = path.join(STYLE_DIR, file);
    console.log(`  ↓ ${file}`);

    const content = await fetchText(url);

    if (CHECK_ONLY) {
      const existing = await fs.readFile(dest, "utf-8").catch(() => null);
      if (existing !== content) {
        console.log(`    ✗ CHANGED (${content.length} bytes)`);
        results.push({ file, changed: true });
      } else {
        console.log(`    ✓ up to date`);
        results.push({ file, changed: false });
      }
    } else {
      await fs.writeFile(dest, content, "utf-8");
      console.log(`    ✓ written (${content.length} bytes)`);
      results.push({ file, changed: true });
    }
  }

  return results;
}

// ── Main ─────────────────────────────────────────────────────────────────────

async function main() {
  console.log(`🔄 Syncing opsis CSS from upstream shadcn/ui (ref: ${REF})`);
  console.log(`   Mode: ${CHECK_ONLY ? "CHECK (dry-run)" : "WRITE"}`);
  console.log(``);

  // 0. Resolve the actual commit SHA for the ref (used in headers + metadata)
  let commitSha = REF;
  try {
    const refData = await fetchJson(
      `https://api.github.com/repos/${REPO}/commits/${REF}`
    );
    commitSha = refData.sha;
    console.log(`📌 Upstream commit: ${commitSha.slice(0, 12)}`);
  } catch {
    console.log(`📌 Using ref as-is: ${REF} (could not resolve commit SHA)`);
  }
  console.log(``);

  // 1. Fetch theme definitions
  console.log("📎 Fetching themes.ts...");
  const themesTs = await fetchText(
    rawUrl("apps/v4/registry/themes.ts")
  );
  console.log("📎 Fetching base-colors.ts...");
  const baseColorsTs = await fetchText(
    rawUrl("apps/v4/registry/base-colors.ts")
  );

  // 2. Parse
  const themes = parseThemes(themesTs);
  const baseColorNames = parseBaseColorNames(baseColorsTs);

  console.log(
    `  Parsed ${themes.length} themes (${baseColorNames.length} base colors, ${themes.length - baseColorNames.length} accent colors)`
  );
  console.log(`  Base colors: ${baseColorNames.join(", ")}`);
  console.log(
    `  Accent colors: ${themes
      .filter((t) => !baseColorNames.includes(t.name))
      .map((t) => t.name)
      .join(", ")}`
  );
  console.log(``);

  // 3. Generate themes.css
  const themesCSS = generateThemesCSS(themes, baseColorNames, commitSha);
  const themesPath = path.join(STYLE_DIR, "themes.css");

  // Track whether themes.css differs
  let themesChanged = false;

  if (CHECK_ONLY) {
    const existing = await fs.readFile(themesPath, "utf-8").catch(() => null);
    if (existing !== themesCSS) {
      console.log("📝 themes.css: CHANGED");
      themesChanged = true;
    } else {
      console.log("📝 themes.css: up to date");
    }
  } else {
    await fs.writeFile(themesPath, themesCSS, "utf-8");
    console.log(
      `📝 themes.css written (${themes.length} themes, ${themesCSS.length} bytes)`
    );
  }

  console.log(``);

  // 4. Fetch style CSS files
  const styleResults = await syncStyles();

  // 5. Fetch tailwind.css (custom variants + keyframes)
  console.log(``);
  console.log("📎 Fetching tailwind.css (custom variants + keyframes)...");
  const tailwindUrl = rawUrl("packages/shadcn/src/tailwind.css");
  const tailwindContent = await fetchText(tailwindUrl);
  const tailwindPath = path.join(STYLE_DIR, "tailwind.css");
  let tailwindChanged = false;

  if (CHECK_ONLY) {
    const existing = await fs.readFile(tailwindPath, "utf-8").catch(() => null);
    if (existing !== tailwindContent) {
      console.log("  ✗ CHANGED");
      tailwindChanged = true;
    } else {
      console.log("  ✓ up to date");
    }
  } else {
    await fs.writeFile(tailwindPath, tailwindContent, "utf-8");
    console.log(`  ✓ written (${tailwindContent.length} bytes)`);
  }

  console.log(``);

  // 6. Write metadata
  if (!CHECK_ONLY) {
    const metadata = {
      repo: REPO,
      ref: REF,
      commit: commitSha,
      syncedAt: new Date().toISOString(),
      files: {
        "themes.css": {
          source: "apps/v4/registry/themes.ts + apps/v4/registry/base-colors.ts",
          generated: true,
          themes: themes.length,
          baseColors: baseColorNames.length,
          accentColors: themes.length - baseColorNames.length,
        },
        "tailwind.css": {
          source: "packages/shadcn/src/tailwind.css",
          generated: false,
        },
        ...Object.fromEntries(
          styleResults.map((r) => [
            r.file,
            { source: `apps/v4/registry/styles/${r.file}`, generated: false },
          ])
        ),
      },
    };

    const metaPath = path.join(STYLE_DIR, ".upstream-sync.json");
    await fs.writeFile(metaPath, JSON.stringify(metadata, null, 2) + "\n", "utf-8");
    console.log(`📋 .upstream-sync.json written`);
  }

  // 7. Summary
  console.log(``);
  if (CHECK_ONLY) {
    const changed = styleResults.filter((r) => r.changed).length;
    if (changed > 0 || themesChanged || tailwindChanged) {
      const total = changed + (themesChanged ? 1 : 0) + (tailwindChanged ? 1 : 0);
      console.log(
        `⚠ ${total} file(s) differ from upstream. Run \`npm run sync\` to update.`
      );
      process.exit(1);
    } else {
      console.log(`✅ All files are up to date with upstream.`);
    }
  } else {
    console.log(`✅ Sync complete! Run \`npm run build\` to rebuild dist CSS.`);
  }
}

main().catch((err) => {
  console.error(`❌ Sync failed: ${err.message}`);
  if (err.message.includes("fetch")) {
    console.error(
      `   Hint: If behind a proxy, set https_proxy env var (e.g., export https_proxy=http://proxy:8080)`
    );
  }
  process.exit(1);
});
