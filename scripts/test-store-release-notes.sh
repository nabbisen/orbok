#!/usr/bin/env bash
# Tests for scripts/store-release-notes.sh (RFC-068 §3.5, §3.2): the CLI, curl and the upload are faked,
# except in one case, which makes one call of the real curl, with the script's own config and arguments, to an
# address that cannot answer. `msix` in release.yml runs the cases, without the mutations, on windows-latest,
# in Git Bash, in every release run and dry run (no secret, no network but that one failed name lookup), so that
# the Windows-only paths (cygpath, find, the temp root, curl -K - with -T) run before a tag reaches them.
# this file's own --mutations mode runs it with the mutations.
#
#   scripts/test-store-release-notes.sh               the cases
#   scripts/test-store-release-notes.sh --mutations   and then every mutation of the script, each of which must be caught
set -uo pipefail
cd "$(dirname "$0")/.."
PY=${PYTHON:-$(command -v python3 || command -v python || true)}
[ -n "$PY" ] || { echo "FAIL  there is no python"; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fails=0
ok()   { echo "ok    $1"; }
fail() { echo "FAIL  $1"; fails=$((fails + 1)); }

echo "-- store-release-notes.sh: the Store's \"What's new\", the CLI, curl and the upload faked, every case (RFC-068 §3.5)"
RN=scripts/store-release-notes.sh
bash -n $RN && ok "store-release-notes.sh parses" || fail "store-release-notes.sh does not parse"
printf '#!/bin/sh\nexec "$PYTHON" "$(dirname "$0")/fake-rn-msstore.py" "$@"\n' > "$tmp/fake-rn-msstore"
cat > "$tmp/fake-rn-msstore.py" <<'FAKE'
import json, os, sys
d = os.environ["FAKE_DIR"]; env = os.environ.get
def rd(n, default=None):
    p = os.path.join(d, n)
    return open(p, encoding="utf-8", newline="").read() if os.path.exists(p) else default
def wr(n, s): open(os.path.join(d, n), "w", encoding="utf-8", newline="\n").write(s)
args = sys.argv[1:]
open(os.path.join(d, "log"), "a", encoding="utf-8", newline="\n").write(" ".join(args) + "\n")
URL = env("FAKE_URL", "https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030")
def initial():
    kind = env("FAKE_KIND", "two")
    en = {"BaseListing": {"Title": "orbok", "Description": "A document search app", "ReleaseNotes": "old notes", "Keywords": ["a"], "Images": []}, "PlatformOverrides": {}}
    ja = {"BaseListing": {"Title": "orbok", "Description": "ドキュメント検索アプリ", "ReleaseNotes": None}}
    s = {"Id": "1152921504", "Pricing": {"PriceId": "Free"}, "Listings": {"en-us": en, "ja-jp": ja},
         "ApplicationPackages": [{"FileName": "orbok-0.19.1.msix", "FileStatus": "PendingUpload", "Id": None}],
         "FileUploadUrl": URL, "Status": "PendingCommit", "StatusDetails": {"Errors": []}}
    if kind == "one": s["Listings"] = {"en-us": en}
    if kind == "nolistings": s["Listings"] = {}
    if kind == "nolistingkey": del s["Listings"]
    if kind == "nobase": s["Listings"]["ja-jp"] = {"PlatformOverrides": {}}
    if kind == "nopkg": s["ApplicationPackages"] = []
    if kind == "lowercase": s = {k.lower(): v for k, v in s.items()}
    return s
if rd("state.json") is None: wr("state.json", json.dumps(initial(), ensure_ascii=False))
state = json.loads(rd("state.json")); phase = rd("phase", "draft")
if env("FAKE_ERR"): sys.stderr.write(env("FAKE_ERR") + "\n")
def emit(obj):
    sys.stdout.write(env("FAKE_BANNER", "").replace("\\n", "\n") + json.dumps(obj, indent=2, ensure_ascii=True) + "\n")
cmd = args[:2]
if cmd == ["apps", "get"]:
    n = int(rd("apps.n", "0")) + 1; wr("apps.n", str(n))
    mode = env("FAKE_PENDING_LATE") if (env("FAKE_PENDING_LATE") and n >= 2) else env("FAKE_PENDING", "ours")
    emit({"Id": "9ABC", "PendingApplicationSubmission": {"none": None, "ours": {"Id": state.get("Id", state.get("id"))}, "other": {"Id": "OTHER"}}[mode]})
elif cmd == ["submission", "get"]:
    if env("FAKE_GET_RC"): sys.exit(int(env("FAKE_GET_RC")))
    if env("FAKE_GET_RAW") is not None: sys.stdout.write(env("FAKE_GET_RAW") + "\n"); sys.exit(0)
    out = dict(state)
    if phase == "committed":
        n = int(rd("poll.n", "0")); wr("poll.n", str(n + 1))
        sts = env("FAKE_STATUSES", "CommitStarted,PreProcessing").split(",")
        out[next((k for k in out if k.lower() == "status"), "Status")] = sts[min(n, len(sts) - 1)]
        if env("FAKE_STATUS_ERRORS"): out["StatusDetails"] = {"Errors": json.loads(env("FAKE_STATUS_ERRORS"))}
        if env("FAKE_POLL_ID"): out["Id"] = env("FAKE_POLL_ID")
    emit(out)
elif cmd == ["submission", "update"]:
    body = sys.stdin.read(); wr("update.json", body)
    if env("FAKE_UPDATE_RC"): sys.exit(int(env("FAKE_UPDATE_RC")))
    new = json.loads(body); a = env("FAKE_AFTER", "")
    if a == "drop_notes": list(new["Listings"].values())[-1]["BaseListing"]["ReleaseNotes"] = "old notes"
    if a == "pkg": new["ApplicationPackages"][0]["FileStatus"] = "Uploaded"
    if a == "pkg_gone": new["ApplicationPackages"] = []
    if a == "id": new["Id"] = "CHANGED"
    if a == "lang": new["Listings"]["fr-fr"] = new["Listings"].pop("ja-jp")
    if a == "url_none": del new["FileUploadUrl"]
    if a == "url_http": new["FileUploadUrl"] = URL.replace("https:", "http:")
    wr("state.json", json.dumps(new)); wr("phase", "updated"); emit(new)
elif cmd == ["submission", "publish"]:
    if env("FAKE_COMMIT_RC"): sys.exit(int(env("FAKE_COMMIT_RC")))
    wr("phase", "committed"); sys.stderr.write("Submission Committed with status CommitStarted\n")
else:
    sys.stderr.write("fake: not a command this script may run: %s\n" % " ".join(args)); sys.exit(99)
FAKE
cat > "$tmp/fake-rn-curl" <<'FAKE'
#!/bin/sh
echo "curl $*" >> "$FAKE_DIR/log"
cat > "$FAKE_DIR/curl.cfg"
prev=; for a in "$@"; do [ "$prev" = -T ] && cp "$a" "$FAKE_DIR/uploaded.zip"; prev=$a; done
[ -n "${FAKE_CURL_ERR:-}" ] && echo "$FAKE_CURL_ERR" >&2
[ -n "${FAKE_CURL_RC:-}" ] && exit "$FAKE_CURL_RC"
printf '%s' "${FAKE_CURL_CODE:-201}"
FAKE
chmod +x "$tmp/fake-rn-msstore" "$tmp/fake-rn-curl"
RN_TEXT="orbok 0.19.1. Release notes: https://github.com/acme/orbok/releases/tag/0.19.1"
printf '%s' "$RN_TEXT" > "$tmp/rn-text"   # to Python as a file: an argument may be rewritten as a path by Git Bash
rn_bad=0; rn_say=1
rn_ok() { # label, a shell test on the state the last rn left
  [ $rn_say = 0 ] && [ $rn_bad -gt 0 ] && return 0   # a mutant already caught: the rest need not run
  if eval "$2"; then [ $rn_say = 1 ] && ok "$1"; else rn_bad=$((rn_bad + 1)); [ $rn_say = 1 ] && fail "$1"; fi
}
# rn LABEL want(pass|fail) WORDS ENV... --   (a fresh world each time; RN_ZIP says what the CLI left; RN_A the arguments)
rn() {
  local label=$1 want=$2 words=$3; shift 3
  [ $rn_say = 0 ] && [ $rn_bad -gt 0 ] && return 0   # a mutant already caught: the rest need not run
  local envs=() rn_a="" rn_zip=ok
  while [ "$1" != -- ]; do
    case $1 in RN_A=*) rn_a=${1#RN_A=} ;; RN_ZIP=*) rn_zip=${1#RN_ZIP=} ;; *) envs+=("$1") ;; esac
    shift
  done
  rm -rf "$tmp/rn"; mkdir -p "$tmp/rn/tmp/MSStore/TempUpload/abc" "$tmp/rn/decoy/MSStore/TempUpload/abc"
  head -c 4096 /dev/urandom > "$tmp/rn/orbok-0.19.1.msix"; head -c 2048 /dev/urandom > "$tmp/rn/other.msix"
  "$PY" -I - "$tmp/rn" "$rn_zip" <<'PY'
import os, sys, zipfile
d, kind = sys.argv[1], sys.argv[2]
z = os.path.join(d, "tmp/MSStore/TempUpload/abc/Upload.zip")
msix = open(os.path.join(d, "orbok-0.19.1.msix"), "rb").read(); other = open(os.path.join(d, "other.msix"), "rb").read()
def make(path, name, data):
    with zipfile.ZipFile(path, "w") as f:
        f.writestr(name, data); f.writestr("Assets/logo.png", b"png")
if kind == "ok": make(z, "orbok-0.19.1.msix", msix)
elif kind == "other": make(z, "orbok-0.19.1.msix", other)
elif kind == "twice":
    with zipfile.ZipFile(z, "w") as f: f.writestr("orbok-0.19.1.msix", msix); f.writestr("x/orbok-0.19.1.msix", msix)
elif kind == "noentry": make(z, "something-else.msix", msix)
elif kind == "notzip": open(z, "wb").write(b"not a zip")
elif kind == "big":
    make(z, "orbok-0.19.1.msix", msix)
    with open(z, "ab") as f: f.truncate(257 * 1024 * 1024)
elif kind == "decoy": make(os.path.join(d, "decoy/MSStore/TempUpload/abc/Upload.zip"), "orbok-0.19.1.msix", msix)
elif kind == "two":
    make(z, "orbok-0.19.1.msix", msix); os.makedirs(os.path.join(d, "tmp/MSStore/TempUpload/def")); make(os.path.join(d, "tmp/MSStore/TempUpload/def/Upload.zip"), "orbok-0.19.1.msix", msix)
PY
  case $rn_zip in none|decoy) rm -rf "$tmp/rn/tmp/MSStore" ;; esac
  : > "$tmp/rn/log"
  local a=${rn_a:-"$tmp/rn/orbok-0.19.1.msix 0.19.1"}
  # shellcheck disable=SC2086
  if env FAKE_DIR="$tmp/rn" MSSTORE="$tmp/fake-rn-msstore" CURL="$tmp/fake-rn-curl" STORE_UPLOAD_ROOT="$tmp/rn/tmp" TMP="$tmp/rn/decoy" TEMP="$tmp/rn/decoy" PYTHON="$PY" STORE_PRODUCT_ID=9ABC \
       GITHUB_SERVER_URL=https://github.com GITHUB_REPOSITORY=acme/orbok STORE_POLL_SECONDS=2 STORE_POLL_DELAY=0 "${envs[@]}" \
       timeout 60 bash "${RN_UNDER:-$RN}" $a > "$tmp/rn/out" 2>&1; then got=pass; else got=fail; fi
  local good=1
  [ "$got" = "$want" ] || good=0
  [ -z "$words" ] || grep -qF -- "$words" "$tmp/rn/out" || good=0
  # the upload address is a credential: it is in no line but the runner's own mask command
  if grep -v '^::add-mask::' "$tmp/rn/out" | grep -qE 'SIGSECRET|store\.(example|invalid)/blob'; then good=0; echo "(the upload address was printed)"; fi
  if [ $good = 1 ]; then [ $rn_say = 1 ] && ok "$label"; else rn_bad=$((rn_bad + 1)); [ $rn_say = 1 ] && { fail "$label (wanted $want${words:+ saying '$words'}, got $got)"; cat "$tmp/rn/out"; }; fi
}
rn_no() { rn_ok "$1" "! grep -q '$2' \"\$tmp/rn/log\""; }
rn_cases() {
  # the whole sequence, once, in its order
  rn "two languages: the text is set, read back, uploaded, committed, and the Store is past CommitStarted" pass "the submission is in" --
  rn_ok "the CLI is asked, in this order: get, apps get, update, get, (upload), apps get, commit, get, get" \
    '[ "$(sed "s/^curl .*/curl/" "$tmp/rn/log")" = "$(printf "submission get 9ABC\napps get 9ABC\nsubmission update 9ABC -\nsubmission get 9ABC\ncurl\napps get 9ABC\nsubmission publish 9ABC\nsubmission get 9ABC\nsubmission get 9ABC")" ]'
  rn_ok "the update holds the text in both listings, and is pure ASCII" '"$PY" -I - "$tmp/rn/update.json" "$tmp/rn-text" <<PY
import json, sys
raw = open(sys.argv[1], "rb").read()
raw.decode("ascii")
d = json.loads(raw)
assert [l["BaseListing"]["ReleaseNotes"] for l in d["Listings"].values()] == [open(sys.argv[2], encoding="utf-8").read()] * 2
PY'
  rn_ok "and nothing else in it changed (titles, descriptions, keywords, pricing, packages, the Japanese text)" '"$PY" -I - "$tmp/rn/update.json" "$tmp/rn-text" <<PY
import json, sys
new = json.load(open(sys.argv[1], encoding="ascii"))
for l in new["Listings"].values(): l["BaseListing"]["ReleaseNotes"] = "OLD"
want = {"Id": "1152921504", "Pricing": {"PriceId": "Free"},
        "Listings": {"en-us": {"BaseListing": {"Title": "orbok", "Description": "A document search app", "ReleaseNotes": "OLD", "Keywords": ["a"], "Images": []}, "PlatformOverrides": {}},
                     "ja-jp": {"BaseListing": {"Title": "orbok", "Description": "ドキュメント検索アプリ", "ReleaseNotes": "OLD"}}},
        "ApplicationPackages": [{"FileName": "orbok-0.19.1.msix", "FileStatus": "PendingUpload", "Id": None}],
        "FileUploadUrl": "https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030", "Status": "PendingCommit", "StatusDetails": {"Errors": []}}
assert new == want, new
PY'
  rn_ok "the upload is the CLI's own Upload.zip, byte for byte" 'cmp -s "$tmp/rn/uploaded.zip" "$tmp/rn/tmp/MSStore/TempUpload/abc/Upload.zip"'
  rn_ok "to the address of the draft, with its + as %2B, as a PUT of a block blob of application/zip, over https only" 'grep -qF "url = \"https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET%2Babc/def==&se=2030\"" "$tmp/rn/curl.cfg" && grep -qF "request = \"PUT\"" "$tmp/rn/curl.cfg" && grep -qF "x-ms-blob-type: BlockBlob" "$tmp/rn/curl.cfg" && grep -qF "Content-Type: application/zip" "$tmp/rn/curl.cfg" && grep -qF "x-ms-version: 2023-11-03" "$tmp/rn/curl.cfg" && grep -qF -- "--proto =https --proto-redir =https" "$tmp/rn/log"'
  rn_ok "and the address is not on curl's command line" '! grep -q "store.example" "$tmp/rn/log"'
  rn "one language: the same" pass "the submission is in" FAKE_KIND=one --
  rn "keys in another case: the same" pass "the submission is in" FAKE_KIND=lowercase --
  rn "a banner and CRLF lines around the answer: the same" pass "the submission is in" FAKE_BANNER="Loading [x]\r\n" --
  rn "the Store still says CommitStarted twice, then PreProcessing: it waits" pass "the submission is in" FAKE_STATUSES=CommitStarted,CommitStarted,PreProcessing --
  rn_ok "it asked three times" '[ "$(grep -c "^submission get" "$tmp/rn/log")" = 5 ]'
  for st in Certification Release Publishing PendingPublication Published; do
    rn "the status is $st straight away: in" pass "the submission is in" FAKE_STATUSES=$st --
  done
  rn "the runner's mask: the address is masked, and is printed nowhere else" pass "::add-mask::https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030" GITHUB_ACTIONS=true --
  rn_ok "and its signature on its own" 'grep -qF "::add-mask::SIGSECRET+abc/def==" "$tmp/rn/out"'
  # before anything is written
  rn "no listing: refused, and nothing is written" fail "no listing" FAKE_KIND=nolistings --
  rn_no "no update was made" '^submission update'; rn_no "no upload" '^curl'; rn_no "no commit" '^submission publish'
  rn "no Listings at all: refused" fail "no listing" FAKE_KIND=nolistingkey --
  rn "a listing without BaseListing: refused, and named" fail "'ja-jp' has no BaseListing" FAKE_KIND=nobase --
  rn_no "no update was made (BaseListing)" '^submission update'
  rn "no package in the draft: refused" fail "no package" FAKE_KIND=nopkg --
  rn_no "no update was made (package)" '^submission update'
  rn "nothing is pending: refused" fail "no submission is pending" FAKE_PENDING=none --
  rn "another submission is pending: refused, and says which" fail "OTHER" FAKE_PENDING=other --
  rn_no "no update was made (pending)" '^submission update'
  rn "msstore submission get refused: refused" fail "submission get was refused" FAKE_GET_RC=255 --
  rn "msstore submission get prints words: refused" fail "no JSON" FAKE_GET_RAW="Could not find the Application." --
  rn "msstore submission get prints -1 (its own failure, with exit 0): refused" fail "no JSON" FAKE_GET_RAW="-1" --
  rn "msstore submission get prints a list: refused" fail "not an object" FAKE_GET_RAW='[{"Id":"1"}]' --
  rn "msstore submission get prints an object with no Id: refused" fail "no Id" FAKE_GET_RAW='{"Title":"x"}' --
  # the write and the read-back
  rn "the update is refused: refused, and says so" fail "submission update was refused" FAKE_UPDATE_RC=255 --
  rn_no "no upload after a refused update" '^curl'; rn_no "no commit after a refused update" '^submission publish'
  rn "a refused update whose message holds the address: the address is not printed" fail "NOT committed" FAKE_UPDATE_RC=255 FAKE_ERR="Bad request: https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030" GITHUB_ACTIONS=true --
  rn "a text that did not stay in one language: refused" fail "the listing 'ja-jp' does not read the text" FAKE_AFTER=drop_notes --
  rn_no "no upload (read-back)" '^curl'; rn_no "no commit (read-back)" '^submission publish'
  rn "a package changed by the update: refused" fail "ApplicationPackages is not as it was" FAKE_AFTER=pkg --
  rn_no "no commit (package)" '^submission publish'
  rn "the package gone after the update: refused" fail "no package" FAKE_AFTER=pkg_gone --
  rn "the Id changed by the update: refused" fail "the Id of the draft changed" FAKE_AFTER=id --
  rn "a listing renamed by the update: refused" fail "the listings changed" FAKE_AFTER=lang --
  rn "no upload address after the update: refused" fail "FileUploadUrl" FAKE_AFTER=url_none --
  rn "an upload address that is not https: refused" fail "FileUploadUrl" FAKE_AFTER=url_http --
  rn_no "no commit (address)" '^submission publish'
  # the zip the CLI left
  rn "no STORE_UPLOAD_ROOT: refused" fail "STORE_UPLOAD_ROOT is not set" STORE_UPLOAD_ROOT= --
  rn "an Upload.zip under TMP and TEMP, none under STORE_UPLOAD_ROOT: refused (the folder is the one given, not TMP)" fail "found 0 Upload.zip" RN_ZIP=decoy --
  rn "no Upload.zip: refused before anything is written" fail "found 0 Upload.zip" RN_ZIP=none --
  rn_no "no read of the draft either" '^submission'
  rn "two Upload.zip: refused (it cannot tell which is ours)" fail "found 2 Upload.zip" RN_ZIP=two --
  rn "an Upload.zip that is not a zip: refused" fail "not a zip" RN_ZIP=notzip --
  rn "an Upload.zip with another package in it: refused" fail "not the package of this release" RN_ZIP=other --
  rn "an Upload.zip with the package twice: refused" fail "2 files named" RN_ZIP=twice --
  rn "an Upload.zip without the package: refused" fail "0 files named" RN_ZIP=noentry --
  [ "$(command -v truncate)" ] && rn "an Upload.zip over 256 MiB: refused" fail "over 256 MiB" RN_ZIP=big --
  # the upload
  rn "the upload fails: refused, nothing is committed" fail "upload of Upload.zip failed" FAKE_CURL_RC=22 FAKE_CURL_ERR="curl: (22) The requested URL returned error: 403" --
  rn_no "no commit after a failed upload" '^submission publish'
  # the real curl, with the script's own config and arguments, to an address that cannot answer (RFC-068 4.5's own step 7, after the commit):
  # it must fail to connect (6, or 7), not on an option, a config it cannot read, or a file it cannot open (2, 3, 26 ...)
  rn "the real curl, to an address that cannot answer: it fails at the connection, and says so" fail "upload of Upload.zip failed (curl" CURL=curl FAKE_URL="https://store.invalid/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030" --
  rn_ok "and that failure is 6 or 7 (could not resolve, could not connect)" 'grep -qE "failed \(curl (6|7)\)" "$tmp/rn/out"'
  rn "the upload is answered 200: refused" fail "answered 200, not 201" FAKE_CURL_CODE=200 --
  rn "the upload is answered 403: refused" fail "answered 403, not 201" FAKE_CURL_CODE=403 --
  rn_no "no commit after a bad answer" '^submission publish'
  # the commit
  rn "the submission is pending another Id at the commit: refused" fail "OTHER" FAKE_PENDING_LATE=other --
  rn_no "no commit when it is not ours" '^submission publish'
  rn "the commit is refused: refused, and says to look first" fail "may or may not have taken it" FAKE_COMMIT_RC=255 --
  # after the commit
  rn "the Store says CommitFailed: refused, as a failure" fail "::error::store-release-notes: the Store reports a failure: CommitFailed" FAKE_STATUSES=CommitStarted,CommitFailed --
  rn_ok "and says the submission IS committed, and not to rerun before looking" 'grep -q "The submission IS committed: look in Partner Center before anything is rerun" "$tmp/rn/out"'
  rn "the Store says PreProcessingFailed: refused" fail "::error::store-release-notes: the Store reports a failure: PreProcessingFailed" FAKE_STATUSES=PreProcessingFailed --
  rn "the Store says Canceled: refused" fail "::error::store-release-notes: the Store reports a failure: Canceled" FAKE_STATUSES=Canceled --
  rn "the Store says PreProcessing and has errors: refused, with the error" fail "::error::store-release-notes: the Store reports a failure: PreProcessing   error: InvalidState" FAKE_STATUSES=PreProcessing FAKE_STATUS_ERRORS='[{"Code":"InvalidState","Details":"no"}]' --
  rn "a status nobody knows: refused" fail "::error::store-release-notes: the Store reports a status this script does not know: Teleporting" FAKE_STATUSES=Teleporting --
  rn "still CommitStarted when the time is spent: refused" fail "still CommitStarted" FAKE_STATUSES=CommitStarted --
  rn "the Store shows another submission after the commit: refused" fail "no longer" FAKE_POLL_ID=OTHER --
  # what the text says
  for v in latest 0.19 v0.19.1 0.19.1-rc.1 "0.19.1;x"; do
    rn "the version '$v': refused" fail "is not X.Y.Z" RN_A="$tmp/rn/orbok-0.19.1.msix $v" --
  done
  rn_no "no read of the Store (version)" '^submission'
  rn "a server that is not https: refused" fail "not an https address" GITHUB_SERVER_URL=http://github.com --
  rn "a repository that is not owner/name: refused" fail "not owner/name" GITHUB_REPOSITORY='acme/orbok;x' --
  rn "no product ID: refused" fail "STORE_PRODUCT_ID" STORE_PRODUCT_ID= --
  rn "a package that is not there: refused" fail "is not there" RN_A="$tmp/rn/none.msix 0.19.1" --
  rn "no arguments: usage" fail "usage" RN_A=" " --
  # the file itself: four commands of the CLI, none of which deletes or reconfigures
  rn_ok "the script calls the CLI only to: apps get, submission get, submission update, submission publish" \
    '[ "$(grep -o "\"\$msstore\" [a-z]* [a-z]*" "${RN_UNDER:-$RN}" | sort -u | tr "\n" ";")" = "\"\$msstore\" apps get;\"\$msstore\" submission get;\"\$msstore\" submission publish;\"\$msstore\" submission update;" ]'
}
rn_cases
[ "$rn_bad" = 0 ] || fail "store-release-notes.sh: $rn_bad cases failed (above)"
rn_say=0
mutate_rn() { # LABEL PYTHON-EXPRESSION-ON-t
  "$PY" -I - "$2" > "$tmp/rn-mutant.sh" <<'MUT'
import sys
t = open("scripts/store-release-notes.sh", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then rn_say=1; fail "$1 (the mutation could not be made)"; rn_say=0; return; fi
  rn_bad=0; RN_UNDER="$tmp/rn-mutant.sh" rn_cases >/dev/null 2>&1; unset RN_UNDER
  if [ "$rn_bad" -gt 0 ]; then rn_say=1; ok "$1: caught ($rn_bad cases failed)"; rn_say=0; else rn_say=1; fail "$1: NOT caught"; rn_say=0; fi
}

if [ "${1:-}" = --mutations ]; then
mutate_rn "the text has no version" "t=t.replace('text=\"orbok \$version. Release','text=\"orbok . Release')"
mutate_rn "the text links to another page than the tag's Release" "t=t.replace('/releases/tag/\$version\"','/releases/latest\"')"
mutate_rn "the text is set in the first listing only" "t=t.replace('        b[rk or \"ReleaseNotes\"] = text\n','        b[rk or \"ReleaseNotes\"] = text\n        break\n')"
mutate_rn "a draft with no listing is let through" "t=t.replace('bail(4, \"the draft has no listing\")','return {}')"
mutate_rn "a listing without BaseListing is let through" "t=t.replace('            bail(5, \"the listing \\'%s\\' has no BaseListing\" % lang)','            continue')"
mutate_rn "a draft with no package is let through" "t=t.replace('if not isinstance(p, list) or not p:','if False:')"
mutate_rn "the read-back does not look at the text" "t=t.replace('        if n != text:','        if False:')"
mutate_rn "the read-back does not compare the packages" "t=t.replace('if packages(a) != packages(b):','if False:')"
mutate_rn "the read-back does not compare the Id" "t=t.replace('if kget(a, \"id\")[1] != kget(b, \"id\")[1]:','if False:')"
mutate_rn "the read-back does not compare the listings" "t=t.replace('if set(la) != set(lb):','if False:')"
mutate_rn "the read-back is not made" "t=t.replace('py_ compare \"\$work/before\" \"\$work/after\" \"\$work/text\" 2> \"\$work/why\" || fail','true || fail')"
mutate_rn "a refused update goes on" "t=t.replace('if [ \$rc -ne 0 ]; then show \"\$work/err\"; fail \"msstore submission update was refused','if false; then show \"\$work/err\"; fail \"msstore submission update was refused')"
mutate_rn "the update's own answer (it holds the address) is shown" "t=t.replace('fail \"msstore submission update was refused (\$rc)\"; fi\n','fail \"msstore submission update was refused (\$rc)\"; fi\ncat \"\$work/raw\"\n')"
mutate_rn "the CLI's messages are shown with the address in them" "t=t.replace('sed \\'s/\\\\r\$//\\' \"\$1\" | py_ redact \"\$masks\" >&2','sed \\'s/\\\\r\$//\\' \"\$1\" >&2')"
mutate_rn "the upload is not made" "t=t.replace('code=\$(printf \\'%s\\\\n\\' \"\$cfg\" | \"\$curl\" \"\${hdr[@]}\" 2> \"\$work/err\"); rc=\$?','code=201; rc=0')"
mutate_rn "a failed upload goes on" "t=t.replace('if [ \$rc -ne 0 ]; then show \"\$work/err\"; fail \"the upload','if false; then show \"\$work/err\"; fail \"the upload')"
mutate_rn "any answer to the upload will do" "t=t.replace('[ \"\$code\" = 201 ] || fail','true || fail')"
mutate_rn "another file is uploaded than the CLI's zip" "t=t.replace('-T \"\$zip\"','-T \"\$msix\"')"
mutate_rn "the + in the address is sent as it is" "t=t.replace('u.replace(\"+\", \"%2B\")','u')"
mutate_rn "the blob is not said to be a block blob" "t=t.replace('header = \"x-ms-blob-type: BlockBlob\"\\\\n','')"
mutate_rn "the zip is not said to be a zip" "t=t.replace('header = \"Content-Type: application/zip\"\\\\n','')"
mutate_rn "the upload may leave https" "t=t.replace(\"--proto '=https' --proto-redir '=https' \",'')"
mutate_rn "the address is put on the command line" "t=t.replace('-T \"\$zip\" -K -)','-T \"\$zip\" \"\$(cat \"\$work/url\")\" -K -)')"
mutate_rn "the commit is made before the notes are written" "t=t.replace('echo \"The draft is submission \$id, the pending one, with its package.\"','echo \"The draft is submission \$id, the pending one, with its package.\"\n\"\$msstore\" submission publish \"\$id_app\" >/dev/null 2>&1')"
mutate_rn "it does not check that the draft is the pending submission at the start" "t=t.replace('pending_is \"\$id\"\necho \"The draft is','echo \"The draft is')"
mutate_rn "it does not check that the pending submission is still ours at the commit" "t=t.replace('pending_is \"\$id\"\n\"\$msstore\" submission publish','\"\$msstore\" submission publish')"
mutate_rn "a refused commit goes on" "t=t.replace('if [ \$rc -ne 0 ]; then show \"\$work/err\"; fail \"msstore submission publish','if false; then show \"\$work/err\"; fail \"msstore submission publish')"
mutate_rn "a failure after the commit says it was not committed" "t=t.replace('PHASE=late\n','')"
mutate_rn "a failed status goes on" "t=t.replace('    11) fail \"the Store reports a failure','    11) echo \"the Store reports a failure')"
mutate_rn "an unknown status goes on" "t=t.replace('    *) fail \"the Store reports a status this script does not know','    *) echo \"the Store reports a status this script does not know')"
mutate_rn "the Store's errors are not looked at" "t=t.replace('if isinstance(errs, list) and errs:','if False:')"
mutate_rn "a name ending in Failed is not a failure" "t=t.replace('st.endswith(\"Failed\") or ','')"
mutate_rn "CommitStarted counts as past CommitStarted" "t=t.replace('    if st in (\"CommitStarted\", \"PendingCommit\"):\n        sys.exit(10)','    if st in (\"CommitStarted\", \"PendingCommit\"):\n        sys.exit(0)')"
mutate_rn "there is no limit to the wait" "t=t.replace('[ \"\$SECONDS\" -lt \"\$deadline\" ] || fail','true || fail')"
mutate_rn "it does not look at which submission the Store shows after the commit" "t=t.replace('[ \"\$(py_ id \"\$work/now\")\" = \"\$id\" ] || fail','true || fail')"
mutate_rn "the address is not put on the runner's mask list" "t=t.replace('    for v in vals:\n                f.write','    for v in []:\n                f.write')"
mutate_rn "the runner is not asked to mask" "t=t.replace('[ \"\${GITHUB_ACTIONS:-}\" = true ] || return 0','return 0')"
mutate_rn "any version will do" "t=t.replace('[[ \$version =~ ^[0-9]+\\\\.[0-9]+\\\\.[0-9]+\$ ]] || fail','true || fail')"
mutate_rn "the server may be http" "t=t.replace('[[ \$server =~ ^https://[A-Za-z0-9.-]+\$ ]] || fail','true || fail')"
mutate_rn "the repository may be anything" "t=t.replace('[[ \$repo =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+\$ ]] || fail','true || fail')"
mutate_rn "the upload address may be http" "t=t.replace('re.fullmatch(r\"https://[^\\\\s\\\\\"\\\\\\\\]+\", u)','re.fullmatch(r\"[^\\\\s\\\\\"\\\\\\\\]+\", u)')"
mutate_rn "another package in the zip is let through" "t=t.replace('    if hashlib.sha256(zf.read(hits[0])).hexdigest() != want:','    if False:')"
mutate_rn "two zips are let through" "t=t.replace('[ \${#zips[@]} -eq 1 ] || fail','[ \${#zips[@]} -ge 1 ] || fail')"
mutate_rn "a zip over the size of one request is let through" "t=t.replace('> 256 * 1024 * 1024:','> 256 * 1024 * 1024 * 1024:')"
mutate_rn "the script asks the CLI for something else" "t=t.replace('\"\$msstore\" apps get \"\$id_app\" > \"\$work/raw\"','\"\$msstore\" apps list \"\$id_app\" > \"\$work/raw\"')"
mutate_rn "the JSON is written back with its non-ASCII characters" "t=t.replace('json.dumps(obj, ensure_ascii=True','json.dumps(obj, ensure_ascii=False')"
mutate_rn "keys are read with their case" "t=t.replace('if str(k).lower() == name:','if str(k) == name:')"
mutate_rn "the folder is read from TMP, not from the one given" "t=t.replace('zroot=\${STORE_UPLOAD_ROOT:-}','zroot=\${TMP:-}')"
mutate_rn "no folder given is let through" "t=t.replace('[ -n \"\$zroot\" ] || fail \"STORE_UPLOAD_ROOT is not set','true || fail \"STORE_UPLOAD_ROOT is not set')"
mutate_rn "curl is not given its config" "t=t.replace('-T \"\$zip\" -K -)','-T \"\$zip\")')"
mutate_rn "curl is given a file that is not there" "t=t.replace('-T \"\$zip\" -K -)','-T \"\$zip.none\" -K -)')"
mutate_rn "curl is given a protocol it does not have" "t=t.replace(\"--proto '=https' --proto-redir\",\"--proto '=htps' --proto-redir\")"
fi
rn_say=1
[ "$fails" -eq 0 ] && { echo "all store-release-notes tests passed"; exit 0; } || { echo "$fails FAILED"; exit 1; }

