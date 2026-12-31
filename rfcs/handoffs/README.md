# Developer Handoffs

This directory holds **developer handoffs**: implementation-ready companions to
the RFCs in `rfcs/`. The RFC answers *what and why* (requirement / external
design); the handoff answers *how* (internal / program design), so an
implementer can go straight to coding per the project workflow:

> Requirement (RFC) → External Design → **Internal/Program Design (handoff)** →
> Implementation → Testing

## Convention

- One handoff per RFC, named `HANDOFF-0NN-<slug>.md`. Larger RFCs may add
  companion files (e.g. a task/PR plan, a QA checklist, or a separate external
  design) sharing the same `0NN` number.
- Each handoff is self-contained: exact crates/files touched, function
  signatures, an ordered task list, the test plan, and a definition-of-done
  checklist.
- Handoffs assume the **release-discipline rule**: all work lands in the current
  release version; no version number is created without explicit instruction.
- Handoffs respect the **boundary rules**: `orbok-ui` does no filesystem or
  database access (RFC-027); platform I/O (OS theme / locale / reduce-motion
  probing, settings persistence, folder picker, downloads) lives in `orbok-app`.
- Every change keeps the build **warning-free** (including `--tests`) and the
  full suite green before the step is considered done.

## Index

One row per handoff, in RFC order. **State** is the handoff's, not the
RFC's: an RFC can stay open after its handoff landed (see
[`../README.md`](../README.md) for each RFC's own state). "Landed" names the
first release that carried the work.

