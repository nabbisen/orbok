#!/usr/bin/env python3
"""compare-lint-findings.py — HANDOFF-065 S3 item 4: compare flatpak-builder-lint's
own JSON output against the committed list of findings this project expects.

Usage:
    compare-lint-findings.py <expected-file> <lint-json-file> [<lint-json-file> ...]

Each <lint-json-file> holds one `flatpak-builder-lint {manifest,repo} <path>`
invocation's own stdout (its JSON object with "errors"/"warnings"/"info" keys,
or an empty file for a clean run with no output at all).

<expected-file> has one finding code per line; `# ...` is a comment (a trailing
comment after a code is its own reason, kept as documentation, not read back
here) and blank lines are ignored.

Exit 1 if any real finding is not in the expected set (a genuinely new problem
-- the point of the gate). Exit 0, with a note on stdout, for an expected
entry that did not appear this run (not a failure on its own -- the finding
may simply no longer apply; a person decides whether to remove the line).
"""

import json
import sys


def expected_codes(path: str) -> set[str]:
    codes = set()
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.split("#", 1)[0].strip()
            if line:
                codes.add(line)
    return codes


def real_codes(path: str) -> set[str]:
    with open(path, encoding="utf-8") as f:
        text = f.read().strip()
    if not text:
        return set()
    data = json.loads(text)
    codes: set[str] = set()
    for key in ("errors", "warnings"):
        codes.update(data.get(key, []))
    for entry in data.get("info", []):
        # "code: detail" (cli.py's own print_gh_annotations parses the same
        # way) -- a bare entry with no ": " is kept whole, just in case.
        codes.add(entry.split(": ", 1)[0] if ": " in entry else entry)
    return codes


def main() -> int:
    if len(sys.argv) < 3:
        print(f"usage: {sys.argv[0]} <expected-file> <lint-json-file> [...]", file=sys.stderr)
        return 1

    expected_file = sys.argv[1]
    json_files = sys.argv[2:]

    expected = expected_codes(expected_file)
    found: set[str] = set()
    for jf in json_files:
        found |= real_codes(jf)

    unexpected = found - expected
    missing = expected - found

    if missing:
        print(f"compare-lint-findings: no longer seen (not a failure on its own): {sorted(missing)}")

    if unexpected:
        print(
            f"compare-lint-findings: {len(unexpected)} finding(s) not in {expected_file}: "
            f"{sorted(unexpected)}",
            file=sys.stderr,
        )
        return 1

    print(f"compare-lint-findings: ok ({len(found)} found, all expected)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
