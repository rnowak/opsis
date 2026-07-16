#!/usr/bin/env bash
#
# Publish leptos-opsis to crates.io and npm.
#
# Usage:
#   ./scripts/publish.sh <version>              # publish everything
#   ./scripts/publish.sh <version> --dry-run     # simulate without publishing
#
# Resumable: each step checks whether it has already been performed and skips
# if so, allowing you to fix a problem and re-run safely.
#
set -euo pipefail

# ──────────────────────────── helpers ─────────────────────────────

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
RESET='\033[0m'

info()  { printf "${CYAN}==> %s${RESET}\n" "$*"; }
ok()    { printf "${GREEN} ✓  %s${RESET}\n" "$*"; }
warn()  { printf "${YELLOW} ⚠  %s${RESET}\n" "$*"; }
die()   { printf "${RED}ERROR: %s${RESET}\n" "$*" >&2; exit 1; }

# Extract version from a Cargo.toml (first `version = "…"` line in [package]).
cargo_version() {
  sed -n '/^\[package\]/,/^\[/{s/^version = "\(.*\)"/\1/p;}' "$1"
}

# Extract version from package.json.
npm_version() {
  node -p "require('$1').version"
}

# Check if a crate version is already published on crates.io.
crate_is_published() {
  local name="$1" ver="$2"
  local status
  status=$(curl -s -o /dev/null -w "%{http_code}" \
    "https://crates.io/api/v1/crates/${name}/${ver}")
  [[ "$status" == "200" ]]
}

# Check if an npm package version is already published.
npm_is_published() {
  local name="$1" ver="$2"
  npm view "${name}@${ver}" version >/dev/null 2>&1
}

# ──────────────────────────── args ────────────────────────────────

VERSION="${1:?Usage: publish.sh <version> [--dry-run]}"
DRY_RUN=false
[[ "${2:-}" == "--dry-run" ]] && DRY_RUN=true

if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?$ ]]; then
  die "'$VERSION' is not valid semver (expected X.Y.Z or X.Y.Z-pre.N)"
fi

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

MACROS_TOML="crates/leptos-leptos-opsis-macros/Cargo.toml"
OPSIS_TOML="crates/leptos-opsis/Cargo.toml"
PACKAGE_JSON="package.json"

info "Publishing @leptos-opsis/styles v${VERSION}$( $DRY_RUN && echo ' (dry run)' || true )"
echo

# ──────────────────────── 1. prerequisites ────────────────────────

info "Checking prerequisites"

command -v cargo >/dev/null || die "cargo not found"
command -v npm   >/dev/null || die "npm not found"
command -v node  >/dev/null || die "node not found"
command -v curl  >/dev/null || die "curl not found"
command -v git   >/dev/null || die "git not found"
command -v sed   >/dev/null || die "sed not found"

if ! $DRY_RUN && ! git diff --quiet HEAD 2>/dev/null; then
  die "Working tree is dirty — commit or stash changes first"
fi

ok "Prerequisites OK"
echo

# ──────────────────────── 2. bump versions ────────────────────────

info "Bumping versions → ${VERSION}"

bump_cargo_version() {
  local file="$1" current
  current="$(cargo_version "$file")"
  if [[ "$current" == "$VERSION" ]]; then
    ok "  ${file} already at ${VERSION}"
  else
    # macOS sed requires -i '' for in-place without backup
    if [[ "$(uname)" == "Darwin" ]]; then
      sed -i '' "s/^version = \"${current}\"/version = \"${VERSION}\"/" "$file"
    else
      sed -i "s/^version = \"${current}\"/version = \"${VERSION}\"/" "$file"
    fi
    ok "  ${file}: ${current} → ${VERSION}"
  fi
}

bump_cargo_version "$MACROS_TOML"
bump_cargo_version "$OPSIS_TOML"

# Ensure opsis's dep on leptos-opsis-macros includes a version for crates.io.
# Cargo ignores `path` when publishing; `version` is required.
if grep -q 'leptos-opsis-macros = { path = "../leptos-opsis-macros"' "$OPSIS_TOML" && \
   ! grep -q "leptos-opsis-macros = { version" "$OPSIS_TOML"; then
  if [[ "$(uname)" == "Darwin" ]]; then
    sed -i '' 's|leptos-opsis-macros = { path = "../leptos-opsis-macros"|leptos-opsis-macros = { version = "'"${VERSION}"'", path = "../leptos-opsis-macros"|' "$OPSIS_TOML"
  else
    sed -i 's|leptos-opsis-macros = { path = "../leptos-opsis-macros"|leptos-opsis-macros = { version = "'"${VERSION}"'", path = "../leptos-opsis-macros"|' "$OPSIS_TOML"
  fi
  ok "  ${OPSIS_TOML}: added version pin to leptos-opsis-macros dep"
elif grep -q "leptos-opsis-macros = { version" "$OPSIS_TOML"; then
  # Update existing version pin
  if [[ "$(uname)" == "Darwin" ]]; then
    sed -i '' 's|leptos-opsis-macros = { version = "[^"]*"|leptos-opsis-macros = { version = "'"${VERSION}"'"|' "$OPSIS_TOML"
  else
    sed -i 's|leptos-opsis-macros = { version = "[^"]*"|leptos-opsis-macros = { version = "'"${VERSION}"'"|' "$OPSIS_TOML"
  fi
  ok "  ${OPSIS_TOML}: updated leptos-opsis-macros version pin"
