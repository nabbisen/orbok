# orbok RFC Index

Managed by RFC-000. Last updated: 2026-12-30 (documentation audit; `main` at `724625a` plus that audit's commit).

The folder an RFC lives in is the source of truth for its state
(`done/` = Implemented, `proposed/` = under review, `accepted/` = review
complete and the implementer may start, `archive/` = Withdrawn/Superseded).
Each RFC's `Status` field mirrors its folder. Under RFC-063, an RFC enters
`done/` with a closure record in [`closures/`](closures/) that names the
evidence for each acceptance criterion.

This project uses RFC-000's [5-folder variant](done/000-rfc-lifecycle-policy.md#folder-layout-5-folder-variant)
(adopted 2026-08-04): `accepted/` makes "the owner signed off, the implementer
may start" a checked state rather than an implicit convention.

**A row marked "open" in `done/`** is an RFC whose design shipped and whose
later amendment, or a defect found since, is not yet built. It names the
handoff that builds it. An RFC returns to `accepted/` only when its central
mechanism is missing (RFC-063 §7).

## Implemented

| ID | Title | Release |
|---|---|---|
| 000 | [RFC lifecycle policy](done/000-rfc-lifecycle-policy.md) | v0.6.0 |
| 001 | [Local Data Classification and Lifecycle](done/001-local-data-classification-and-lifecycle.md) | v0.1.0 |
| 002 | [SQLite Catalog Schema and Migration Policy](done/002-sqlite-catalog-schema-and-migration-policy.md) | v0.1.0 |
| 003 | [Source Registration and File Access Boundary](done/003-source-registration-and-file-access-boundary.md) | 0.27.0 — closed 2026-09-24 (Task 110); Amendment 1 (§10a) dropped single-file sources, Amendment 2 (§10b) replaced the default excludes with a rule. [Closure record](closures/003-source-registration-and-file-access-boundary.md) |
| 004 | [File Scanner and Change Detection](done/004-file-scanner-and-change-detection.md) | v0.1.0 |
| 005 | [Document Extraction Pipeline](done/005-document-extraction-pipeline.md) | v0.1.0 |
| 006 | [Adaptive Chunking and Location Metadata](done/006-adaptive-chunking-and-location-metadata.md) | v0.2.0 |
| 007 | [Keyword Search Engine Selection](done/007-keyword-search-engine-selection.md) | v0.2.0 |
| 008 | [Embedding Model and Vector Storage](done/008-embedding-model-and-vector-storage.md) | v0.3.0 |
| 009 | [Hybrid Search and RRF Fusion](done/009-hybrid-search-and-rrf-fusion.md) | v0.3.0 |
| 011 | [Storage Dashboard and Cleanup UX](done/011-storage-dashboard-and-cleanup-ux.md) | 0.27.0 — closed 2026-09-24 (Task 099). [Closure record](closures/011-storage-dashboard-and-cleanup-ux.md). **Amendment 3 (2026-12-30) is open:** two Safe cleanup buttons clear tables nothing writes, and the default view names extracted text "Temporary previews" (HANDOFF-011 follow-up) |
| 012 | [Model Registry and Installation Workflow](done/012-model-registry-and-installation-workflow.md) | v0.5.0 — **criterion 5 unmet** (found 2026-12-30): a model change does not mark or erase the old vectors, and every model is registered under one name (HANDOFF-012 follow-up) |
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
| 037 | [Source Lifecycle, Refresh Policy and Change Detection UX](done/037-source-lifecycle-refresh-policy-and-change-detection-ux.md) | 0.25.0 — first RFC closed under RFC-063, [closure record](closures/037-source-lifecycle-refresh-policy-and-change-detection-ux.md). **Amendment 2 (2026-12-30) is open:** a file a scan confirms gone leaves nothing derived behind, criterion 11 (HANDOFF-059 follow-up) |
| 038 | [Result Freshness, Trust Badges and Recovery Actions](done/038-result-freshness-trust-badges-and-recovery-actions.md) | 0.26.0 — criteria 1–10 evidenced, [closure record](closures/038-result-freshness-trust-badges-and-recovery-actions.md) |
| 039 | [Privacy Modes and Local Data Visibility](done/039-privacy-modes-and-local-data-visibility.md) | v0.19.0 — Amendment 1 (§20a, 2026-09-25): fixed defaults and one switch. **Open defect (2026-12-30):** with the switch Off and the setting unsaved, a search is still recorded (HANDOFF-039 follow-up) |
| 042 | [Search History and Reopen Recent Searches](done/042-search-history-and-reopen.md) | v0.21.0 |
| 043 | [Model Download Readiness and Bounded Concurrency](done/043-model-download-readiness-and-concurrency.md) | v0.19.0 |
| 044 | [orbok-extract Production Hardening](done/044-orbok-extract-production-hardening.md) | v0.16.0 |
| 045 | [Search-in-Folder Flow and Friendly Folder Management](done/045-search-in-folder-flow-and-friendly-folder-management.md) | v0.20.0 |
| 046 | [Declared Candle Embedding Backend — Status and Options](done/046-candle-embedding-backend-status.md) | v0.22.0 |
| 049 | [Portable Runtime Data Isolation](done/049-portable-runtime-data-isolation.md) | 0.25.0 |
| 050 | [Trusted Atomic Model Delivery](done/050-trusted-atomic-model-delivery.md) | 0.25.0 |
| 051 | [Reproducible Reviewed-Source Packaging](done/051-reproducible-reviewed-source-packaging.md) | 0.25.0 |
| 052 | [UI Localization and Design-Gate Compliance](done/052-ui-localization-and-design-gate-compliance.md) | 0.25.0 |
| 053 | [rusqlite Line and Rust MSRV Policy](done/053-rusqlite-line-and-msrv-policy.md) | 0.25.0 |
| 054 | [Runtime Data Override Profile Scope](done/054-runtime-data-override-profile-scope.md) | 0.25.0 |
| 055 | [Fail-Closed Settings Path Resolution](done/055-settings-path-fail-closed.md) | 0.25.0 |
| 056 | [Hosting the Indexing Scheduler in the Application](done/056-hosting-the-indexing-scheduler.md) | 0.25.0 |
| 057 | [Live Resource Signals for the Indexing Scheduler](done/057-live-resource-signals.md) | 0.25.0 — §7 manual battery criterion deferred to Owner Task 003 Part C |
| 059 | [Erasure Completeness and Cache Lifetime](done/059-erasure-completeness-and-cache-lifetime.md) | 0.25.0 — criteria 1–10 evidenced, [closure record](closures/059-erasure-completeness-and-cache-lifetime.md). **Open defect (2026-12-30):** Remove folder leaves the folder's extracted text in the cache (HANDOFF-059 follow-up) |
| 060 | [Search Result Integrity](done/060-search-result-integrity.md) | 0.26.0 — criteria 0a and 7 need a real model; they run in `release-checks.yml`, [closure record](closures/060-search-result-integrity.md) |
| 062 | [Migration Integrity and Schema Guards](done/062-migration-integrity-and-schema-guards.md) | 0.25.0 — criteria 1–6 evidenced, [closure record](closures/062-migration-integrity-and-schema-guards.md) |
| 063 | [Evidence for the Implemented Transition](done/063-evidence-for-the-implemented-transition.md) | 0.25.0 — criteria 1–6 evidenced, [closure record](closures/063-evidence-for-the-implemented-transition.md) |
| 064 | [What a Folder Covers](done/064-what-a-folder-covers.md) | 0.27.0 — closed 2026-09-25 (Tasks 113, 114): every file belongs to one folder; a folder covers "This folder and subfolders" or "This folder only". [Closure record](closures/064-what-a-folder-covers.md) |
| 066 | [Easy to Read, Easy to Use](done/066-easy-to-read-easy-to-use.md) | 0.32.0 — closed 2026-12-15 (Tasks 140, 151, 158). [Closure record](closures/066-easy-to-read-easy-to-use.md). Follow-up (snora 0.74–0.77, arrow keys) in 0.33.0 |
| 067 | [Dependency Licences and Sources](done/067-dependency-licences-and-sources.md) | 0.32.0 — closed 2026-12-30 (`4dd59d7`, HANDOFF-067). [Closure record](closures/067-dependency-licences-and-sources.md) |

## Accepted

| ID | Title | Status |
|---|---|---|
| 040 | [Safe Diagnostics and Redacted Support Bundle](accepted/040-safe-diagnostics-and-redacted-support-bundle.md) | Returned from `done/` 2026-09-17 — open: nothing creates a support file; `crates/app/src/diagnostics.rs` is unwired under `#![allow(dead_code)]`, and `DiagnosticsCreateBundle` has no handler. §22 criteria 1–7, 9, 10, 11 unmet (dev-team Task 067 — not RFC-067). RFC-065 §5 item 4 waits on it |
| 041 | [Search, Narrow Results, and Browse Around](accepted/041-search-narrow-and-browse-around.md) | Returned from `done/` 2026-09-03 (Review 201 §2) — open: the search mode reaches the query (Task 053, 0.26.0) and the kind and folder filters reach it (RFC-060 Slice 4b), but **no view offers a filter**: `components::filter_chip` has never had a caller, no view emits `ApplySuggestedFilter`/`RemoveFilter`/`ClearFilters`/`OpenMoreWays`, `suggested_filters` is never filled, and the browse-around messages have no handler. §25 criteria 2, 3, 5, 6, 7 unmet. Also: `KindFilter` lists extensions orbok cannot read (xlsx, ods, odt, rtf) |
| 048 | [Real-Model Benchmark Performance Recovery](accepted/048-real-model-performance-recovery.md) | Accepted — open: timing breakdowns exist (`crates/bench/src/report.rs`). **The bench does not follow Amendment 1** (it still builds the model per sample and times `search_profile`, not production's request path), and **the last real-model evidence (2026-08-11) fails the indexing gate: 4.8 files/s against ≥ 10** (p99 157.87 ms passed). See HANDOFF-048's update of 2026-12-30. A machine with the model installed is required; CI cannot produce the evidence |
| 058 | [Verifying the Wired Application](accepted/058-verifying-the-wired-application.md) | Accepted 2026-09-02, Amendment 1 (§4a, 2026-09-16) re-worded criteria 1–2 and withdrew 6 — open: the §6 rows are written and green; criterion 4's sample count is not reported (`LatencyMetrics` has no count field; HANDOFF-048's update) |
| 061 | [Catalog Access and the Application Boundary](accepted/061-catalog-access-and-application-boundary.md) | Accepted 2026-09-02 — open: all slices landed (0.25.0); criteria 3, 4 (startup half: `an_unreadable_existing_data_folder_fails_startup_as_a_data_folder_failure`), 7, 8, 9 evidenced. Criteria 1, 2, 5 have no test; criterion 6 is the bench's per-sample model construction (RFC-048) |
| 065 | [orbok on Flathub](accepted/065-flatpak-on-flathub.md) | Accepted 2026-10-21; Amendment 2 (2026-11-22): the AUR is dropped, Flathub is orbok's Linux channel; Amendment 3 (2026-12-26): the Flatpak is built and linted on CI — done: the shared app ID, AppStream metadata, document-portal paths (Task 139), the AUR recipes removed (Task 152, 0.32.0), the sandbox measured (HANDOFF-065, Review 334), the CI build on x86_64 and aarch64 (HANDOFF-065-flatpak-built-on-ci, 0.33.0). Open: §5 item 4 (waits on RFC-040), item 5 (Japanese fonts, not yet measured), item 7 (partial); then the owner's submission |
| 068 | [One Tag Publishes Everywhere](accepted/068-one-tag-publishes-everywhere.md) | Accepted 2026-12-26 — implemented (HANDOFF-068): a pushed `X.Y.Z` tag checks, then publishes the GitHub Release, the 11 crates by trusted publishing, and the MSIX to the Microsoft Store; a manual run is a dry run (green: `52560241102` on the 0.33.0 release commit). Criteria 4–5 wait for the first tag |

## Proposed

| ID | Title | Status |
|---|---|---|
| 023 | [Vector ANN Indexing](proposed/023-vector-ann-indexing.md) | **Parked** since v0.8.0 — no ANN index exists. Reopen when a corpus exceeds the exact-scan ceiling (measured at 0.8 % of search cost) |
| 024 | [Vector Quantization](proposed/024-vector-quantization.md) | **Parked** since v0.8.0 — `quantize_to_i8`/`upsert_i8` have no production caller |
| 025 | [OCR Pipeline](proposed/025-ocr-pipeline.md) | **Parked** since v0.8.0 — no OCR code exists; scanned documents are a stated non-goal |
| 028 | [Plugin Extractor Architecture](proposed/028-plugin-extractor-architecture.md) | **Parked** — interface only; the extensibility stance is undecided |
| 010 | [Optional Local Reranking](proposed/010-optional-local-reranking.md) | **Parked** since v0.4.0 — moved out of `done/` 2026-09-04 (RFC-060 §8, Task 040); the only implementation scored by passage length, not relevance, and had no production caller. Reopen when the p99 search-latency gate is met with one embedding model |
| 047 | [v1.0.0 RC Evidence Collection and Review](proposed/047-v1-rc-evidence-collection.md) | Proposed |


## History

**2026-09-01 — external architecture audit; dispositions applied 2026-09-02.**
An independent audit (76 findings: 6 Critical, 23 High) was reviewed and its
load-bearing claims verified by execution. RFC-058 through RFC-063 are its
design output; all six were accepted on 2026-09-02, and 059, 060, 062 and 063
are now implemented.

RFC-063 found that **nine RFCs in `done/` carried `Status: Implemented` while
making a false claim about the product**, because RFC-000's `Implemented`
transition then required no evidence. Its dispositions:

- 023, 024, 025, 028 → `proposed/`, each with a parked note and the condition
  that would reopen it. Nothing shipped for any of them.
- 037 and 038 → `accepted/` (the design shipped, the wiring did not). Both
  were wired and returned to `done/`: 037 in 0.25.0, 038 in 0.26.0.
- 041 and 045 first stayed in `done/` with a deferred note. 041 was returned
  to `accepted/` on 2026-09-03 (Review 201); 045's gap was closed.
- 010 → `proposed/` 2026-09-04 (RFC-060 §8, Task 040), with the dead reranker
  wiring deleted and the trait kept as a seam.

Since then an RFC enters `done/` only with a closure record. No new folder or
lifecycle state was added (RFC-063 §8).

**2026-12-30 — documentation audit.** The audit re-checked every RFC's row
against the code, corrected the release of each "unreleased" or "release
pending" row, moved 064, 066 and 067 to the Implemented table, closed RFC-067,
and recorded the defects it found against the RFC each one breaks (rows 011,
012, 037, 039, 059; handoffs indexed in [`handoffs/`](handoffs/)).

## Related records

- Developer handoffs: [`handoffs/`](handoffs/) (indexed with each one's state).
- Closure records: [`closures/`](closures/).
- Appendices: [`appendices/`](appendices/). APPENDIX-B is RFC-050's normative
  model trust data; the resolved `--features tract` finding of v0.23.0 is
  [`appendices/FINDING-tract-feature-build.md`](appendices/FINDING-tract-feature-build.md).

## Archive

| ID | Title | Reason |
|---|---|---|
| 026 | [Encrypted Local Indexes](archive/026-encrypted-local-indexes.md) | Withdrawn — key-management design needs a dedicated security audit; deferred to post-v1.0.0. |
