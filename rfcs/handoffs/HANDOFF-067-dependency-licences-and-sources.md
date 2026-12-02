# Implementation Handoff — RFC-067: Dependency Licences and Sources

**Project:** orbok\
**RFC:** 067\
**Lifecycle stage:** implemented (`4dd59d7`) and accepted 2026-12-02; ships with the release after 0.32.0, then the closure record.\
**Primary owner:** `deny.toml` (new), `.github/workflows/ci.yml`, `scripts/`, `docs/src/maintainers/`, `README.md`\
**RFC:** [`../accepted/067-dependency-licences-and-sources.md`](../accepted/067-dependency-licences-and-sources.md)

> **Scope rule:** enforce the policy as written. Don't widen the allow-list
> to make something pass; a licence that isn't listed is reported, and the
> RFC is amended with the owner first.

---

## 1. `deny.toml`

At the repository root:
- `[licenses]`: `allow` is exactly RFC-067 §3.2's list. `confidence-threshold = 0.9`.
- `[sources]`: crates.io only. Unknown registries and git sources are denied.
- `[bans]` and `[advisories]`: not used (RFC-067 §3.4 and §3.5). Say so in a comment, with the reason.
- **A comment heading the file** points to RFC-067. Changing the list means amending it.

## 2. CI

In the Security gate, beside `cargo audit`:
- install `cargo-deny` at a **pinned** version, `--locked`, like `cargo-audit`;
- run `cargo deny check licenses sources`.

**No new job.** The Security gate already exists, and this adds seconds.

## 3. The self-test

`scripts/check-deny-policy.test.sh`, run in CI before the gate, the same pattern as the other `*.test.sh` self-tests:
- in a temporary copy of the workspace (`git worktree` or a scratch directory, removed afterwards), add a throwaway crate licensed only `LGPL-2.1-or-later`;
- run `cargo deny check licenses`;
- **expect it to fail**, naming that crate;
- also expect a clean run on the unmodified tree.

It reads metadata only and builds nothing.

## 4. Docs

- **`docs/src/maintainers/dep_audit.md`:** the "2026-07-11 cargo-deny deferral" becomes a short note that RFC-067 ends it, with the policy in one paragraph.
- **`release_readiness.md`:** the gate in the gate table; remove "Advisory `cargo deny` policy is not blocking".
- **`README.md`,** the licence section: RFC-067 §6.5's sentence.
- **`CHANGELOG` `[Unreleased]`, for maintainers:** "Dependency licences and sources are checked with `cargo-deny` on every change (RFC-067): MPL-2.0 and permissive licences only, never GPL or LGPL; crates.io only."

## 5. Local resources

Everything here is metadata only. Run the self-test and the check through `.git-exclude/tools/cool-run.sh` anyway. No local full suite: CI runs it.

## 6. Definition of done

- One commit; CI green, with the new step visible in the Security gate's log.
- RFC-067 §6's criteria 1–5, each with where it is shown.
- **The reply goes to the architect:** the commit, the CI run, and the self-test's red-and-green output.

## 7. Stop conditions

- **A crate fails the licence check:** report it, with its licence expression. Don't widen the list.
- **A crate has no `license` field** (only `license-file`): report it, with the file's licence as read. A `[[licenses.clarify]]` entry needs the architect's review.
