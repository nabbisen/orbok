#!/usr/bin/env bash
# check-release-date.test.sh — self-test for check-release-date.sh
# (Review 343 §2.1, Review 344 §2.5), against a scratch git repository
# and scratch Cargo.toml/metainfo, never the real orbok ones.
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "check-release-date.test.sh: FAILED: $1" >&2; exit 1; }

repo="$tmp/repo"
git init -q "$repo"
git -C "$repo" config user.email "test@example.com"
git -C "$repo" config user.name "test"

cat > "$tmp/Cargo.toml" <<'EOF'
[workspace.package]
version = "1.0.0"
EOF

write_metainfo() {
  cat > "$tmp/metainfo.xml" <<EOF
<release version="1.0.0" date="$1" />
EOF
}

check() {
  CARGO_TOML="$tmp/Cargo.toml" METAINFO="$tmp/metainfo.xml" GIT_ROOT="$repo" \
    bash scripts/check-release-date.sh "$@"
}

commit_at() {
  GIT_AUTHOR_DATE="$1T00:00:00" GIT_COMMITTER_DATE="$1T00:00:00" \
    git -C "$repo" commit -q --allow-empty -m "commit at $1"
}

# (a) a fresh commit, real tag push (no --dry-run): passes.
write_metainfo "2026-12-28"
commit_at "2026-12-29"
check >/dev/null 2>&1 || fail "(a) expected exit 0 for a 1-day-old date on a real push"
echo "ok: (a) a fresh metainfo date passes on a real push"

# (b) a stale commit, real tag push: hard failure, the fake tag context.
write_metainfo "2026-12-01"
commit_at "2026-12-29"
out="$(check 2>&1)" && fail "(b) expected exit 1 for a stale date on a real push" || true
grep -q "::error::" <<<"$out" || fail "(b) expected an ::error:: line, got: $out"
echo "ok: (b) a stale metainfo date fails a real tag push"

# (c) the same stale commit, --dry-run: only a warning, exit 0.
out="$(check --dry-run 2>&1)" || fail "(c) expected exit 0 for a stale date on a dry run"
grep -q "::warning::" <<<"$out" || fail "(c) expected a ::warning:: line, got: $out"
echo "ok: (c) the same stale date only warns on a dry run"

# (d) exactly at the 3-day boundary: passes, not stale.
write_metainfo "2026-12-26"
commit_at "2026-12-29"
check >/dev/null 2>&1 || fail "(d) expected exit 0 for exactly 3 days"
echo "ok: (d) exactly 3 days is not stale"

# (e) 4 days: fails on a real push.
write_metainfo "2026-12-25"
commit_at "2026-12-29"
if check >/dev/null 2>&1; then
  fail "(e) expected exit 1 for 4 days on a real push"
fi
echo "ok: (e) 4 days fails on a real push"

echo "check-release-date.test.sh: ok"
