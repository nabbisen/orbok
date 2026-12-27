#!/usr/bin/env bash
# scripts/publish-crates.sh — publish orbok's 11 crates to crates.io, in
# dependency order, skipping anything already there (HANDOFF-068 §1,
# RFC-068 §3.2/§3.3, after omriss's own sample §3.3).
#
# Usage:
#   CARGO_REGISTRY_TOKEN=... scripts/publish-crates.sh <version>
#
# For each crate, in dependency order (docs/src/maintainers/
# release_readiness.md "Publish to crates.io", re-derived from the real
# dependency graph, not `cargo tree`'s flattened output):
#   crates.io answers 200 -> already published at this version, skipped;
#   crates.io answers 404 -> not yet published, `cargo publish --locked`;
#   anything else         -> stop; publishing on a guess is worse than
#                             stopping (omriss's own lesson, §3.3).
# `orbok-bench` is never published (`publish = false`, Cargo.toml) --
# deliberately absent from the order below.
#
# A crate cannot be verified until every crate before it in the order is
# actually live on the registry (release_readiness.md, "2. Publish in
# dependency order") -- this is why the order matters and why this script
# publishes one at a time rather than in parallel.
#
# Tests only: CRATES_IO_BASE (default https://crates.io/api/v1/crates),
# CURL (default curl), CARGO (default cargo).
set -euo pipefail

version=${1:-}
[ -n "$version" ] || { echo "usage: $0 <version>" >&2; exit 1; }
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::publish-crates: '$version' is not X.Y.Z" >&2; exit 1; }

base=${CRATES_IO_BASE:-https://crates.io/api/v1/crates}
curl_cmd=${CURL:-curl}
cargo_cmd=${CARGO:-cargo}

# docs/src/maintainers/release_readiness.md's own order, re-derived from
# each crate's [dependencies] at every release rather than assumed to
# stay correct.
CRATES=(
  orbok-core
  orbok-models
  orbok-db
  orbok-embed
  orbok-fs
  orbok-cache
  orbok-extract
  orbok-search
  orbok-ui
  orbok-workers
  orbok
)

for crate in "${CRATES[@]}"; do
  code=$("$curl_cmd" -s -o /dev/null -w '%{http_code}' --user-agent "orbok-release-workflow" \
         "$base/$crate/$version" || true)
  case "$code" in
    200) echo "::notice::$crate $version is already on crates.io; skipped" ;;
    404) "$cargo_cmd" publish -p "$crate" --locked ;;
    *)   echo "::error::crates.io answered '$code' for $crate $version; nothing was published for $crate" >&2; exit 1 ;;
  esac
done
