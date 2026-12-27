#!/usr/bin/env bash
# Adapted from nabbisen/omriss@0549785, scripts/store-check.sh (Apache-2.0).
#
# RFC-068 §3.2: what `store-check` in release.yml reads, kept here so that it can be tested
# (scripts/test-store-release-notes.sh covers store-release-notes.sh; this file has no fakes of its own yet,
# since its own logic -- the JSON reading -- is exercised directly by its two subcommands' own tests below).
# It only READS. The one command it runs is `msstore apps get`, which is one GET to Partner
# Center; it never publishes, submits, updates or deletes, and the test fails if this file
# says it does.
#
#   store-check.sh credentials   the five values are present, or the failure names what is missing
#   store-check.sh app           the Store answers for the app, and no submission is pending
#
# Environment: AZURE_AD_TENANT_ID SELLER_ID AZURE_AD_APPLICATION_CLIENT_ID
# AZURE_AD_APPLICATION_SECRET STORE_PRODUCT_ID (credentials); STORE_PRODUCT_ID (app).
# Tests only: MSSTORE (the CLI to run, default `msstore`), PYTHON (default python3, else python).
#
# What `msstore apps get <productId>` does (microsoft/msstore-cli, read, not run by anyone
# here before the first tag): it prints the application as JSON on stdout and exits 0; on a
# refused sign-in, a wrong ID or any other error it prints nothing on stdout and exits -1.
# The JSON has a `PendingApplicationSubmission` (null or absent when there is none). The key
# is read without regard to its case, because the CLI's naming policy was not read to the end.
set -uo pipefail

die() { echo "::error::store-check: $*" >&2; exit 1; }

credentials() {
  local missing=() name
  for name in AZURE_AD_TENANT_ID SELLER_ID AZURE_AD_APPLICATION_CLIENT_ID \
              AZURE_AD_APPLICATION_SECRET STORE_PRODUCT_ID; do
    [ -n "${!name:-}" ] || missing+=("$name")
  done
  if [ ${#missing[@]} -ne 0 ]; then
    die "not set on the 'microsoft-store' environment: ${missing[*]}. Set them, or set STORE_PUBLISH to something other than 'true' to leave the Store out of this release"
  fi
  echo "All five Store credentials are present."
}

# Reads the application's JSON on stdin. Exit 0: it answers, nothing is pending. 3: not an
# application. 4: a submission is pending.
read_app() {
  "$py" -I -c '
import json, re, sys
text = sys.stdin.read()
# the answer starts at the first line that begins with { or [: a list is no application, and
# a line of words before it, even with a bracket in it, is no part of the answer
m = re.search(r"^[ \t]*([\[{])", text, re.M)
if not m:
    sys.exit(3)
i = m.start(1)
try:
    app, _ = json.JSONDecoder().raw_decode(text[i:])
except ValueError:
    sys.exit(3)
if not isinstance(app, dict):
    sys.exit(3)
keys = {str(k).lower(): v for k, v in app.items()}
if "id" not in keys:
    sys.exit(3)
if keys.get("pendingapplicationsubmission") not in (None, "", {}, []):
    sys.exit(4)
'
}

app() {
  [ -n "${STORE_PRODUCT_ID:-}" ] || die "STORE_PRODUCT_ID is not set"
  py=${PYTHON:-$(command -v python3 || command -v python || true)}
  [ -n "$py" ] || die "there is no python to read the Store's answer with"
  local msstore=${MSSTORE:-msstore} out rc
  err=$(mktemp) || die "no temporary file"
  trap 'rm -f "$err"' EXIT
  out=$("$msstore" apps get "$STORE_PRODUCT_ID" 2>"$err")
  rc=$?
  if [ $rc -ne 0 ]; then
    echo "::group::what msstore said" >&2; sed 's/\r$//' "$err" >&2; echo "::endgroup::" >&2
    die "msstore apps get was refused ($rc): the Store does not answer for the app. The ID (STORE_PRODUCT_ID) is wrong, or this account may not read it"
  fi
  printf '%s\n' "$out" | read_app
  rc=$?
  case $rc in
    0) echo "The Store answers for the app, and no submission is pending." ;;
    4) die "a submission is already pending in Partner Center: publish would delete it, or fail after crates.io. Finish or delete it there, then run this tag's run again" ;;
    *) die "msstore apps get answered, but not with an application: nothing to read an ID or a pending submission from" ;;
  esac
}

case "${1:-}" in
  credentials) credentials ;;
  app) app ;;
  *) echo "usage: store-check.sh credentials|app" >&2; exit 2 ;;
esac
