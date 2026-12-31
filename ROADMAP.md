# orbok Roadmap

## Current Status (2026-12-30)

Releases are listed below; each release's details are in
[`CHANGELOG.md`](CHANGELOG.md), and each RFC's state in
[`rfcs/README.md`](rfcs/README.md). Distribution: crates.io, a reviewed source
archive on each GitHub release, an MSIX for the Microsoft Store, and Flathub
for Linux (RFC-065; the owner's submission is open, the AUR was dropped). From
0.33.0, one pushed tag publishes the GitHub Release and the crates, and
submits the MSIX to the Store when the owner has enabled it (RFC-068).
Flathub stays the owner's, by hand.

Stack: snora 0.77 / iced 0.14; localcache 0.26 and rusqlite 0.41 sharing one
`libsqlite3-sys` (0.39); `tract` for the embedding model; MSRV 1.91.

The design-system program (RFC-032–035) completed across v0.12.0–v0.14.0;
the stabilization and search-foundation programs landed across
v0.16.0–v0.24.0:

- v0.16.0 — RFC-044 (orbok-extract production hardening).
- v0.17.0 — RFC-036 (resource-aware scheduler and backpressure).
- v0.18.0 — RFC-041 (search / narrow / browse), RFC-037 (source lifecycle), RFC-038 (result trust).
- v0.19.0 — RFC-043 (model download readiness), RFC-039 (privacy modes), RFC-040 (safe diagnostics).
- v0.20.0 — RFC-045 (search-in-folder flow and friendly folder management).
- v0.21.0 — RFC-042 (search history and reopen recent searches).
- v0.22.0 — RFC-046 (Candle backend cleanup, Option B1).
- v0.23.0 — release gate stabilization, real `tract` ONNX inference, and
  keyword-only benchmark p99 stabilization.
- v0.24.0 — v1.0.0 evidence workflow, CI/release-gate alignment, real-model
  benchmark guards, model evidence, and timing diagnostics.
- 0.25.0 — PDF text extraction and search by meaning fixed (RFC-060
  amendments), Reset and Remove folder erase what they indexed (RFC-059), a
  repaired released migration with an integrity gate (RFC-062), one catalog
  and visible failures (RFC-061), duplicate folders refused (Task 047); eleven
  RFCs recorded as implemented, including RFC-049, RFC-050, RFC-051 and
  RFC-053.
- 0.26.0 — files orbok could only partly read were silently missing from
  search, and are found again (Task 077) along with those an earlier version
  left behind (Task 078); the UI stopped claiming what did not happen
  (Tasks 070, 073, 074, 075); orbok says why it cannot start (Task 071);
  removing a folder asks first (Task 062) and a confirmation can only be
  confirmed while on screen (Task 069); results carry trust badges and
  working recovery actions (RFC-038 closed); the Storage page shows measured
  numbers (Task 081); Microsoft Store readiness (Task 061).
- 0.26.1 — a packaging release: orbok's library crates pinned each other
  loosely, so a published `orbok` could have taken a sibling from an older
  release. First version published to crates.io since 0.24.0 (Task 089).
- 0.27.0 — three data fixes: a scan could mark files it had just seen as
  missing (Task 116), upgrading could reset every setting (Task 117), and
  "database is locked" failures (Task 119); what a folder covers, with each
  file in one folder (RFC-064, Tasks 113–114); a private folder is asked
  about first (Task 110, RFC-003 closed); what orbok skips follows the
  platform (Task 120); every setting shows what it is set to (Task 118); the
  sidebar's AI section is where it searches (Task 124); RFC-011 closed.
  Migrates the catalog one way (RFC-062).
- 0.28.0 — the language choice is saved at last (Task 131); a new app icon,
  shown by the window too (Task 130); search results show each heading once
  and cut at a whole word (Task 128); Text size reaches snora's chrome
  (Task 127); the folder list keeps its order (Task 126); a privacy policy
  and Arch Linux packaging (Tasks 129–130). No migration.
- 0.29.0 — the TLS library for the model download patched (Task 134); added
  folders offered when searching (Task 132); text size reaches every word
  (Task 136); release packages for the AUR, published with the owner's
  approval (Task 133). No AUR package: its model download broke on the
  provider's side before it was packaged. No migration.
- 0.30.0 — the model downloads again (Task 142, Appendix B Amendment 1),
  with an honest message when a download is refused; the sidebar names its
  places (snora 0.57, Task 143); "Follow system" follows the system
  (Task 138); one application ID on every Linux package (Task 137 §1);
  AppStream metadata; dependency advisories cleared (Tasks 139, 141). The
  SQLite update is held back for a keyword-search slowdown (Task 144; Task
  145 fixes the query). No migration.
- 0.31.0 — keyword search no longer slows down as the library grows
  (Task 145), which lets SQLite 3.54.1 in (CVE-2026-119375); easier to
  read and to use: ×2.0 text, 7:1 for orbok's own text, 44 px controls,
  semibold headings, a minimum window size (RFC-066, Task 140); Search
  always answers (Task 147); UI checks run headless across every
  combination (Task 148). The cache format moves forward, one way
  (localcache 0.26). No catalog migration.
- 0.32.0 — every control reachable and usable by keyboard alone, the page
  scrolling to what is focused (RFC-066, Tasks 151 and 158); toasts and
  notices marked by kind; every label at 7:1 (snora 0.69); the minimum
  window widened to 550 px so no tab name is squeezed at ×2.0; the AUR
  recipes removed (RFC-065 Amendment 2). Dependency licences and sources
  checked by `cargo-deny` (RFC-067). No migration.
- 0.33.0 — choices answer the arrow keys again; disabled controls drawn
  legibly; "Follow system" follows a system's high-contrast setting; dialogs
  and side bars scroll instead of hiding controls that do not fit (snora
  0.69 → 0.77, HANDOFF-066 follow-up); `zbus` 5.19.1 (RUSTSEC-2026-0724); the
  Flatpak built and linted on CI (RFC-065 Amendment 3); the first release
  published by one tag (RFC-068). No migration.

## Open Work (verified against the code, 2026-12-30)

Each item names the code that shows it and the instrument that fixes it.
Found by the documentation audit of 2026-12-30 unless noted.

### Defects

| # | Defect | Instrument |
|---|---|---|
| 1 | **Remove folder leaves the folder's extracted text** in `orbok-cache.sqlite3` (`bootstrap::remove_source` touches only the catalog), while its confirmation says orbok removes what it prepared. Fixed on `main` (`ee05bb7`, Review 356), ships in the next release. | HANDOFF-059 follow-up §1 |
| 2 | **A deleted file's prepared data is kept forever** (chunks, both keyword indexes, vectors, extracted text) until Reset. The retention rule RFC-059 routed to RFC-037 was never written; it is now RFC-037 Amendment 2. Erasure built (`ee05bb7`); the unreadable-subfolder protection RFC-037 §19a rules 5–7 require is fixed on `main` (`1ea0219`); **open:** more than 32,764 files gone in one scan make every scan fail (HANDOFF-059 follow-up, update 2027-01-01; Review 358). | HANDOFF-059 follow-up §2 |
| 3 | **"Remember recent searches" Off can still record a search** when the setting could not be saved: each search re-reads the file instead of following the switch. Fixed on `main` (`f46ca02`, Review 356), ships in the next release. | HANDOFF-039 follow-up |
| 4 | **e5 is used without its `query: ` / `passage: ` prefixes** on both the search and the indexing path. Found by the 2026-09-01 audit and recorded only here until now. | HANDOFF-012 follow-up |
| 5 | **Every model is registered as `multilingual-e5-small`/`v1`**, so a different model chosen from the person's own files shares the old vectors' identity; RFC-012 criterion 5 (stale on model change) has no production caller. | HANDOFF-012 follow-up |
| 6 | **Two Safe cleanup buttons clear tables nothing writes**, and the default Storage view calls the documents' extracted text "Temporary previews". | HANDOFF-011 follow-up (RFC-011 Amendment 3) |
| 7 | ~~Checks that claim more than they do: an empty "security" test in CI, an untested consent branch, self-referential download-policy tests, a sensitive path in a warning, a dead delete path.~~ Closed in 0.33.0 (Review 349; the dead delete path is kept on purpose, RFC-059). | Task 163 |
| 8 | ~~Tab does nothing on the model-setup screens. The wizard is drawn outside snora's layout, so no Tab handling reached it; a keyboard user had only Enter and Escape there.~~ A regression **released in 0.33.0** (HANDOFF-066, `9996d75`, removed orbok's own Tab binding without wrapping the wizard); fixed on `main` by `3fd92b7` (Review 353), ships in the next release. | Task 165 |

