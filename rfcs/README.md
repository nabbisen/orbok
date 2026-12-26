# orbok RFC Index

Managed by RFC-000. Last updated: 2026-09-01 (main at `3e26f92`).

The folder an RFC lives in is the source of truth for its state
(`done/` = Implemented, `proposed/` = under review, `accepted/` = review
complete and the implementer may start, `archive/` = Withdrawn/Superseded).
Each RFC's `Status` field mirrors its folder.

This project uses RFC-000's [5-folder variant](done/000-rfc-lifecycle-policy.md#folder-layout-5-folder-variant)
(adopted 2026-08-04 — see that RFC's adoption note for why) because every RFC
accepted for implementation here (049, 050, 051, 052, 053) shipped while
still sitting in `proposed/`, with authorization coming from task directives
instead of the folder. `accepted/` makes "the owner signed off, implementer
may start" a checked state rather than an implicit convention.

## Implemented

| ID | Title | Release |
|---|---|---|
| 000 | [RFC lifecycle policy](done/000-rfc-lifecycle-policy.md) | v0.6.0 |
| 001 | [Local Data Classification and Lifecycle](done/001-local-data-classification-and-lifecycle.md) | v0.1.0 |
| 002 | [SQLite Catalog Schema and Migration Policy](done/002-sqlite-catalog-schema-and-migration-policy.md) | v0.1.0 |
| 003 | [Source Registration and File Access Boundary](done/003-source-registration-and-file-access-boundary.md) | Implemented (unreleased) — closed 2026-09-24 (Task 110): §10.2's question before saving is built (picker, typed path and search-in-folder); Amendment 1 (§10a, Task 109) dropped single-file sources and the §10.1 controls; Amendment 2 (§10b, Task 120, 2026-09-26) replaced §6.3's default excludes with a rule. Closure record: [closures/003](closures/003-source-registration-and-file-access-boundary.md) |
| 004 | [File Scanner and Change Detection](done/004-file-scanner-and-change-detection.md) | v0.1.0 |
| 005 | [Document Extraction Pipeline](done/005-document-extraction-pipeline.md) | v0.1.0 |
| 006 | [Adaptive Chunking and Location Metadata](done/006-adaptive-chunking-and-location-metadata.md) | v0.2.0 |
| 007 | [Keyword Search Engine Selection](done/007-keyword-search-engine-selection.md) | v0.2.0 |
| 008 | [Embedding Model and Vector Storage](done/008-embedding-model-and-vector-storage.md) | v0.3.0 |
| 009 | [Hybrid Search and RRF Fusion](done/009-hybrid-search-and-rrf-fusion.md) | v0.3.0 |
| 011 | [Storage Dashboard and Cleanup UX](done/011-storage-dashboard-and-cleanup-ux.md) | Implemented (unreleased) — closed 2026-09-24 (Task 099 follow-up): criteria 5 and 6 built by Task 099 (Advanced view Storage: "Prepare keyword search again", "Prepare search by meaning again"); criterion 7 met by §9a's Cancel/Confirm dialog (Task 086). Closure record: [closures/011](closures/011-storage-dashboard-and-cleanup-ux.md) |
| 012 | [Model Registry and Installation Workflow](done/012-model-registry-and-installation-workflow.md) | v0.5.0 |
| 013 | [Search View and Result Explanation UX](done/013-search-view-and-result-explanation-ux.md) | v0.4.0 |
| 014 | [Japanese and Mixed-Language Search Strategy](done/014-japanese-and-mixed-language-search-strategy.md) | v0.4.0 |
| 015 | [Security Hardening for Local Files and Local API](done/015-security-hardening-for-local-files-and-local-api.md) | v0.5.0 |
| 016 | [Benchmark and Retrieval Evaluation Plan](done/016-benchmark-and-retrieval-evaluation-plan.md) | v0.5.0 |
| 017 | [Packaging and Distribution Strategy](done/017-packaging-and-distribution-strategy.md) | v0.5.0 |
| 018 | [Crash Recovery, Diagnostics, and Repair Tools](done/018-crash-recovery-diagnostics-and-repair-tools.md) | v0.5.0 |
| 019 | [Test Matrix and Release Readiness](done/019-test-matrix-and-release-readiness.md) | v0.6.0 |
| 020 | [Documentation and User Guidance Structure](done/020-documentation-and-user-guidance-structure.md) | v0.6.0 |
| 021 | [Default Embedding Model Selection](done/021-default-embedding-model-selection.md) | v0.7.0 |
| 022 | [PDF Extraction Backend Selection](done/022-pdf-extraction-backend-selection.md) | v0.7.0 |
| 027 | [GUI Framework Finalization](done/027-gui-framework-finalization.md) | v0.1.0 |
| 029 | [Model Download Integrity and Trust Policy](done/029-model-download-integrity-and-trust-policy.md) | v0.7.0 |
| 030 | [Portable Mode](done/030-portable-mode.md) | v0.8.0 |
| 031 | [GUI Internationalization (i18n)](done/031-gui-internationalization.md) | v0.1.0 |
| 032 | [Design Token Foundation and Theming](done/032-design-token-foundation-and-theming.md) | v0.12.0 |
| 033 | [Component Primitive Migration](done/033-component-primitive-migration.md) | v0.12.0 |
| 034 | [Accessibility Conformance (WCAG 2.1 AA)](done/034-accessibility-conformance.md) | v0.13.0 |
| 035 | [Inclusive Design](done/035-inclusive-design.md) | v0.14.0 |
| 036 | [Resource-Aware Indexing Scheduler and Backpressure](done/036-resource-aware-indexing-scheduler-and-backpressure.md) | v0.17.0 |
| 037 | [Source Lifecycle, Refresh Policy and Change Detection UX](done/037-source-lifecycle-refresh-policy-and-change-detection-ux.md) | 0.25.0 — **first RFC closed under RFC-063**, [closure record](closures/037-source-lifecycle-refresh-policy-and-change-detection-ux.md) |
| 039 | [Privacy Modes and Local Data Visibility](done/039-privacy-modes-and-local-data-visibility.md) | v0.19.0 |
| 043 | [Model Download Readiness and Bounded Concurrency](done/043-model-download-readiness-and-concurrency.md) | v0.19.0 |
| 044 | [orbok-extract Production Hardening](done/044-orbok-extract-production-hardening.md) | v0.16.0 |
| 045 | [Search-in-Folder Flow and Friendly Folder Management](done/045-search-in-folder-flow-and-friendly-folder-management.md) | v0.20.0 |
| 042 | [Search History and Reopen Recent Searches](done/042-search-history-and-reopen.md) | v0.21.0 |
| 046 | [Declared Candle Embedding Backend — Status and Options](done/046-candle-embedding-backend-status.md) | v0.22.0 |
| 049 | [Portable Runtime Data Isolation](done/049-portable-runtime-data-isolation.md) | 0.25.0 |
| 050 | [Trusted Atomic Model Delivery](done/050-trusted-atomic-model-delivery.md) | 0.25.0 |
| 053 | [rusqlite Line and Rust MSRV Policy](done/053-rusqlite-line-and-msrv-policy.md) | 0.25.0 |
| 051 | [Reproducible Reviewed-Source Packaging](done/051-reproducible-reviewed-source-packaging.md) | 0.25.0 |
| 054 | [Runtime Data Override Profile Scope](done/054-runtime-data-override-profile-scope.md) | 0.25.0 |
| 055 | [Fail-Closed Settings Path Resolution](done/055-settings-path-fail-closed.md) | 0.25.0 |
| 052 | [UI Localization and Design-Gate Compliance](done/052-ui-localization-and-design-gate-compliance.md) | 0.25.0 |
| 056 | [Hosting the Indexing Scheduler in the Application](done/056-hosting-the-indexing-scheduler.md) | 0.25.0 |
| 057 | [Live Resource Signals for the Indexing Scheduler](done/057-live-resource-signals.md) | 0.25.0 — §7 manual battery criterion deferred to Owner Task 003 Part C |
| 059 | [Erasure Completeness and Cache Lifetime](done/059-erasure-completeness-and-cache-lifetime.md) | 0.25.0 — criteria 1–10 evidenced, [closure record](closures/059-erasure-completeness-and-cache-lifetime.md) |
| 060 | [Search Result Integrity](done/060-search-result-integrity.md) | main; release pending — criteria 0a and 7 evidenced only where a real embedding model is available, [closure record](closures/060-search-result-integrity.md) |
| 062 | [Migration Integrity and Schema Guards](done/062-migration-integrity-and-schema-guards.md) | 0.25.0 — criteria 1–6 evidenced, [closure record](closures/062-migration-integrity-and-schema-guards.md) |
| 063 | [Evidence for the Implemented Transition](done/063-evidence-for-the-implemented-transition.md) | 0.25.0 — criteria 1–6 evidenced, [closure record](closures/063-evidence-for-the-implemented-transition.md) |
| 038 | [Result Freshness, Trust Badges and Recovery Actions](done/038-result-freshness-trust-badges-and-recovery-actions.md) | main; release pending — criteria 1–10 evidenced, [closure record](closures/038-result-freshness-trust-badges-and-recovery-actions.md) |

## Accepted

| ID | Title | Status |
|---|---|---|
| 040 | [Safe Diagnostics and Redacted Support Bundle](accepted/040-safe-diagnostics-and-redacted-support-bundle.md) | Returned from `done/` 2026-09-17 — open: no UI creates a support file and nothing writes one; `diagnostics.rs` is unwired under `#![allow(dead_code)]`. §22 criteria 1–7, 9, 10, 11 unmet or unobservable (Task 067) |
| 041 | [Search, Narrow Results, and Browse Around](accepted/041-search-narrow-and-browse-around.md) | Returned from `done/` 2026-09-03 (Review 201 §2) — open: filters reach the query (RFC-060 Slice 4b) but no view emits `ApplySuggestedFilter`/`RemoveFilter`/`ClearFilters`/`OpenMoreWays`, the browse-around messages have no handler, and the search-mode control is ignored (`Auto` hardcoded). §25 criteria 2, 3, 5, 6, 7, 9 unmet (Task 052) |
| 048 | [Real-Model Benchmark Performance Recovery](accepted/048-real-model-performance-recovery.md) | Accepted — open: timing breakdowns exist (`crates/bench/src/report.rs` `timing_ms`); the gate itself is unevidenced. Closing needs a guarded `--expect-mode hybrid-real-model` benchmark run (1,000 documents, `--features orbok-embed/tract`, `--model-dir` pointing at multilingual-e5-small) meeting RFC-047's p99 ≤ 200 ms and indexing ≥ 10 files/s, or a later RFC changing that policy — a machine with the model installed is required; CI cannot produce it |
| 058 | [Verifying the Wired Application](accepted/058-verifying-the-wired-application.md) | Accepted 2026-09-02 — open: rows written and green; §10 criteria 1–2 can no longer be observed as worded (fixes landed before assertions; HANDOFF-058 substituted mutation — needs an amendment), criterion 4's ≥ 100-sample half is not reported, criterion 6 has no scratch-branch evidence or CI count check (Task 052) |
| 061 | [Catalog Access and the Application Boundary](accepted/061-catalog-access-and-application-boundary.md) | Accepted 2026-09-02 — open: all slices landed; criteria 3, 7, 8, 9 evidenced. Criterion 4's user-visible notice does not exist for an unopenable catalog (fails before the event loop), criterion 6's benchmark still rebuilds the model per search, and 1, 2, 5 have no test (Task 052) |
| 064 | [What a Folder Covers](done/064-what-a-folder-covers.md) | Implemented (unreleased) — closed 2026-09-25 (Tasks 113 and 114): every file belongs to one folder (nested adds refused, folders above added ones combine them, search in a subfolder registers nothing, overlaps combined at startup) and a folder covers "This folder and subfolders" or "This folder only", chosen on its card. Closure record: [closures/064](closures/064-what-a-folder-covers.md) |
| 065 | [orbok on Flathub](accepted/065-flatpak-on-flathub.md) | Accepted 2026-10-21, amended 2026-10-27 and **2026-11-22: the AUR is dropped, Flathub is orbok's Linux channel** (Amendment 2; deferral lifted) — done: the shared app ID (Task 137 §1), the AppStream metadata, a never-submitted test build, picked document-portal paths resolved to real paths (Task 139). Next: the AUR's removal (Task 152), the sandbox measurements (Task 153), then the owner's submission |
| 066 | [Easy to Read, Easy to Use](done/066-easy-to-read-easy-to-use.md) | Implemented (0.32.0) — closed 2026-12-15 (Tasks 140, 151, 158): named sidebar items, text up to ×2.0 offered on the first screen, 7:1 text in every preset, 44 px controls, underlined links, semibold headings, every control reachable by keyboard, a 550 px minimum window. Closure record: [closures/066](closures/066-easy-to-read-easy-to-use.md) |
| 067 | [Dependency Licences and Sources](accepted/067-dependency-licences-and-sources.md) | Accepted 2026-12-02 — orbok stays Apache-2.0; dependencies: permissive licences and MPL-2.0, never GPL or LGPL; crates.io only; enforced by `cargo-deny` in CI (HANDOFF-067) — implemented on `main` (`4dd59d7`), accepted 2026-12-02; ships with the release after 0.32.0, then the closure record |

## Proposed

| ID | Title | Status |
|---|---|---|
| 023 | [Vector ANN Indexing](proposed/023-vector-ann-indexing.md) | **Parked** since v0.8.0 — no ANN index exists. Reopen when a corpus exceeds the exact-scan ceiling (measured at 0.8 % of search cost) |
| 024 | [Vector Quantization](proposed/024-vector-quantization.md) | **Parked** since v0.8.0 — `quantize_to_i8`/`upsert_i8` have no production caller |
| 025 | [OCR Pipeline](proposed/025-ocr-pipeline.md) | **Parked** since v0.8.0 — no OCR code exists; scanned documents are a stated non-goal |
| 028 | [Plugin Extractor Architecture](proposed/028-plugin-extractor-architecture.md) | **Parked** — interface only; the extensibility stance is undecided |
| 010 | [Optional Local Reranking](proposed/010-optional-local-reranking.md) | **Parked** since v0.4.0 — moved out of `done/` 2026-09-04 (RFC-060 §8, Task 040); the only implementation scored by passage length, not relevance, and had no production caller. Reopen when the p99 search-latency gate is met with one embedding model |
| 047 | [v1.0.0 RC Evidence Collection and Review](proposed/047-v1-rc-evidence-collection.md) | Proposed |
| 068 | [One Tag Publishes Everywhere](proposed/068-one-tag-publishes-everywhere.md) | Proposed 2026-12-26 — after omriss's pipeline: a pushed `X.Y.Z` tag checks, then publishes the GitHub Release, the 11 crates by trusted publishing, and the MSIX to the Microsoft Store; a manual run is a dry run; the owner's one act stays the authorization in words |


**2026-09-01 — external audit; dispositions applied 2026-09-02.** An independent
architecture audit (76 findings: 6 Critical, 23 High) was reviewed and its
load-bearing claims verified by execution. RFC-058 through RFC-063 are its design
output and **all six were accepted on 2026-09-02**.

RFC-063 found that **nine RFCs in `done/` carried `Status: Implemented` while
making a false claim about the product**, because RFC-000's `Implemented`
transition requires no evidence and names no verifier. Of the 55 RFCs then in
`done/`, the 11 that had a review of their own all held; all 9 false ones were
among the 44 that did not. Its dispositions are now applied:

- **023, 024, 025, 028 → `proposed/`**, each carrying a parked note and the
  condition that would reopen it. Nothing shipped for any of them.
- **037, 038 → `accepted/`** — the design shipped, the wiring did not.
- **041, 045 stay in `done/`** with an explicit deferred note naming the unmet
  criterion, per RFC-000's granularity clause.
- **010 was deliberately left in `done/` pending RFC-060 §8's decision — now
  made.** RFC-060 §8 decided against building a real cross-encoder for now
  (a second model before the first is fast is the wrong order) and against
  leaving the false claim in place. **010 → `proposed/` 2026-09-04 (Task
  040)**, with the dead reranker wiring deleted and the trait kept as a
  seam. See its own parked note for the reopen condition.

**No new folder or lifecycle state was added.** RFC-000 stands as written and the
5-folder variant is sufficient (RFC-063 §8).

Developer handoffs live in [`handoffs/`](handoffs/). The v0.23.0 resolved
finding note for the separate `--features tract` recovery is in
[`appendices/FINDING-tract-feature-build.md`](appendices/FINDING-tract-feature-build.md).
The v0.24.0 readiness trail is represented by RFC-047 and RFC-048. The
architecture preparation review opened RFC-049 through RFC-052 for the
portable-data, model-delivery, release-provenance, and UI-compliance blockers
that must be resolved before release-candidate promotion. RFC-049, RFC-050,
and RFC-051 are now implemented on `main`; RFC-050's normative model trust
data and provenance evidence are recorded in
[`APPENDIX-B-default-model-trust-root.md`](appendices/APPENDIX-B-default-model-trust-root.md).
RFC-052 is implemented: the dev-team work landed and CI-green, and the project
owner completed §9's manual Japanese QA on 2026-08-08, accepting all 21 Phase 2
strings without amendment. RFC-053 (rusqlite line and Rust MSRV policy) is a separate
dependency-maintenance track, not part of the architecture-review blocker
set; it is also now implemented on `main`. RFC-048's real-model measurement
work is accepted and in progress (Owner Task 003); RFC-047 remains paused
behind the other blockers and has not been accepted. RFC-054 is implemented on `main`; it narrowed a cross-platform gap found in RFC-049 after
it shipped: `ORBOK_DATA_DIR` relocates a profile's data but not its settings,
and the workaround for that exists only on Linux. RFC-056 is accepted and awaiting implementation; it hosts
RFC-036's scheduler in the application: the policy engine and the background
execution pattern both already exist, and indexing has never been connected to
either — see RFC-008 §27 and RFC-009 §24 for how that went unnoticed. RFC-055 is implemented on `main`; it is the
`app-json-settings` dependency track — it makes settings-path resolution
fail-closed and decides what portable mode does where no platform configuration
directory exists.

## Archive

| ID | Title | Reason |
|---|---|---|
| 026 | [Encrypted Local Indexes](archive/026-encrypted-local-indexes.md) | Withdrawn — key-management design needs a dedicated security audit; deferred to post-v1.0.0. |
