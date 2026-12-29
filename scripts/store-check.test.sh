#!/usr/bin/env bash
# store-check.test.sh -- self-test for store-check.sh's `app` subcommand
# (Review 344 §2.3), against a fake `msstore`. release.yml's own
# store-rehearsal job runs this on windows-latest, without the
# mutations; `--mutations` runs it again with each mutation below.
#
# msstore apps get is the only thing standing between a tag's run and
# `msstore publish` silently deleting a pending draft (omriss §4.4) --
# this is the one script that matters most to get right.
set -uo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
PY=${PYTHON:-$(command -v python3 || command -v python || true)}
[ -n "$PY" ] || { echo "store-check.test.sh: no python3/python found" >&2; exit 1; }
fails=0
sc_say=1

ok() { [ "$sc_say" = 1 ] && echo "ok: $1"; }
fail() { [ "$sc_say" = 1 ] && echo "FAIL: $1" >&2; fails=$((fails + 1)); }

cat > "$tmp/fake-msstore" <<'EOF'
#!/usr/bin/env bash
cat "$FAKE_RESPONSE_FILE"
exit "${FAKE_EXIT_CODE:-0}"
EOF
chmod +x "$tmp/fake-msstore"

sc() { # calls store-check.sh app with FAKE_RESPONSE_FILE/FAKE_EXIT_CODE already exported
  STORE_PRODUCT_ID=prod123 MSSTORE="$tmp/fake-msstore" PYTHON="$PY" \
    bash "${SC_UNDER:-scripts/store-check.sh}" app
}

write() { printf '%s' "$2" > "$tmp/$1"; echo "$tmp/$1"; }

