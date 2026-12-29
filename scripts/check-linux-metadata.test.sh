#!/usr/bin/env bash
# check-linux-metadata.test.sh — regression test for
# check-linux-metadata.sh. Runs against copies of the real Cargo.toml,
# the real metainfo file and main.rs in a temp directory; touches
# nothing in the real repository.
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

reset_fixture() {
  rm -rf "$tmp/work"
  mkdir -p "$tmp/work/packaging/flatpak" "$tmp/work/packaging/linux" "$tmp/work/scripts" "$tmp/work/crates/app/src"
  cp "$repo_root/Cargo.toml" "$tmp/work/Cargo.toml"
  cp "$repo_root/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml" "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
  cp "$repo_root/packaging/linux/io.github.nabbisen.orbok.desktop" "$tmp/work/packaging/linux/io.github.nabbisen.orbok.desktop"
  cp "$repo_root/crates/app/src/main.rs" "$tmp/work/crates/app/src/main.rs"
  cp "${GATE_UNDER_TEST:-$repo_root/scripts/check-linux-metadata.sh}" "$tmp/work/scripts/check-linux-metadata.sh"
}

# GIT_ROOT points at the real repository, not the fixture's own
# "$tmp/work" (which has no .git at all) -- the screenshot-ref checks
# (item 4) need real git history to resolve against. This is sound even
# for a *copy* of the real metainfo: its <image> refs name real tags/
# commits in the real repo, and a case that deliberately corrupts a ref
# or path makes it unresolvable against any repo, the real one included.
run_gate() {
  if (cd "$tmp/work" && GIT_ROOT="$repo_root" bash scripts/check-linux-metadata.sh) >"$tmp/out" 2>&1; then
    echo "pass"
  else
    echo "fail"
  fi
}

expect_message() {
  grep -qF -- "$1" "$tmp/out" \
    || { echo "FAIL: gate output must mention '$1'; got:" >&2; cat "$tmp/out" >&2; fail=1; }
}

# A sed -i that matches nothing (e.g. a hardcoded commit hash the real
# metainfo no longer uses, after it moves on) silently no-ops: the
# fixture stays unmutated, and the case "passes" for the wrong reason
# -- it never actually exercised the gate. Fail loudly instead.
sed_i_or_die() {
  local pattern="$1" file="$2"
  local before after
  before="$(md5sum "$file")"
  sed -i "$pattern" "$file"
  after="$(md5sum "$file")"
  if [ "$before" = "$after" ]; then
    echo "FAIL: sed -i '$pattern' matched nothing in $file -- the fixture is stale" >&2
    fail=1
  fi
}

workspace_version="$(awk '/^\[/ { s = ($0 == "[workspace.package]"); next } s && /^version/ { gsub(/.*"|".*/, ""); print; exit }' "$repo_root/Cargo.toml")"

# (a) The real Cargo.toml and metainfo pass together.
reset_fixture
check "(a) the real Cargo.toml and metainfo pass" "pass" "$(run_gate)"

# (b) A missing metainfo file fails outright.
reset_fixture
rm "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
check "(b) a missing metainfo file fails" "fail" "$(run_gate)"
expect_message "missing packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"

# (c) The metainfo's own <id> not matching APP_ID fails.
reset_fixture
sed -i 's#<id>io.github.nabbisen.orbok</id>#<id>io.github.nabbisen.orbok2</id>#' "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
check "(c) a mismatched metainfo <id> fails" "fail" "$(run_gate)"
expect_message "<id>io.github.nabbisen.orbok2</id> does not match APP_ID"

# (d) A workspace version bump with no matching <release version=...>
#     entry in the metainfo fails.
reset_fixture
sed -i -E '/^\[workspace.package\]/,/^\[/ s/^version = "[^"]*"/version = "9.9.9"/' "$tmp/work/Cargo.toml"
check "(d) a workspace version bump with no matching metainfo release fails" "fail" "$(run_gate)"
expect_message "does not match the workspace version 9.9.9"

# (e) A strict-only AppStream warning fails (HANDOFF-065 §1 item 1).
# "summary-has-dot-suffix" is an AppStream info-level finding -- not an
# error under a plain `appstreamcli validate`, but --strict treats every
# finding as fatal, the same strictness Flathub's own check applies.
reset_fixture
sed -i 's#<summary>Search your documents by meaning</summary>#<summary>Search your documents by meaning.</summary>#' \
  "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
check "(e) a strict-only AppStream warning fails" "fail" "$(run_gate)"
expect_message "validate --strict --no-net"
expect_message "summary-has-dot-suffix"

# (f) A broken desktop entry fails (HANDOFF-065 §1 item 2).
reset_fixture
sed -i 's/^Type=Application/Type=Bogus/' "$tmp/work/packaging/linux/io.github.nabbisen.orbok.desktop"
check "(f) a broken desktop entry fails" "fail" "$(run_gate)"
expect_message "is not a registered type value"

# (g) A screenshot URL naming a missing tag fails (HANDOFF-065 §1 item 3).
reset_fixture
sed_i_or_die 's#/orbok/985d4aa4cf25a6324ecc155b3521e0e9d4e040ba/#/orbok/this-tag-does-not-exist/#' \
  "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
check "(g) a screenshot URL naming a missing tag fails" "fail" "$(run_gate)"
expect_message "is neither a full 40-hex commit nor an existing tag"

# (h) A screenshot URL naming a real commit but a missing file fails.
reset_fixture
sed_i_or_die 's#packaging/flatpak/screenshots/en-1-search-by-meaning.png#packaging/flatpak/screenshots/en-9-does-not-exist.png#' \
  "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
check "(h) a screenshot URL naming a file the commit does not hold fails" "fail" "$(run_gate)"
expect_message "does not hold"

# (i) A screenshot URL on a host/path shape other than
#     raw.githubusercontent.com/<repo>/<ref>/<path> fails outright,
#     rather than being silently skipped.
reset_fixture
sed_i_or_die 's#https://raw.githubusercontent.com/nabbisen/orbok/985d4aa4cf25a6324ecc155b3521e0e9d4e040ba/packaging/flatpak/screenshots/en-1-search-by-meaning.png#https://example.com/en-1-search-by-meaning.png#' \
  "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
check "(i) a screenshot URL not shaped like raw.githubusercontent.com/<repo>/<ref>/<path> fails" "fail" "$(run_gate)"
expect_message "not of the form"

# Self-check: a gutted gate must fail this self-test, proving the 'fail'
# results above were the real gate firing, not this harness.
if [ -z "${GATE_UNDER_TEST:-}" ]; then
  gutted="$tmp/gutted.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' >"$gutted"
  if GATE_UNDER_TEST="$gutted" bash "$0" >"$tmp/gutted-out" 2>&1; then
    echo "FAIL: this self-test passed against a gutted gate -- its checks are vacuous" >&2
    fail=1
  else
    echo "ok: the self-test goes red against a gutted gate"
  fi
fi

if [ "$fail" -eq 0 ]; then
  echo "check-linux-metadata.test.sh: ok"
  exit 0
fi
echo "check-linux-metadata.test.sh: failed" >&2
exit 1
