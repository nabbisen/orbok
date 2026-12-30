# RFC-067: Dependency Licences and Sources

**Project:** orbok\
**RFC:** 067\
**Title:** Dependency Licences and Sources\
**Status:** Implemented (0.32.0)\
**Accepted:** 2026-12-02 by the project owner ("orbok stays Apache-2.0. MPL-2.0 can be accepted. GPL and LGPL never."; the enforcement recommended here, accepted the same day)\
**Implemented:** 2026-12-02 (`4dd59d7`, HANDOFF-067, accepted in Review 333), released in 0.32.0 — the target was "the release after 0.32.0", but the commit landed before the 0.32.0 tag. Closed 2026-12-30. Closure record: `rfcs/closures/067-dependency-licences-and-sources.md`\
**Date:** 2026-12-02\
**Related RFCs:** RFC-017 (packaging and distribution); RFC-051 (the reviewed source archive)\
**Related documents:** `docs/src/maintainers/dep_audit.md` (the 2026-07-11 cargo-deny deferral, which this RFC ends)

---

## 1. Summary

orbok is licensed Apache-2.0, and every dependency must allow that. Today,
`cargo-audit` checks dependencies against the RustSec advisory database on
every change, but **nothing checks licences**. This RFC records the licence
and source policy, and makes CI enforce it with `cargo-deny`.

## 2. Motivation

- **No tool checks licences.** A dependency update could bring in a crate
  licensed only under the GPL without anyone noticing.
- **The 2026-07-11 deferral** kept `cargo-deny` advisory until the project
  wrote down a policy: acceptable licences, sources, duplicate versions, and
  who reviews waivers. This RFC is that policy.
- **The tree is clean today** (measured 2026-12-02, §5). The point is to keep
  it clean.

## 3. Decisions

### 3.1 orbok's own licence

**Apache-2.0**, unchanged (`LICENSE`, `NOTICE`, every crate's `license`).

### 3.2 Licences a dependency may use

**Allowed:**
- permissive licences: `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`,
  `MIT`, `MIT-0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `0BSD`,
  `Unicode-3.0`, `Unlicense`, `CC0-1.0`, `BSL-1.0`, `CDLA-Permissive-2.0`;
- **`MPL-2.0`** (the owner, 2026-12-02). Its copyleft applies to the files
  of the MPL-licensed crate itself, which orbok uses unmodified.

**Never:** the GPL and LGPL families (`GPL-*`, `LGPL-*`, `AGPL-*`), in any
version.

**A choice of licences** ("A OR B") is accepted when **one** of them is
allowed. orbok then uses the crate under the allowed one. For example,
`self_cell` is "Apache-2.0 OR GPL-2.0-only", and orbok uses it under
Apache-2.0. A combination ("A AND B") needs **every** part allowed.

**A licence not listed** fails the check. It is added only by amending this
RFC, with the owner's agreement and the reason. No per-crate exception
without the same.

### 3.3 Sources

**crates.io only.** No git or other registry dependency. Today every one of
the 642 locked packages comes from crates.io.

### 3.4 Advisories

**`cargo-audit` stays the advisory check** (`.cargo/audit.toml`, and
`scripts/check-audit-ignores.sh`, which keeps every waiver justified and
still needed). `cargo-deny`'s own advisory check is **not** enabled, so
there is one waiver list, not two.

### 3.5 Duplicate versions

**Not checked.** The GUI stack legitimately carries several versions of
some crates (for example two `rustix`, two `r-efi`). Checking them would be
noise that teaches people to ignore the gate. A duplicate that matters
(`libsqlite3-sys`, RFC-002 §16) has its own check.

### 3.6 Enforcement

- **`deny.toml`** at the repository root holds §3.2 and §3.3.
- **CI runs `cargo deny check licenses sources`** in the Security gate, on
  every push and pull request, with a pinned `cargo-deny` version.
- **A self-test** proves the gate fails: a scratch crate licensed only under
  LGPL is rejected (measured 2026-12-02: "licenses FAILED … rejected:
  license is not explicitly allowed").

## 4. What does not change

- orbok's licence, and every dependency in use today.
- `cargo-audit`, its waiver list and its gate.

## 5. Measured, 2026-12-02

- **The licences in the tree:** `0BSD`, `Apache-2.0`, `Apache-2.0 WITH
  LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`,
  `BlueOak-1.0.0`, `CC0-1.0`, `CDLA-Permissive-2.0`, `GPL-2.0-only`, `ISC`,
  `LGPL-2.1-or-later`, `MIT`, `MIT-0`, `MPL-2.0`, `Unicode-3.0`,
  `Unlicense`, `Zlib`.
- **Every GPL or LGPL is an alternative:**
  - `self_cell` 1.2.2: "Apache-2.0 OR GPL-2.0-only";
  - `r-efi` 5.3.0 and 6.0.0: "MIT OR Apache-2.0 OR LGPL-2.1-or-later".
- **`BlueOak-1.0.0`** is an alternative too (`anymap3`: "BlueOak-1.0.0 OR
  MIT OR Apache-2.0"), so it isn't allowed separately.
- **`MPL-2.0`:** `dyn-eq` 0.1.3, `option-ext` 0.2.0.
- **With §3.2's list,** `cargo deny check licenses` passes: "licenses ok".

## 6. Acceptance criteria

1. `deny.toml` exists with exactly §3.2's allow-list and §3.3's source rule.
2. CI's Security gate runs `cargo deny check licenses sources` on every
   push, and it is green.
3. A self-test shows the gate rejects a GPL- or LGPL-only crate.
4. `docs/src/maintainers/dep_audit.md` replaces the 2026-07-11 deferral with
   a pointer to this RFC, and `release_readiness.md` lists the gate.
5. The README's licence section can then say: "Dependencies are checked
   against the RustSec advisory database with `cargo-audit`, and their
   licences and sources with `cargo-deny`, on every change."
