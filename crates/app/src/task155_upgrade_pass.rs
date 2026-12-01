//! Task 155 §2: the upgrade pass, committed. Task 150 §4.2 did this by
//! hand, as scratch code removed before its own commit (worktree build,
//! temporary test, deleted once checked) -- this is the same check,
//! kept, so CI and a person run exactly the same thing instead of a
//! person re-deriving it from a review request's own prose each release.
//!
//! Driven by two environment variables, so a person reproduces CI's own
//! run rather than a different, hand-rolled one:
//!
//! - `ORBOK_UPGRADE_OLD_PROFILE_DIR`: a directory holding the previous
//!   release's own `orbok-catalog.sqlite3`, `orbok-cache.sqlite3` (both
//!   pre-migration -- written by that release's own code, never opened
//!   by this one) and a `settings.json` written the same way that
//!   release wrote one.
//! - `ORBOK_UPGRADE_OLD_RESULTS_FILE`: a JSON file holding that same
//!   release's own keyword-search results for [`FIXED_QUERY`], as a
//!   JSON array of `canonical_path` strings, in the order that release
//!   returned them.
//!
//! `docs/src/maintainers/testing.md`'s own "The upgrade pass" section
//! documents how to produce both from the previous release's tag. This
//! test never builds anything at an old tag itself -- it only opens
//! what it is given, the same split `the_real_model_download_installs_
//! and_searches` draws between "the pass that fetches something real"
//! and "the pass that proves orbok's own code is correct against it".
//!
//! Run:
//! ```sh
//! ORBOK_UPGRADE_OLD_PROFILE_DIR=/path/to/old-profile \
//! ORBOK_UPGRADE_OLD_RESULTS_FILE=/path/to/old-results.json \
//!   cargo test -p orbok --bin orbok task155_upgrade_pass:: -- --ignored --nocapture
//! ```

use super::bootstrap;
use orbok::runtime_context::{PlatformRuntimePaths, RuntimeContext, RuntimeSelection};
use std::path::{Path, PathBuf};

fn test_context(data_dir: &Path) -> RuntimeContext {
    RuntimeContext::resolve(
        RuntimeSelection::resolve(false, Some(data_dir.as_os_str().to_os_string())).unwrap(),
        data_dir,
        PlatformRuntimePaths {
            standard_data_dir: Some(data_dir),
            standard_settings_dir: Some(data_dir),
            home_dir: None,
        },
    )
    .unwrap()
}

/// The query both the fixture-producing step (`testing.md`) and this
/// test run, so their results are comparable at all. The benchmark
/// corpus's own second labeled query (`crates/bench/src/queries.rs`),
/// not a query invented for this test alone -- one fixed string with
/// one real owner, not two that could drift apart. Index 1
/// ("ERR-4042"), not 0: probed directly against `corpus::generate`'s
/// own synthetic templates (not `rfcs/`, the real tree `LABELED_QUERIES`
/// was originally measured against, per `rfc060_duplication_
/// measurement.rs`) -- index 0 ("refresh token expiry") returns zero
/// results there, which this comparison could pass trivially (an empty
/// list equals an empty list) without proving anything. "ERR-4042"
/// returns several, from two different templates, on the same corpus.
const FIXED_QUERY: &str = orbok_bench_lib::queries::LABELED_QUERIES[1].query;

fn env_path(var: &str) -> PathBuf {
    PathBuf::from(std::env::var(var).unwrap_or_else(|_| {
        panic!(
            "{var} must be set -- see this test's own module comment and \
             docs/src/maintainers/testing.md's \"The upgrade pass\""
        )
    }))
}

