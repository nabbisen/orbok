#!/usr/bin/env python3
"""check-release-workflow.py -- release.yml stays the workflow RFC-068
describes, not whatever an innocent-looking edit turns it into
(HANDOFF-068 Section 3, RFC-068 Section 3.6).

    check-release-workflow.py <release.yml>

Parses the file with a real YAML parser (never regex over the text),
and fails on the first of RFC-068's ten rules a mutation of the file
would break. Run at CI's fast gate on every PR; its own mutation suite
is scripts/check-release-workflow.test.py.
"""
import re
import sys

try:
    import yaml
except ImportError:
    print("check-release-workflow: PyYAML is not installed (pip install pyyaml)", file=sys.stderr)
    sys.exit(1)

PUBLISHING_JOBS = ["store-check", "release", "crates", "publish"]
ALLOWED_ENVIRONMENTS = {"github-release", "crates-io", "microsoft-store"}
TAG_PATTERN = "[0-9]+.[0-9]+.[0-9]+"

# The cumulative "every check, plus the job before it" chain HANDOFF-068
# §1 requires (RFC-068 §3.2's own "needs every check" wording).
EXPECTED_NEEDS = {
    "store-check": {"verify", "archive", "msix"},
    "release": {"verify", "archive", "msix", "store-check"},
    "crates": {"verify", "archive", "msix", "store-check", "release"},
    "publish": {"verify", "archive", "msix", "store-check", "release", "crates"},
}

SHA_PIN = re.compile(r"^[^@]+@[0-9a-f]{40}(\s|$)")
LOCAL_WORKFLOW = re.compile(r"^\./")
GITHUB_CONTEXT_IN_RUN = re.compile(r"\$\{\{\s*github\.(ref_name|head_ref|event\.[A-Za-z0-9_.]*)\s*\}\}")
CARGO_UNLOCKED = re.compile(r"\bcargo\s+(build|publish)\b(?![^\n]*--locked)")


class Problems(list):
    def add(self, rule, detail):
        self.append(f"[{rule}] {detail}")


def all_run_steps(job):
    for step in job.get("steps", []) or []:
        if "run" in step:
            yield step["run"]


def all_uses(doc):
    for job in doc.get("jobs", {}).values():
        if "uses" in job:
            yield job, job["uses"]
        for step in job.get("steps", []) or []:
            if "uses" in step:
                yield job, step["uses"]


def all_if_conditions(doc):
    """Every `if:` string in the parsed tree -- never the raw file text,
    which would also match the word inside a YAML comment."""
    for job in doc.get("jobs", {}).values():
        if "if" in job:
            yield job["if"]
        for step in job.get("steps", []) or []:
            if "if" in step:
                yield step["if"]


