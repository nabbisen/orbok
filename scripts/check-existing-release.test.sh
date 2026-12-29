#!/usr/bin/env bash
# check-existing-release.test.sh — self-test for check-existing-release.sh
# (Review 344 §2.4.2), against a fake `gh`.
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "check-existing-release.test.sh: FAILED: $1" >&2; exit 1; }

echo "abc123  orbok-1.0.0.tar.gz" > "$tmp/orbok-1.0.0.tar.gz.sha256"
: > "$tmp/orbok-1.0.0.tar.gz"

# A fake `gh`: `release view <tag> --json assets` answers $FAKE_ASSETS
# (empty means "no release"); `release download <tag> -p NAME -O -`
# prints $FAKE_SHA_CONTENT.
cat > "$tmp/fake-gh" <<'EOF'
#!/usr/bin/env bash
case "$1 $2" in
  "release view")
    [ -n "${FAKE_ASSETS:-}" ] || exit 1
    printf '%s' "$FAKE_ASSETS"
    ;;
  "release download")
    printf '%s' "${FAKE_SHA_CONTENT:-}"
    ;;
  *) exit 1 ;;
esac
EOF
chmod +x "$tmp/fake-gh"

run() {
  GH="$tmp/fake-gh" bash scripts/check-existing-release.sh \
    "1.0.0" "$tmp/orbok-1.0.0.tar.gz" "$tmp/orbok-1.0.0.tar.gz.sha256"
}

# (a) no release exists: "create".
export FAKE_ASSETS=""
out="$(run)" || fail "(a) expected exit 0"
[ "$out" = "create" ] || fail "(a) expected 'create', got '$out'"
echo "ok: (a) no existing release -- create"

# (b) exists, both assets present, sha256 matches: "skip".
export FAKE_ASSETS='{"assets":[{"name":"orbok-1.0.0.tar.gz"},{"name":"orbok-1.0.0.tar.gz.sha256"}]}'
export FAKE_SHA_CONTENT="abc123  orbok-1.0.0.tar.gz"
out="$(run)" || fail "(b) expected exit 0"
[ "$out" = "skip" ] || fail "(b) expected 'skip', got '$out'"
echo "ok: (b) matching existing release -- skip"

# (c) exists, missing the archive asset: hard failure.
export FAKE_ASSETS='{"assets":[{"name":"orbok-1.0.0.tar.gz.sha256"}]}'
export FAKE_SHA_CONTENT="abc123  orbok-1.0.0.tar.gz"
if run >/dev/null 2>&1; then fail "(c) expected exit 1 for a missing archive asset"; fi
echo "ok: (c) missing archive asset -- hard failure"

# (d) exists, missing the sha256 asset: hard failure.
export FAKE_ASSETS='{"assets":[{"name":"orbok-1.0.0.tar.gz"}]}'
export FAKE_SHA_CONTENT=""
if run >/dev/null 2>&1; then fail "(d) expected exit 1 for a missing sha256 asset"; fi
echo "ok: (d) missing sha256 asset -- hard failure"

# (e) exists, both present, sha256 differs: hard failure.
export FAKE_ASSETS='{"assets":[{"name":"orbok-1.0.0.tar.gz"},{"name":"orbok-1.0.0.tar.gz.sha256"}]}'
export FAKE_SHA_CONTENT="deadbeef  orbok-1.0.0.tar.gz"
if run >/dev/null 2>&1; then fail "(e) expected exit 1 for a mismatched sha256"; fi
echo "ok: (e) mismatched sha256 -- hard failure"

echo "check-existing-release.test.sh: ok"
