#!/usr/bin/env bash
# check-existing-release.sh — release.yml's `release` job (Review 344
# §2.4.2): a GitHub Release at this tag must not be silently "left as
# is" just because it exists. If it exists, its assets must be exactly
# the archive and sidecar just built, by name AND by the sidecar's own
# recorded sha256 -- not merely present.
#
#   check-existing-release.sh <tag> <local-archive> <local-sha256-file>
#
# Prints one word to stdout and exits 0:
#   create   no release exists at this tag -- create one.
#   skip     a release exists and its assets already match exactly --
#            safe to leave as is (a rerun after a partial earlier run).
# Exits 1, with ::error::, and prints nothing to stdout, when a release
# exists but is missing an asset or its sha256 differs -- a different
# archive must never be published silently under an existing tag.
#
# Overridable for the self-test: GH (the `gh` binary to call).
set -euo pipefail

tag="${1:-}"
archive="${2:-}"
sha_file="${3:-}"
[ -n "$tag" ] && [ -n "$archive" ] && [ -n "$sha_file" ] || {
  echo "usage: $0 <tag> <local-archive> <local-sha256-file>" >&2
  exit 1
}

gh_cmd="${GH:-gh}"
archive_name="$(basename "$archive")"
sha_name="$(basename "$sha_file")"

assets_json="$("$gh_cmd" release view "$tag" --json assets 2>/dev/null || true)"
if [ -z "$assets_json" ]; then
  echo "create"
  exit 0
fi

has_asset() {
  python3 -I -c '
import json, sys
data = json.load(sys.stdin)
names = {a["name"] for a in data.get("assets", [])}
sys.exit(0 if sys.argv[1] in names else 1)
' "$1" <<<"$assets_json"
}

if ! has_asset "$archive_name"; then
  echo "::error::check-existing-release: a release already exists at $tag, but it has no $archive_name asset -- refusing to touch it silently" >&2
  exit 1
fi
if ! has_asset "$sha_name"; then
  echo "::error::check-existing-release: a release already exists at $tag, but it has no $sha_name asset -- refusing to touch it silently" >&2
  exit 1
fi

local_hash="$(awk '{print $1}' "$sha_file")"
remote_hash="$("$gh_cmd" release download "$tag" -p "$sha_name" -O - 2>/dev/null | awk '{print $1}')"

if [ -z "$remote_hash" ]; then
  echo "::error::check-existing-release: a release already exists at $tag, but $sha_name could not be read back" >&2
  exit 1
fi
if [ "$local_hash" != "$remote_hash" ]; then
  echo "::error::check-existing-release: a release already exists at $tag, but its $sha_name ($remote_hash) does not match the archive just built ($local_hash) -- a different archive must never be published silently under the same tag" >&2
  exit 1
fi

echo "skip"
