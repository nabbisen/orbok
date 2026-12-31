# RFC-037: Source Lifecycle, Refresh Policy, and Change Detection UX

**Project:** orbok  
**Former project name:** orbit  
**RFC:** 037  
**Title:** Source Lifecycle, Refresh Policy, and Change Detection UX  
**Status:** Implemented (0.25.0)
**Target milestone:** Source management / refresh stability  
**Date:** 2026-06-18  
**Amended:** 2026-09-03 (Amendment 1, §19), 2026-12-30 (Amendment 2, §19a: a file that is gone — criterion 11 closed by the HANDOFF-059 follow-up: `ChunkRepository::erase_for_missing_files`, called from `Scanner::scan` right after `FileRepository::mark_missing_unseen`)  

**Closed 2026-09-03.** Wired by dev-team Task 035, verified in Review 200; closure record at
[`../closures/037-source-lifecycle-refresh-policy-and-change-detection-ux.md`](../closures/037-source-lifecycle-refresh-policy-and-change-detection-ux.md)
— the first RFC to enter `done/` under RFC-063's evidence requirement.

**Was returned to `accepted/` 2026-09-02 (RFC-063 §7).** Accepted 2026-06-18; carried `Implemented (v0.18.0)` while §10.1 *Startup Check* and §10.2 *Manual Refresh* — both marked **Required** — do not exist, and `orbok_fs::source_lifecycle` has zero production callers. §21 criteria 3 and 4 are unmet. **The design is settled and authorized; the wiring is dev-team Task 035.** Do not re-derive the design.
**Related RFCs:** RFC-003 Source Registration and File Access Boundary, RFC-004 File Scanner and Change Detection, RFC-041 Search, Narrow Results, and Browse Around, RFC-036 Resource-Aware Indexing Scheduler and Backpressure  

---

## 1. Summary

This RFC defines how orbok manages registered folders over time.

The accepted direction is:

```text
Use startup scan and manual refresh as the required stable baseline.
Treat live file watching as optional future work.
Represent missing, changed, removed, and preparing states clearly.
Avoid surprising background churn.
```

orbok must be honest about what it has prepared, what needs update, and what can no longer be found.

---

## 2. Motivation

Users expect local search to reflect their files, but local files are unstable: folders are renamed, external drives are disconnected, files are edited or deleted, and generated directories can change thousands of files at once.

If orbok refreshes too aggressively, it may feel noisy and heavy. If it refreshes too little, users may distrust results. This RFC defines a calm source lifecycle that favors stability and clarity.

---

## 3. Goals

- Define source states clearly.
- Define file states within a source.
- Support startup refresh.
- Support manual refresh.
- Defer live watching until the rest is stable.
- Handle missing folders gently.
- Avoid endless re-indexing from change storms.
- Keep source files safe; orbok never deletes user files.
- Provide simple user-facing copy.
- Integrate with scheduler and result trust states.

---

## 4. Non-Goals

This RFC does not define a full file watcher implementation, cloud folder sync, remote drive protocols, distributed indexing, real-time collaboration, extraction internals, or ranking behavior.

---

## 5. Product Decision

Use this baseline:

```text
Startup scan + manual refresh first.
Live watcher later.
```

Default behavior:

- when app starts, quickly check registered folders;
- mark obvious changes;
- refresh changed files in background;
- allow user to search prepared data immediately;
- allow manual refresh from Folders view;
- do not constantly watch every change in the v1 baseline.

---

## 6. User-Facing Terms

| Internal concept | User-facing label |
|---|---|
| source | Folder |
| recursive scan | Prepare folder |
| stale | Needs update |
| missing source | Folder not found |
| removed source | Removed folder |
| file watcher | Automatic refresh |
| reindex | Prepare again |
| scan | Check folder |

Avoid `source`, `watcher`, `inode`, `mtime`, `hash`, `index`, and `reindex` in default UI.

---