### Open RFC work

| RFC | What is missing |
|---|---|
| 041 | No view offers a filter (`components::filter_chip` has never had a caller) and browse-around has no handler. The filters themselves reach the query. Dev-team Task 052. |
| 040 | Nothing creates a support file; `diagnostics.rs` is unwired. Dev-team Task 067. RFC-065 §5 item 4 waits on it. |
| 048 | The bench still builds the model per sample (contrary to Amendment 1), and the last real-model evidence (2026-08-11) fails the indexing gate: 4.8 files/s against ≥ 10. HANDOFF-048's update of 2026-12-30. |
| 058, 061 | RFC-058 criterion 4's sample count; RFC-061 criteria 1, 2 and 5 have no test, and 6 is the bench (RFC-048). |
| 065 | §5 item 5 (Japanese fonts in the sandbox) not measured, item 7 partial; then the owner's Flathub submission. |
| 068 | Criteria 4–5 are observed at the first tag. |

## v1.0.0 Gate

1. **recall@5 ≥ 0.75** with the real embedding model on a user corpus. The
   last figure was measured without the e5 prefixes (Open Work #4); re-measure
   after HANDOFF-012's follow-up.
2. **p99 ≤ 200 ms and indexing ≥ 10 files/s** in release mode on a
   1,000-document corpus, with the model built once (RFC-048 Amendment 1).
   Last real-model evidence (2026-08-11, before Amendment 1 was implemented in
   the bench): p99 157.87 ms, **indexing 4.8 files/s — failing**. If it still
   fails after the bench is corrected, RFC-048 §6 applies: a follow-up
   decision, not a relaxed gate.
3. **Manual QA** signed off on Linux and Windows. macOS is covered by CI's
   `cross` job without a human pass (owner decision, 2026-08-15; see
   [`release_readiness.md`](docs/src/maintainers/release_readiness.md)).

The commands and evidence templates are in
[`docs/src/maintainers/v1_0_readiness.md`](docs/src/maintainers/v1_0_readiness.md).
v1.0.0 is not released without explicit project-owner confirmation.

## Tracked Technical Debt — named, not scheduled

- **Two RFC-050 Windows volume tests never run.**
  `real_distinct_supported_volumes_are_rejected` and
  `junction_into_real_unsupported_storage_is_rejected_before_following`
  (`model_durability/tests.rs`) need fixtures CI does not provide. The three
  separate-process helpers (`crash_injection_child`, `proxy_client_child`,
  `lifecycle_interleaving_child`) do run: non-ignored parent tests launch them
  in CI. These paths hold the workspace's only `unsafe` (Win32 FFI).
- **File-size rule (DEC-004) is broadly unmet**: 40 tracked `.rs` files under
  `crates/` exceed 500 lines at `724625a` (22 production, 18 test; largest
  `model_delivery.rs` 2,295 and `scheduler_host/tests.rs` 3,946). Split by
  stable responsibility as each subsystem stabilizes.
- **The catalog's WAL is not counted** in the Storage view
  (`runtime_storage.rs` measures `catalog_file()` only).
- **No integrity or repair path over the catalog.** `PRAGMA integrity_check`
  runs on the cache only; `check_catalog_integrity` (`recovery.rs`) has no
  production caller; `JobType::Rebuild` is never enqueued; a corrupt
  embedding is silently read as empty (`repo/embeddings.rs`,
  `blob_to_vec(...).unwrap_or_default()`), removing a document from search by
  meaning with no error. The Storage view's two "Prepare … again" actions
  (Task 099) are the only rebuild path.

Closed since the 2026-09-01 list: the FTS index's unbounded growth (RFC-059,
0.25.0); storage double counting and the ×256 estimate (Task 081, 0.26.0);
MSRV and toolchain pins (Tasks 036 and 039: `msrv` on 1.91; `fast`,
`security` and `cross` on 1.98.1; `release` on `@stable` on purpose, so a new
lint surfaces early).

