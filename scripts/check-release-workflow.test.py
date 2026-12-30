#!/usr/bin/env python3
"""check-release-workflow.test.py -- mutation tests for
check-release-workflow.py (HANDOFF-068 Section 3, RFC-068 Section 3.6).

Each case takes a copy of the REAL .github/workflows/release.yml,
applies exactly one mutation, and asserts the checker catches it with
the expected rule tag. A final case asserts the unmutated file passes.
Run directly: python3 scripts/check-release-workflow.test.py
"""
import pathlib
import subprocess
import sys
import tempfile

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
CHECKER = REPO_ROOT / "scripts" / "check-release-workflow.py"
WORKFLOW = REPO_ROOT / ".github" / "workflows" / "release.yml"

original = WORKFLOW.read_text(encoding="utf-8")
failures = []


def run(text):
    with tempfile.NamedTemporaryFile("w", suffix=".yml", delete=False) as f:
        f.write(text)
        path = f.name
    try:
        proc = subprocess.run(
            [sys.executable, str(CHECKER), path],
            capture_output=True, text=True,
        )
        return proc.returncode, proc.stdout + proc.stderr
    finally:
        pathlib.Path(path).unlink()


def mutation(label, rule_tag, old, new):
    if old not in original:
        failures.append(f"{label}: target text not found in release.yml -- test is stale")
        return
    mutated = original.replace(old, new, 1)
    if mutated == original:
        failures.append(f"{label}: replace had no effect")
        return
    code, output = run(mutated)
    if code == 0:
        failures.append(f"{label}: mutation was NOT caught (exit 0)")
        return
    if f"[{rule_tag}]" not in output:
        failures.append(f"{label}: caught, but not with [{rule_tag}] -- got: {output.strip()}")
        return
    print(f"ok: {label} -- caught as [{rule_tag}]")


# (a) a publishing job reachable by a manual run.
mutation(
    "a publishing job reachable by a manual run",
    "manual-run-reachable",
    "if: github.event_name == 'push' && github.ref_type == 'tag'\n    needs: [verify, archive, msix]\n",
    "if: true\n    needs: [verify, archive, msix]\n",
)

# (b) a publishing job missing one of the checks / the chain order broken.
mutation(
    "a publishing job missing a required check",
    "missing-need",
    "needs: [verify, archive, msix, store-check]\n    steps:\n      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4.3.0\n\n      - uses: actions/download-artifact",
    "needs: [verify, archive, msix]\n    steps:\n      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4.3.0\n\n      - uses: actions/download-artifact",
)

# (c) a dry_run input on workflow_dispatch.
mutation(
    "a dry_run input added to workflow_dispatch",
    "dry-run-input",
    "  workflow_dispatch:\n\npermissions: {}",
    "  workflow_dispatch:\n    inputs:\n      dry_run:\n        type: boolean\n\npermissions: {}",
)

# (d) a reviewer/unvetted environment.
mutation(
    "an unvetted environment",
    "unvetted-environment",
    "environment: crates-io",
    "environment: some-new-environment",
)

# (e) id-token: write outside `crates`.
mutation(
    "id-token: write granted outside crates",
    "id-token-scope",
    "    timeout-minutes: 20\n    permissions:\n      contents: read\n    needs: [verify]\n    steps:",
    "    timeout-minutes: 20\n    permissions:\n      contents: read\n      id-token: write\n    needs: [verify]\n    steps:",
)

# (f) always() in a condition.
mutation(
    "always() used in an if: condition",
    "always-used",
    "if: github.event_name == 'push' && github.ref_type == 'tag'\n    needs: [verify, archive, msix]\n",
    "if: (github.event_name == 'push' && github.ref_type == 'tag') || always()\n    needs: [verify, archive, msix]\n",
)

# (g) a new trigger.
mutation(
    "a new trigger added",
    "new-trigger",
    "  workflow_dispatch:\n\npermissions: {}",
    "  workflow_dispatch:\n  pull_request:\n\npermissions: {}",
)