## 7. Source States

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceState {
    Active,
    Preparing,
    NeedsUpdate,
    Paused,
    FolderNotFound,
    PermissionProblem,
    Removed,
}
```

### 7.1. Active

User copy:

```text
Ready
```

Meaning: folder exists, orbok can read it, and no known urgent refresh is pending.

### 7.2. Preparing

User copy:

```text
Preparing
```

Meaning: orbok is scanning or preparing files.

### 7.3. NeedsUpdate

User copy:

```text
Needs update
```

Meaning: folder exists and some files changed or need refresh.

### 7.4. Paused

User copy:

```text
Paused
```

Meaning: user or resource policy paused preparation.

### 7.5. FolderNotFound

User copy:

```text
Folder not found
```

Likely causes: external drive disconnected, folder renamed, or network drive unavailable.

### 7.6. PermissionProblem

User copy:

```text
Cannot open
```

Meaning: folder exists but orbok cannot read it.

### 7.7. Removed

User copy:

```text
Removed
```

Meaning: user removed it from orbok. Source files are not deleted.

---

## 8. File States

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    Discovered,
    Preparing,
    Ready,
    NeedsUpdate,
    PartlyPrepared,
    CouldNotPrepare,
    FileNotFound,
    Ignored,
}
```

User-facing labels:

| FileState | Copy |
|---|---|
| Discovered | Waiting |
| Preparing | Preparing |
| Ready | Ready |
| NeedsUpdate | Needs update |
| PartlyPrepared | Partly prepared |
| CouldNotPrepare | Could not prepare |
| FileNotFound | File not found |
| Ignored | Skipped |

---

## 9. Source Lifecycle

```text
Added
  ↓
Preparing
  ↓
Active
  ├─ file changes detected → Needs update
  ├─ folder missing → Folder not found
  ├─ permission lost → Cannot open
  ├─ user pauses → Paused
  └─ user removes → Removed
```

---

## 10. Refresh Types

### 10.1. Startup Check

Required.

On app start:

```text
check registered folder exists
check permission lightly
detect obvious changed/missing files
queue safe refresh work
```

User copy if visible:

```text
Checking folders...
```

### 10.2. Manual Refresh

Required.

User action:

```text
[Check again]
```

or:

```text
[Prepare again]
```

For missing folders, prefer `Check again`. For active folders, prefer `Prepare again`.

### 10.3. Automatic Refresh

Deferred.

Automatic refresh means live filesystem watching. This should not be required for initial stabilization. If implemented later, it must be debounced, pausable, source-scoped, optional, resource-aware, and clear in settings.

---

## 11. Change Detection

### 11.1. Baseline Detection

For each file, store enough metadata:

```rust
pub struct FileFingerprint {
    pub size_bytes: u64,
    pub modified_at: Option<Timestamp>,
    pub content_hash: Option<String>,
}
```

Default policy:

```text
metadata check first
content hash only when needed
```

### 11.2. Change Outcomes

| Condition | File state |
|---|---|
| unchanged metadata | Ready |
| size/mtime changed | NeedsUpdate |
| file missing | FileNotFound |
| new file | Discovered |
| unsupported file | Ignored |
| read error | CouldNotPrepare |

### 11.3. Hash Policy

Do not hash every file on every startup by default. It is too expensive.

Use hash after extraction, when metadata is suspicious, when exact confirmation is required, or when data integrity requires it.

---

## 12. Missing Folders

When a folder is missing:

```text
Folder not found
```

Friendly detail:

```text
This can happen if a drive is disconnected or the folder was moved.
```

Actions:

```text
[Check again]
[Choose folder again]
[Remove from orbok]
```

Rules:

- do not immediately delete indexed data;
- mark results from this folder as file/folder not found where relevant;
- let the user recover by reconnecting drive and checking again.

---

## 13. External Drives and Network Folders

Treat unstable paths gently.

If a folder disappears:

```text
do not assume deletion
```

Keep it in the folder list as:

```text
Folder not found
```

Only remove it when user chooses:

```text
Remove from orbok
```

User copy:

```text
Your files were not deleted. orbok just cannot find this folder right now.
```

---

## 14. Change Storms

A change storm occurs when many changes arrive quickly, such as build output, dependency installation, sync client update, or git checkout.

Rules:

- batch changes;
- debounce automatic refresh;
- avoid many individual notices;
- use one summary.

User copy:

```text
Many files changed. orbok will prepare them gradually.
```

---

## 15. Ignore Policy

Default ignored examples may include:

```text
.git
target
node_modules
dist
build
.cache
```

This is sensitive because some users may want those folders. Keep ignored defaults conservative, show in Advanced view, and allow override later.