## Considered and Declined

- **`#[non_exhaustive]` on public types before 1.0** (external audit E-01,
  declined 2026-09-01). The eleven library crates are published with every
  release, and every reverse dependency of each on crates.io is another orbok
  crate, so there is no outside consumer to protect. Revisit only if a
  library crate is promoted as independently reusable.
- **A gate that every i18n key is shown** — superseded rather than declined.
  Task 109 (0.27.0) added `crates/ui/src/tests/task109_every_key_is_shown.rs`:
  every `MessageKey` is used outside the catalog, or is on a shrink-only list
  with its reason. The list holds 34 keys at `724625a`, all RFC-041's narrowing
  and browse-around copy and RFC-040's support-file copy, written in both
  languages for features not yet shown.

## Future Process Hardening Candidates

- A reusable owner-run evidence checklist template, extracted from the
  RFC-048 timing checklist in `v1_0_readiness.md`, so owner-run benchmarks,
  manual QA and release evidence are recorded in project files. Open a
  dedicated RFC only if it changes release policy or adds gates.

## History

### The 2026-09-01 external architecture audit

An independent audit at `3e26f92` returned 76 findings (6 Critical, 23 High);
its load-bearing claims were verified by execution. Its conclusion was that
the blockers this roadmap then tracked were not the ones that mattered most.
Its blockers, and where each ended:

