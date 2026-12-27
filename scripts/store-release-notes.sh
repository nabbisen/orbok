#!/usr/bin/env bash
# Adapted from nabbisen/omriss@0549785, scripts/store-release-notes.sh (Apache-2.0).
#
# RFC-068 §3.5 / §3.2: the Store's "What's new in this version". `publish` in release.yml runs
# `msstore publish <msix> -id <id> --noCommit` first (the CLI makes the draft with our package, uploads
# it, and stops before the commit); this script does everything after that, and the commit is its last
# act. scripts/test-store-release-notes.sh runs it against a fake `msstore` and a fake `curl`, case by case,
# each with a mutation; the Store itself cannot be rehearsed, the next tag is the proof.
#
#   store-release-notes.sh MSIX VERSION
#
# Environment: STORE_PRODUCT_ID; GITHUB_SERVER_URL and GITHUB_REPOSITORY (the text names the Release);
# STORE_UPLOAD_ROOT: the folder the step gave the CLI as its TMP and TEMP (release.yml makes it empty, and
# gives the same value to both steps). The CLI puts its Upload.zip under <that>/MSStore/TempUpload/<random>/;
# this script reads the folder from here, never from TMP or TEMP, which Git Bash may rewrite.
# Tests only: MSSTORE, CURL, PYTHON, STORE_POLL_SECONDS (default 900), STORE_POLL_DELAY (default 30).
#
# 1. The text for version V (RFC-068 §3.5): "orbok V. Release notes: <the Release's URL>". Nothing else.
# 2. `submission get` reads the draft; this script records its Id and its ApplicationPackages, and
#    checks with `apps get` that this Id is the PENDING submission.
# 3. The text is set in every listing (BaseListing.ReleaseNotes); no other field is touched. Written
#    back with `submission update` (the CLI PUTs the whole draft). The JSON is written pure ASCII.
# 4. `submission get` again. Fails unless every listing reads exactly the text, the Id is the same and
#    ApplicationPackages is unchanged.
# 5. The CLI's own Upload.zip is uploaded again to the draft's FileUploadUrl (omriss §4.5 D): the PUT of the
#    notes then comes BEFORE the last upload, which is the order Microsoft documents (create, PUT,
#    upload, commit). Same bytes, as the CLI sends them: one block blob, "+" as "%2B", application/zip.
# 6. `apps get` once more (the pending submission is still ours), then `submission publish`: the commit.
# 7. `submission get`, until the status is past CommitStarted; fails on CommitFailed or any *Failed, on
#    Canceled, on StatusDetails.Errors, on a status it does not know, or when the budget is spent.
#    (The CLI's own `poll` returns 0 for all of these but CommitFailed, and has no timeout.)
#
# FileUploadUrl is a credential (a SAS that can write to the submission's blob). It is masked
# (::add-mask::) the moment it is read, kept in a file that is removed on exit, never put in an
# argument list, and nothing the CLI prints on stdout is ever shown (`get` and `update` carry it).
# What the CLI prints on stderr is shown only with every secret value replaced.
#
# Every failure before step 6's commit leaves our own draft uncommitted: rerunning `publish` is the
# recovery (`msstore publish` replaces a pending draft). A failure after it says so, and says not to.
set -uo pipefail

PHASE=early
fail() {
  if [ "$PHASE" = early ]; then
    echo "::error::store-release-notes: $*. The submission was NOT committed. Rerun this tag's run: publish replaces our draft." >&2
  else
    echo "::error::store-release-notes: $*. The submission IS committed: look in Partner Center before anything is rerun (publish would replace the pending submission)." >&2
  fi
  exit 1
}

