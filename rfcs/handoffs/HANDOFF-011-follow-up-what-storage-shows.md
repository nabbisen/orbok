# HANDOFF-011 follow-up: what the Storage page shows is what orbok holds

**RFC:** [RFC-011](../done/011-storage-dashboard-and-cleanup-ux.md) Amendment 3
(§10b, 2026-12-30). Closed in 0.27.0 ([closure record](../closures/011-storage-dashboard-and-cleanup-ux.md)).
**Written:** 2026-12-30, by the architect, from the documentation audit of
that date (`.git-exclude/reviewed/347-documentation-audit-2026-12-30.md`).
**Lands in:** the release after 0.33.0. No version number is created by this work.

## Why

Read §10b first. In short, three catalog tables (`snippet_cache`,
`search_result_cache`, `search_queries`) are never written by any released
version. Two Safe cleanup buttons clear them and report success. The default
view's **Temporary previews** line is really the extracted text of the
person's documents.

Confirmed at `724625a`:

- no `INSERT` into any of the three tables outside tests;
- `CleanupAction::ClearSnippetCache` / `ClearExpiredSearchCache`
  (`crates/data/db/src/repo/cleanup.rs:93, 242-261`, `crates/app/src/bootstrap/cleanup.rs:10, 18`);
- the default view's sum (`crates/ui/src/views.rs:1384-1400`).

## What to build

1. Remove **Clear temporary previews** and **Clear old search results**: the
   buttons, the two Advanced-view rows (`StorageCategory::SnippetCache`,
   `StorageCategory::SearchCache`), their done-notices, the two
   `CleanupAction` variants and the `bootstrap::cleanup` functions behind
   them. Remove their `MessageKey`s from both locales (the exhaustive i18n
   test and Task 109's every-key-is-shown test will tell you if one is left).
2. The default view's third line: label `StorageCategoryTemporaryExtraction`
   ("Extracted text" / "抽出したテキスト"), summing `TemporaryExtraction`
   only. Remove `StorageGroupCaches` if nothing else uses it.
3. A new migration drops `snippet_cache`, `search_result_cache` and
   `search_queries` (and any index on them). Follow RFC-062: a new numbered
   file, the migration integrity gate green, `EDITED-RELEASED-ALLOWLIST.txt`
   untouched. Remove them from `RESET_DELETE_ORDER` (`cleanup.rs:54`), from
   `runtime_storage.rs`'s measurement, and from `orbok-core`'s
   `StorageCategory` and `DataClass` if they only exist for these.
4. Docs in the same change: `docs/src/users/storage.md`, `faq.md` ("How do I
   free up disk space?"), and the Microsoft Store listings
   (`packaging/windows/store-listing/*/listing.md`) if they name either
   button.

## Tests

1. The existing Storage view tests, updated: the default view shows
   **Extracted text** with the `TemporaryExtraction` bytes, and no other
   cache line. Run the Task 148 layout matrix as usual.
2. An upgrade test: a catalog at the previous schema with rows in the three
   tables migrates, and the tables are gone (RFC-062's upgrade pattern; the
   `release-checks.yml` upgrade pass also covers a real previous release).
3. Reset still erases everything (RFC-059 criterion 1's test unchanged and
   green).

## Definition of done

- [ ] Built; CI green; the release-checks upgrade pass green.
- [ ] Docs updated as in (4).
- [ ] CHANGELOG `[Unreleased]`, under Changed: "The Storage page no longer
      offers two buttons that had nothing to clear, and names the extracted
      text of your documents as such." Mention the catalog migration and that
      it is one way.
- [ ] RFC-011's "open until" note replaced by the evidence.
- [ ] Review request in `.git-exclude/review-request/`.