def check(doc):
    problems = Problems()
    jobs = doc.get("jobs", {})

    # 1. a publishing job reachable by a manual run.
    for name in PUBLISHING_JOBS:
        job = jobs.get(name)
        if job is None:
            problems.add("missing-job", f"'{name}' does not exist")
            continue
        cond = str(job.get("if", ""))
        if "github.event_name == 'push'" not in cond or "github.ref_type == 'tag'" not in cond:
            problems.add(
                "manual-run-reachable",
                f"'{name}' has no tag-push-only `if:` guard (got: {cond!r}) -- "
                "workflow_dispatch could run it",
            )

    # 2 & 3. a publishing job missing a check, or the chain out of order.
    for name, expected in EXPECTED_NEEDS.items():
        job = jobs.get(name)
        if job is None:
            continue
        needs = job.get("needs", [])
        if isinstance(needs, str):
            needs = [needs]
        got = set(needs)
        missing = expected - got
        if missing:
            problems.add(
                "missing-need",
                f"'{name}' no longer needs {sorted(missing)} (needs: {sorted(got)})",
            )

    # 4. a dry_run input (or any input at all) on workflow_dispatch.
    wd = (doc.get("on", {}) or {}).get("workflow_dispatch")
    if isinstance(wd, dict) and wd.get("inputs"):
        problems.add("dry-run-input", f"workflow_dispatch has inputs: {sorted(wd['inputs'])}")

    # 5. a reviewer/unvetted environment.
    for name, job in jobs.items():
        env = job.get("environment")
        if env is None:
            continue
        env_name = env if isinstance(env, str) else env.get("name")
        if env_name not in ALLOWED_ENVIRONMENTS:
            problems.add("unvetted-environment", f"'{name}' uses environment '{env_name}', not one of {sorted(ALLOWED_ENVIRONMENTS)}")

    # 6. id-token: write outside `crates`.
    top_perms = doc.get("permissions")
    if isinstance(top_perms, dict) and top_perms.get("id-token") == "write":
        problems.add("id-token-scope", "the workflow's top-level permissions grants id-token: write")
    for name, job in jobs.items():
        perms = job.get("permissions")
        if isinstance(perms, dict) and perms.get("id-token") == "write" and name != "crates":
            problems.add("id-token-scope", f"'{name}' has permissions.id-token: write (only 'crates' may)")

    # 7. always() in an `if:` condition (never a false hit on the word
    # appearing in a comment, since this walks the parsed tree).
    for cond in all_if_conditions(doc):
        if "always()" in str(cond):
            problems.add("always-used", f"an `if:` uses always(): {cond!r} -- a skipped check must never be bypassed")

    # 8. a new trigger.
    on = doc.get("on", {}) or {}
    if set(on.keys()) != {"push", "workflow_dispatch"}:
        problems.add("new-trigger", f"on: has {sorted(on.keys())}, not exactly ['push', 'workflow_dispatch']")
    else:
        push = on.get("push") or {}
        tags = push.get("tags")
        if tags != [TAG_PATTERN] or set(push.keys()) != {"tags"}:
            problems.add("new-trigger", f"on.push is {push!r}, not {{'tags': ['{TAG_PATTERN}']}}")

    # 9. store-check running anything but sign-in and `apps get`.
    store_check = jobs.get("store-check")
    if store_check is not None:
        for run in all_run_steps(store_check):
            lowered = run.lower()
            if "publish" in lowered or "submission" in lowered or "apps create" in lowered or "apps update" in lowered:
                problems.add(
                    "store-check-overreach",
                    f"store-check runs something beyond sign-in/apps get: {run.strip()[:120]!r}",
                )

    # 10. an action not pinned to a full commit SHA. A local reusable
    # workflow (./.github/workflows/x.yml) is exempt -- it always runs
    # at the exact commit of the run calling it, no separate supply
    # chain to pin against.
    for job, uses in all_uses(doc):
        if LOCAL_WORKFLOW.match(uses):
            continue
        if not SHA_PIN.match(uses):
            problems.add("unpinned-action", f"'{uses}' is not pinned to a full commit SHA")

    # 11 (Review 344 §2.5): nothing may `needs:` flathub-evidence --
    # RFC-065's own "evidence only" must hold inside release.yml too.
    for name, job in jobs.items():
        needs = job.get("needs", [])
        if isinstance(needs, str):
            needs = [needs]
        if "flathub-evidence" in needs:
            problems.add("flathub-evidence-blocks", f"'{name}' needs flathub-evidence -- it must never block anything")

    # 12 (Review 344 §2.4.1): every cargo build/publish in release.yml's
    # own run: text carries --locked.
    for job_name, job in jobs.items():
        for run in all_run_steps(job):
            for m in CARGO_UNLOCKED.finditer(run):
                problems.add(
                    "cargo-not-locked",
                    f"'{job_name}' runs `cargo {m.group(1)}` without --locked on the same line: {run.strip()[:120]!r}",
                )

    # 13 (Review 344 §2.4.3): a github.* value that is any caller's to
    # choose (a branch/tag name, a PR title, ...) must never be
    # interpolated directly into run: text -- pass it through env:
    # instead, as every secret here already is.
    for job_name, job in jobs.items():
        for run in all_run_steps(job):
            m = GITHUB_CONTEXT_IN_RUN.search(run)
            if m:
                problems.add(
                    "github-context-injection",
                    f"'{job_name}' interpolates {m.group(0)} directly into run: text -- pass it through env: instead",
                )

    # 14 (Review 344 §2.1): `publish`'s msstore-publish step and its
    # notes step must agree on TMP/TEMP/STORE_UPLOAD_ROOT, and a step
    # before both must create that directory -- otherwise the CLI's
    # Upload.zip lands somewhere the notes step never looks.
    publish_job = jobs.get("publish")
    if publish_job is not None:
        steps = publish_job.get("steps", []) or []
        msstore_publish_idx = next(
            (i for i, s in enumerate(steps) if "msstore" in s.get("run", "") and "publish" in s.get("run", "") and "--noCommit" in s.get("run", "")),
            None,
        )
        notes_idx = next(
            (i for i, s in enumerate(steps) if "store-release-notes.sh" in s.get("run", "")),
            None,
        )
        if msstore_publish_idx is None:
            problems.add("upload-zip-race", "'publish' has no step running `msstore publish ... --noCommit`")
        if notes_idx is None:
            problems.add("upload-zip-race", "'publish' has no step running store-release-notes.sh")
        if msstore_publish_idx is not None and notes_idx is not None:
            publish_env = steps[msstore_publish_idx].get("env", {}) or {}
            notes_env = steps[notes_idx].get("env", {}) or {}
            keys = ("TMP", "TEMP", "STORE_UPLOAD_ROOT")
            missing = [k for k in keys if k not in publish_env or k not in notes_env]
            if missing:
                problems.add("upload-zip-race", f"'publish': {missing} must be set on both the msstore-publish step and the notes step")
            else:
                mismatched = [k for k in keys if publish_env[k] != notes_env[k]]
                if mismatched:
                    problems.add("upload-zip-race", f"'publish': {mismatched} differ between the msstore-publish step and the notes step")
                elif publish_env["TMP"] != publish_env["STORE_UPLOAD_ROOT"]:
                    problems.add("upload-zip-race", "'publish': TMP/TEMP are not equal to STORE_UPLOAD_ROOT")
            creates_dir = any(
                "mkdir" in s.get("run", "") and "STORE_UPLOAD_ROOT" in s.get("run", "")
                for s in steps[:msstore_publish_idx]
            )
            if not creates_dir:
                problems.add("upload-zip-race", "'publish' has no step before msstore-publish that creates $STORE_UPLOAD_ROOT")

    # 15 (Review 344 §2.2): store-rehearsal must not name an
    # environment or read a secret -- it runs on every event, with no
    # Store credentials anywhere near it.
    store_rehearsal = jobs.get("store-rehearsal")
    if store_rehearsal is not None:
        if store_rehearsal.get("environment") is not None:
            problems.add("store-rehearsal-isolation", "'store-rehearsal' names an environment")
        text = yaml.dump(store_rehearsal)
        if "secrets." in text:
            problems.add("store-rehearsal-isolation", "'store-rehearsal' references secrets.* somewhere")

    # 16 (release run 52720964541): actions/checkout replaces a pushed
    # annotated tag with a lightweight ref to its commit, so the step that
    # reads the tag's authorization line must first fetch the tag object
    # itself from origin, in the same step, before the check runs.
    verify = jobs.get("verify") or {}
    auth_runs = [r for r in all_run_steps(verify) if "check-release-authorization.sh" in r]
    if not auth_runs:
        problems.add("tag-object-refetched", "'verify' never runs check-release-authorization.sh")
    for run in auth_runs:
        fetch = re.search(r'git fetch\b[^\n]*--force[^\n]*refs/tags/\$\{TAG\}:refs/tags/\$\{TAG\}', run)
        check_at = run.find("check-release-authorization.sh")
        if fetch is None or fetch.start() > check_at:
            problems.add(
                "tag-object-refetched",
                "the authorization check does not first re-fetch refs/tags/${TAG} from origin "
                "(actions/checkout leaves a lightweight ref there)",
            )

    return problems


def main():
    if len(sys.argv) != 2:
        print("usage: check-release-workflow.py <release.yml>", file=sys.stderr)
        return 1
    path = sys.argv[1]
    with open(path, encoding="utf-8") as f:
        text = f.read()
    doc = yaml.safe_load(text)
    # YAML 1.1 reads a bare `on:` key as the boolean True; release.yml's
    # own `on:` is a YAML key spelled "on", so this is always expected.
    if True in doc and "on" not in doc:
        doc["on"] = doc.pop(True)
    problems = check(doc)
    if problems:
        print(f"check-release-workflow: {len(problems)} problem(s) in {path}:", file=sys.stderr)
        for p in problems:
            print(f"  {p}", file=sys.stderr)
        return 1
    print(f"check-release-workflow: ok ({path} matches RFC-068 §3)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