---

## 16. Symlink Policy

Default recommended policy:

```text
Do not follow symlinks outside selected folder.
```

If a symlink points outside, skip it, record an Advanced-view warning, and avoid scary default errors.

User copy if needed:

```text
Some linked folders were skipped because they point outside the folder you chose.
```

---

## 17. UI Wireframes

### 17.1. Folder List — Healthy

```text
Folders

[Choose a folder]

┌──────────────────────────────────────────────┐
│ Documents                                    │
│ Ready · 812 files                            │
│ [Prepare again] [Remove from orbok]          │
└──────────────────────────────────────────────┘
```

### 17.2. Folder Preparing

```text
┌──────────────────────────────────────────────┐
│ Documents                                    │
│ Preparing · 124 files ready                  │
│ ███████████░░░░░░ 62%                         │
│ [Pause preparing]                            │
└──────────────────────────────────────────────┘
```

### 17.3. Folder Missing

```text
┌──────────────────────────────────────────────┐
│ Reports                                      │
│ Folder not found                             │
│ This can happen if a drive is disconnected   │
│ or the folder was moved.                     │
│ [Check again] [Choose folder again]          │
│ [Remove from orbok]                          │
└──────────────────────────────────────────────┘
```

### 17.4. Needs Update

```text
┌──────────────────────────────────────────────┐
│ Documents                                    │
│ Needs update · 12 files changed              │
│ Search still works with prepared files.      │
│ [Prepare again]                              │
└──────────────────────────────────────────────┘
```

---

## 18. Events

```rust
pub enum SourceEvent {
    SourceAdded(SourceId),
    SourceCheckStarted(SourceId),
    SourceCheckFinished(SourceId),
    SourceMissing(SourceId),
    SourcePermissionProblem(SourceId),
    SourceRefreshRequested(SourceId),
    SourceRefreshPaused(SourceId),
    SourceRefreshResumed(SourceId),
    SourceRemoved(SourceId),
    FileDiscovered(FileId),
    FileChanged(FileId),
    FileMissing(FileId),
    FileIgnored(FileId),
}
```

---

## 19. Data Model (Amendment 1)

> **Amendment 1 (2026-09-03), after Task 035 landed.** This section specifies
> `SourceRecord.state` as a **persisted** field carrying the full 7-variant
> `SourceState`. The implementation persists 5 variants instead —
> `orbok_core::SourceStatus`, matching the `sources.status` catalog CHECK
> constraint — and derives `Preparing`/`NeedsUpdate` at render time from
> queued-job and stale-file counts the catalog already holds, rather than
> persisting them.
>
> This is a deliberate deviation, confirmed correct by review (Review 200,
> `.git-exclude/reviewed/200-task035-wire-rfc037-source-refresh-review.md`
> §2.2 — not git-tracked, see RFC-063 §5), not an oversight this section
> failed to anticipate: `Preparing` and
> `NeedsUpdate` are derived facts, computable from state the catalog already
> holds. Persisting them as their own column would be denormalization that
> can go stale — a worse failure mode than deriving them fresh on every
> render. `check_source_path` (`orbok_fs::source_lifecycle`) only ever
> returns `Active`/`FolderNotFound`/`PermissionProblem` in practice, so the
> 5-variant `SourceStatus` never needed to represent the other two anyway.
>
> The `SourceRecord` shape below is retained as originally specified — it
> remains the correct target for a future migration that widens
> `sources.status`, should one ever be needed — with this note recording
> that the shipped implementation does not match it in full. See the
> [closure record](../closures/037-source-lifecycle-refresh-policy-and-change-detection-ux.md)
> for how this was verified.

```rust
pub struct SourceRecord {
    pub id: SourceId,
    pub display_name: String,
    pub root_path: PathBuf,
    pub state: SourceState,
    pub last_checked_at: Option<Timestamp>,
    pub last_prepared_at: Option<Timestamp>,
    pub file_count_ready: u64,
    pub file_count_needs_update: u64,
    pub file_count_failed: u64,
}
```

```rust
pub struct FileRecord {
    pub id: FileId,
    pub source_id: SourceId,
    pub path: PathBuf,
    pub state: FileState,
    pub fingerprint: FileFingerprint,
    pub last_seen_at: Option<Timestamp>,
    pub last_prepared_at: Option<Timestamp>,
    pub last_problem_kind: Option<String>,
}
```

