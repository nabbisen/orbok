#!/usr/bin/env bash
# compare-lint-findings.test.sh — self-test for compare-lint-findings.py
# (HANDOFF-065 §3 item 4). Every case must pass.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

compare() {
  python3 "$script_dir/compare-lint-findings.py" "$@"
}

fail() {
  echo "compare-lint-findings.test.sh: FAILED: $1" >&2
  exit 1
}

# (a) no findings at all, expected list has one entry: ok, "no longer seen" note, exit 0.
printf 'finish-args-redundant-home-and-host # documented, never actually seen\n' >"$tmp/expected-a.txt"
echo '{}' >"$tmp/a.json"
out="$(compare "$tmp/expected-a.txt" "$tmp/a.json")" || fail "(a) expected exit 0"
echo "$out" | grep -q "no longer seen" || fail "(a) expected a 'no longer seen' note"
echo "ok: (a)"

# (b) a real finding that is on the expected list: ok, exit 0.
printf 'manifest-json-warnings # a known, accepted warning\n' >"$tmp/expected-b.txt"
echo '{"errors": ["manifest-json-warnings"]}' >"$tmp/b.json"
compare "$tmp/expected-b.txt" "$tmp/b.json" >/dev/null || fail "(b) expected exit 0"
echo "ok: (b)"

# (c) a real finding that is NOT on the expected list: fails, exit 1.
: >"$tmp/expected-c.txt"
echo '{"warnings": ["some-new-finding"]}' >"$tmp/c.json"
if compare "$tmp/expected-c.txt" "$tmp/c.json" >/dev/null 2>&1; then
  fail "(c) expected exit 1 for an unexpected finding"
fi
echo "ok: (c)"

# (d) an "info" entry carries its own "code: detail" suffix -- only the
# code before ": " is compared, the detail is not matched literally.
printf 'manifest-json-warnings\n' >"$tmp/expected-d.txt"
echo '{"info": ["manifest-json-warnings: some detail that varies run to run"]}' >"$tmp/d.json"
compare "$tmp/expected-d.txt" "$tmp/d.json" >/dev/null || fail "(d) expected exit 0 (code matched, detail ignored)"
echo "ok: (d)"

# (e) two json files (manifest + repo checks), a finding only in the second: still caught.
: >"$tmp/expected-e.txt"
echo '{}' >"$tmp/e1.json"
echo '{"errors": ["repo-only-finding"]}' >"$tmp/e2.json"
if compare "$tmp/expected-e.txt" "$tmp/e1.json" "$tmp/e2.json" >/dev/null 2>&1; then
  fail "(e) expected exit 1 for a finding only in the second json file"
fi
echo "ok: (e)"

# (f) comments and blank lines in the expected file are ignored, not treated as codes.
cat >"$tmp/expected-f.txt" <<'EOF'
# a comment on its own line

real-code # inline reason
EOF
echo '{"errors": ["real-code"]}' >"$tmp/f.json"
compare "$tmp/expected-f.txt" "$tmp/f.json" >/dev/null || fail "(f) expected exit 0"
echo "ok: (f)"

echo "compare-lint-findings.test.sh: ok"
