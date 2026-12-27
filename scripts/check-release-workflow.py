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


class Problems(list):
    def add(self, rule, detail):
        self.append(f"[{rule}] {detail}")


def all_run_steps(job):
    for step in job.get("steps", []) or []:
        if "run" in step:
            yield step["run"]


def all_uses(doc):
    for job in doc.get("jobs", {}).values():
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

    # 10. an action not pinned to a full commit SHA.
    for job, uses in all_uses(doc):
        if not SHA_PIN.match(uses):
            problems.add("unpinned-action", f"'{uses}' is not pinned to a full commit SHA")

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
