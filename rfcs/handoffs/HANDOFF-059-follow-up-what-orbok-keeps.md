# HANDOFF-059 follow-up: what orbok keeps after a folder or a file is gone

**RFCs:** [RFC-059](../done/059-erasure-completeness-and-cache-lifetime.md)
(closed in 0.25.0, [closure record](../closures/059-erasure-completeness-and-cache-lifetime.md))
and [RFC-037 Amendment 2](../done/037-source-lifecycle-refresh-policy-and-change-detection-ux.md#19a-amendment-2-2026-12-30--a-file-that-is-gone)
(§19a, criterion 11).
**Written:** 2026-12-30, by the architect, from the documentation audit of
that date (the review record is `.git-exclude/reviewed/347-documentation-audit-2026-12-30.md`).
**Lands in:** the release after 0.33.0. No version number is created by this work.

## Why

Two places where orbok keeps a person's text after saying, or implying, that
it is gone. Both were found by reading the code, then confirmed by the
architect at `724625a`. Neither is a regression; both are in 0.32.0.

1. **Remove folder leaves the folder's extracted text in the cache.**
   `source_removal::remove` → `bootstrap::remove_source`
   (`crates/app/src/bootstrap/sources.rs:311`) calls only
   `SourceRepository::delete_with_all_data`, which is the catalog. The
   folder's `ExtractSegments` entries (full document text, keyed by path) stay
   in `orbok-cache.sqlite3` until Clear extracted text, Reset, the 90-day
   freshness limit, or the idle trim above 20,000 entries. The confirmation
   says "orbok removes what it prepared to search this folder"
   (`crates/ui/src/i18n/en.rs:321`). "This folder only" already does this
   right: `narrow_source` (same file, line ~552) evicts the cache first, then
   erases the catalog rows. RFC-059 criterion 8 covered only the two keyword
   indexes for Remove folder, so no criterion and no test caught it.
2. **A deleted file's prepared data stays forever.** RFC-037 §19a (new): when
   a scan of a reachable folder confirms a file is gone, orbok erases what it
   prepared from it in the same pass. Today the scan only marks its chunks
   `stale` (`crates/data/fs/src/scanner.rs:178-184`,
   `ChunkRepository::deactivate_for_missing_files`).

## What to build

### §1 Remove folder empties the cache too

- Give `source_removal::remove` the profile's cache (`ProfileCache`, as
  `narrow_source` has), read every path the folder holds, evict those paths'
  extraction entries, then delete the folder. Same order and the same reasoning
  as `narrow_source`'s doc comment (**cache first, catalog second**), including
  the "late" re-check for a file a running scan added in between.
- A cache that cannot be opened fails the removal before the catalog
  changes, so "Try again" starts over (Task 073's notice already offers it).

### §2 A file that is gone leaves nothing derived behind (RFC-037 §19a)

- In the scan (`scanner.rs`, the block that calls `mark_missing_unseen` and
  `deactivate_for_missing_files`), replace the deactivation with an erasure of
  everything derived from each newly missing file: its chunks, both keyword
  indexes' rows (address them through `keyword_index_records` **before** the
  chunks go; RFC-059 §2a.1 explains why the cascade cannot reach them), its
  vectors, and its extraction. Keep the `files` row as `missing`. Reuse
  `SourceRepository::erase_files_at`'s statements where they fit; do not
  write a second copy of RFC-059's delete order.
- Put the erased paths in `summary.erased_paths`, so the existing eviction in
  `scheduler_host.rs:743` removes their cache entries. **Check every scan
  entry point** (startup check, Prepare again, the background refresh, and
  any `bootstrap::scan_and_index_source` caller) and make the eviction happen
  in one place every scan passes through, not in each caller.
- A file that comes back is prepared again from scratch. Remove
  `ChunkRepository::reactivate_last_stale_generation` and its caller in
  `Scanner::process_file`'s `restored_status` path if nothing else uses them,
  with their tests; if something else does, say what in the review request.
- A folder that cannot be reached marks nothing missing today; keep it so, and
  prove it (§4).

### §3 Words

- No new user-facing text is needed. Check that `docs/src/users/storage.md`
  and `docs/src/users/sources.md` say what is now true, and update them in the
  same change.

## §4 Tests (each observed failing before its fix)

1. **Remove folder, cache.** Prepare a folder holding a PDF (so its text is in
   the cache), remove the folder, then assert the cache holds no
   `ExtractSegments` entry for any of its paths. Run it against the real
   `source_removal::remove` path, not the repository alone.
2. **RFC-037 criterion 11.** A reachable folder with a file holding a
   distinctive term: delete the file on disk, scan, and assert no chunk, no
   `chunk_fts` row, no `chunk_fts_trigram` row (query both tables for the term
   directly), no vector and no cache entry for it, and the search finds
   nothing. Put the file back, scan, and the search finds it again.
3. **Unreachable folder.** The same folder with its root made unreachable
   (renamed away, as the existing missing-folder tests do): scan, and nothing
   is erased.
4. **The invariant test.** Add "a file deleted on disk, then scanned" as an
   operation in RFC-059 criterion 4's invariant test
   (`erasure_invariant_holds_after_all_five_operations`), so it becomes six.
5. Mutations to report in the review request: drop the eviction from §1
   (test 1 fails); restore `deactivate_for_missing_files` in place of the
   erasure (test 2 fails); erase on an unreachable folder (test 3 fails).

## Definition of done

- [ ] §1 and §2 built; §4's tests green in CI on all three platforms
      (`cross` runs `orbok --bin`).
- [ ] The mutations in §4.5 observed failing, restored byte-identical.
- [ ] RFC-037 criterion 11's **Open** note replaced by the evidence, and the
      RFC-059 closure record's "Follow-up work" first bullet points here.
