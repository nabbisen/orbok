#!/usr/bin/env bash
# check-linux-metadata.sh — the files Flathub (and any AppStream-reading
# software center) reads about orbok are self-consistent and point at
# something real, before a release, not after one:
#
# 1. The metainfo's own <id> and newest <release version=...> agree
#    with orbok's one application ID (`crate::APP_ID` in
#    `crates/app/src/main.rs`) and the workspace version, never a
#    hand-copied literal that could drift from either.
# 2. The metainfo validates against AppStream's own schema, strictly --
#    the same strictness Flathub's own check applies (HANDOFF-065 §1).
# 3. The desktop entry validates against the freedesktop.org spec.
# 4. Every <image> screenshot URL names a real tag or full commit that
#    really holds that file -- a branch (which moves) or a ref that
#    does not exist yet would silently 404 once Flathub, or anyone
#    else, fetches it.
#
# Formerly check-pkgbuild.sh, when it also checked both Arch PKGBUILD
# templates' pkgver and sha256sums; those templates and the AUR
# automation left the repository (Task 152, RFC-065 Amendment 2 -- the
# AUR is dropped, Flathub is orbok's Linux channel). This gate keeps
# what still guards the archive's Linux files and the Flatpak.
#
# Runs in CI's Fast gate, beside check-store-manifest.sh (its Windows
# twin), so a version bump without a matching metainfo <release> entry
# fails at once, not at release time (Review 329 §4.1). Needs the full
# git history for item 4 (a shallow checkout cannot resolve an older
# tag or commit) -- CI's own checkout already uses fetch-depth: 0, for
# the same reason check-migration-integrity.sh does.
#
# Overridable for the self-test: CARGO_TOML, APP_ID_SOURCE, METAINFO,
# DESKTOP_FILE, APPSTREAMCLI, DESKTOP_FILE_VALIDATE, GIT_ROOT,
# GITHUB_REPO.
set -euo pipefail

cargo_toml="${CARGO_TOML:-Cargo.toml}"
app_id_source="${APP_ID_SOURCE:-crates/app/src/main.rs}"
appstreamcli="${APPSTREAMCLI:-appstreamcli}"
desktop_file_validate="${DESKTOP_FILE_VALIDATE:-desktop-file-validate}"
git_root="${GIT_ROOT:-.}"
github_repo="${GITHUB_REPO:-nabbisen/orbok}"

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
desktop_file="${DESKTOP_FILE:-packaging/linux/$app_id.desktop}"

tool_out="$(mktemp)"
trap 'rm -f "$tool_out"' EXIT

fail=0

# ── 1. <id> and newest <release version=...> ────────────────────────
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

  # ── 2. AppStream validation, strict, offline ───────────────────────
  if ! "$appstreamcli" validate --strict --no-net "$metainfo" >"$tool_out" 2>&1; then
    echo "check-linux-metadata: $appstreamcli validate --strict --no-net $metainfo failed:" >&2
    cat "$tool_out" >&2
    fail=1
  fi

  # ── 4. Screenshot URLs point at a real tag or commit that holds the
  #       file. Only checked when the metainfo exists -- item 1 above
  #       already reports a missing file on its own.
  while IFS= read -r url; do
    [ -n "$url" ] || continue
    prefix="https://raw.githubusercontent.com/$github_repo/"
    case "$url" in
      "$prefix"*)
        rest="${url#"$prefix"}"
        ref="${rest%%/*}"
        path="${rest#*/}"
        ;;
      *)
        echo "check-linux-metadata: $metainfo has a screenshot URL not of the form ${prefix}<ref>/<path>: $url" >&2
        fail=1
        continue
        ;;
    esac
    if [[ "$ref" =~ ^[0-9a-f]{40}$ ]]; then
      if ! git -C "$git_root" cat-file -e "$ref^{commit}" 2>/dev/null; then
        echo "check-linux-metadata: $metainfo's screenshot URL names a commit that does not exist: $ref ($url)" >&2
        fail=1
        continue
      fi
    elif git -C "$git_root" rev-parse --verify --quiet "refs/tags/$ref" >/dev/null; then
      :
    else
      echo "check-linux-metadata: $metainfo's screenshot URL's ref is neither a full 40-hex commit nor an existing tag (a branch name is not allowed, since it moves): $ref ($url)" >&2
      fail=1
      continue
    fi
    if ! git -C "$git_root" cat-file -e "$ref:$path" 2>/dev/null; then
      echo "check-linux-metadata: $metainfo's screenshot URL names a file $path that $ref does not hold: $url" >&2
      fail=1
    fi
  done < <(grep -oE '<image[^>]*>https://[^<]+</image>' "$metainfo" | sed -E 's#<image[^>]*>(.*)</image>#\1#')
fi

# ── 3. Desktop entry validation ───────────────────────────────────────
if [ ! -f "$desktop_file" ]; then
  echo "check-linux-metadata: missing $desktop_file" >&2
  fail=1
elif ! "$desktop_file_validate" "$desktop_file" >"$tool_out" 2>&1; then
  echo "check-linux-metadata: $desktop_file_validate $desktop_file failed:" >&2
  cat "$tool_out" >&2
  fail=1
fi

[ "$fail" -eq 0 ] \
  && echo "check-linux-metadata: ok: $metainfo (id $metainfo_id, newest release $metainfo_release), $desktop_file"

exit "$fail"
