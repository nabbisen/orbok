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