- [ ] CHANGELOG `[Unreleased]`: "Removing a folder now also removes the text
      orbok extracted from its files" and "A file you delete is removed from
      orbok's search data the next time its folder is checked."
- [ ] Review request in `.git-exclude/review-request/`.

## Update 2026-12-31: only a complete listing confirms a file gone (Review 356)

**What is wrong with the landed §2.** The irreversible erasure is triggered
by "not seen in this scan", and a file can go unseen without being gone. In
`crates/data/fs/src/scanner.rs`'s walk:

- `std::fs::read_dir(&dir)` failing on a **subfolder** (permission denied,
  any other error) leads to `continue`. Every file below it goes unseen, so
  `mark_missing_unseen` marks them missing and `erase_for_missing_files`
  erases them all.
- `let Ok(entry) = entry else { … continue }` and
  `let Ok(file_type) = entry.file_type() else { … continue }` do the same to
  single files that the listing just showed exist.
- `process_file` returning `Err` (for example a non-permission `metadata`
  error) leaves a listed file unseen in the same way.

Before `ee05bb7` these cases only deactivated, which could be undone. Now one
unreadable subfolder on a network share erases everything prepared from it.
The person then sees "File not found" for files that exist, and everything
is prepared again from scratch when the folder is readable again. RFC-037
§19a now spells out what "confirms" means (rules 5–7). Rule 7 (an empty
folder that can be listed is a complete answer) needs no change: it is
what the code already does.

**Do:**

1. **An incomplete listing protects its subtree.** Record every directory
   whose listing failed or broke off, including the top folder itself.
   Files under any of them are neither seen nor missing in this scan: they
   keep their status and everything prepared from them. Keep the scan's
   `permission_denied_files` and `failed_files` counts as they are.
   - Do this in `mark_missing_unseen`'s inputs, so the erasure that follows
     can never see such a file. For example, pass the protected directory
     prefixes and exclude paths under them. Compare whole path components:
     `/a/b` must not protect `/a/bc`. Do not use a bare SQL `LIKE`, which
     mis-handles `%` and `_` in folder names.
2. **A listed file is seen.** Once an entry appears in a listing, the file
   counts as seen for this generation, whatever happens next. If its type,
   its metadata or its processing fails, record the failure as the file's
   status (the existing `PermissionDenied` path shows how). It never
   becomes `missing`.
3. **Tests**, beside `a_missing_file_s_prepared_data_is_erased_and_restored_from_scratch`:
   - **Unreadable subfolder** (unix: `chmod 000` on a prepared subfolder,
     restored in a drop guard; skip if running as root). Scan: no file
     below it is missing, its chunks, both FTS tables' rows, its vectors and
     its cached text are all still there, and its term is still found. Make
     the folder readable again, scan, and nothing is prepared again (no new
     `Extract` job for those files).
   - **Unreadable top folder** (readable metadata, no listing): nothing
     anywhere in the source is marked missing or erased.
   - **A listed file that cannot be read** (unix: `chmod 000` on the file):
     it is not `missing`, and it shows the permission status.
   - **Component boundary:** an unreadable `/src/a/b` does not protect a
     deleted file in `/src/a/bc`, which is still erased.
   - **The emptied folder (rule 7):** delete every file in a prepared
     folder and scan. All of it is erased, and the folder is not reported
     as unreachable.
4. **Mutations** (restore each byte-identical):
   - drop the subtree protection → the unreadable-subfolder test fails;
   - compare by string prefix instead of path components → the boundary
     test fails;
   - let a listed file's `file_type` error leave it unseen → the
     listed-file test fails.
5. **Docs:** `docs/src/users/storage.md`, "When a folder or a file is
   gone": one sentence saying that a folder orbok cannot read keeps
   everything as it was until it can read it again. Criterion 11 in RFC-037
   and closure 037 entry 11 move to met, with the new tests named.

**Order:** before anything else. This blocks the next release: the landed
§2 must not ship without it.

## Update 2027-01-01: no limit on how many files can go at once (Review 358)

**What is wrong.** `FileRepository::mark_missing_unseen`
(`crates/data/db/src/repo/files.rs`, `1ea0219`) marks the newly missing
paths with one `UPDATE … WHERE canonical_path IN (?3, ?4, …)`, which binds
one parameter per path. The bundled SQLite allows 32,766 parameters per
statement (`SQLITE_MAX_VARIABLE_NUMBER`, libsqlite3-sys 0.39.1, with no
override in our build). If more than 32,764 files go missing in one scan
(someone deletes a large archive folder, or rule 7's emptied folder), the
statement fails with "too many SQL variables". The `?` makes the whole scan
fail, and it fails the same way on every scan after that. Those files are
never marked missing and their text is never erased. That is criterion 11
failing silently at scale.

**Do:**

1. Mark the paths in batches, inside the same transaction, with a batch
   size well below the limit (for example 500). Alternatively insert the
   paths into a temporary table and update with a join. Either way, no
   statement's parameter count may grow with the number of files.
2. **Test** at the DB level, where it is cheap: 40,000 cataloged files, none
   seen in the generation, no protected prefix. All 40,000 are returned and
   marked `missing`, in one call, and the transaction commits.
3. **Mutation:** put the single statement back. The test fails with
   SQLite's "too many SQL variables". Restore byte-identical.
4. Request 357 recorded that the walk's `entry.file_type()` error branch
   has no test, because the error cannot be forced portably. Move the
   decision to where it can be tested: extract the per-entry handling into
   a function that takes the `io::Result<FileType>`, and unit-test it with
   an `Err`. The listed file must be recorded with a status, never left
   unseen. **Mutation:** a bare `continue` in that branch makes the new
   test fail.

**Order:** first. This blocks the next release, like the update before it.