# (h) store-check running something beyond sign-in / apps get.
mutation(
    "store-check running more than sign-in and apps get",
    "store-check-overreach",
    "run: bash scripts/store-check.sh app",
    "run: bash scripts/store-check.sh app && msstore submission publish",
)

# (i) an action not pinned to a full commit SHA.
mutation(
    "an action not pinned to a full commit SHA",
    "unpinned-action",
    "uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4.3.0",
    "uses: actions/checkout@v4",
)

# (k) flathub-evidence named in another job's needs: -- it must never block.
mutation(
    "flathub-evidence put in another job's needs:",
    "flathub-evidence-blocks",
    "needs: [verify, archive, msix]\n",
    "needs: [verify, archive, msix, flathub-evidence]\n",
)

# (l) a cargo build/publish without --locked.
mutation(
    "cargo build without --locked",
    "cargo-not-locked",
    "run: cargo build --release --locked --package orbok",
    "run: cargo build --release --package orbok",
)

# (m) a github.* value interpolated directly into run: text.
mutation(
    "github.ref_name interpolated directly into run: text",
    "github-context-injection",
    '          bash scripts/check-release-authorization.sh "$TAG" "origin/main"\n',
    '          bash scripts/check-release-authorization.sh "${{ github.ref_name }}" "origin/main"\n',
)

# (n) the msstore-publish step loses TMP, so its Upload.zip lands
# somewhere the notes step never looks (Review 344 §2.1's own first
# mutation to prove).
mutation(
    "the msstore-publish step is missing TMP",
    "upload-zip-race",
    '          STORE_UPLOAD_ROOT: ${{ runner.temp }}/msstore-upload\n          TMP: ${{ runner.temp }}/msstore-upload\n          TEMP: ${{ runner.temp }}/msstore-upload\n        shell: bash\n        run: |\n          "${{ runner.temp }}/msstore/msstore.exe" publish',
    '          STORE_UPLOAD_ROOT: ${{ runner.temp }}/msstore-upload\n          TEMP: ${{ runner.temp }}/msstore-upload\n        shell: bash\n        run: |\n          "${{ runner.temp }}/msstore/msstore.exe" publish',
)

# (o) store-rehearsal gains an environment -- it must never need one.
mutation(
    "store-rehearsal names an environment",
    "store-rehearsal-isolation",
    "  store-rehearsal:\n    name: Store scripts rehearsal (Windows)\n    runs-on: windows-latest\n    timeout-minutes: 20\n    permissions:\n      contents: read\n",
    "  store-rehearsal:\n    name: Store scripts rehearsal (Windows)\n    runs-on: windows-latest\n    timeout-minutes: 20\n    environment: microsoft-store\n    permissions:\n      contents: read\n",
)

# (p) the tag object is no longer re-fetched before the authorization
# check -- the state release run 52720964541 failed on.
mutation(
    "the authorization check reads checkout's lightweight tag",
    "tag-object-refetched",
    '          git fetch --no-tags --force origin "+refs/tags/${TAG}:refs/tags/${TAG}"\n',
    "",
)

# (q) the re-fetch moved after the check -- too late to help.
mutation(
    "the tag re-fetch runs after the authorization check",
    "tag-object-refetched",
    '          git fetch --no-tags --force origin "+refs/tags/${TAG}:refs/tags/${TAG}"\n          bash scripts/check-release-authorization.sh "$TAG" "origin/main"\n',
    '          bash scripts/check-release-authorization.sh "$TAG" "origin/main"\n          git fetch --no-tags --force origin "+refs/tags/${TAG}:refs/tags/${TAG}"\n',
)

# (j) baseline: the real, unmutated file passes.
code, output = run(original)
if code != 0:
    failures.append(f"baseline: the unmutated release.yml did NOT pass: {output.strip()}")
else:
    print("ok: baseline -- the unmutated release.yml passes")

if failures:
    print(f"check-release-workflow.test.py: {len(failures)} FAILURE(S):", file=sys.stderr)
    for f in failures:
        print(f"  {f}", file=sys.stderr)
    sys.exit(1)

print("check-release-workflow.test.py: ok")