---

## 19a. Amendment 2 (2026-12-30) — a file that is gone

> **Written by the architect, 2026-12-30**, from the documentation audit of
> that date. RFC-059 Amendment 1 §2a.1 found the case and Amendment 2 §2b
> routed it here "as a retention rule"; the rule was never written, so the
> requirement existed only in RFC-059's closure record's follow-up list. It
> is written now.

**The case.** A folder is reachable, and a scan finds that one of its files
is gone (the person deleted or moved it). Today the file becomes `missing`,
its chunks become `stale` (`ChunkRepository::deactivate_for_missing_files`),
and everything orbok prepared from it stays on disk: the chunks, both
keyword indexes' rows, its vectors, and its extracted text in the cache.
Search hides it, but nothing ever removes it except Reset or Remove folder.
A person who deletes a sensitive file expects its text to be gone from orbok
too.

**The rule.**

1. When a scan of a **reachable** folder confirms that a file is gone,
   orbok erases what it prepared from that file in the same pass: the
   chunks, the rows of both keyword indexes (`chunk_fts`,
   `chunk_fts_trigram`), the vectors, and the file's extracted text in the
   cache. The file's own catalog row may stay, as `missing`, so the
   folder's counts stay honest; nothing derived from its content stays.
2. A folder that **cannot be reached** (§12, §13: a disconnected drive, a
   network folder that is down) marks no file missing and erases nothing.
   §12's "do not immediately delete indexed data" stands for folders.
3. A file that comes back is prepared again from scratch, like a new one.
   This gives up the reactivation of an unchanged file's stale chunks
   (`reactivate_last_stale_generation`). That saving is small (one file's
   preparation) and it is the only reason to keep a deleted file's content.
4. The erasure keeps RFC-059's invariants: no keyword-index row without a
   live chunk, and no cache entry for a path the catalog no longer
   prepares.

**What "confirms" means (clarification, 2026-12-31, Review 356).** Since
the erasure cannot be undone, the word "confirms" in rule 1 is exact:

5. A file is confirmed gone only when **the folder that held it was listed
   completely in this scan** and the file was not in the listing. A
   subfolder that cannot be listed (permission denied, an I/O error, a
   network folder dropping out mid-scan), or whose listing breaks off,
   confirms nothing about anything below it. Those files keep their status
   and everything prepared from them, exactly as an unreachable folder does
   (rule 2). The same holds for the top folder itself if it can be opened
   but not listed.
6. A file that **is** in a listing is there, even if reading its details
   then fails. It is shown with that error, never as missing, and nothing
   prepared from it is erased.
7. A folder that can be listed and is empty is a complete answer: what it
   held is gone. This includes a drive's mount point left behind as an
   empty folder after the drive is disconnected, which cannot be told apart
   from a folder the person emptied. Rule 2 covers a folder whose path
   disappears; this case is treated as emptied, because keeping a deleted
   file's text is the worse error. Only derived data is erased, and it is
   prepared again when the drive returns.

**Why erase at once, not after a period.** A waiting period keeps a deleted
file's text for that period and needs a timer, a setting and a test for
each; erasing at once needs none of them. A wrong "missing" (Task 116's
kind) costs one file's preparation again, never data the person cannot get
back: everything erased here is derived from the person's own files.

**Criterion 11 (added by this amendment).** With a reachable folder prepared
and one file holding a distinctive term, deleting that file from disk and
running the folder's scan leaves no chunk, no `chunk_fts` row, no
`chunk_fts_trigram` row, no vector and no extracted-text cache entry for it;
a search for the term returns nothing; and putting the file back and
scanning again finds it. With the folder's drive unreachable instead,
nothing is erased. With a subfolder that cannot be listed, nothing below it
is marked missing or erased; and a listed file whose details cannot be read
is not marked missing (rules 5 and 6).

Implementation: `rfcs/handoffs/HANDOFF-059-follow-up-what-orbok-keeps.md`.

---

## 20. Testing

### 20.1. Unit Tests

- source state transitions;
- file state transitions;
- metadata change detection;
- missing folder detection;
- manual refresh creates jobs;
- removed source cancels jobs.

