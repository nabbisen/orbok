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
  mkdir -p "$tmp/work/packaging/flatpak" "$tmp/work/scripts" "$tmp/work/crates/app/src"
  cp "$repo_root/Cargo.toml" "$tmp/work/Cargo.toml"
  cp "$repo_root/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml" "$tmp/work/packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml"
  cp "$repo_root/crates/app/src/main.rs" "$tmp/work/crates/app/src/main.rs"
  cp "${GATE_UNDER_TEST:-$repo_root/scripts/check-linux-metadata.sh}" "$tmp/work/scripts/check-linux-metadata.sh"
}

run_gate() {
  if (cd "$tmp/work" && bash scripts/check-linux-metadata.sh) >"$tmp/out" 2>&1; then
    echo "pass"
  else
    echo "fail"
  fi
}

expect_message() {
  grep -qF -- "$1" "$tmp/out" \
    || { echo "FAIL: gate output must mention '$1'; got:" >&2; cat "$tmp/out" >&2; fail=1; }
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
