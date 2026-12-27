#!/usr/bin/env bash
# check-release-checks-run.test.sh — self-test for
# check-release-checks-run.sh (HANDOFF-068 §1), against a fake `gh`.
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "check-release-checks-run.test.sh: FAILED: $1" >&2; exit 1; }

# A fake `gh api ... --jq ...`: answers from $FAKE_RUNS (one
# "<name>|<conclusion>" per line), ignoring the real jq filter.
cat > "$tmp/fake-gh" <<'EOF'
#!/usr/bin/env bash
# $1=api $2=<path> $3=--jq $4=<filter>
filter="$4"
name="$(printf '%s' "$filter" | sed -n 's/.*select(\.name == "\([^"]*\)").*/\1/p')"
while IFS='|' read -r n c; do
  [ "$n" = "$name" ] && printf '%s\n' "$c"
done < "${FAKE_RUNS:-/dev/null}"
exit 0
EOF
chmod +x "$tmp/fake-gh"

run() { GH="$tmp/fake-gh" bash scripts/check-release-checks-run.sh "owner/repo" "$@"; }

# (a) a successful run exists: ok.
printf 'Release checks @ abc123|success\n' > "$tmp/runs"
FAKE_RUNS="$tmp/runs" run abc123 >/dev/null 2>&1 || fail "(a) expected exit 0 for a successful run"
echo "ok: (a) a successful run for the commit is accepted"

# (b) the run exists but failed, real tag push (no --dry-run): hard failure.
printf 'Release checks @ abc123|failure\n' > "$tmp/runs"
if FAKE_RUNS="$tmp/runs" run abc123 >/dev/null 2>&1; then
  fail "(b) expected exit 1 for a failed run on a real push"
fi
echo "ok: (b) a failed run on a real push is a hard failure"

# (c) no run at all, real tag push: hard failure.
: > "$tmp/runs"
if FAKE_RUNS="$tmp/runs" run abc123 >/dev/null 2>&1; then
  fail "(c) expected exit 1 for no run at all on a real push"
fi
echo "ok: (c) no run at all on a real push is a hard failure"

# (d) no run at all, --dry-run: a notice, exit 0.
: > "$tmp/runs"
out="$(FAKE_RUNS="$tmp/runs" run abc123 --dry-run 2>&1)" || fail "(d) expected exit 0 on a dry run"
grep -q "::notice::" <<<"$out" || fail "(d) expected an ::notice:: line, got: $out"
echo "ok: (d) no run at all on a dry run is a notice, not a failure"

# (e) a run for a DIFFERENT commit does not satisfy this commit's check.
printf 'Release checks @ other-commit|success\n' > "$tmp/runs"
if FAKE_RUNS="$tmp/runs" run abc123 >/dev/null 2>&1; then
  fail "(e) expected exit 1 when only a different commit's run succeeded"
fi
echo "ok: (e) a different commit's successful run does not count"

echo "check-release-checks-run.test.sh: ok"