### 20.2. Integration Tests

- add folder;
- edit file;
- delete file;
- rename folder;
- disconnect simulated source;
- permission failure where platform supports;
- re-add moved folder;
- refresh after app restart.

### 20.3. UX Tests

- missing folder copy is understandable;
- remove from orbok does not imply deleting files;
- needs-update state does not block existing search;
- progress remains calm for many changes.

---

## 21. Acceptance Criteria

This RFC is accepted when:

1. Source states are explicit.
2. File states are explicit.
3. Startup check exists.
4. Manual refresh exists.
5. Missing folders are recoverable.
6. Removed folders do not delete source files.
7. Change detection marks files as needing update.
8. Search can still use prepared data while refresh is pending.
9. Live watcher is not required for initial stability.
10. User-facing labels avoid technical terms.
11. *(Added by Amendment 2, §19a.)* A file a scan of a reachable folder
    confirms gone leaves nothing derived from its content behind. **Met**
    (rules 1–7, HANDOFF-059 follow-up, update 2026-12-31). Rules 1–4 are met
    by the HANDOFF-059 follow-up: `ChunkRepository::erase_for_missing_files`
    erases the chunks, both keyword indexes' rows and the vectors in the
    same pass `Scanner::scan` marks the file missing, and `summary.erased_paths`
    carries the paths to `scheduler_host.rs`'s existing cache eviction, so
    the extracted text goes too. Evidence: `crates/search/engine/src/tests/rfc059_erasure_invariant.rs`'s
    `erasure_invariant_holds_after_all_six_operations` (operation 6) and
    `crates/app/src/scheduler_host/tests.rs`'s
    `a_missing_file_s_prepared_data_is_erased_and_restored_from_scratch`
    (criterion 11's own scenario, end to end, with the term queried out of
    `chunk_fts`/`chunk_fts_trigram` directly) and
    `a_folder_that_cannot_be_reached_marks_nothing_missing` (the
    unreachable-folder half). Rules 5–7 are met by the same update:
    `Scanner::scan`'s own `protected` set, read by
    `FileRepository::mark_missing_unseen`'s `protected_prefixes` argument,
    leaves a file under a subfolder whose listing failed or broke off
    exactly as it was (rule 5); a listed file whose type, metadata or read
    fails is written with that failure as its own status, through
    `Scanner::upsert_status_only`, never as missing (rule 6); an emptied but
    still listable folder erases what it held normally, not protected as if
    its listing had failed (rule 7). Evidence:
    `crates/app/src/scheduler_host/tests.rs`'s
    `an_unreadable_subfolder_protects_everything_below_it` and
    `crates/app/src/wired_application_tests.rs`'s
    `an_unreadable_root_marks_nothing_missing_either` (rule 5, subfolder and
    root); `crates/data/fs/src/tests/scanner.rs`'s
    `a_listed_file_that_cannot_be_read_is_not_marked_missing` and
    `an_unreadable_folder_does_not_protect_a_sibling_whose_name_is_a_string_prefix_match`
    (rule 6, plus the component-boundary case Review 356 itself named); and
    `an_emptied_but_still_listable_folder_erases_everything_that_was_in_it`
    (rule 7). Rules 5–7 hold at any scale (HANDOFF-059 follow-up, update
    2027-01-01, Review 358): `mark_missing_unseen`'s `UPDATE` is batched, so
    its bound-parameter count stays fixed no matter how many files went
    missing in one scan, instead of growing past SQLite's 32,766-parameter
    limit and failing the same way on every later scan; and the walk's own
    `entry.file_type()` error decision moved into
    `Scanner::classify_entry_file_type`, a function a canned `Err` can
    unit-test, since the real syscall cannot be forced to fail portably.
    Evidence: `crates/data/db/src/tests/rfc037_mark_missing_unseen_batching.rs`'s
    `forty_thousand_files_missing_at_once_are_all_marked_in_one_call` and
    `crates/data/fs/src/tests/scanner.rs`'s
    `a_file_type_error_is_recorded_as_a_failure_never_left_unseen`.

---

## 22. Final Decision

Implement a stable source lifecycle based on:

```text
startup check
manual refresh
gentle missing-folder recovery
bounded refresh jobs
deferred live watching
```

This keeps orbok reliable without surprising the user.
