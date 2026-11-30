#!/usr/bin/env bash
# check-linux-metadata.sh — the AppStream metadata's own <id> and newest
# <release version=...> agree with orbok's one application ID
# (`crate::APP_ID` in `crates/app/src/main.rs`) and the workspace
# version, never a hand-copied literal that could drift from either.
#
# Formerly check-pkgbuild.sh, when it also checked both Arch PKGBUILD
# templates' pkgver and sha256sums; those templates and the AUR
# automation left the repository (Task 152, RFC-065 Amendment 2 -- the
# AUR is dropped, Flathub is orbok's Linux channel). This gate keeps
# what still guards the archive's Linux files and the Flatpak.
#
# Runs in CI's Fast gate, beside check-store-manifest.sh (its Windows
# twin), so a version bump without a matching metainfo <release> entry
# fails at once, not at release time (Review 329 §4.1).
#
# Overridable for the self-test: CARGO_TOML, APP_ID_SOURCE, METAINFO.
set -euo pipefail

cargo_toml="${CARGO_TOML:-Cargo.toml}"
app_id_source="${APP_ID_SOURCE:-crates/app/src/main.rs}"

[ -f "$cargo_toml" ] || { echo "check-linux-metadata: missing $cargo_toml" >&2; exit 1; }

# The `version = "..."` line inside [workspace.package].
workspace_version="$(awk '
  /^\[/ { in_section = ($0 == "[workspace.package]") ; next }
  in_section && /^[[:space:]]*version[[:space:]]*=/ {
    line = $0; sub(/^[^"]*"/, "", line); sub(/".*$/, "", line); print line; exit
  }
' "$cargo_toml")"
[ -n "$workspace_version" ] \
  || { echo "check-linux-metadata: no version in [workspace.package] of $cargo_toml" >&2; exit 1; }

[ -f "$app_id_source" ] || { echo "check-linux-metadata: missing $app_id_source" >&2; exit 1; }
app_id="$(sed -n 's/.*pub(crate) const APP_ID: &str = "\([^"]*\)".*/\1/p' "$app_id_source")"
[ -n "$app_id" ] \
  || { echo "check-linux-metadata: no 'pub(crate) const APP_ID: &str = \"...\"' line in $app_id_source" >&2; exit 1; }

metainfo="${METAINFO:-packaging/flatpak/$app_id.metainfo.xml}"

fail=0

if [ ! -f "$metainfo" ]; then
  echo "check-linux-metadata: missing $metainfo" >&2
  fail=1
else
  metainfo_id="$(sed -n 's#.*<id>\([^<]*\)</id>.*#\1#p' "$metainfo" | head -1)"
  if [ "$metainfo_id" != "$app_id" ]; then
    echo "check-linux-metadata: $metainfo's <id>$metainfo_id</id> does not match APP_ID ($app_id_source: $app_id)" >&2
    fail=1
  fi
  metainfo_release="$(grep -m1 -oE '<release version="[^"]+"' "$metainfo" | sed -E 's/.*version="([^"]+)"/\1/')"
  if [ -z "$metainfo_release" ]; then
    echo "check-linux-metadata: $metainfo has no '<release version=\"...\">' line" >&2
    fail=1
  elif [ "$metainfo_release" != "$workspace_version" ]; then
    echo "check-linux-metadata: $metainfo's newest <release version=\"$metainfo_release\"> does not match the workspace version $workspace_version -- add a release entry in the release commit" >&2
    fail=1
  fi
  [ "$fail" -eq 0 ] && echo "check-linux-metadata: ok: $metainfo (id $metainfo_id, newest release $metainfo_release)"
fi

exit "$fail"