msix=${1:-}; version=${2:-}
[ -n "$msix" ] && [ -n "$version" ] || { echo "usage: store-release-notes.sh MSIX VERSION" >&2; exit 2; }
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "the version '$version' is not X.Y.Z"
server=${GITHUB_SERVER_URL:-}; repo=${GITHUB_REPOSITORY:-}
[[ $server =~ ^https://[A-Za-z0-9.-]+$ ]] || fail "GITHUB_SERVER_URL ('$server') is not an https address"
[[ $repo =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$ ]] || fail "GITHUB_REPOSITORY ('$repo') is not owner/name"
[ -n "${STORE_PRODUCT_ID:-}" ] || fail "STORE_PRODUCT_ID is not set"
id_app=$STORE_PRODUCT_ID
text="orbok $version. Release notes: $server/$repo/releases/tag/$version"
py=${PYTHON:-$(command -v python3 || command -v python || true)}
[ -n "$py" ] || fail "there is no python to read the Store's answers with"
msstore=${MSSTORE:-msstore}
curl=${CURL:-curl}
if command -v cygpath >/dev/null 2>&1; then msix=$(cygpath -u "$msix"); fi
[ -f "$msix" ] || fail "the package $msix is not there"

work=$(mktemp -d) || fail "no temporary folder"
trap 'rm -rf "$work"' EXIT
chmod 700 "$work" 2>/dev/null || true
masks=$work/masks; : > "$masks"
printf '%s' "$text" > "$work/text"   # to Python as a file: an argument may be rewritten as a path by Git Bash

PYLIB=$(cat <<'PY'
import hashlib, json, os, re, sys, zipfile
from urllib.parse import urlsplit

# On Windows Python writes "\r\n" for "\n" and reads with the code page: neither may reach bash or a file it reads
sys.stdout.reconfigure(encoding="utf-8", errors="replace", newline="\n")
sys.stderr.reconfigure(encoding="utf-8", errors="replace", newline="\n")
sys.stdin.reconfigure(encoding="utf-8", errors="replace")

def bail(code, msg):
    sys.stderr.write(msg + "\n"); sys.exit(code)

def kget(d, name):
    for k, v in d.items():
        if str(k).lower() == name:
            return k, v
    return None, None

def load(path):
    text = open(path, encoding="utf-8-sig", errors="replace").read()
    m = re.search(r"^[ \t]*([\[{])", text, re.M)
    if not m:
        bail(3, "it printed no JSON")
    try:
        obj, _ = json.JSONDecoder().raw_decode(text[m.start(1):])
    except ValueError:
        bail(3, "what it printed is not JSON")
    if not isinstance(obj, dict):
        bail(3, "what it printed is not a submission (not an object)")
    return obj

def draft(path):
    obj = load(path)
    _, i = kget(obj, "id")
    if not isinstance(i, str) or not i:
        bail(3, "what it printed has no Id: not a submission")
    return obj

def listings(obj):
    k, ls = kget(obj, "listings")
    if not isinstance(ls, dict) or not ls:
        bail(4, "the draft has no listing")
    for lang, l in ls.items():
        if not isinstance(l, dict):
            bail(5, "the listing '%s' is not an object" % lang)
        bk, b = kget(l, "baselisting")
        if not isinstance(b, dict):
            bail(5, "the listing '%s' has no BaseListing" % lang)
    return ls

def packages(obj):
    k, p = kget(obj, "applicationpackages")
    if not isinstance(p, list) or not p:
        bail(6, "the draft has no package in ApplicationPackages")
    return p

def dump(obj):
    return json.dumps(obj, ensure_ascii=True, indent=2)

mode = sys.argv[1]
if mode == "object":              # RAW OUT MASKS: the draft, validated; its upload URL is put on the mask list
    obj = draft(sys.argv[2])
    open(sys.argv[3], "w", encoding="ascii", newline="\n").write(dump(obj))
    _, u = kget(obj, "fileuploadurl")
    if isinstance(u, str) and u:
        vals = [u] + [q.partition("=")[2] for q in urlsplit(u).query.split("&") if len(q.partition("=")[2]) >= 4]
        with open(sys.argv[4], "a", encoding="utf-8", newline="\n") as f:
            for v in vals:
                f.write(v.replace("\n", " ") + "\n")
elif mode == "id":
    d = draft(sys.argv[2]); print(kget(d, "id")[1])
elif mode == "start":             # OBJ: what has to be true before anything is written
    obj = draft(sys.argv[2]); listings(obj); packages(obj)
elif mode == "notes":             # IN OUT TEXT: ReleaseNotes in every listing, nothing else
    obj = draft(sys.argv[2]); text = open(sys.argv[4], encoding="utf-8", newline="").read()
    ls = listings(obj); packages(obj)
    for lang, l in ls.items():
        bk, b = kget(l, "baselisting")
        rk, _ = kget(b, "releasenotes")
        b[rk or "ReleaseNotes"] = text
    open(sys.argv[3], "w", encoding="ascii", newline="\n").write(dump(obj))
elif mode == "compare":           # BEFORE AFTER TEXT
    a = draft(sys.argv[2]); b = draft(sys.argv[3]); text = open(sys.argv[4], encoding="utf-8", newline="").read()
    if kget(a, "id")[1] != kget(b, "id")[1]:
        bail(7, "the Id of the draft changed (%s, then %s)" % (kget(a, "id")[1], kget(b, "id")[1]))
    la = listings(a); lb = listings(b)
    if set(la) != set(lb):
        bail(8, "the listings changed: %s, then %s" % (sorted(la), sorted(lb)))
    for lang, l in lb.items():
        n = kget(kget(l, "baselisting")[1], "releasenotes")[1]
        if n != text:
            bail(9, "the listing '%s' does not read the text (it reads %r)" % (lang, n if isinstance(n, str) and len(n) < 200 else type(n).__name__))
    if packages(a) != packages(b):
        bail(10, "ApplicationPackages is not as it was before the update")
elif mode == "upload":            # OBJ URLFILE: the address to send the zip to, written only to the file
    obj = draft(sys.argv[2])
    _, u = kget(obj, "fileuploadurl")
    if not isinstance(u, str) or not re.fullmatch(r"https://[^\s\"\\]+", u):
        bail(11, "the draft has no https FileUploadUrl")
    open(sys.argv[3], "w", encoding="ascii", newline="\n").write(u.replace("+", "%2B"))
    sv = re.search(r"[?&]sv=([0-9]{4}-[0-9]{2}-[0-9]{2})(?:&|$)", u)
    print(sv.group(1) if sv else "")
elif mode == "zip":               # ZIP MSIX: it holds this package, byte for byte, and is small enough for one request
    z, m = sys.argv[2], sys.argv[3]
    if os.path.getsize(z) > 256 * 1024 * 1024:
        bail(12, "Upload.zip is over 256 MiB: the CLI would send it in blocks, which this script does not")
    want = hashlib.sha256(open(m, "rb").read()).hexdigest()
    try:
        zf = zipfile.ZipFile(z)
    except zipfile.BadZipFile:
        bail(12, "Upload.zip is not a zip")
    hits = [n for n in zf.namelist() if os.path.basename(n) == os.path.basename(m)]
    if len(hits) != 1:
        bail(12, "Upload.zip holds %d files named %s, not one" % (len(hits), os.path.basename(m)))
    if hashlib.sha256(zf.read(hits[0])).hexdigest() != want:
        bail(12, "the package in Upload.zip is not the package of this release")
elif mode == "pending":           # RAW ID: the application's pending submission is ID
    app = load(sys.argv[2])
    if kget(app, "id")[1] in (None, ""):
        bail(3, "it printed no application")
    p = kget(app, "pendingapplicationsubmission")[1]
    if not isinstance(p, dict) or not p:
        bail(4, "no submission is pending")
    if str(kget(p, "id")[1]) != sys.argv[3]:
        bail(5, "the pending submission is %s, not %s" % (kget(p, "id")[1], sys.argv[3]))
elif mode == "status":            # OBJ: 0 past CommitStarted, 10 still starting, 11 failed, 12 unknown
    obj = draft(sys.argv[2])
    st = kget(obj, "status")[1]
    sd = kget(obj, "statusdetails")[1]
    errs = kget(sd, "errors")[1] if isinstance(sd, dict) else None
    print(st if isinstance(st, str) else "(none)")
    if isinstance(errs, list) and errs:
        for e in errs[:5]:
            c = kget(e, "code")[1] if isinstance(e, dict) else e
            d = kget(e, "details")[1] if isinstance(e, dict) else ""
            print("  error: %s %s" % (c, str(d)[:300]))
        sys.exit(11)
    if not isinstance(st, str):
        sys.exit(12)
    if st in ("CommitStarted", "PendingCommit"):
        sys.exit(10)
    if st.endswith("Failed") or st in ("Canceled", "None"):
        sys.exit(11)
    if st in ("PreProcessing", "Certification", "Release", "PendingPublication", "Publishing", "Published"):
        sys.exit(0)
    sys.exit(12)
elif mode == "redact":            # MASKS, stdin to stdout
    vals = sorted({l.rstrip("\n") for l in open(sys.argv[2], encoding="utf-8")} - {""}, key=len, reverse=True) if os.path.exists(sys.argv[2]) else []
    t = sys.stdin.read()
    for v in vals:
        t = t.replace(v, "***").replace(v.replace("+", "%2B"), "***")
    sys.stdout.write(t)
PY
)
py_() { "$py" -I -c "$PYLIB" "$@"; }

# What the CLI said on stderr, with every secret value taken out.
show() { echo "::group::what msstore said" >&2; sed 's/\r$//' "$1" | py_ redact "$masks" >&2; echo "::endgroup::" >&2; }
# The mask list goes to the runner before anything else is printed.
mask() {
  [ "${GITHUB_ACTIONS:-}" = true ] || return 0
  while IFS= read -r v; do [ -n "$v" ] && printf '::add-mask::%s\n' "$v"; done < "$masks"
}
why() { sed 's/\r$//' "$work/why" | py_ redact "$masks"; }

# draft_into OUT: one `submission get`, the draft validated into OUT
draft_into() {
  "$msstore" submission get "$id_app" > "$work/raw" 2> "$work/err"; local rc=$?
  if [ $rc -ne 0 ]; then show "$work/err"; fail "msstore submission get was refused ($rc)"; fi
  py_ object "$work/raw" "$1" "$masks" 2> "$work/why" || fail "msstore submission get: $(why)"
  mask
}
# the pending submission of the application is the draft we hold
pending_is() {
  "$msstore" apps get "$id_app" > "$work/raw" 2> "$work/err"; local rc=$?
  if [ $rc -ne 0 ]; then show "$work/err"; fail "msstore apps get was refused ($rc)"; fi
  py_ pending "$work/raw" "$1" 2> "$work/why" || fail "the draft is not the pending submission: $(why)"
}

# 0. what has to be true before anything is written
zroot=${STORE_UPLOAD_ROOT:-}
[ -n "$zroot" ] || fail "STORE_UPLOAD_ROOT is not set: nowhere to look for the CLI's Upload.zip"
if command -v cygpath >/dev/null 2>&1; then zroot=$(cygpath -u "$zroot"); fi
zips=()
while IFS= read -r z; do zips+=("$z"); done < <(find "$zroot/MSStore/TempUpload" -mindepth 2 -maxdepth 2 -type f -name Upload.zip 2>/dev/null)
[ ${#zips[@]} -eq 1 ] || fail "found ${#zips[@]} Upload.zip files under $zroot/MSStore/TempUpload, not one: the CLI's own zip is the one to upload"
zip=${zips[0]}
py_ zip "$zip" "$msix" 2> "$work/why" || fail "$(why)"

echo "The text for the Store: $text"
draft_into "$work/before"
id=$(py_ id "$work/before") || fail "no Id"
py_ start "$work/before" 2> "$work/why" || fail "the draft cannot take the notes: $(why)"
pending_is "$id"
echo "The draft is submission $id, the pending one, with its package."

# 1. the text in every listing, written back
py_ notes "$work/before" "$work/new" "$work/text" 2> "$work/why" || fail "$(why)"
"$msstore" submission update "$id_app" - < "$work/new" > "$work/raw" 2> "$work/err"; rc=$?
if [ $rc -ne 0 ]; then show "$work/err"; fail "msstore submission update was refused ($rc)"; fi

# 2. read back
draft_into "$work/after"
py_ compare "$work/before" "$work/after" "$work/text" 2> "$work/why" || fail "the update is not as it was written: $(why)"
echo "Read back: every listing reads the text, the Id and the packages are as they were."

# 3. the CLI's own zip, again (omriss §4.5 D)
sv=$(py_ upload "$work/after" "$work/url" 2> "$work/why") || fail "$(why)"
hdr=(--silent --show-error --proto '=https' --proto-redir '=https' --retry 3 --max-time 1800
     --output /dev/null --write-out '%{http_code}' -T "$zip" -K -)
cfg=$(printf 'url = "%s"\nrequest = "PUT"\nheader = "x-ms-blob-type: BlockBlob"\nheader = "Content-Type: application/zip"\nheader = "Expect:"\n' "$(cat "$work/url")")
[ -z "$sv" ] || cfg="$cfg"$'\n'"header = \"x-ms-version: $sv\""
code=$(printf '%s\n' "$cfg" | "$curl" "${hdr[@]}" 2> "$work/err"); rc=$?
if [ $rc -ne 0 ]; then show "$work/err"; fail "the upload of Upload.zip failed (curl $rc)"; fi
[ "$code" = 201 ] || fail "the upload of Upload.zip was answered $code, not 201"
echo "Upload.zip uploaded again, after the notes."

# 4. the commit, last
pending_is "$id"
"$msstore" submission publish "$id_app" > "$work/raw" 2> "$work/err"; rc=$?
if [ $rc -ne 0 ]; then show "$work/err"; fail "msstore submission publish (the commit) was refused ($rc): Partner Center may or may not have taken it; look there first"; fi
PHASE=late
echo "Committed."

# 5. until the Store is past CommitStarted
deadline=$((SECONDS + ${STORE_POLL_SECONDS:-900}))
while :; do
  draft_into "$work/now"
  [ "$(py_ id "$work/now")" = "$id" ] || fail "the submission the Store shows is no longer $id"
  st=$(py_ status "$work/now"); rc=$?
  echo "Status after the commit: $(printf '%s' "$st" | head -n1)"
  case $rc in
    0) echo "The Store is past CommitStarted: the submission is in."; exit 0 ;;
    10) ;;
    11) fail "the Store reports a failure: $(printf '%s' "$st" | tr '\n' ' ')" ;;
    *) fail "the Store reports a status this script does not know: $(printf '%s' "$st" | head -n1)" ;;
  esac
  [ "$SECONDS" -lt "$deadline" ] || fail "the status is still CommitStarted after ${STORE_POLL_SECONDS:-900} s"
  sleep "${STORE_POLL_DELAY:-30}"
done
