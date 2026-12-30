#!/usr/bin/env bash
# check-release-authorization.test.sh — self-test for
# check-release-authorization.sh (HANDOFF-068 §1), against a scratch git
# repository, never the real orbok history.
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

repo="$tmp/repo"
git init -q "$repo"
git -C "$repo" config user.email "test@example.com"
git -C "$repo" config user.name "test"
git -C "$repo" commit -q --allow-empty -m "first"
git -C "$repo" branch -f main HEAD
git -C "$repo" commit -q --allow-empty -m "second, the release commit"
release_commit="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" branch -f main HEAD   # main has now merged the release commit
git -C "$repo" commit -q --allow-empty -m "third, not yet on main"
unmerged_commit="$(git -C "$repo" rev-parse HEAD)"

check() { GIT_ROOT="$repo" bash scripts/check-release-authorization.sh "$@"; }

fail() { echo "check-release-authorization.test.sh: FAILED: $1" >&2; exit 1; }

# (a) a lightweight tag: refused, named as such. `git update-ref` directly,
# not `git tag`, so this is hermetic regardless of an ambient tag.gpgSign.
git -C "$repo" update-ref "refs/tags/light" "$release_commit"
out="$(check light main 2>&1)" && fail "(a) expected exit 1 for a lightweight tag" || true
grep -q "is not an annotated tag" <<<"$out" || fail "(a) expected the lightweight-tag message, got: $out"
echo "ok: (a) a lightweight tag is refused"

# (b) an annotated tag with no Authorized line: refused.
git -C "$repo" tag -a --no-sign -m "orbok 1.0.0" good-noauth "$release_commit"
out="$(check good-noauth main 2>&1)" && fail "(b) expected exit 1 for no Authorized line" || true
grep -q "no 'Authorized" <<<"$out" || fail "(b) expected the missing-authorization message, got: $out"
echo "ok: (b) an annotated tag with no Authorized line is refused"

# (c) an annotated tag with the line, on main: accepted.
git -C "$repo" tag -a --no-sign -m "$(printf 'orbok 1.0.0\n\nAuthorized: 2026-12-28 (Owner Task 7)\n')" good "$release_commit"
check good main >/dev/null 2>&1 || fail "(c) expected exit 0 for an annotated, authorized tag on main"
echo "ok: (c) an annotated, authorized tag on main is accepted"

# (d) same, but the commit is not an ancestor of main: refused.
git -C "$repo" tag -a --no-sign -m "$(printf 'orbok 1.0.1\n\nAuthorized: 2026-12-28 (Owner Task 7)\n')" unmerged "$unmerged_commit"
out="$(check unmerged main 2>&1)" && fail "(d) expected exit 1 for a commit not on main" || true
grep -q "is not an ancestor of main" <<<"$out" || fail "(d) expected the not-an-ancestor message, got: $out"
echo "ok: (d) a commit not on main is refused"

# (e) a malformed Authorized line (no Owner Task number): refused.
git -C "$repo" tag -a --no-sign -m "$(printf 'orbok 1.0.0\n\nAuthorized: 2026-12-28\n')" bad-format "$release_commit"
out="$(check bad-format main 2>&1)" && fail "(e) expected exit 1 for a malformed Authorized line" || true
grep -q "no 'Authorized" <<<"$out" || fail "(e) expected the missing-authorization message, got: $out"
echo "ok: (e) a malformed Authorized line is refused"

# (f) Task 163 §7: the full-ref form (`refs/tags/good`) must be accepted
# exactly like the bare name (c) -- `git tag -l --format=...` used to take
# its argument as a name *pattern*, so the full ref never matched and this
# wrongly failed with "no 'Authorized' line".
check refs/tags/good main >/dev/null 2>&1 || fail "(f) expected exit 0 for the full-ref form of an authorized tag"
echo "ok: (f) the full-ref form of an authorized tag is accepted"

echo "check-release-authorization.test.sh: ok"
