#!/usr/bin/env bash
# Adapted from nabbisen/omriss@0549785, scripts/install-msstore.sh (Apache-2.0).
#
# Installs the Microsoft Store CLI, the one scripts/msstore-cli.pin names, and only if its bytes are the ones
# the pin records (RFC-068 §3.4). release.yml's `store-check` and `publish` run this, so that the program that
# is handed the Store's secret is not whatever a GitHub release says today.
#
#   scripts/install-msstore.sh DEST    download, check, unpack into DEST, put DEST on the PATH of the next steps
#
# In order, and each step ends the script if it fails: the pin is read and must be well formed; the asset is
# downloaded from github.com over https only; its SHA-256 is compared with the pin's, and a different one
# deletes the download and unpacks NOTHING; the archive is unpacked (no debugging symbols); msstore.exe must be
# there and must say it is the pinned version. DEST goes to $GITHUB_PATH when that is set.
#
# Tests only: PIN (the pin file), CURL (the downloader), MSSTORE_BASE (where releases are).
set -euo pipefail
cd "$(dirname "$0")/.."

die() { echo "::error::install-msstore: $*" >&2; exit 1; }

dest=${1:-}
[ -n "$dest" ] && [ $# -eq 1 ] || die "usage: install-msstore.sh DEST"
pin=${PIN:-scripts/msstore-cli.pin}
curl_cmd=${CURL:-curl}
base=${MSSTORE_BASE:-https://github.com/microsoft/msstore-cli/releases/download}

[ -f "$pin" ] || die "no pin file: $pin"
field() { # the value of the line that begins with $1; there must be exactly one
  local n
  n=$(grep -c "^$1 " "$pin" || true)
  [ "$n" -eq 1 ] || die "$pin has $n lines beginning '$1', not one"
  grep "^$1 " "$pin" | sed "s/^$1 //; s/\r\$//"
}
version=$(field version); asset=$(field asset); want=$(field sha256)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "the pinned version is not X.Y.Z: '$version'"
[[ "$asset" =~ ^[A-Za-z0-9._-]+\.zip$ ]] || die "the pinned asset is not the name of a zip: '$asset'"
[[ "$want" =~ ^[0-9a-f]{64}$ ]] || die "the pinned SHA-256 is not 64 lowercase hex digits: '$want'"

work=$(mktemp -d "${TMPDIR:-/tmp}/msstore-cli.XXXXXX"); trap 'rm -rf "$work"' EXIT
url="$base/v$version/$asset"
"$curl_cmd" --fail --silent --show-error --location --proto '=https' --proto-redir '=https' -o "$work/$asset" "$url" \
  || die "could not download $url"
got=$(sha256sum "$work/$asset" | cut -d' ' -f1)
if [ "$got" != "$want" ]; then
  rm -f "$work/$asset"
  die "the downloaded $asset is not the pinned one: its SHA-256 is $got, the pin says $want. Nothing was unpacked. A release asset was replaced, or the pin is wrong"
fi
echo "$asset of v$version: SHA-256 $got, as pinned"

mkdir -p "$dest"
python3 -I - "$work/$asset" "$dest" <<'PY'
import os, sys, zipfile
archive, dest = sys.argv[1:3]
with zipfile.ZipFile(archive) as z:
    for info in z.infolist():
        name = info.filename
        if info.is_dir() or name.endswith(".pdb") or name.startswith("_manifest/"):
            continue
        target = os.path.normpath(os.path.join(dest, name))
        if os.path.commonpath([os.path.abspath(dest), os.path.abspath(target)]) != os.path.abspath(dest):
            sys.exit(f"{name} would be written outside {dest}")
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with z.open(info) as src, open(target, "wb") as out:
            out.write(src.read())
        os.chmod(target, 0o755)
PY
[ -f "$dest/msstore.exe" ] || die "$asset has no msstore.exe"

said=$("$dest/msstore.exe" --version 2>&1 | head -n1 | tr -d '\r') || true
case "$said" in
  "$version"|"$version".*|"$version"+*) echo "msstore says $said" ;;
  *) die "msstore.exe says '$said', not $version" ;;
esac

if [ -n "${GITHUB_PATH:-}" ]; then
  if command -v cygpath > /dev/null 2>&1; then cygpath -w "$dest" >> "$GITHUB_PATH"; else (cd "$dest" && pwd) >> "$GITHUB_PATH"; fi
fi
