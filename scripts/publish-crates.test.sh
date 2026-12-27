#!/usr/bin/env bash
# scripts/publish-crates.test.sh — self-test for publish-crates.sh
# (HANDOFF-068 §1). crates.io's answer is faked in each case it can give
# (present, absent, anything else), after omriss's own sample (RFC-068
# §3.3's source letter).
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fail() { echo "publish-crates.test.sh: FAILED: $1" >&2; exit 1; }

# A fake curl: always answers the code FAKE_CODE says, regardless of URL.
cat > "$tmp/fake-curl" <<'EOF'
#!/usr/bin/env bash
printf '%s' "${FAKE_CODE:-404}"
EOF
chmod +x "$tmp/fake-curl"

# A fake cargo: records every "publish -p <crate>" call it is given.
cat > "$tmp/fake-cargo" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$FAKE_CARGO_LOG"
EOF
chmod +x "$tmp/fake-cargo"

run() {
  CURL="$tmp/fake-curl" CARGO="$tmp/fake-cargo" FAKE_CARGO_LOG="$tmp/cargo.log" FAKE_CODE="$1" \
    bash scripts/publish-crates.sh "0.33.0"
}

# (a) every crate already published (200): nothing is published, nothing fails.
: > "$tmp/cargo.log"
out="$(run 200 2>&1)" || fail "(a) expected exit 0 for every crate already published"
[ -s "$tmp/cargo.log" ] && fail "(a) expected no cargo publish calls, got: $(cat "$tmp/cargo.log")"
grep -q "orbok-core 0.33.0 is already on crates.io" <<<"$out" || fail "(a) expected a notice naming orbok-core"
echo "ok: (a) every crate already published -- skipped, no publish calls"

# (b) every crate absent (404): all 11 are published, in order.
: > "$tmp/cargo.log"
run 404 >/dev/null 2>&1 || fail "(b) expected exit 0 for every crate absent"
want="publish -p orbok-core --locked
publish -p orbok-models --locked
publish -p orbok-db --locked
publish -p orbok-embed --locked
publish -p orbok-fs --locked
publish -p orbok-cache --locked
publish -p orbok-extract --locked
publish -p orbok-search --locked
publish -p orbok-ui --locked
publish -p orbok-workers --locked
publish -p orbok --locked"
got="$(cat "$tmp/cargo.log")"
[ "$got" = "$want" ] || fail "(b) expected exactly the 11 crates in dependency order, got:
$got"
echo "ok: (b) every crate absent -- all 11 published, in dependency order"

# (c) crates.io answers anything else (500): stops before publishing anything.
: > "$tmp/cargo.log"
if run 500 >/dev/null 2>&1; then
  fail "(c) expected exit 1 when crates.io answers 500"
fi
[ -s "$tmp/cargo.log" ] && fail "(c) expected no cargo publish calls after a 500, got: $(cat "$tmp/cargo.log")"
echo "ok: (c) crates.io answers 500 -- stops, nothing published"

# (d) orbok-bench is never in the order (publish = false) -- checked
# against the CRATES array itself, not the file's own comments (one of
# which names orbok-bench to explain why it's absent).
array="$(sed -n '/^CRATES=(/,/^)/p' scripts/publish-crates.sh)"
grep -q "orbok-bench" <<<"$array" && fail "(d) orbok-bench must not appear in publish-crates.sh's own CRATES array"
echo "ok: (d) orbok-bench is not in the publish order"

echo "publish-crates.test.sh: ok"
