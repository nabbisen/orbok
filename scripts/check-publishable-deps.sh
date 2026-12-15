#!/usr/bin/env bash
# check-publishable-deps.sh — every published workspace crate's
# dependency on another workspace crate that is `publish = false` --
# normal, dev, or build -- must carry no version requirement (path
# only), so `cargo publish` drops it instead of looking for a release
# of a crate that will never exist (Task 159).
#
# Origin: `cargo publish -p orbok` failed at 0.32.0 with "no matching
# package named `orbok-bench`". `orbok-bench = { workspace = true }`
# gave orbok's dev-dependency on it a version requirement, even though
# orbok-bench is `publish = false`. The release preparation's own dry
# run is expected to fail for every crate but orbok-core (their own
# workspace dependencies aren't on crates.io yet), which hid this one
# real failure among the expected ones. Fixed on main in 61feff5.
#
# Reads `cargo metadata --no-deps` only -- no build, no network, no
# dependency resolution beyond the workspace's own manifests.
#
# Overridable for the self-test: CARGO_METADATA (a command whose
# stdout is the same JSON `cargo metadata --no-deps --format-version=1`
# would produce).
set -euo pipefail

cargo_metadata="${CARGO_METADATA:-cargo metadata --no-deps --format-version=1}"

metadata="$($cargo_metadata 2>/dev/null)" || {
  echo "check-publishable-deps: '$cargo_metadata' failed" >&2
  exit 1
}

# `--no-deps` lists only workspace members in `.packages`, so every
# name there is a workspace crate, never an external one -- the lookup
# below doesn't need to check `.source`/`.path` to tell them apart.
#
# `.publish` is `null` (or an absent key, same thing to jq) when a
# crate can publish (the default); `publish = false` in Cargo.toml
# shows up as `[]` (an empty registry list); `publish = ["name"]`
# shows up as that list. "Published" is `null` or non-empty.
violations="$(jq -r '
  . as $root
  | ($root.packages | map(select(.publish == [])) | map(.name)) as $unpublished
  | $root.packages[]
  | select(.publish == null or (.publish | length) > 0)
  | .name as $pname
  | .dependencies[]
  | select(.name as $d | $unpublished | index($d) != null)
  | select(.req != "*")
  | "\($pname) -> \(.name) (\(.kind // "normal"))"
' <<<"$metadata")"

if [ -n "$violations" ]; then
  echo "check-publishable-deps: a published crate depends on an unpublished workspace crate with a version requirement -- cargo publish will drop the dependency, keep the version requirement, and then fail looking for it on crates.io. Use a path-only dependency instead (no 'version' key, no 'workspace = true'):" >&2
  while IFS= read -r line; do
    echo "  $line" >&2
  done <<<"$violations"
  exit 1
fi

echo "check-publishable-deps: ok"