fi

# Bump package.json
CURRENT_NPM="$(npm_version "$PACKAGE_JSON")"
if [[ "$CURRENT_NPM" == "$VERSION" ]]; then
  ok "  ${PACKAGE_JSON} already at ${VERSION}"
else
  npm version "$VERSION" --no-git-tag-version --allow-same-version >/dev/null
  ok "  ${PACKAGE_JSON}: ${CURRENT_NPM} → ${VERSION}"
fi

echo

# ──────────────── 3. build CSS (dist/ needed for embedded-css) ────

info "Building CSS"

npm run build --silent
ok "crates/leptos-opsis/dist/opsis.css built"

# Ensure dist/ is included in the cargo package for embedded-css.
# Cargo excludes gitignored files by default; we need an explicit `include`
# or we temporarily un-ignore dist/ during packaging. We use cargo's
# package.include to be explicit.
if ! grep -q '^\[package\]' "$OPSIS_TOML" || ! grep -q 'include' "$OPSIS_TOML"; then
  warn "dist/ is gitignored and not in Cargo.toml [package].include"
  warn "The embedded-css feature won't work from crates.io without it."
  warn "Consider adding: include = [\"src/**/*\", \"style/**/*\", \"dist/**/*\", \"Cargo.toml\"]"
fi

echo

# ──────────────────────── 4. verify builds ────────────────────────

info "Verifying builds"

cargo check -p leptos-opsis-macros --quiet
ok "leptos-opsis-macros compiles"

cargo check -p leptos-opsis --quiet
ok "leptos-opsis compiles"

cargo check -p leptos-opsis --features hydrate --quiet
ok "leptos-opsis (hydrate) compiles"

echo

# ──────────── 5. publish leptos-opsis-macros to crates.io ────────────────

info "Publishing leptos-opsis-macros v${VERSION} to crates.io"

if crate_is_published "leptos-opsis-macros" "$VERSION"; then
  ok "leptos-opsis-macros@${VERSION} already published — skipping"
else
  if $DRY_RUN; then
    cargo publish -p leptos-opsis-macros --dry-run --quiet 2>&1
    ok "leptos-opsis-macros dry run passed"
  else
    cargo publish -p leptos-opsis-macros
    ok "leptos-opsis-macros@${VERSION} published"

    # Wait for crates.io to index it so leptos-opsis can resolve the dep
    info "Waiting for crates.io to index leptos-opsis-macros@${VERSION}..."
    for i in $(seq 1 30); do
      if crate_is_published "leptos-opsis-macros" "$VERSION"; then
        ok "Indexed after ~${i}0s"
        break
      fi
      if [[ $i -eq 30 ]]; then
        die "Timed out waiting for crates.io to index leptos-opsis-macros@${VERSION}"
      fi
      sleep 10
    done
  fi
fi

echo

# ──────────────── 6. publish leptos-opsis to crates.io ───────────────────

info "Publishing @leptos-opsis/styles v${VERSION} to crates.io"

if crate_is_published "leptos-opsis" "$VERSION"; then
  ok "@leptos-opsis/styles@${VERSION} already published — skipping"
else
  if $DRY_RUN; then
    cargo publish -p leptos-opsis --dry-run --quiet 2>&1
    ok "leptos-opsis dry run passed"
  else
    cargo publish -p leptos-opsis
    ok "@leptos-opsis/styles@${VERSION} published"
  fi
fi

echo

# ──────────────── 7. publish npm package ──────────────────────────

info "Publishing @leptos-opsis/styles v${VERSION} to npm"

if npm_is_published "@leptos-opsis/styles" "$VERSION"; then
  ok "@leptos-opsis/styles@${VERSION} already published — skipping"
else
  if $DRY_RUN; then
    npm publish --access public --dry-run 2>&1
    ok "npm dry run passed"
  else
    npm publish --access public
    ok "@leptos-opsis/styles@${VERSION} published"
  fi
fi

echo

# ──────────────── 8. git tag & commit ─────────────────────────────

TAG="v${VERSION}"

if $DRY_RUN; then
  info "Dry run — skipping git commit and tag"
  ok "Would commit version bump and tag ${TAG}"
else
  info "Creating release commit and tag"

  if git rev-parse "$TAG" >/dev/null 2>&1; then
    ok "Tag ${TAG} already exists — skipping"
  else
    # Stage only the version-bumped files
    git add "$MACROS_TOML" "$OPSIS_TOML" "$PACKAGE_JSON"

    # Only commit if there are staged changes
    if git diff --cached --quiet; then
      ok "No version changes to commit (already committed)"
    else
      git commit -m "chore(release): v${VERSION}"
    fi

    git tag -a "$TAG" -m "Release ${VERSION}"
    ok "Tagged ${TAG}"
  fi

  echo
  warn "Push when ready:"
  echo "  git push && git push origin ${TAG}"
fi

echo
info "Done! 🎉"