| # | Blocker | Closed by |
|---|---|---|
| 1 | Registered folders were never re-scanned Fixed on `main` (`ee05bb7`, Review 356), ships in the next release. | Task 035 (RFC-037), 0.25.0 |
| 2 | Reset did not erase the trigram index or the extraction cache. Erasure built (`ee05bb7`); the unreadable-subfolder protection RFC-037 §19a rules 5–7 require is fixed on `main`, ships in the next release. | RFC-059, 0.25.0 |
| 3 | Japanese results ranked worst-first; PDF/DOCX/HTML snippets read the wrong bytes Fixed on `main` (`f46ca02`, Review 356), ships in the next release. | Task 034 (ranking); RFC-060 (snippets), 0.26.0 |
| 3a | PDF extraction returned nothing (object ids passed as page numbers) | RFC-060 Amendment 1 §4a.1, 0.25.0 |
| 4 | The benchmark could not see the model being built on every search | Production: RFC-061 Slices 4–5 (one model per process, search off the GUI thread), 0.25.0. **The bench itself: still open** (RFC-048) |
| 5 | The DOCX decompression limit trusted a declared header | Task 034 (counts bytes actually read), 0.25.0 |
| 6 | Result trust, filters, folder scope and source status were inert | RFC-060 and RFC-038, 0.26.0; **the filter UI is still open** (RFC-041) |
| 7 | The README asserted capabilities that did not exist | Task 034; re-checked 2026-12-30 |
| — | A released migration had been edited in place | RFC-062, 0.25.0 |

**Why the tracked schedule had been wrong**, kept because the mechanism is
general: nine RFCs in `done/` carried `Status: Implemented` while making a
false claim about the product, because RFC-000's `Implemented` transition
required no evidence and named no verifier. The acceptance criteria had
decayed into capability phrasing ("X exists") because nothing ran them.
RFC-058 §5 fixed the phrasing and RFC-063 added the evidence step: an RFC now
enters `done/` with a closure record. The 2026-12-30 audit found the same
mechanism at a smaller scale: a requirement routed in a closure record's
follow-up list (RFC-059 → RFC-037) and one recorded only in this roadmap (the
e5 prefixes) were never assigned. **A follow-up is assigned when it is
written: an amendment, a handoff, or a task, never a sentence alone.**