sc_cases() {
  # (a) a clean answer: passes.
  export FAKE_RESPONSE_FILE; FAKE_RESPONSE_FILE=$(write clean.json '{"Id":"app123","PendingApplicationSubmission":null,"Marker":"SC_TEST_MARKER_9f3a"}')
  export FAKE_EXIT_CODE=0
  if out=$(sc 2>&1); then ok "a clean answer: passes"; else fail "a clean answer: passes ($out)"; fi

  # (b) a pending submission, keys lowercase: refused.
  FAKE_RESPONSE_FILE=$(write pending_lower.json '{"id":"app123","pendingapplicationsubmission":{"id":"sub1"}}')
  if out=$(sc 2>&1); then
    fail "a pending submission (lowercase keys): refused ($out)"
  elif grep -qi "pending" <<<"$out"; then
    ok "a pending submission (lowercase keys): refused"
  else
    fail "a pending submission (lowercase keys): refused, but not with a 'pending' message ($out)"
  fi

  # (a2) a pending submission, keys in another case entirely: refused.
  FAKE_RESPONSE_FILE=$(write pending_upper.json '{"ID":"app123","PENDINGAPPLICATIONSUBMISSION":{"id":"sub1"}}')
  if out=$(sc 2>&1); then
    fail "a pending submission (any case): refused ($out)"
  elif grep -qi "pending" <<<"$out"; then
    ok "a pending submission (any case): refused"
  else
    fail "a pending submission (any case): refused, but not with a 'pending' message ($out)"
  fi

  # (c) no id at all: refused.
  FAKE_RESPONSE_FILE=$(write no_id.json '{"PendingApplicationSubmission":null,"Name":"orbok"}')
  if out=$(sc 2>&1); then fail "no id at all: refused ($out)"; else ok "no id at all: refused"; fi

  # (d) not JSON at all: refused.
  FAKE_RESPONSE_FILE=$(write not_json.txt 'this is not JSON at all.')
  if out=$(sc 2>&1); then fail "not JSON at all: refused ($out)"; else ok "not JSON at all: refused"; fi

  # (d2) a JSON list, not an application object: refused.
  FAKE_RESPONSE_FILE=$(write a_list.json '["app123","app456"]')
  if out=$(sc 2>&1); then fail "a JSON list (not an application): refused ($out)"; else ok "a JSON list (not an application): refused"; fi

  # (d3) msstore itself refuses (a bad sign-in, a wrong ID): refused --
  # even though its stdout alone would otherwise read as a clean
  # application with no submission pending -- and that stdout (which
  # may carry secrets in a real run) is never shown.
  export FAKE_EXIT_CODE
  FAKE_RESPONSE_FILE=$(write cli_refused.json '{"Id":"app123","PendingApplicationSubmission":null,"Marker":"SC_TEST_MARKER_refused"}')
  FAKE_EXIT_CODE=1
  if out=$(sc 2>&1); then fail "msstore itself refuses: refused ($out)"; else ok "msstore itself refuses: refused"; fi
  FAKE_EXIT_CODE=0

  # (e) a banner line before the JSON: handled, passes.
  FAKE_RESPONSE_FILE=$(write banner.json 'msstore CLI v0.4.5
Signing in...
{"Id":"app123","PendingApplicationSubmission":null,"Marker":"SC_TEST_MARKER_banner"}')
  if out=$(sc 2>&1); then ok "a banner line before the JSON: handled, passes"; else fail "a banner line before the JSON: handled, passes ($out)"; fi

  # (f) CRLF line endings: handled, passes.
  FAKE_RESPONSE_FILE="$tmp/crlf.json"
  printf '{"Id":"app123",\r\n"PendingApplicationSubmission":null,\r\n"Marker":"SC_TEST_MARKER_crlf"}\r\n' > "$FAKE_RESPONSE_FILE"
  if out=$(sc 2>&1); then ok "CRLF line endings: handled, passes"; else fail "CRLF line endings: handled, passes ($out)"; fi

  # (g) the whole answer is never printed, across every case above.
  all_out=""
  for f in clean.json pending_lower.json pending_upper.json no_id.json not_json.txt a_list.json banner.json; do
    FAKE_RESPONSE_FILE="$tmp/$f"
    all_out="$all_out
$(sc 2>&1)"
  done
  FAKE_RESPONSE_FILE="$tmp/crlf.json"
  all_out="$all_out
$(sc 2>&1)"
  FAKE_RESPONSE_FILE="$tmp/cli_refused.json"
  FAKE_EXIT_CODE=1
  all_out="$all_out
$(sc 2>&1)"
  FAKE_EXIT_CODE=0
  if grep -q "SC_TEST_MARKER" <<<"$all_out"; then
    fail "the whole answer is never printed (a marker from a fixture leaked into the output)"
  else
    ok "the whole answer is never printed"
  fi
}

sc_cases
[ "$fails" = 0 ] || fail_summary="store-check.sh: $fails cases failed (above)"
if [ -n "${fail_summary:-}" ]; then echo "$fail_summary" >&2; fi

sc_say=0
mutate_sc() { # LABEL PYTHON-EXPRESSION-ON-t
  "$PY" -I - "$2" > "$tmp/sc-mutant.sh" <<'MUT'
import sys
t = open("scripts/store-check.sh", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then
    echo "FAIL: $1 (the mutation could not be made)" >&2
    fails=$((fails + 1))
    return
  fi
  local before=$fails
  fails=0; SC_UNDER="$tmp/sc-mutant.sh" sc_cases >/dev/null 2>&1; local caught=$fails
  fails=$before
  if [ "$caught" -gt 0 ]; then
    echo "ok: $1: caught ($caught case(s) failed)"
  else
    echo "FAIL: $1: NOT caught" >&2
    fails=$((fails + 1))
  fi
}

if [ "${1:-}" = --mutations ]; then
mutate_sc "the case of the pending key is not ignored" "t=t.replace('keys = {str(k).lower(): v for k, v in app.items()}','keys = {str(k): v for k, v in app.items()}')"
mutate_sc "a pending submission is not refused" "t=t.replace('    sys.exit(4)\n','    pass\n')"
mutate_sc "an answer with no id is let through" "t=t.replace('if \"id\" not in keys:\n    sys.exit(3)\n','')"
mutate_sc "a banner line is not skipped" "t=t.replace('re.search(r\"^[ \\\\t]*([\\\\[{])\", text, re.M)','re.match(r\"([\\\\[{])\", text)')"
mutate_sc "the refusal exit code is not checked" "t=t.replace('if [ \$rc -ne 0 ]; then\n','if false; then\n')"
mutate_sc "the raw answer is echoed on a refusal" "t=t.replace('die \"msstore apps get was refused','echo \"\$out\"\n  die \"msstore apps get was refused')"
fi

if [ "$fails" -eq 0 ]; then
  echo "all store-check tests passed"
  exit 0
fi
echo "$fails FAILED"
exit 1
