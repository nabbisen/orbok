#!/usr/bin/env bash
# check-deny-policy.test.sh — regression test for deny.toml (RFC-067).
#
# `cargo deny check licenses sources` in CI (ci.yml's Security gate)
# answers "does every crate in the graph use an allowed licence, from
# an allowed source?" This test proves the gate actually rejects a
# crate it shouldn't allow, not just that it passes on a tree that was
# already clean -- a gate that always says "ok" because its allow-list
# was copied from whatever the tree already uses would never catch a
# real regression.
#
# Mechanism: a git worktree of HEAD (shares the object database, no
# second clone), with one throwaway workspace member added -- licensed
# only LGPL-2.1-or-later, which RFC-067 §3.2 explicitly never allows.
# `cargo metadata` (which `cargo deny` calls internally) regenerates
# Cargo.lock for the new member on its own; this reads metadata only,
# it builds nothing.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
worktree="$(mktemp -d)"
cleanup() {
  git -C "$repo_root" worktree remove --force "$worktree" 2>/dev/null || true
  rm -rf "$worktree"
}
trap cleanup EXIT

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

git -C "$repo_root" worktree add --detach --quiet "$worktree" HEAD
# deny.toml itself may still be uncommitted work (this test runs
# during its own development, and in CI before the gate, on the same
# checkout) -- copy it explicitly rather than relying on HEAD to
# already have it.
cp "${DENY_TOML:-$repo_root/deny.toml}" "$worktree/deny.toml"

run_gate() {
  if (cd "$worktree" && cargo deny check licenses) >"$worktree/.deny-out" 2>&1; then
    echo "pass"
  else
    echo "fail"
  fi
}

# (a) The unmodified tree passes.
check "(a) the unmodified tree passes" "pass" "$(run_gate)"

# (b) A workspace member licensed only LGPL-2.1-or-later is rejected,
# by name.
crate_dir="$worktree/crates/_check_deny_policy_selftest"
mkdir -p "$crate_dir/src"
cat >"$crate_dir/Cargo.toml" <<'EOF'
[package]
name = "check-deny-policy-selftest"
version = "0.0.0"
edition = "2024"
license = "LGPL-2.1-or-later"
publish = false
EOF
echo '// scratch crate for check-deny-policy.test.sh; never committed' \
  >"$crate_dir/src/lib.rs"
awk '/^members = \[/ { print; print "    \"crates/_check_deny_policy_selftest\","; next } { print }' \
  "$worktree/Cargo.toml" >"$worktree/Cargo.toml.new"
mv "$worktree/Cargo.toml.new" "$worktree/Cargo.toml"

check "(b) an LGPL-only crate is rejected" "fail" "$(run_gate)"
grep -qF "check-deny-policy-selftest" "$worktree/.deny-out" \
  || { echo "FAIL: gate output must name the rejected crate; got:" >&2; cat "$worktree/.deny-out" >&2; fail=1; }
grep -qiF "license is not explicitly allowed" "$worktree/.deny-out" \
  || { echo "FAIL: gate output must say why; got:" >&2; cat "$worktree/.deny-out" >&2; fail=1; }

if [ "$fail" -eq 0 ]; then
  echo "check-deny-policy.test.sh: ok"
else
  echo "check-deny-policy.test.sh: failed" >&2
  exit 1
fi
