/**
 * Shared upstream config loader.
 *
 * Reads repo + ref from scripts/config.json, with CLI override via --commit <ref>.
 * All sync/generate scripts should use this instead of hardcoding REPO/REF.
 */

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const config = require("../config.json");

const args = process.argv.slice(2);
const commitIdx = args.indexOf("--commit");

/** Upstream GitHub repository (owner/name). */
export const REPO = config.upstream.repo;

/** Git ref to fetch from — config.json default, overridden by --commit. */
export const REF = commitIdx !== -1 ? args[commitIdx + 1] : config.upstream.ref;

/** Whether --check (dry-run) mode was requested. */
export const CHECK_ONLY = args.includes("--check");
