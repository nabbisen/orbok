#!/usr/bin/env bash
# check-publishable-deps.test.sh — regression test for
# check-publishable-deps.sh, against two real points in this
# repository's own history, not a synthetic fixture: the incident
# commit itself (Task 159's own origin), and its fix, already on main.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fail=0
check() {
  local desc="$1" expected="$2" actual="$3"
  if [ "$actual" != "$expected" ]; then
    echo "FAIL: $desc (expected $expected, got $actual)" >&2
    fail=1
  else
    echo "ok: $desc"
  fi
}

gate="${GATE_UNDER_TEST:-$repo_root/scripts/check-publishable-deps.sh}"

run_gate() {
  local dir="$1"
  if (cd "$dir" && CARGO_METADATA="cargo metadata --no-deps --format-version=1" bash "$gate") >"$tmp/out" 2>&1; then
    echo "pass"
  else
    echo "fail"
  fi
}

expect_message() {
  grep -qF -- "$1" "$tmp/out" \
    || { echo "FAIL: gate output must mention '$1'; got:" >&2; cat "$tmp/out" >&2; fail=1; }
}

# (a) 62d6dd5 -- the commit the 0.32.0 tag points at, one commit before
# the fix (61feff5): orbok's own orbok-bench dev-dependency still
# carries a version requirement on a crate that is publish = false.
# Extracted via `git archive`, not checked out -- this test touches
# nothing in the real working tree.
incident="$tmp/incident"
mkdir -p "$incident"
(cd "$repo_root" && git archive 62d6dd5) | tar -x -C "$incident"
check "(a) the incident commit (62d6dd5) fails" "fail" "$(run_gate "$incident")"
expect_message "orbok -> orbok-bench (dev)"

# (b) The real, current tree (the fix, 61feff5, already on main) passes.
check "(b) the current tree passes" "pass" "$(run_gate "$repo_root")"

# Self-check: a gutted gate must fail this self-test, proving the
# 'fail' result above was the real gate firing, not this harness.
if [ -z "${GATE_UNDER_TEST:-}" ]; then
  gutted="$tmp/gutted.sh"
  printf '#!/usr/bin/env bash\necho ok\n' >"$gutted"
  if GATE_UNDER_TEST="$gutted" bash "$0" >"$tmp/gutted-out" 2>&1; then
    echo "FAIL: this self-test passed against a gutted gate -- its checks are vacuous" >&2
    fail=1
  else
    echo "ok: the self-test goes red against a gutted gate"
  fi
fi

if [ "$fail" -eq 0 ]; then
  echo "check-publishable-deps.test.sh: ok"
  exit 0
fi
echo "check-publishable-deps.test.sh: failed" >&2
exit 1
