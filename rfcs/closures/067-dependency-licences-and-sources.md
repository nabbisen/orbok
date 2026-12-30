# Closure Record — RFC-067: Dependency Licences and Sources

**RFC:** [067](../done/067-dependency-licences-and-sources.md)
**Format:** RFC-063 §6.1/§6.2 option B.
**Implemented by:** HANDOFF-067, commit `4dd59d7` (2026-12-02), accepted in
Review 333 (`.git-exclude/reviewed/333-rfc067-dependency-licences-and-sources-review.md`,
not git-tracked; RFC-063 §5).
**Released in 0.32.0** (tag `0.32.0`, commit `62d6dd5`; `git tag --contains
4dd59d7` → `0.32.0`). The RFC targeted "the release after 0.32.0"; the work
landed before that tag, so it shipped one release early. The 0.32.0 CHANGELOG
section did not list it (the line stayed under `[Unreleased]` and was carried
into 0.33.0's draft); corrected 2026-12-30.
**Closed:** 2026-12-30, by the architect, during the documentation audit of
that date. Each criterion below was re-checked against the tree at `724625a`,
not copied from the review.

---

## §6 acceptance criteria

### 1. `deny.toml` exists with exactly §3.2's allow-list and §3.3's source rule.

→ what was checked: `deny.toml`'s `[licenses] allow` holds the 15 entries of
§3.2 (14 permissive licences and `MPL-2.0`), nothing more;
`confidence-threshold = 0.9`; `[sources]` has `unknown-registry = "deny"`,
`unknown-git = "deny"`, `allow-registry` = crates.io only, `allow-git = []`.
→ where verified: `deny.toml`, compared line by line with §3.2's list.

### 2. CI's Security gate runs `cargo deny check licenses sources` on every push, and it is green.

→ what was checked: `.github/workflows/ci.yml`, Security gate: `cargo-deny`
0.22.2 installed with `--locked`, the self-test, then `cargo deny check
licenses sources`. The job is not path-filtered, so it runs on every push.
→ where verified: run `46834297785` (`4dd59d7`), run `49410667586` (`62d6dd5`,
the 0.32.0 release commit) and run `52533734556` (`724625a`): "Security gate
(audit + security tests): success" in each.

### 3. A self-test shows the gate rejects a GPL- or LGPL-only crate.

→ what was checked: `scripts/check-deny-policy.test.sh`: in a detached
worktree, (a) the clean tree passes; (b) a workspace member licensed only
`LGPL-2.1-or-later` makes the gate fail, and the output names the crate and
the reason. CI runs it before the gate itself.
→ where verified: the script, and the same three CI runs.

### 4. `dep_audit.md` replaces the 2026-07-11 deferral with a pointer to this RFC, and `release_readiness.md` lists the gate.

→ where verified: `docs/src/maintainers/dep_audit.md`, "2026-12-02 RFC-067:
the cargo-deny deferral ends"; `docs/src/maintainers/release_readiness.md`,
Automation Coverage, "Dependency licence and source policy (RFC-067)".

### 5. The README's licence section says so.

→ where verified: `README.md`, "License": "Dependencies are checked against
the RustSec advisory database with `cargo-audit`, and their licences and
sources with `cargo-deny`, on every change."

---

## Not part of this closure

- `[bans]` and `[advisories]` stay out of `deny.toml` on purpose (§3.4, §3.5;
  `cargo-audit` already covers advisories). Changing the allow-list means
  amending this RFC, as the file's heading comment says.