### Settled design decisions

- **GUI**: iced 0.14 via snora (0.77 today) — no WebView, no local HTTP API
  (RFC-027).
- **i18n**: compile-time typed catalog, English and Japanese (RFC-031,
  RFC-052).
- **SQLite**: one `libsqlite3-sys` shared by localcache and rusqlite
  (RFC-053, which superseded RFC-002 §16's pin).
- **Keyword search**: SQLite FTS5, contentless, with
  `keyword_index_records.fts_rowid` mapping (RFC-007), and a second trigram
  index for CJK and partial words (RFC-014).
- **Chunking**: structure-aware (Markdown headings) with a paragraph fallback
  (RFC-006).
- **Pipeline**: extract → chunk and keyword-index → embed, each a scheduled
  job (RFC-036, RFC-056), each file's writes atomic (RFC-006 §12).

---

> The sections below are the milestone record of v0.1–v0.9, kept as written
> at the time. Several statuses in them were later found false (RFC-063); for
> any current state, read [`rfcs/README.md`](rfcs/README.md) and the sections
> above.

## Milestone Status

| M | Name | v0.1 | v0.2 |
|---|---|:---:|:---:|
| M0 | Project Skeleton and Architecture Boundaries | ✓ | |
| M1 | Local Data Lifecycle and SQLite Catalog | ✓ | |
| M2 | Source Registration and Safe File Access | ✓ | |
| M3 | File Scanner and Change Detection | ✓ | |
| M4 | Document Extraction Pipeline | ✓ | |
| M5 | Adaptive Chunking and Location Metadata | | ✓ |
| M6 | Keyword Search MVP | Proto | ✓ |
| M7 | Embedding and Vector Search MVP | | |
| M8 | Hybrid Search and RRF | | |
| M9 | Search UI MVP | Shell | Partial |
| M10 | Storage Dashboard and Cleanup | Partial | |
| M11 | Optional Reranking | | |
| M12 | Model Registry and Installation UX | Types | |
| M13 | Hardening, Benchmarks, and Packaging | | |

## Next (v0.3 targets)

### M7 — Embeddings and Vector Search

- `EmbeddingModel` trait + mock implementation (deterministic, test-safe).
- `EmbeddingWorker` in `orbok-workers`: reads chunk text from extraction
  cache, generates embeddings, stores them in the `embeddings` table.
- Exact cosine-similarity scan (no ANN in v0.3; dataset sizes are small).
- Vector storage as `sqlite_blob` in the catalog embeddings table.
- Model version tracking: changing the embedding model marks existing
  embeddings stale.
- **RFC-008** implementation target.

### M8 — Hybrid Search and RRF

- `HybridSearchService` merging keyword and vector candidates.
- Reciprocal Rank Fusion (k=60, configurable) — RFC-009.
- Candidate deduplication by chunk or parent context.
- Result explanation badges: Keyword / Semantic / Fused.
- Search mode selector in `orbok-ui` (Auto / Exact / Conceptual).

### M9 (complete) — Search UI

- Result preview panel with "why this result" explanation.
- Stale/missing source badges on result cards.
- Filter drawer (source, file type, date range).
- Open file / open folder actions wired to `orbok-app`.
- **RFC-013** implementation target.

### Other v0.3 candidates

- Persist locale preference to catalog settings on change.
- Source health banner in the UI (stale/missing file counts).
- Scan-on-startup option (configurable via settings).
- Storage accounting populated after index runs.
- RFC-014 scoping: evaluate unicode61 trigram vs Tantivy for Japanese.

## Design decisions (settled)

- **GUI**: iced 0.14 via snora 0.8 — no WebView, no local HTTP API (RFC-027).
- **i18n**: compile-time typed catalog, En+Ja (RFC-031).
- **DB pin**: localcache 0.21 + rusqlite 0.39 — one libsqlite3-sys (RFC-002 §16, superseded by RFC-053).
- **FTS**: SQLite FTS5 contentless + `keyword_index_records.fts_rowid` mapping (RFC-007).
- **Chunking**: structure-aware (Markdown headings) + paragraph fallback (RFC-006).
- **Pipeline**: extract → chunk+index in two worker steps, atomic per-file transactions (RFC-006 §12).

## v0.4 status

| RFC | Title | v0.4 |
|---|---|:---:|
| RFC-010 | Optional Local Reranking | ✓ |
| RFC-011 | Storage Dashboard and Cleanup UX | ✓ |
| RFC-013 | Search View and Result Explanation UX | ✓ |
| RFC-014 | Japanese and Mixed-Language Search | ✓ |

## v0.5 targets

- **RFC-012**: Model Registry and Installation Workflow — full model registry UI, locate/install/validate model files, reindex-on-change flow.
- **RFC-015**: Security Hardening — CSRF protection for local API (when applicable), path-traversal audit, HTML render sanitization hardening.
- **RFC-016**: Benchmarks and Retrieval Evaluation — search quality test corpus, indexing throughput, memory profiling.
- **RFC-017**: Packaging and Distribution — cross-platform release binaries, Debian/RPM packages, macOS .app bundle, Windows installer.
- **M9 complete**: Two-pane preview panel with full explanation (RFC-013 follow-through), file-open OS integration in orbok-app.
- **M10 complete**: Storage dashboard cleanup actions wired end-to-end (CleanupService combining catalog + cache).

## v0.5 status

| RFC | Title | v0.5 |
|---|---|:---:|
| RFC-012 | Model Registry and Installation Workflow | ✓ |
| RFC-015 | Security Hardening | ✓ |
| RFC-016 | Benchmark and Retrieval Evaluation | ✓ |
| RFC-017 | Packaging and Distribution | ✓ |
| RFC-018 | Crash Recovery and Diagnostics | ✓ |

## v0.6 targets (historical)

- **RFC-019**: Test Matrix and Release Readiness — cross-platform CI definition, integration test scenarios, release gate criteria.
- **RFC-020**: Documentation and User Guidance — complete mdbook docs, API reference, tutorial content for new/intermediate/maintainer paths.
- **RFC-019/020 complete**: these are the final RFCs in Part 4 (operational).
- **M10 complete**: Storage cleanup actions fully wired — CleanupService combining catalog + cache, one-click cleanup triggering both.
- **M12 complete**: Real embedding model loading via candle/ONNX backend (replaces MockEmbeddingModel in production paths).
- **Remaining Part 5 RFCs** (021–030): at this point in the historical plan,
  these were deferred future work. Current RFC state is tracked in
  [`rfcs/README.md`](rfcs/README.md).

## v0.6 status — All Part 1–4 RFCs complete ✓

| RFC | Title | Status |
|---|---|:---:|
| RFC-019 | Test Matrix and Release Readiness | ✓ v0.6 |
| RFC-020 | Documentation and User Guidance | ✓ v0.6 |
| M10 | Storage Cleanup (CleanupService end-to-end) | ✓ v0.6 |
| M12 | Backend Config (EmbeddingModelConfig, RerankerConfig) | ✓ v0.6 |

## v0.7+ — Part 5 Deferred Future Work (historical)

At this point in the historical plan, these RFCs were tracked as deferred
future work. Current RFC state is tracked in [`rfcs/README.md`](rfcs/README.md).

| RFC | Title | Priority |
|---|---|---|
| RFC-021 | Default Embedding Model Selection | High |
| RFC-022 | PDF Extraction Backend | High |
| RFC-023 | Vector ANN Indexing | Medium |
| RFC-024 | Vector Quantization | Medium |
| RFC-025 | OCR Pipeline | Low |
| RFC-026 | Encrypted Local Indexes | Low |
| RFC-028 | Plugin Extractor Architecture | Low |
| RFC-029 | Model Download Integrity and Trust | Medium |
| RFC-030 | Portable Mode | Low |

## v1.0.0 readiness (historical criteria)

At this point in the historical plan, orbok was expected to reach v1.0.0 when:
1. RFC-021 (real embedding model) and RFC-022 (PDF backend) are implemented.
2. Benchmarks meet RFC-019 targets: recall@5 ≥ 0.75, p99 ≤ 200 ms.
3. All three platforms (Linux/Windows/macOS) pass the manual QA checklist.
4. Release level RL-4 is achieved.

## v0.7 status

| Item | Status |
|---|:---:|
| RFC-021 Default Embedding Model (multilingual-e5-small) | ✓ |
| RFC-022 PDF Extraction (lopdf) | ✓ |
| RFC-029 Model Integrity + Trust | ✓ |
| orbok-embed crate (feature-flagged backends) | ✓ |

## v0.8 targets (historical path to v1.0.0)

**Remaining draft RFCs at this point in the historical plan:**
- RFC-023: Vector ANN Indexing (HNSW for > 100k chunks)
- RFC-024: Vector Quantization (INT8 / binary)
- RFC-025: OCR Pipeline (image PDFs, screenshots)
- RFC-026: Encrypted Local Indexes
- RFC-028: Plugin Extractor Architecture
- RFC-030: Portable Mode (single-dir deployment)

**v1.0.0 gate (3 conditions — awaiting confirmation):**
1. recall@5 ≥ 0.75 on labeled query set with real model
2. p99 search latency ≤ 200 ms on 1,000-doc corpus
   (green for keyword-only release-mode benchmark; real-model run pending)
3. Manual QA checklist signed off on Linux + Windows + macOS

> v1.0.0 will not be released without explicit project owner confirmation.

## v0.8 status — All RFCs resolved ✓

| RFC | Title | Status |
|---|---|:---:|
| RFC-023 | ANN Indexing | Decision: exact scan ✓ |
| RFC-024 | Vector Quantization | INT8 implemented ✓ |
| RFC-025 | OCR Pipeline | Detection only ✓ |
| RFC-026 | Encrypted Indexes | Archived (post-v1.0) |
| RFC-028 | Plugin Architecture | Interface defined ✓ |
| RFC-030 | Portable Mode | --portable flag ✓ |

## v1.0.0 — Awaiting confirmation

Three conditions must be verified before v1.0.0 is released:

1. **recall@5 ≥ 0.75** with a real embedding model on a user corpus
   (currently 87.5% with keyword-only on the 1,000-document synthetic release
   corpus ✓)
2. **p99 ≤ 200 ms** in release mode on a 1,000-document corpus
   (currently 149.79 ms in release mode on the 1,000-document keyword-only
   synthetic release corpus ✓)
3. **Manual QA checklist** signed off on Linux, Windows, and macOS

**v1.0.0 requires explicit project owner confirmation.**

### Post-v1.0.0 backlog

- RFC-026 revisited: encrypted local indexes (key management design)
- RFC-023 revisited: HNSW ANN (when user corpora show > 200 ms)
- XLSX, PPTX extraction (new RFC)
- Plugin dynamic loading (RFC-028 full activation)
- Mobile/browser companion (new RFC)

## v0.9.0 RC status

| Item | Status |
|---|:---:|
| DOCX extractor (ZIP+XML) | ✓ |
| HTML extractor (tag stripper) | ✓ |
| End-to-end pipeline integration test | ✓ |
| Pre-release gate tests | ✓ |
| Zero compiler warnings | ✓ |
| 169 tests / 0 failures | ✓ |

## v1.0.0 checklist (awaiting owner confirmation)

- [ ] Real embedding model installed and validated
- [ ] Benchmark with real model: recall@5 ≥ 0.75
- [x] Release build p99 ≤ 200 ms on 1,000-document keyword-only corpus
- [ ] Benchmark with real model artifact on release hardware
- [ ] Manual QA signed off: Linux
- [ ] Manual QA signed off: macOS
- [ ] Manual QA signed off: Windows
- [ ] CHANGELOG finalized
- [ ] **Explicit owner confirmation received**