| RFC | Handoff | Theme | State |
|-----|---------|-------|-------|
| 011 | HANDOFF-011-follow-up-what-storage-shows | RFC-011 Amendment 3: remove the two Safe cleanup buttons that clear tables nothing writes, name the "Temporary previews" line for what it holds (extracted text), drop the three dead tables | **open** (2026-12-30) |
| 012 | HANDOFF-012-follow-up-embeddings-know-their-model | e5's `query: `/`passage: ` prefixes on both paths; a vector's model identity follows the model files and the input recipe; old vectors erased on change (RFC-012 §11.1, criterion 5) | **open** (2026-12-30) |
| 032 | HANDOFF-032-design-token-foundation | design token foundation and theming | landed 0.12.0 |
| 033 | HANDOFF-033-component-primitive-migration | component primitive migration (snora as primitive gateway) | landed 0.12.0 |
| 034 | HANDOFF-034-accessibility-conformance | accessibility conformance (WCAG 2.1 AA; RFC-066 later raised text to 7:1) | landed 0.13.0 |
| 035 | HANDOFF-035-inclusive-design | inclusive design (text scale, reduced motion, CVD-safe, i18n formatting) | landed 0.14.0 |
| 036 | HANDOFF-036-scheduler | resource-aware indexing scheduler and backpressure (hosted in the app only by RFC-056) | landed 0.17.0 |
| 037 | HANDOFF-037-source-lifecycle | source lifecycle, refresh policy, change-detection UX (wired by Task 035) | landed 0.25.0 |
| 038 | HANDOFF-038-result-trust | result freshness and trust badges (the design) | landed 0.18.0 as design; wired by the next row |
| 038 | HANDOFF-038-rendering-trust-and-recovery | render the trust badge, and wire the four recovery actions that stay inside orbok | landed 0.26.0 |
| 039 | HANDOFF-039-privacy-modes | privacy modes (Amendment 1 later reduced them to fixed defaults and one switch) | landed 0.19.0 |
| 039 | HANDOFF-039-follow-up-the-switch-decides | "Remember recent searches": recording follows the switch the person sees, not a re-read of the settings file | landed (`f46ca02`, Review 356) |
| 040 | HANDOFF-040-diagnostics | safe diagnostics and a redacted support file | **open**: RFC-040 returned to `accepted/` 2026-09-17; nothing creates a support file (Task 067) |
| 041 | HANDOFF-041-search-narrow-and-browse-around | search, narrow results (kind, folder, date), browse around | **open**: the filters reach the query (RFC-060) but no view offers them; browse-around has no handler (RFC-041 in `accepted/`) |
| 041 | HANDOFF-041-opening-results | open a found document and show it in its folder, through the path guard, never a shell | landed 0.26.0 |
| 042 | HANDOFF-042-search-history (+ `RFC-042-search-history-external-design.md`) | search history and reopening recent searches | landed 0.21.0 |
| 043 | HANDOFF-043-model-download | model download readiness and bounded concurrency | landed 0.19.0 |
| 044 | HANDOFF-044-extract-hardening | orbok-extract production hardening and boundary cleanup | landed 0.16.0 |
| 045 | HANDOFF-045-implementation, -task-breakdown-pr-plan, -acceptance-qa-checklist | search-in-folder flow and friendly folder management | landed 0.20.0 |
| 046 | HANDOFF-046-candle-backend-removal | Candle backend cleanup (Option B1) | landed 0.22.0 |
| 047 | HANDOFF-047-v1-rc-evidence-collection | v1.0.0 RC evidence collection and review | paused (RFC-047 proposed) |
| 048 | HANDOFF-048-real-model-performance-recovery | real-model benchmark performance recovery; **update 2026-12-30**: the bench does not follow Amendment 1, and the last evidence fails the indexing gate | **open** |
| 049 | HANDOFF-049-portable-runtime-data-isolation | one runtime data context and standard/portable isolation | landed 0.25.0 |
| 050 | HANDOFF-050-trusted-atomic-model-delivery + Appendix B | trusted manifest, generation transaction, crash recovery | landed 0.25.0 |
| 051 | HANDOFF-051-reproducible-reviewed-source-packaging | reviewed tracked inputs, lockfile, deterministic archives | landed 0.25.0 |
| 052 | HANDOFF-052-ui-localization-and-design-gate-compliance | complete En/Ja UI copy and mandatory token/i18n gates | landed 0.25.0 |
| 053 | HANDOFF-053-rusqlite-line-and-msrv | the rusqlite line, measured MSRV, and the localcache upgrade it unblocked | landed 0.25.0 |
| 054 | HANDOFF-054-runtime-data-override-profile-scope | `ORBOK_DATA_DIR` moves the whole profile, settings included | landed 0.25.0 |
| 055 | HANDOFF-055-settings-path-fail-closed | fail-closed settings-path resolution; portable mode with no platform config dir | landed 0.25.0 |
| 056 | HANDOFF-056-hosting-the-indexing-scheduler | hosting RFC-036's scheduler in the application | landed 0.25.0 |
| 057 | HANDOFF-057-live-resource-signals | user-activity and battery signals for RFC-036's policy | landed 0.25.0 |
| 058 | HANDOFF-058-verifying-the-wired-application | the end-to-end reachability test, the benchmark's timing boundary, the release gate | landed 0.25.0; RFC-058 still open (criterion 4's sample count, see HANDOFF-048's update) |
| 059 | HANDOFF-059-erasure-completeness-and-cache-lifetime | Reset and Remove folder erase both keyword indexes; the extraction cache gets an on-demand erase | landed 0.25.0 |
| 059 | HANDOFF-059-slice6-idle-time-cache-bound | Slice 6: the extraction-cache size bound, enforced when indexing goes idle | landed 0.25.0 |
| 059 | HANDOFF-059-follow-up-what-orbok-keeps | Remove folder also empties the extraction cache; a file a scan confirms gone leaves nothing derived behind (RFC-037 Amendment 2, criterion 11) | §1, §2 and the 2026-12-31 update landed (`ee05bb7`, `1ea0219`; Reviews 356, 358); **open: update 2027-01-01** (no limit on how many files can go at once) |
| 060 | HANDOFF-060-slice1-pdf-extraction-and-location-quality | Slice 1: PDF extraction by page number, and chunk location quality | landed 0.25.0 |
| 060 | HANDOFF-060-slices2-5-wiring-snippets-and-the-guard | source status at the query layer, snippets by location kind, the search request struct, the path guard | landed 0.26.0 |
| 061 | HANDOFF-061-catalog-access-and-application-boundary | one shared catalog, one model per process, failures surfaced | landed 0.25.0; RFC-061 still open (criteria 1, 2, 5 untested; 6 is the bench, see HANDOFF-048) |
| 062 | HANDOFF-062-migration-integrity-and-schema-guards | the 0007 repair, the downgrade guard, the migration gate | landed 0.25.0 |
| 065 | HANDOFF-065-flatpak-on-flathub | the sandbox measured on a local, never-submitted build; Flathub's own files stay the owner's | landed (Review 334); the owner's submission is open |
| 065 | HANDOFF-065-flatpak-built-on-ci | Amendment 3: AppStream and desktop entry validated on every change, the generator pinned, the Flatpak built and linted on x86_64 and aarch64 | landed 0.33.0 (accepted in Review 343; rehearsal `52556714316` green on the 0.33.0 release commit) |
| 066 | HANDOFF-066-easy-to-read-easy-to-use | text to ×2.0, 7:1, 44 px controls, keyboard reach | landed 0.31.0 and 0.32.0 (RFC closed) |
| 066 | HANDOFF-066-follow-up-snora-0.74 | snora 0.69 → 0.77, choices back to `radio_group` with arrow keys, legible disabled controls, "Follow system" with more contrast | landed 0.33.0 |
| 067 | HANDOFF-067-dependency-licences-and-sources | `deny.toml`, the CI step, a self-test that a GPL/LGPL-only crate is rejected | landed 0.32.0 (RFC closed 2026-12-30) |
| 068 | HANDOFF-068-one-tag-publishes-everywhere | `release.yml`: one pushed tag checks, then publishes the GitHub Release, the crates and the Store submission; a manual run is a dry run | landed 0.33.0; first tag 2026-12-30 published the Release and crates, the Store step failed on a wrong product ID; **open: update 2026-12-31** (the Store check confirms whose product it is) |

Handoffs for RFC-010 to RFC-031 predate this directory; their RFCs carry
their own implementation notes.

**Numbering vs. dependency order:** the 041–045 foundation RFCs were authored
before the 036–040 stabilization RFCs but received later numbers (032–035 were
already taken by the design-system program). Dependencies flow from cross-
references, not numeric order.

**Where tasks live (the owner's instruction, 2026-11-30):** a dev-team task
that implements an RFC lives here as its handoff. Release, advisory and other
volatile work stays outside `rfcs/`.

**Index rebuilt 2026-12-30** (documentation audit): one table in RFC order
with each handoff's state, replacing per-program tables whose "implemented"
headings had gone stale (RFC-040 and RFC-041 were returned to `accepted/`
after those headings were written).