/// `PRAGMA user_version` on a SQLite file, read directly -- the same
/// header field Task 150 §4.2's own manual pass inspected, and the one
/// `localcache`'s migration writes when it runs. Opened read-write
/// (SQLite requires it to even read a pragma on some versions) but
/// executes nothing else, so this alone cannot be what changes the
/// value between a "before" and "after" call.
fn user_version(sqlite_path: &Path) -> i64 {
    let conn = rusqlite::Connection::open(sqlite_path)
        .unwrap_or_else(|error| panic!("{}: {error}", sqlite_path.display()));
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

fn row_count(catalog: &orbok_db::Catalog, table: &str) -> i64 {
    catalog
        .lock()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap_or_else(|error| panic!("counting {table}: {error}"))
}

#[test]
#[ignore = "needs ORBOK_UPGRADE_OLD_PROFILE_DIR and ORBOK_UPGRADE_OLD_RESULTS_FILE; see this file's own module comment"]
fn task155_upgrade_pass() {
    let old_profile_dir = env_path("ORBOK_UPGRADE_OLD_PROFILE_DIR");
    let old_results_file = env_path("ORBOK_UPGRADE_OLD_RESULTS_FILE");

    let old_catalog_path = old_profile_dir.join(orbok_db::CATALOG_FILE_NAME);
    let old_cache_path = old_profile_dir.join(orbok_db::CACHE_FILE_NAME);
    assert!(
        old_catalog_path.is_file(),
        "{}: not found in {} -- see this file's own module comment",
        orbok_db::CATALOG_FILE_NAME,
        old_profile_dir.display()
    );
    assert!(
        old_cache_path.is_file(),
        "{}: not found in {} -- see this file's own module comment",
        orbok_db::CACHE_FILE_NAME,
        old_profile_dir.display()
    );

    // A working copy: the candidate's own startup code migrates files in
    // place, and the given profile may be a fixture or a CI artifact a
    // later step also inspects -- this test must not mutate either.
    let work = tempfile::tempdir().unwrap();
    for name in [orbok_db::CATALOG_FILE_NAME, orbok_db::CACHE_FILE_NAME] {
        std::fs::copy(old_profile_dir.join(name), work.path().join(name)).unwrap();
    }
    if old_profile_dir.join("settings.json").is_file() {
        std::fs::copy(
            old_profile_dir.join("settings.json"),
            work.path().join("settings.json"),
        )
        .unwrap();
    }

    let cache_version_before = user_version(&work.path().join(orbok_db::CACHE_FILE_NAME));
    let (files_before, chunks_before, sources_before) = {
        let catalog = orbok_db::Catalog::open(work.path().join(orbok_db::CATALOG_FILE_NAME))
            .expect(
                "the previous release's own catalog must still open with this release's driver",
            );
        (
            row_count(&catalog, "files"),
            row_count(&catalog, "chunks"),
            row_count(&catalog, "sources"),
        )
    };

    // The candidate's own real startup path -- the exact function
    // `main.rs` calls before ever creating a window (Task 150 §4.2's
    // own "opened with the candidate's own real startup code").
    let context = test_context(work.path());
    let state = bootstrap::load_initial_state(&context).unwrap_or_else(|error| {
        panic!("the candidate's own startup must open the previous release's profile: {error:?}")
    });

    // Task 155 §1 step 3 / Review 331 §3.1: "the cache migrated *or*
    // opened" means exactly one thing -- the upgraded cache ends up at
    // the *candidate's own* schema version, not merely "higher than
    // before" (which passes even when a due migration silently didn't
    // run, if the previous release's own version already happened to be
    // close). A regression (the version going backward) is checked
    // first and separately, since that failure mode has a different,
    // more alarming cause than "didn't reach the candidate's version".
    let cache_version_after = user_version(&work.path().join(orbok_db::CACHE_FILE_NAME));
    assert!(
        cache_version_after >= cache_version_before,
        "the cache's own PRAGMA user_version went backward (before {cache_version_before}, \
         after {cache_version_after}) -- opening the previous release's cache must migrate it \
         forward or leave it, never regress it"
    );
    // The candidate's own schema version, from a cache it creates fresh
    // (no prior file -- the same first-run path `runtime_isolation_
    // tests.rs` already exercises) in its own scratch directory, never
    // hard-coded: `localcache`'s own `CURRENT_VERSION` is a private
    // constant, not exposed to orbok.
    let fresh = tempfile::tempdir().unwrap();
    bootstrap::load_initial_state(&test_context(fresh.path()))
        .unwrap_or_else(|error| panic!("the candidate's own fresh-profile startup: {error:?}"));
    let candidate_cache_version = user_version(&fresh.path().join(orbok_db::CACHE_FILE_NAME));
    assert_eq!(
        cache_version_after, candidate_cache_version,
        "the upgraded cache's own PRAGMA user_version ({cache_version_after}) does not match \
         the candidate's own fresh-profile schema version ({candidate_cache_version}) -- \
         \"migrated or opened\" means the upgrade must end up at the candidate's own version"
    );
    eprintln!(
        "cache user_version: {cache_version_before} -> {cache_version_after} (candidate's own: {candidate_cache_version})"
    );

    let catalog = orbok_db::Catalog::open(work.path().join(orbok_db::CATALOG_FILE_NAME)).unwrap();
    let (files_after, chunks_after, sources_after) = (
        row_count(&catalog, "files"),
        row_count(&catalog, "chunks"),
        row_count(&catalog, "sources"),
    );
    assert_eq!(
        (files_before, chunks_before, sources_before),
        (files_after, chunks_after, sources_after),
        "the catalog's own files/chunks/sources row counts changed across the \
         upgrade -- a schema migration must not add, drop or duplicate rows"
    );
    eprintln!(
        "catalog rows (files, chunks, sources): ({files_before}, {chunks_before}, {sources_before}) unchanged"
    );

    // The same keyword query, against the migrated catalog, through the
    // candidate's own real search service -- not a copy of it.
    let results = orbok_search::HybridSearchService::keyword_only(&catalog)
        .search(FIXED_QUERY, orbok_search::SearchMode::Auto, 20)
        .unwrap_or_else(|error| panic!("keyword search on the migrated catalog: {error}"));
    let new_paths: Vec<String> = results.into_iter().map(|r| r.canonical_path).collect();
    let old_paths: Vec<String> = {
        let raw = std::fs::read_to_string(&old_results_file)
            .unwrap_or_else(|error| panic!("{}: {error}", old_results_file.display()));
        serde_json::from_str(&raw).unwrap_or_else(|error| {
            panic!(
                "{}: not a JSON array of strings: {error}",
                old_results_file.display()
            )
        })
    };
    assert_eq!(
        new_paths, old_paths,
        "{FIXED_QUERY:?} returns different files (or a different order) on the \
         candidate than the previous release's own recorded results"
    );
    eprintln!(
        "keyword search {FIXED_QUERY:?}: {} identical results",
        new_paths.len()
    );

    // The settings file: a previous release's own saved `text_scale`
    // value loads through the candidate's real settings path
    // (`settings::OrbokSettings` -> `startup::load_initial_state`'s own
    // `TextScale::parse(&settings.text_scale).unwrap_or_default()`),
    // not `TextScale::parse` called on its own -- that part already has
    // its own unit coverage (`crates/ui/src/tests/state.rs`); what this
    // proves is that a real file, read through the real loader, reaches
    // it. Expects `"larger"`, the value Task 150 §4.2 itself checked
    // (now `TextScale::Larger`, x1.5 -- the same saved *name* keeps
    // meaning something, even though what it means has grown since the
    // release that wrote the file).
    assert_eq!(
        state.text_scale,
        orbok_ui::theme::TextScale::Larger,
        "a previous-release settings.json with text_scale \"larger\" did not load as Larger \
         through the candidate's own real startup path"
    );
    eprintln!(
        "settings: text_scale \"larger\" loaded as {:?}",
        state.text_scale
    );
}
