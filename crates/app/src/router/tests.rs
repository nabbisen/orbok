//! Task 084 §2: `route` is now a plain function, so these are the first
//! tests to call it directly -- each proves a claim an earlier task
//! (073, 075, 081) could not test, because `main.rs`'s closure could not
//! be driven.
//!
//! `iced::Task::units()` is the discriminator used throughout: `Task::none()`
//! carries `units() == 0`; `Task::done`/`Task::perform` carry `units() == 1`.
//! An arm whose correct behaviour dispatches real work (a deferred message,
//! a storage measurement) is pinned by asserting `units() == 1`; the exact
//! mutation §2 names -- deleting the early `return` so the arm falls
//! through to the closure's final `app.update(message); Task::none()` --
//! always drops that to `0`, since the generic path never issues async
//! work of its own for these messages.
//!
//! Four of the seven arms §2 test 1 names (clear-history, refresh,
//! settings, launch) have no such discriminator: their correct behaviour
//! *also* returns `Task::none()`, and every reducer arm behind them
//! (`SourceRefreshRequested`, `OpenResult`/`RevealResult`,
//! `ConfirmClearRecentSearches`, `PersistLocale`) is written to be a safe
//! no-op or an idempotent set specifically so a stray extra `app.update`
//! call is harmless -- this project's existing defence against exactly the
//! failure class this task closes (see each reducer arm's own comment in
//! `crates/ui/src/state.rs`). For those four, falling through is
//! genuinely unobservable through `AppState` or the returned `Task` as
//! they stand today: Task 073's review request (250 §2) reached the same
//! conclusion for `SourceRemoved` alone ("Not covered by any test... the
//! reducer arm now empty, that fall-through would change nothing").
//! Rather than write a test that cannot fail, each of those four gets a
//! positive test proving `route` dispatches its real backend effect
//! (persistence, a catalog write, a raised notice) -- and the gap is
//! named here and in the review request instead of hidden.

use super::*;
use crate::ResetOutcome;
use crate::bootstrap;
use orbok::runtime_context::{PlatformRuntimePaths, RuntimeSelection};
use orbok_ui::i18n::Locale;
use orbok_ui::state::{AppState, Message, ResultTrustDisplay, SearchResultDisplay, ViewId};

/// Task 139: a [`crate::portal_path::DocumentPortal`] for `run_folder_
/// picker`'s own tests, which pick paths that are never under a
/// document-portal mount -- `resolve_portal_path` must return before
/// asking the portal anything, so asking it at all is already the bug.
struct NeverAsked;
impl crate::portal_path::DocumentPortal for NeverAsked {
    async fn host_paths(
        &self,
        _doc_id: &str,
    ) -> Option<std::collections::HashMap<String, std::path::PathBuf>> {
        panic!("the document portal must never be asked about a path outside its own mount")
    }
}

fn test_deps(dir: &std::path::Path) -> AppDeps {
    // A home of the test's own, beside nothing real: on Windows the system temp
    // folder lies under the real home's `AppData`, which orbok asks about before
    // adding (Task 120), so the tests must not be judged against the real home.
    let home = dir.join("test-home");
    let runtime = RuntimeContext::resolve(
        RuntimeSelection::resolve(false, Some(dir.as_os_str().to_os_string())).unwrap(),
        dir,
        PlatformRuntimePaths {
            standard_data_dir: Some(dir),
            standard_settings_dir: Some(dir),
            home_dir: Some(&home),
        },
    )
    .unwrap();
    let catalog = Arc::new(bootstrap::open_catalog(&runtime).unwrap());
    let search_cache = Arc::new(bootstrap::cache_service(&runtime).ok());
    let (resource_signal_tx, _resource_signal_rx) =
        futures::channel::mpsc::channel::<scheduler_host::ResourceObservation>(16);
    AppDeps {
        runtime,
        catalog,
        search_model: Arc::new(search_model::SearchModel::new(None)),
        search_cache,
        resource_signal_tx,
        active_download_cancel: Arc::new(Mutex::new(None)),
    }
}

fn result_for(canonical_path: &str) -> SearchResultDisplay {
    SearchResultDisplay {
        display_path: canonical_path.to_string(),
        canonical_path: canonical_path.to_string(),
        title: None,
        heading_path: None,
        snippet: None,
        keyword_rank: 1,
        badges: vec![],
        trust: ResultTrustDisplay::default(),
    }
}

// ── §2 test 1: the routing returns (three arms with a real discriminator) ─

#[test]
fn removal_dispatches_the_deferred_message_not_a_fallthrough_update() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState {
        confirm_remove_source: Some("src-1".into()),
        ..AppState::default()
    });
    let task = route(&mut app, Message::ConfirmRemoveSource, &deps);
    assert_eq!(
        task.units(),
        1,
        "a pending removal must dispatch SourceRemoved as a real task, \
         not fall through to Task::none()"
    );
    assert!(
        app.state.confirm_remove_source.is_none(),
        "take_confirmed_removal always clears the pending id"
    );
}

#[test]
fn reset_dispatches_a_measurement_task_not_a_fallthrough_update() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let task = route(&mut app, Message::ConfirmResetCatalog, &deps);
    assert_eq!(
        task.units(),
        1,
        "a confirmed reset must dispatch a fresh storage measurement, \
         not fall through to Task::none()"
    );
}

#[test]
fn cleanup_dispatches_a_measurement_task_not_a_fallthrough_update() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    for cleanup in [
        Message::CleanSnippets,
        Message::CleanSearchCache,
        Message::CleanTemporaryExtraction,
        Message::RemoveReplacedStaleIndexes,
    ] {
        let mut app = OrbokApp::with_state(AppState::default());
        let task = route(&mut app, cleanup.clone(), &deps);
        assert_eq!(
            task.units(),
            1,
            "{cleanup:?} must dispatch a fresh storage measurement, \
             not fall through to Task::none()"
        );
    }
}

/// §2 test 3: `NoticeActionPressed` is handled before the generic path --
/// the same discriminator as the three tests above. The mutation this
/// pins is different from theirs (§2's own list): moving the *generic
/// fall-through* above this check, not deleting this arm's own `return`.
#[test]
fn notice_action_pressed_dispatches_the_stored_retry_not_a_fallthrough_update() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    app.state.update(&Message::ShowNoticeWithAction {
        notice: orbok_ui::notice::UserNotice::StorageUnavailable,
        action: Box::new(Message::CleanSnippets),
    });
    let task = route(&mut app, Message::NoticeActionPressed, &deps);
    assert_eq!(
        task.units(),
        1,
        "a pending notice action must be dispatched as a real task, \
         not fall through to Task::none()"
    );
    assert!(
        app.state.notice_action.is_none(),
        "take_notice_action always clears the stored retry"
    );
}

// ── §2 test 1: the remaining four arms (no Task/state discriminator) ──────
//
// Each proves `route` reaches the real backend effect. None can also prove
// "and app.update(message) was not additionally called" -- see this file's
// module doc comment for why that is not a gap in these tests.

#[test]
fn clear_history_actually_clears_the_catalog() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let settings = bootstrap::load_runtime_settings(&deps.runtime).unwrap_or_default();
    history::record_search(
        &deps.catalog,
        &settings.privacy_settings(),
        &settings.history_settings(),
        "a past query",
        &[],
        1,
        &settings.locale,
    );
    assert_eq!(
        history::load_history(&deps.catalog).len(),
        1,
        "baseline: the entry must exist before it is cleared"
    );
    let mut app = OrbokApp::with_state(AppState::default());
    let task = route(&mut app, Message::ConfirmClearRecentSearches, &deps);
    assert_eq!(task.units(), 0, "clearing history is synchronous");
    assert!(
        history::load_history(&deps.catalog).is_empty(),
        "the catalog's history must actually be cleared, not just the UI list"
    );
}

#[test]
fn refresh_actually_reloads_sources_from_the_catalog() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let source_dir = temp.path().join("source");
    std::fs::create_dir_all(&source_dir).unwrap();
    let (card, _) =
        bootstrap::add_source_expect_added(&deps.catalog, &source_dir.to_string_lossy()).unwrap();
    let mut app = OrbokApp::with_state(AppState::default());
    assert!(
        app.state.sources.is_empty(),
        "baseline: nothing loaded into UI state yet"
    );
    let task = route(
        &mut app,
        Message::SourceRefreshRequested(card.source_id.clone()),
        &deps,
    );
    assert_eq!(task.units(), 0, "the refresh runs synchronously");
    assert_eq!(
        app.state.sources.len(),
        1,
        "the refresh must load the real source list from the catalog, \
         not leave the UI's list empty"
    );
}

#[test]
fn settings_actually_persists_the_new_locale() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let task = route(&mut app, Message::PersistLocale(Locale::Ja), &deps);
    assert_eq!(task.units(), 0, "persisting a setting runs synchronously");
    assert_eq!(app.state.locale, Locale::Ja);
    let stored = orbok_db::repo::SettingsRepository::new(&deps.catalog)
        .get::<String>("ui.locale")
        .unwrap();
    assert_eq!(
        stored.as_deref(),
        Some(Locale::Ja.as_str()),
        "the new locale must actually be written to the catalog, not only held in memory"
    );
}

/// Task 131: the Settings page's own language buttons (`views.rs`'s
/// `language_row`) dispatch `Message::SetLocale`, not `PersistLocale` --
/// confirmed by `grep`, the only production call site is
/// `on_press: Message::SetLocale(*candidate)`. The test above only ever
/// routed `PersistLocale` directly, so it stayed green while the real
/// button press silently never reached `backend_actions::persist_locale`:
/// the choice showed at once (`AppState::update`'s shared match arm) and
/// reverted to "auto" on the next start. Found during the 0.28.0 manual
/// pass (RFC-051), reproduced on both 0.27.0 and this commit's parent.
#[test]
fn clicking_the_language_button_actually_persists_the_choice() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let task = route(&mut app, Message::SetLocale(Locale::Ja), &deps);
    assert_eq!(task.units(), 0, "persisting a setting runs synchronously");
    assert_eq!(app.state.locale, Locale::Ja);
    let stored = orbok_db::repo::SettingsRepository::new(&deps.catalog)
        .get::<String>("ui.locale")
        .unwrap();
    assert_eq!(
        stored.as_deref(),
        Some(Locale::Ja.as_str()),
        "the language button must actually write the new locale to the catalog, \
         not only show it until the next restart"
    );
}

#[test]
fn launch_raises_the_real_refusal_notice_for_a_path_outside_every_source() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let outside = temp.path().join("outside.md");
    std::fs::write(&outside, "not in any source").unwrap();
    let mut app = OrbokApp::with_state(AppState {
        search_results: vec![result_for(&outside.to_string_lossy())],
        ..AppState::default()
    });
    let task = route(&mut app, Message::OpenResult(0), &deps);
    assert_eq!(task.units(), 0, "a refused launch runs synchronously");
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FileCouldNotBeFound),
        "a path outside every registered source must raise the real \
         refusal notice, proving route reached result_launch"
    );
}

// ── §2 test 2: the Storage measurement is asked for ───────────────────────

/// Task 081's untestable wiring, closed: switching to Storage, finishing a
/// cleanup, and finishing a reset each dispatch a real measurement task.
#[test]
fn storage_measurement_is_requested_by_switching_cleaning_and_resetting() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());

    let mut switched = OrbokApp::with_state(AppState::default());
    let task = route(&mut switched, Message::Switch(ViewId::Storage), &deps);
    assert_eq!(
        task.units(),
        1,
        "switching to Storage must dispatch a measurement"
    );
    assert_eq!(switched.state.active_view, ViewId::Storage);

    let mut cleaned = OrbokApp::with_state(AppState::default());
    let task = route(&mut cleaned, Message::CleanSnippets, &deps);
    assert_eq!(
        task.units(),
        1,
        "finishing a cleanup must dispatch a measurement"
    );

    let mut reset = OrbokApp::with_state(AppState::default());
    let task = route(&mut reset, Message::ConfirmResetCatalog, &deps);
    assert_eq!(
        task.units(),
        1,
        "finishing a reset must dispatch a measurement"
    );
}

// ── Task 096: compaction never freezes the window ──────────────────────

/// Inflate the catalog with schema-valid file rows, fast -- one source,
/// `count` files, one transaction, padded columns. The same shape Task
/// 095's own `seed_bulk_files` uses (`orbok-workers`'s tests), duplicated
/// here rather than shared across crates for one small helper.
fn seed_bulk_files(catalog: &orbok_db::Catalog, count: usize) {
    let source_id = orbok_db::repo::SourceRepository::new(catalog)
        .insert(orbok_db::repo::NewSource {
            source_type: orbok_core::SourceType::File,
            persistence_mode: orbok_core::PersistenceMode::Persistent,
            display_name: Some("bulk".into()),
            original_path: "/bulk".into(),
            canonical_path: "/bulk".into(),
            index_mode: orbok_core::IndexMode::Balanced,
            include_patterns: vec![],
            exclude_patterns: vec![],
            hidden_file_policy: orbok_core::HiddenFilePolicy::Exclude,
            symlink_policy: orbok_core::SymlinkPolicy::Ignore,
            max_file_size_bytes: None,
        })
        .unwrap()
        .source_id;

    let padding = "x".repeat(600);
    let mut conn = catalog.lock();
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    for i in 0..count {
        tx.execute(
            "INSERT INTO files (file_id, source_id, original_path, canonical_path, \
             display_path, extension, file_size_bytes, modified_at, platform_file_key, \
             content_hash, hash_algorithm, file_status, last_seen_at, last_scanned_at, \
             created_at, updated_at) \
             VALUES (?1,?2,?3,?4,?5,'md',1024,'2026-01-01T00:00:00Z',NULL,?6,'sha256', \
             'indexed','2026-01-01T00:00:00Z','2026-01-01T00:00:00Z', \
             '2026-01-01T00:00:00Z','2026-01-01T00:00:00Z')",
            rusqlite::params![
                format!("file_{i}_{padding}"),
                source_id.as_str(),
                format!("/bulk/file_{i}_{padding}.md"),
                format!("/bulk/file_{i}_{padding}.md"),
                format!("file_{i}.md"),
                format!("{padding}{i}"),
            ],
        )
        .unwrap();
    }
    tx.commit().unwrap();
}

/// Force whichever connection next attempts a `wal_checkpoint(TRUNCATE)`
/// against `path` into the busy path -- the same mechanism
/// `orbok-db`'s own `vacuum_logs_a_warning_when_another_connection_blocks_the_checkpoint`
/// uses: a genuine second connection to the same on-disk file, holding an
/// open read transaction. Not a mock -- this is the real condition a
/// lingering scheduler-host query produces.
fn hold_a_read_transaction(path: &std::path::Path) -> rusqlite::Connection {
    let reader = rusqlite::Connection::open(path).unwrap();
    reader
        .execute_batch("BEGIN; SELECT * FROM schema_migrations LIMIT 1;")
        .unwrap();
    reader
}

/// Task 096/097 test 1: with a reader forcing the busy path, `route` itself
/// -- the update thread -- must still return promptly. Before Task 096,
/// compaction ran inline inside this same call; before Task 097, the
/// delete itself still did (727.9 ms on a 600 MB catalog, Review 274 §4 --
/// the dominant cost, not compaction's 56.8 ms). 500 ms is the bound: an
/// order of magnitude below the 5 s timeout a synchronous checkpoint would
/// hit, and two orders above what deleting a handful of seeded rows
/// genuinely costs, so it cannot pass by accident on a slow CI runner --
/// only by the whole reset genuinely not running inline.
#[test]
fn confirming_a_reset_returns_promptly_even_when_a_reader_would_block_compaction() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    seed_bulk_files(&deps.catalog, 50);

    let reader = hold_a_read_transaction(deps.catalog.path());

    let mut app = OrbokApp::with_state(AppState::default());
    let start = std::time::Instant::now();
    let task = route(&mut app, Message::ConfirmResetCatalog, &deps);
    let elapsed = start.elapsed();

    reader.execute_batch("COMMIT;").unwrap();

    assert!(
        elapsed < std::time::Duration::from_millis(500),
        "route() must return promptly regardless of checkpoint contention \
         -- the reset's own work must not run inline; took {elapsed:?}"
    );
    assert_eq!(
        task.units(),
        1,
        "the reset (then compaction, then measurement) must still be \
         dispatched as a real task, just not run synchronously here"
    );
}

/// Task 097 §3 test 2: the §0 second-half hazard, extended from Task 096's
/// own compaction-only proof to the whole reset -- moving work off the
/// update thread is not enough if it still takes the *shared* connection's
/// mutex, since a background thread holding that mutex for the busy
/// timeout blocks the update thread's next catalog access just the same.
/// Runs `reset_catalog_delete_compact_and_measure` (the exact function
/// `reset_task` wraps) on a background thread under forced contention, and
/// proves `deps.catalog` -- the shared one -- answers an ordinary read
/// promptly throughout.
///
/// **No corresponding mutation**, deliberately: unlike Task 096's
/// `compact_reset_files` (which took the shared catalog as a parameter it
/// promised never to touch -- Review 274 §3 flagged that as an invitation
/// for a future edit to "fix" the unused parameter and reintroduce the
/// freeze), `reset_catalog_delete_compact_and_measure` never receives the
/// shared catalog at all. There is no reference to misuse, so this
/// property is enforced by the function's own signature, not by a test
/// that could be deleted alongside a regression.
#[test]
fn the_shared_connection_stays_free_while_the_reset_runs_on_its_own() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    seed_bulk_files(&deps.catalog, 50);

    let reader = hold_a_read_transaction(deps.catalog.path());

    let runtime = deps.runtime.clone();
    let reset_thread =
        std::thread::spawn(move || crate::reset_catalog_delete_compact_and_measure(&runtime));

    // Give the reset thread time to actually reach the checkpoint and
    // start contending, so the read below measures real overlap rather
    // than a race at start-up.
    std::thread::sleep(std::time::Duration::from_millis(300));

    let start = std::time::Instant::now();
    let _: i64 = deps
        .catalog
        .lock()
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
        .unwrap();
    let elapsed = start.elapsed();

    reader.execute_batch("COMMIT;").unwrap();
    reset_thread.join().unwrap();

    assert!(
        elapsed < std::time::Duration::from_millis(500),
        "the shared connection's own read must not be blocked while the \
         reset contends on its own, separate connection; took {elapsed:?}"
    );
}

/// Task 096/097 test 4: the Storage measurement taken after a reset must
/// reflect the *compacted* file size, not whatever was on disk before
/// compaction ran -- still true now that the delete moved off-thread too,
/// since `reset_catalog_delete_compact_and_measure` runs all three steps
/// in that plain sequential order, on the one connection it opens.
#[test]
fn the_post_reset_measurement_sees_the_compacted_catalog_size() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    seed_bulk_files(&deps.catalog, 4000);

    let before = std::fs::metadata(deps.catalog.path()).unwrap().len();
    assert!(
        before > 512 * 1024,
        "baseline: must be meaningfully large before reset, or this test \
         proves nothing (was {before} bytes)"
    );

    // The exact function `reset_task` wraps -- proves the real wiring's
    // order, not a reimplementation of it.
    let outcome = crate::reset_catalog_delete_compact_and_measure(&deps.runtime);
    let ResetOutcome::Succeeded {
        rows,
        cache_file_bytes: _,
    } = outcome
    else {
        panic!("expected a successful reset, got {outcome:?}");
    };

    let after = std::fs::metadata(deps.catalog.path()).unwrap().len();
    assert!(
        after < before / 4,
        "baseline: compaction must have actually shrunk the file, or this \
         test proves nothing (before={before} after={after})"
    );

    let persistent = rows
        .iter()
        .find(|(cat, _)| *cat == orbok_core::StorageCategory::PersistentCatalog)
        .map(|(_, m)| *m)
        .unwrap();
    assert_eq!(
        persistent,
        orbok_core::StorageMeasurement::Measured {
            bytes: after,
            items: 0,
        },
        "the measurement must reflect the compacted file size ({after} bytes), \
         not the pre-compaction one ({before} bytes)"
    );
}

// ── Task 097 §3 test 3: the outcome is unchanged (migrated from
// `backend_actions/tests.rs`'s own Row 2, Review 253 §2.4 -- the write-lock
// scenario there is dropped: the fresh connection this task opens per
// attempt uses the standard 5 s busy timeout, not the 50 ms
// `Profile::new()` set on its own, single, long-lived connection there, so
// reusing that mechanism here would make an equivalent test ~5 s slower
// for coverage `orbok-db`'s own busy-checkpoint test already provides) ──

/// (a) The reload read fails too: the `sources` table is moved aside by a
/// second connection, so the reset fails on it and so does the reload. No
/// list to show.
#[test]
fn a_reset_whose_reload_also_fails_reports_no_sources_to_show() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let source_dir = temp.path().join("source");
    std::fs::create_dir_all(&source_dir).unwrap();
    bootstrap::add_source_expect_added(&deps.catalog, &source_dir.to_string_lossy()).unwrap();

    let mover = rusqlite::Connection::open(deps.catalog.path()).unwrap();
    mover
        .execute_batch("ALTER TABLE sources RENAME TO sources_moved_aside;")
        .unwrap();

    let outcome = crate::reset_catalog_delete_compact_and_measure(&deps.runtime);

    let read_failed = bootstrap::get_sources(&deps.catalog).is_err();
    mover
        .execute_batch("ALTER TABLE sources_moved_aside RENAME TO sources;")
        .unwrap();
    assert!(
        read_failed,
        "control: the reload's read fails while the table is aside"
    );

    match outcome {
        ResetOutcome::Failed { sources: None } => {}
        other => panic!("expected Failed {{ sources: None }}, got {other:?}"),
    }
}

/// (b) The catalog step commits and the cache purge fails: a directory
/// sits where the cache database file belongs, so the purge cannot open
/// it. The reset reports failure, and the reload shows the truth -- the
/// catalog no longer holds the folder, so the list is empty.
#[test]
fn a_reset_that_fails_after_the_catalog_step_reports_what_the_catalog_holds() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let source_dir = temp.path().join("source");
    std::fs::create_dir_all(&source_dir).unwrap();
    bootstrap::add_source_expect_added(&deps.catalog, &source_dir.to_string_lossy()).unwrap();
    let cache_db = temp.path().join(orbok_db::CACHE_FILE_NAME);
    std::fs::create_dir_all(&cache_db).unwrap();

    let outcome = crate::reset_catalog_delete_compact_and_measure(&deps.runtime);

    assert!(
        bootstrap::get_sources(&deps.catalog).unwrap().is_empty(),
        "control: the catalog step committed"
    );
    match outcome {
        ResetOutcome::Failed {
            sources: Some(cards),
        } => {
            assert!(
                cards.is_empty(),
                "the reload shows what the catalog holds: no folders"
            );
        }
        other => panic!("expected Failed {{ sources: Some([]) }}, got {other:?}"),
    }
}

/// (c) A reset that succeeds clears everything.
#[test]
fn a_reset_that_succeeds_reports_success_and_an_empty_catalog() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let source_dir = temp.path().join("source");
    std::fs::create_dir_all(&source_dir).unwrap();
    bootstrap::add_source_expect_added(&deps.catalog, &source_dir.to_string_lossy()).unwrap();

    let outcome = crate::reset_catalog_delete_compact_and_measure(&deps.runtime);

    assert!(matches!(outcome, ResetOutcome::Succeeded { .. }));
    assert!(bootstrap::get_sources(&deps.catalog).unwrap().is_empty());
}

/// Task 097 §3 mutation target ("success dispatched before the delete
/// completes"): a genuine failure (the table-moved-aside trick above) must
/// never be reported as `Succeeded`. Mutating
/// `reset_catalog_delete_compact_and_measure` to ignore
/// `bootstrap::reset_catalog`'s `Result` and always proceed as if it were
/// `Ok` makes this fail -- see the review request for the mutation run.
#[test]
fn a_failed_delete_is_never_reported_as_succeeded() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mover = rusqlite::Connection::open(deps.catalog.path()).unwrap();
    mover
        .execute_batch("ALTER TABLE sources RENAME TO sources_moved_aside;")
        .unwrap();

    let outcome = crate::reset_catalog_delete_compact_and_measure(&deps.runtime);

    mover
        .execute_batch("ALTER TABLE sources_moved_aside RENAME TO sources;")
        .unwrap();

    assert!(
        !matches!(outcome, ResetOutcome::Succeeded { .. }),
        "a delete that never committed must not be reported as succeeded; got {outcome:?}"
    );
}

// ── Task 097 §2 measurement: how long the window is in the in-flight
// state, on the same 100,000-file profile Task 095/096 measured -- not a
// gate, `#[ignore]`d. Run:
// `cargo test -p orbok --release --bin orbok router::tests::task097_measure_the_in_flight_window -- --ignored --nocapture`

#[test]
#[ignore = "measurement; run with --ignored --nocapture"]
fn task097_measure_the_in_flight_window() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    seed_bulk_files(&deps.catalog, 100_000);

    let start = std::time::Instant::now();
    let outcome = crate::reset_catalog_delete_compact_and_measure(&deps.runtime);
    let elapsed = start.elapsed();

    assert!(matches!(outcome, ResetOutcome::Succeeded { .. }));
    println!(
        "reset_catalog_delete_compact_and_measure (delete + compact + measure, off the \
         update thread) took {elapsed:?} on a 100,000-file profile"
    );
}

// ── Task 099 §5 test 5: rebuild actions run off the update thread ──────
// (RFC-011 §14 criteria 5/6, Task 097's shape) ─────────────────────────

/// `route()` itself must return promptly for `ConfirmDeleteKeywordIndex`
/// even under checkpoint/write contention -- the delete-then-backfill work
/// must not run inline on the update thread. Same bound and reasoning as
/// `confirming_a_reset_returns_promptly_even_when_a_reader_would_block_compaction`.
#[test]
fn confirming_a_keyword_rebuild_returns_promptly_even_when_a_reader_would_block() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    seed_bulk_files(&deps.catalog, 50);

    let reader = hold_a_read_transaction(deps.catalog.path());

    let mut app = OrbokApp::with_state(AppState::default());
    let start = std::time::Instant::now();
    let task = route(&mut app, Message::ConfirmDeleteKeywordIndex, &deps);
    let elapsed = start.elapsed();

    reader.execute_batch("COMMIT;").unwrap();

    assert!(
        elapsed < std::time::Duration::from_millis(500),
        "route() must return promptly regardless of checkpoint contention -- the keyword \
         rebuild's own work must not run inline; took {elapsed:?}"
    );
    assert_eq!(
        task.units(),
        1,
        "the delete-then-backfill (then measurement) must still be dispatched as a real task"
    );
}

/// Same proof, `ConfirmDeleteVectorIndex`.
#[test]
fn confirming_a_vector_rebuild_returns_promptly_even_when_a_reader_would_block() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    seed_bulk_files(&deps.catalog, 50);

    let reader = hold_a_read_transaction(deps.catalog.path());

    let mut app = OrbokApp::with_state(AppState::default());
    let start = std::time::Instant::now();
    let task = route(&mut app, Message::ConfirmDeleteVectorIndex, &deps);
    let elapsed = start.elapsed();

    reader.execute_batch("COMMIT;").unwrap();

    assert!(
        elapsed < std::time::Duration::from_millis(500),
        "route() must return promptly regardless of checkpoint contention -- the vector \
         rebuild's own work must not run inline; took {elapsed:?}"
    );
    assert_eq!(
        task.units(),
        1,
        "the delete-then-backfill (then measurement) must still be dispatched as a real task"
    );
}

/// §5 test 6 / Task 075: a failed rebuild (a moved-aside table forces the
/// delete itself to fail) raises `CleanupDidNotFinish` with `Try again`
/// re-opening the confirmation -- never silently swallowed, never
/// reported as if it had succeeded.
#[test]
fn a_failed_keyword_rebuild_raises_cleanup_did_not_finish_with_retry() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mover = rusqlite::Connection::open(deps.catalog.path()).unwrap();
    mover
        .execute_batch("ALTER TABLE keyword_index_records RENAME TO keyword_index_records_moved;")
        .unwrap();

    let outcome = crate::delete_keyword_index_and_measure(&deps.runtime);

    mover
        .execute_batch("ALTER TABLE keyword_index_records_moved RENAME TO keyword_index_records;")
        .unwrap();

    assert!(
        matches!(outcome, crate::RebuildOutcome::Failed),
        "a delete that could not run must be reported as Failed, got {outcome:?}"
    );
    let messages = crate::rebuild_outcome_to_messages(outcome, Message::AskDeleteKeywordIndex);
    assert!(
        messages.iter().any(|m| matches!(
            m,
            Message::ShowNoticeWithAction { notice, action }
                if *notice == orbok_ui::notice::UserNotice::CleanupDidNotFinish
                    && matches!(action.as_ref(), Message::AskDeleteKeywordIndex)
        )),
        "expected a CleanupDidNotFinish notice retrying AskDeleteKeywordIndex, got {messages:?}"
    );
}

// ── Task 105: choosing a folder always does something ───────────────────

fn source_rows(deps: &AppDeps) -> i64 {
    deps.catalog
        .lock()
        .query_row("SELECT COUNT(*) FROM sources", [], |r| r.get(0))
        .unwrap()
}

fn typed(app: &mut OrbokApp, deps: &AppDeps, text: &str) -> iced::Task<Message> {
    app.update(Message::SourcePathChanged(text.to_string()));
    route(app, Message::SubmitSourcePath, deps)
}

/// §2.1: Enter in the path field with a real directory's path adds it, clears
/// the field, and opens no picker.
#[test]
fn a_typed_path_is_added_and_no_picker_opens() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let folder = temp.path().join("notes");
    std::fs::create_dir(&folder).unwrap();
    let mut app = OrbokApp::with_state(AppState::default());

    let task = typed(&mut app, &deps, &folder.to_string_lossy());

    assert_eq!(task.units(), 0, "no picker task is returned");
    assert_eq!(app.state.sources.len(), 1, "the folder was added");
    assert_eq!(source_rows(&deps), 1);
    assert!(app.state.source_path_input.is_empty(), "the field clears");
}

/// §2.3: a bad path raises the failure notice, keeps the typed text, adds
/// nothing.
#[test]
fn a_bad_typed_path_is_kept_for_correction_and_adds_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let bad = temp
        .path()
        .join("no-such-folder")
        .to_string_lossy()
        .to_string();

    let task = typed(&mut app, &deps, &bad);

    assert_eq!(task.units(), 0);
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FolderCouldNotBeAdded)
    );
    assert_eq!(app.state.source_path_input, bad, "the text is unchanged");
    assert_eq!(source_rows(&deps), 0);
}

/// Task 105 §1.1: only a folder can be added. A typed file path is refused
/// with the same notice, and no row is created (single files were dropped,
/// RFC-003 Amendment 1).
#[test]
fn a_typed_file_path_is_refused_and_creates_no_row() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let file = temp.path().join("one.md");
    std::fs::write(&file, "# one\n").unwrap();
    let mut app = OrbokApp::with_state(AppState::default());

    let _ = typed(&mut app, &deps, &file.to_string_lossy());

    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FolderCouldNotBeAdded)
    );
    assert_eq!(source_rows(&deps), 0, "no row for a file");
    assert!(app.state.sources.is_empty());
}

/// §2.4: Enter with an empty (or blank) field does nothing.
#[test]
fn enter_in_an_empty_path_field_does_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());

    for text in ["", "   "] {
        let task = typed(&mut app, &deps, text);
        assert_eq!(task.units(), 0, "no task for {text:?}");
        assert!(app.state.notice.is_none(), "no notice for {text:?}");
    }
    assert_eq!(source_rows(&deps), 0);
}

/// §2.5: the Add folder button still opens the picker, and only it does.
#[test]
fn the_button_opens_the_picker_and_the_field_does_not() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());

    let task = route(&mut app, Message::RequestAddSource, &deps);
    assert_eq!(task.units(), 1, "the button opens the picker");
    assert!(app.state.add_source_picker_in_progress);
}

/// §2.6: "Choose a folder" opens the search picker and respects the
/// one-picker flag: a second press while it is open does nothing.
#[test]
fn choose_a_folder_opens_the_picker_once() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState {
        query: "meeting notes".into(),
        ..AppState::default()
    });

    let first = route(&mut app, Message::ChooseSearchFolder, &deps);
    assert_eq!(first.units(), 1, "the picker task");
    assert!(app.state.search_location.picker_in_progress);
    assert_eq!(
        app.state.search_location.pending_query.as_deref(),
        Some("meeting notes"),
        "the query is kept for after the pick"
    );

    let second = route(&mut app, Message::ChooseSearchFolder, &deps);
    assert_eq!(second.units(), 0, "a second press does nothing");
}

/// `race_with_deadline` itself (Task 132 review §2: now used only around
/// the Linux portal *probe*, never around the dialog itself -- see
/// `a_slow_user_still_gets_their_folder` below for that distinction). A
/// future that never resolves, raced against a short deadline, times out
/// instead of hanging the race forever. Linux-only, like the function.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_probe_future_that_never_resolves_times_out() {
    let result = race_with_deadline(
        std::future::pending::<()>(),
        std::time::Duration::from_millis(20),
    )
    .await;
    assert!(result.is_none(), "the deadline, not the future, decides");
}

/// The companion case: a future that resolves well inside the deadline is
/// not mistaken for a timeout.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_probe_future_that_resolves_in_time_is_not_timed_out() {
    let result = race_with_deadline(async { 42 }, std::time::Duration::from_millis(200)).await;
    assert_eq!(result, Some(42));
}

/// Task 132 review §2/§3.1: a probe that finds nothing to answer never
/// touches the dialog future at all -- if it did, this `panic!` would fire.
#[tokio::test]
async fn a_failed_probe_returns_unavailable_without_touching_the_dialog() {
    let outcome = run_folder_picker(
        std::future::ready(false),
        async { panic!("the dialog must never be awaited when the probe fails") },
        &NeverAsked,
    )
    .await;
    assert!(matches!(outcome, PickerOutcome::Unavailable));
}

/// The companion case: a working probe proceeds to the dialog, and its
/// pick comes through unchanged.
#[tokio::test]
async fn a_working_probe_proceeds_to_the_dialog() {
    let outcome = run_folder_picker(
        std::future::ready(true),
        async { Some(std::path::PathBuf::from("/chosen")) },
        &NeverAsked,
    )
    .await;
    assert!(matches!(
        outcome,
        PickerOutcome::Picked(p) if p == std::path::Path::new("/chosen")
    ));
}

/// Task 132 review §2/§3.1, the regression this whole follow-up exists to
/// prevent: nothing may race the dialog itself once the probe has passed.
/// A dialog future that takes 30 *real* seconds -- compressed to
/// effectively nothing by `start_paused`, which advances virtual time
/// through any pending timer once nothing else can make progress -- still
/// delivers its pick, with no "did not open" outcome in between. Red
/// against the version of this fix Review 310 rejected: that version raced
/// the *whole* `pick_folder()` future against a 10s deadline, so this
/// future would have resolved to `Unavailable` at 10s, long before the
/// pick at 30s ever had a chance to land.
#[tokio::test(start_paused = true)]
async fn a_slow_user_still_gets_their_folder() {
    let outcome = run_folder_picker(
        std::future::ready(true),
        async {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            Some(std::path::PathBuf::from("/chosen-after-a-while"))
        },
        &NeverAsked,
    )
    .await;
    assert!(matches!(
        outcome,
        PickerOutcome::Picked(p) if p == std::path::Path::new("/chosen-after-a-while")
    ));
}

/// Task 132 §2 test 3, end to end for the search picker: once the
/// "unavailable" message arrives, `picker_in_progress` is false again and
/// the "did not open" notice is raised; pressing "Choose a folder" again
/// opens a new request rather than being swallowed by a flag a failed
/// probe forgot to clear. Red before Task 132: `SearchFolderPickerUnavailable`
/// did not exist, so nothing cleared the flag a hung request left set.
#[test]
fn a_search_picker_timeout_clears_the_flag_and_a_retry_opens_a_new_request() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());

    // The picker is open, as a real press would leave it.
    let _ = route(&mut app, Message::ChooseSearchFolder, &deps);
    assert!(app.state.search_location.picker_in_progress);

    let timeout_task = route(&mut app, Message::SearchFolderPickerUnavailable, &deps);
    assert_eq!(timeout_task.units(), 0, "no task of its own");
    assert!(
        !app.state.search_location.picker_in_progress,
        "the deadline clears the flag a hung request left set"
    );
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FolderPickerDidNotOpen)
    );

    let retry = route(&mut app, Message::ChooseSearchFolder, &deps);
    assert_eq!(
        retry.units(),
        1,
        "pressing Choose a folder again opens a new request, not nothing"
    );
}

/// Task 132 review §3.4: the message `search_folder_failed()` stores as its
/// retry, when actually routed (as pressing the notice's button would route
/// it), opens a real picker request -- not just that the stored message's
/// *identity* is `ChooseSearchFolder` (already covered in
/// `notice_retry::tests`). `NoticeActionPressed` itself returns
/// `Task::done(retry)` regardless of what `retry` is, so `units() == 1`
/// there alone cannot tell a working retry from a dead one; this routes
/// the extracted message itself, the way iced would once that `Task`
/// resolves. Red before the review's §3.4 fix: the stored retry was
/// `ChooseFolderRequested`, which only sets `picker_in_progress` and never
/// calls `open_folder_picker` -- `route`'s generic fallthrough for it
/// returns `units() == 0`, and the flag it set would have blocked every
/// later "Choose a folder" press too.
#[test]
fn the_search_folder_failed_retry_actually_opens_a_request() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    app.state
        .update(&crate::notice_retry::search_folder_failed());
    let retry = app
        .state
        .take_notice_action()
        .expect("search_folder_failed always stores a retry");

    let task = route(&mut app, retry, &deps);

    assert_eq!(
        task.units(),
        1,
        "the retry must open a real picker task, not silently mark one pending"
    );
    assert!(app.state.search_location.picker_in_progress);
}

/// Review 326 §3.1 item 3: `SubmitSearch` with exactly one usable
/// folder and nothing chosen picks it itself -- visibly, in the chip --
/// and runs the search in the same press, rather than showing the
/// "choose a folder" line for a choice that was never really one. Red
/// before this follow-up: the one-usable-folder rule ran only from
/// `Message::SourceAdded`, so a folder removed or paused down to one
/// (the state this fixture models directly) left this case stuck
/// showing the line forever.
#[test]
fn submit_search_with_one_usable_folder_chooses_it_and_runs() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState {
        query: "renewal policy".into(),
        sources: vec![orbok_ui::state::SourceCard {
            display_name: "Docs".into(),
            display_path: "/docs".into(),
            indexed: 1,
            stale: 0,
            failed: 0,
            no_text_found: 0,
            unfinished_jobs: 0,
            covers_subfolders: true,
            status: orbok_core::SourceStatus::Active,
            source_id: "s_docs".into(),
        }],
        ..AppState::default()
    });

    let task = route(&mut app, Message::SubmitSearch, &deps);

    let source_id = orbok_core::SourceId::from_string("s_docs".to_string());
    assert_eq!(
        app.state
            .search_location
            .selected
            .as_ref()
            .map(|l| l.source_id()),
        Some(Some(&source_id)),
        "the only usable folder is chosen, visibly, in the chip"
    );
    assert!(
        app.state.search_location.pending_query.is_none(),
        "nothing is pending -- the search already ran"
    );
    assert_eq!(
        task.units(),
        1,
        "the search itself must run in the same press, not wait for a second one"
    );
}

/// Review 326 §3.1/§3.2: two folders, one removed, leaving one usable --
/// pressing Search afterward chooses the remaining one and runs, the
/// same as `submit_search_with_one_usable_folder_chooses_it_and_runs`
/// but reached by removal rather than starting with one.
#[test]
fn submit_search_after_a_folder_is_removed_chooses_the_remaining_one() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState {
        query: "renewal policy".into(),
        sources: vec![
            orbok_ui::state::SourceCard {
                display_name: "Docs".into(),
                display_path: "/docs".into(),
                indexed: 1,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                covers_subfolders: true,
                status: orbok_core::SourceStatus::Active,
                source_id: "s_docs".into(),
            },
            orbok_ui::state::SourceCard {
                display_name: "Notes".into(),
                display_path: "/notes".into(),
                indexed: 1,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                covers_subfolders: true,
                status: orbok_core::SourceStatus::Active,
                source_id: "s_notes".into(),
            },
        ],
        ..AppState::default()
    });
    app.state
        .update(&Message::SourceRemovalSucceeded("s_notes".to_string()));

    let task = route(&mut app, Message::SubmitSearch, &deps);

    let source_id = orbok_core::SourceId::from_string("s_docs".to_string());
    assert_eq!(
        app.state
            .search_location
            .selected
            .as_ref()
            .map(|l| l.source_id()),
        Some(Some(&source_id)),
        "the remaining usable folder is chosen after the other was removed"
    );
    assert_eq!(task.units(), 1, "the search itself must run");
}

/// Same as above, reached by pausing the other folder rather than
/// removing it -- a paused source is not usable either.
#[test]
fn submit_search_after_a_folder_is_paused_chooses_the_remaining_one() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState {
        query: "renewal policy".into(),
        sources: vec![
            orbok_ui::state::SourceCard {
                display_name: "Docs".into(),
                display_path: "/docs".into(),
                indexed: 1,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                covers_subfolders: true,
                status: orbok_core::SourceStatus::Active,
                source_id: "s_docs".into(),
            },
            orbok_ui::state::SourceCard {
                display_name: "Notes".into(),
                display_path: "/notes".into(),
                indexed: 1,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                covers_subfolders: true,
                status: orbok_core::SourceStatus::Paused,
                source_id: "s_notes".into(),
            },
        ],
        ..AppState::default()
    });

    let task = route(&mut app, Message::SubmitSearch, &deps);

    let source_id = orbok_core::SourceId::from_string("s_docs".to_string());
    assert_eq!(
        app.state
            .search_location
            .selected
            .as_ref()
            .map(|l| l.source_id()),
        Some(Some(&source_id)),
        "the one active folder is chosen; the paused one does not count"
    );
    assert_eq!(task.units(), 1, "the search itself must run");
}

/// Task 132 §1.1: choosing an already-added folder promotes it to the
/// search location and resumes the search that was pending -- the same
/// outcome `folder_picked` gives a brand new path, without the picker in
/// between. Red before Task 132: `ExistingSearchFolderChosen` did not exist.
#[test]
fn choosing_an_existing_folder_resumes_the_pending_search() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    // Review 326 §3.1: two usable folders, not one -- with exactly one,
    // `SubmitSearch` now chooses it itself and runs (its own test,
    // `submit_search_with_one_usable_folder_chooses_it_and_runs`), so
    // this scenario (an ambiguous choice, a pending query, resumed by
    // an explicit pick) needs the genuinely ambiguous case to still
    // reach it.
    let mut app = OrbokApp::with_state(AppState {
        query: "renewal policy".into(),
        sources: vec![
            orbok_ui::state::SourceCard {
                display_name: "Docs".into(),
                display_path: "/docs".into(),
                indexed: 1,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                covers_subfolders: true,
                status: orbok_core::SourceStatus::Active,
                source_id: "s_docs".into(),
            },
            orbok_ui::state::SourceCard {
                display_name: "Notes".into(),
                display_path: "/notes".into(),
                indexed: 1,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                covers_subfolders: true,
                status: orbok_core::SourceStatus::Active,
                source_id: "s_notes".into(),
            },
        ],
        ..AppState::default()
    });
    // As a submitted search with no location leaves it (Task 132 §1.1): the
    // choices are already on the page, so only the query is remembered.
    let _ = route(&mut app, Message::SubmitSearch, &deps);
    assert!(app.state.search_location.pending_query.is_some());

    let source_id = orbok_core::SourceId::from_string("s_docs".to_string());
    let task = route(
        &mut app,
        Message::ExistingSearchFolderChosen(source_id.clone()),
        &deps,
    );

    assert_eq!(
        app.state
            .search_location
            .selected
            .as_ref()
            .map(|l| l.source_id()),
        Some(Some(&source_id)),
        "the chosen folder is now the search location"
    );
    assert_eq!(
        task.units(),
        1,
        "the pending search resumes through RetrySearch -> SubmitSearch"
    );
}

/// A folder removed from another view between the offer rendering and the
/// click lands here has nothing to promote -- a no-op, not a panic.
#[test]
fn choosing_a_folder_that_was_removed_meanwhile_does_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());

    let task = route(
        &mut app,
        Message::ExistingSearchFolderChosen(orbok_core::SourceId::from_string(
            "s_gone".to_string(),
        )),
        &deps,
    );

    assert_eq!(task.units(), 0);
    assert!(app.state.search_location.selected.is_none());
}

/// The same deadline message, for each of the other two pickers (Task 122):
/// one function, so all three callers get the same timeout behaviour.
#[test]
fn the_add_source_and_wizard_pickers_also_clear_their_flag_on_timeout() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());

    let _ = route(&mut app, Message::RequestAddSource, &deps);
    assert!(app.state.add_source_picker_in_progress);
    let _ = route(&mut app, Message::AddSourceFolderPickerUnavailable, &deps);
    assert!(!app.state.add_source_picker_in_progress);
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FolderPickerDidNotOpen)
    );

    let mut app = OrbokApp::with_state(AppState::default());
    let _ = route(&mut app, Message::WizardChooseFolder, &deps);
    assert!(app.state.wizard_picker_in_progress);
    let _ = route(&mut app, Message::WizardFolderPickerUnavailable, &deps);
    assert!(!app.state.wizard_picker_in_progress);
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FolderPickerDidNotOpen)
    );
}

/// §2.7: the picker's arm and the typed path's arm both call the one
/// routine, so a notice, the already-added check and the scan cannot differ.
#[test]
fn both_add_arms_call_the_one_routine() {
    let source = include_str!("../router.rs");
    let arm = |start: &str, end: &str| {
        let from = source.find(start).unwrap();
        let to = from + source[from..].find(end).unwrap();
        &source[from..to]
    };
    for (name, body) in [
        (
            "AddSourceFolderPicked",
            arm(
                "Message::AddSourceFolderPicked(folder) =>",
                "Message::SubmitSourcePath =>",
            ),
        ),
        (
            "SubmitSourcePath",
            arm(
                "Message::SubmitSourcePath =>",
                "Message::AddSourceFolderPickerCancelled =>",
            ),
        ),
    ] {
        assert!(
            body.contains("add_folder_from_path("),
            "the {name} arm must call add_folder_from_path"
        );
    }
}

// ── Task 122: choosing a model folder works like choosing any folder ────

/// A folder with both files the wizard needs (a presence check reads only their
/// metadata).
fn model_folder(root: &std::path::Path, complete: bool) -> std::path::PathBuf {
    let folder = root.join(if complete { "complete" } else { "incomplete" });
    std::fs::create_dir_all(folder.join("onnx")).unwrap();
    std::fs::write(folder.join("onnx").join("model.onnx"), b"model").unwrap();
    if complete {
        std::fs::write(folder.join("tokenizer.json"), b"{}").unwrap();
    }
    folder
}

fn wizard_app() -> OrbokApp {
    OrbokApp::with_state(AppState {
        wizard: Some(orbok_ui::state::WizardState::NotConfigured),
        ..AppState::default()
    })
}

/// §2.1: the button opens the picker once; a second press while it is open does
/// nothing.
#[test]
fn the_wizards_choose_a_folder_opens_the_picker_once() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = wizard_app();

    let first = route(&mut app, Message::WizardChooseFolder, &deps);
    assert_eq!(first.units(), 1, "the picker task");
    assert!(app.state.wizard_picker_in_progress);
    let second = route(&mut app, Message::WizardChooseFolder, &deps);
    assert_eq!(second.units(), 0, "a second press does nothing");
}

/// §2.2: a picked folder is checked at once, with no further press: complete ->
/// "Use this model" is offered (the Ready page); missing a file -> the checklist
/// says which.
#[test]
fn a_picked_folder_is_checked_at_once() {
    use orbok_ui::state::WizardState;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());

    let mut app = wizard_app();
    let complete = model_folder(temp.path(), true);
    let _ = route(&mut app, Message::WizardChooseFolder, &deps);
    let _ = route(
        &mut app,
        Message::WizardFolderPicked(complete.clone()),
        &deps,
    );
    assert_eq!(
        app.state.wizard_path_input,
        complete.to_string_lossy(),
        "the picker's answer fills the field"
    );
    assert!(!app.state.wizard_picker_in_progress);
    assert!(
        matches!(app.state.wizard, Some(WizardState::Ready { .. })),
        "a complete folder is ready to use: {:?}",
        app.state.wizard
    );

    let mut app = wizard_app();
    let incomplete = model_folder(temp.path(), false);
    let _ = route(&mut app, Message::WizardChooseFolder, &deps);
    let _ = route(&mut app, Message::WizardFolderPicked(incomplete), &deps);
    match &app.state.wizard {
        Some(WizardState::Checked {
            all_ok: false,
            checks,
            ..
        }) => {
            let found = |name: &str| {
                checks
                    .iter()
                    .find(|c| c.relative_path == name)
                    .map(|c| c.found)
            };
            assert_eq!(found("onnx/model.onnx"), Some(true));
            assert_eq!(
                found("tokenizer.json"),
                Some(false),
                "the checklist says which"
            );
        }
        other => panic!("expected the checklist, got {other:?}"),
    }
}

/// §2.3: Enter in the field checks what is typed; typing alone does not.
#[test]
fn enter_checks_the_typed_path_and_typing_alone_does_not() {
    use orbok_ui::state::WizardState;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let complete = model_folder(temp.path(), true);
    let mut app = wizard_app();

    let _ = route(
        &mut app,
        Message::WizardPathChanged(complete.to_string_lossy().to_string()),
        &deps,
    );
    assert!(
        matches!(app.state.wizard, Some(WizardState::NotConfigured)),
        "typing did not check"
    );
    let _ = route(&mut app, Message::WizardValidate, &deps);
    assert!(
        matches!(app.state.wizard, Some(WizardState::Ready { .. })),
        "Enter checked it"
    );
}

/// §2.4: a cancelled picker changes nothing.
#[test]
fn a_cancelled_model_folder_picker_changes_nothing() {
    use orbok_ui::state::WizardState;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = wizard_app();
    app.state.wizard_path_input = "typed".into();
    let _ = route(&mut app, Message::WizardChooseFolder, &deps);
    let _ = route(&mut app, Message::WizardFolderPickerCancelled, &deps);
    assert_eq!(app.state.wizard_path_input, "typed");
    assert!(matches!(app.state.wizard, Some(WizardState::NotConfigured)));
    assert!(!app.state.wizard_picker_in_progress);
}

/// §2.6: the three folder pickers (Folders, search, wizard) share one function,
/// and `rfd` is called from exactly one place.
#[test]
fn the_three_pickers_share_one_function() {
    let source = include_str!("../router.rs");
    // Only the non-test part: this file's own text is not in `router.rs`.
    assert_eq!(
        source.matches("rfd::AsyncFileDialog").count(),
        1,
        "one place opens the system folder picker"
    );
    let arm = |start: &str, end: &str| {
        let from = source.find(start).unwrap();
        let to = from + source[from..].find(end).unwrap();
        &source[from..to]
    };
    for (name, body) in [
        (
            "the search picker",
            arm("fn open_search_folder_picker(", "/// Task 108:"),
        ),
        (
            "RequestAddSource",
            arm(
                "Message::RequestAddSource =>",
                "Message::AddSourceFolderPicked(folder) =>",
            ),
        ),
        (
            "WizardChooseFolder",
            arm(
                "Message::WizardChooseFolder =>",
                "Message::WizardFolderPicked(",
            ),
        ),
    ] {
        assert!(
            body.contains("open_folder_picker("),
            "{name} must open the picker through open_folder_picker"
        );
    }
}

// ── Task 110: a private folder is asked about first ─────────────────────

/// A directory the sensitive-folder check flags (`.ssh` is on its list).
fn private_folder(root: &std::path::Path) -> std::path::PathBuf {
    let folder = root.join(".ssh");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("notes.md"), "# keys\n").unwrap();
    folder
}

fn job_rows(deps: &AppDeps) -> i64 {
    deps.catalog
        .lock()
        .query_row("SELECT COUNT(*) FROM index_jobs", [], |r| r.get(0))
        .unwrap()
}

/// §3.1: each of the three ways to add a folder asks first for a private
/// one, and **no row exists in `sources` or `index_jobs`** until the answer.
#[test]
fn every_way_of_adding_a_private_folder_asks_first_and_saves_nothing() {
    use orbok_ui::state::FolderAddOrigin;
    let temp = tempfile::tempdir().unwrap();
    let folder = private_folder(temp.path());
    let path = folder.to_string_lossy().to_string();

    // The Add folder picker's answer.
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = route(
        &mut app,
        Message::AddSourceFolderPicked(folder.clone()),
        &deps,
    );
    let pending = app.state.pending_folder_add.clone().expect("it asked");
    assert_eq!(pending.origin, FolderAddOrigin::FoldersPage);
    assert_eq!((source_rows(&deps), job_rows(&deps)), (0, 0), "picker");

    // The typed path.
    let deps = test_deps(&temp.path().join("typed"));
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = typed(&mut app, &deps, &path);
    let pending = app.state.pending_folder_add.clone().expect("it asked");
    assert_eq!(pending.origin, FolderAddOrigin::FoldersPage);
    assert_eq!((source_rows(&deps), job_rows(&deps)), (0, 0), "typed path");

    // The search-in-folder picker.
    let deps = test_deps(&temp.path().join("search"));
    let mut app = OrbokApp::with_state(AppState {
        query: "keys".into(),
        ..AppState::default()
    });
    let _ = route(&mut app, Message::ChooseSearchFolder, &deps);
    let _ = route(&mut app, Message::FolderPicked(folder.clone()), &deps);
    let pending = app.state.pending_folder_add.clone().expect("it asked");
    assert_eq!(pending.origin, FolderAddOrigin::SearchPage);
    assert_eq!((source_rows(&deps), job_rows(&deps)), (0, 0), "search");
}

/// §3.2: cancel is neutral -- nothing is saved or queued, no notice, and the
/// typed text (Folders page) and the pending query (search page) are kept.
#[test]
fn cancelling_the_private_folder_question_changes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let folder = private_folder(temp.path());
    let path = folder.to_string_lossy().to_string();

    // Typed path: the text stays in the field.
    let deps = test_deps(&temp.path().join("typed"));
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = typed(&mut app, &deps, &path);
    let _ = route(&mut app, Message::CancelAddSensitiveFolder, &deps);
    assert!(app.state.pending_folder_add.is_none());
    assert_eq!(app.state.source_path_input, path, "the typed text stays");
    assert!(app.state.notice.is_none(), "no notice");
    assert_eq!((source_rows(&deps), job_rows(&deps)), (0, 0));

    // Search-in-folder: the query stays, the picker flag is released.
    let deps = test_deps(&temp.path().join("search"));
    let mut app = OrbokApp::with_state(AppState {
        query: "keys".into(),
        ..AppState::default()
    });
    let _ = route(&mut app, Message::ChooseSearchFolder, &deps);
    let _ = route(&mut app, Message::FolderPicked(folder), &deps);
    assert!(app.state.pending_folder_add.is_some());
    let _ = route(&mut app, Message::CancelAddSensitiveFolder, &deps);
    assert_eq!(app.state.query, "keys", "the query stays");
    assert!(!app.state.search_location.picker_in_progress);
    assert!(app.state.notice.is_none());
    assert_eq!((source_rows(&deps), job_rows(&deps)), (0, 0));
}

/// §3.3: "Add anyway" adds and prepares the folder, and the old "the folder
/// was added" notice does not appear (only the ordinary "Folder added").
#[test]
fn add_anyway_adds_and_prepares_the_folder_without_the_old_notice() {
    let temp = tempfile::tempdir().unwrap();
    let folder = private_folder(temp.path());
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());

    let _ = typed(&mut app, &deps, &folder.to_string_lossy());
    let task = route(&mut app, Message::ConfirmAddSensitiveFolder, &deps);
    assert_eq!(task.units(), 1, "the confirmed add is dispatched");
    // The dispatched message is what the runtime would deliver next.
    let _ = route(
        &mut app,
        Message::AddFolderConfirmed(folder.to_string_lossy().to_string()),
        &deps,
    );

    assert!(app.state.pending_folder_add.is_none());
    assert_eq!(source_rows(&deps), 1, "the folder was added");
    assert!(job_rows(&deps) >= 1, "and its scan was queued");
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::FolderAdded),
        "the ordinary notice, not a warning about the folder"
    );
}

/// §3.4 / §3.5: an ordinary folder, and one already added, are not asked
/// about.
#[test]
fn ordinary_and_already_added_folders_are_not_asked_about() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let ordinary = temp.path().join("notes");
    std::fs::create_dir(&ordinary).unwrap();
    let mut app = OrbokApp::with_state(AppState::default());

    let _ = typed(&mut app, &deps, &ordinary.to_string_lossy());
    assert!(app.state.pending_folder_add.is_none(), "an ordinary folder");
    assert_eq!(source_rows(&deps), 1);

    // A private folder registered earlier (through the confirmed path) is not
    // asked about again: nothing would be added.
    let private = private_folder(temp.path());
    let _ = route(
        &mut app,
        Message::AddFolderConfirmed(private.to_string_lossy().to_string()),
        &deps,
    );
    assert_eq!(source_rows(&deps), 2);
    let _ = typed(&mut app, &deps, &private.to_string_lossy());
    assert!(
        app.state.pending_folder_add.is_none(),
        "an already-added folder is reused without asking"
    );
}

// ── Task 113: every file belongs to one folder ─────────────────────────

fn folder(root: &std::path::Path, rel: &str) -> std::path::PathBuf {
    // Component by component, so the separators are the platform's own, as a
    // canonical path's are.
    let path = rel
        .split('/')
        .fold(root.canonicalize().unwrap().join("docs"), |path, part| {
            path.join(part)
        });
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// §2.1: a typed folder inside an added one adds nothing, names both, and
/// keeps the typed text (Task 105's rule for an add that did not happen).
#[test]
fn a_typed_folder_inside_an_added_folder_adds_nothing_and_says_so() {
    use orbok_ui::notice::UserNotice;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let a = folder(temp.path(), "a");
    let b = folder(temp.path(), "a/b");
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = typed(&mut app, &deps, &a.to_string_lossy());
    assert_eq!(source_rows(&deps), 1);

    let task = typed(&mut app, &deps, &b.to_string_lossy());

    assert_eq!(task.units(), 0);
    assert_eq!(source_rows(&deps), 1, "nothing was registered");
    assert_eq!(app.state.sources.len(), 1, "and no card was added");
    assert_eq!(
        app.state.notice,
        Some(UserNotice::FolderAlreadyIncluded {
            folder: "b".into(),
            parent: "a".into(),
        })
    );
    assert_eq!(
        app.state.source_path_input,
        b.to_string_lossy(),
        "the typed text stays"
    );
}

/// §2.2: a typed folder above an added one absorbs it: one card, one
/// registered folder, the notice says which folder became part of which.
#[test]
fn a_typed_folder_above_an_added_one_combines_them_and_says_so() {
    use orbok_ui::notice::UserNotice;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let a = folder(temp.path(), "a");
    let b = folder(temp.path(), "a/b");
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = typed(&mut app, &deps, &b.to_string_lossy());
    assert_eq!(app.state.sources.len(), 1);

    let _ = typed(&mut app, &deps, &a.to_string_lossy());

    assert_eq!(source_rows(&deps), 1);
    assert_eq!(app.state.sources.len(), 1, "b's card is gone");
    assert_eq!(app.state.sources[0].display_name, "a");
    assert_eq!(
        app.state.notice,
        Some(UserNotice::FoldersCombined {
            folders: vec!["b".into()],
            parent: "a".into(),
        })
    );
    assert!(app.state.source_path_input.is_empty(), "the add succeeded");
}

/// §2.4: choosing a subfolder of an added folder to search in registers
/// nothing; the location is the added folder, limited to the subfolder, and
/// shows the subfolder's name. A sibling whose name only starts the same is a
/// different folder and is added.
#[test]
fn search_in_a_subfolder_registers_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let a = folder(temp.path(), "a");
    let b = folder(temp.path(), "a/b");
    let a2 = folder(temp.path(), "a2");
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = typed(&mut app, &deps, &a.to_string_lossy());
    let a_id = app.state.sources[0].source_id.clone();

    let _ = route(&mut app, Message::FolderPicked(b.clone()), &deps);

    assert_eq!(source_rows(&deps), 1, "the subfolder was not registered");
    let location = app.state.search_location.selected.clone().unwrap();
    assert_eq!(location.source_id().unwrap().as_str(), a_id);
    assert_eq!(location.display_name(), "b");
    assert_eq!(location.limit_path(), Some(b.to_string_lossy().as_ref()));

    let _ = route(&mut app, Message::FolderPicked(a2.clone()), &deps);
    assert_eq!(source_rows(&deps), 2, "`a2` is not inside `a`");
    assert_eq!(
        app.state
            .search_location
            .selected
            .as_ref()
            .unwrap()
            .limit_path(),
        None
    );
}

/// §1.3: the folder the search was looking at becomes part of a new folder
/// above it; the search keeps looking at the same files.
#[test]
fn a_selected_search_folder_that_is_combined_keeps_its_meaning() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let a = folder(temp.path(), "a");
    let b = folder(temp.path(), "a/b");
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = route(&mut app, Message::FolderPicked(b.clone()), &deps);
    assert_eq!(source_rows(&deps), 1, "b was added by the search");
    let b_id = app
        .state
        .search_location
        .selected
        .as_ref()
        .unwrap()
        .source_id()
        .unwrap()
        .clone();

    let _ = typed(&mut app, &deps, &a.to_string_lossy());

    assert_eq!(source_rows(&deps), 1);
    let location = app.state.search_location.selected.clone().unwrap();
    assert_ne!(
        location.source_id().unwrap(),
        &b_id,
        "not the folder that went"
    );
    assert_eq!(
        location.source_id().unwrap().as_str(),
        app.state.sources[0].source_id
    );
    assert_eq!(location.display_name(), "b");
    assert_eq!(location.limit_path(), Some(b.to_string_lossy().as_ref()));
}

/// §1.3 through the search-in-folder path: choosing a folder above an added
/// one to search in combines them, selects the new folder, and says so.
#[test]
fn search_in_a_folder_above_an_added_one_combines_them() {
    use orbok_ui::notice::UserNotice;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let a = folder(temp.path(), "a");
    let b = folder(temp.path(), "a/b");
    let mut app = OrbokApp::with_state(AppState::default());
    let _ = route(&mut app, Message::FolderPicked(b), &deps);
    assert_eq!(source_rows(&deps), 1);

    let _ = route(&mut app, Message::FolderPicked(a), &deps);

    assert_eq!(source_rows(&deps), 1, "b became part of a");
    assert_eq!(app.state.sources.len(), 1);
    let location = app.state.search_location.selected.clone().unwrap();
    assert_eq!(location.display_name(), "a");
    assert_eq!(location.limit_path(), None, "the whole of the new folder");
    assert_eq!(
        location.source_id().unwrap().as_str(),
        app.state.sources[0].source_id
    );
    assert_eq!(
        app.state.notice,
        Some(UserNotice::FoldersCombined {
            folders: vec!["b".into()],
            parent: "a".into(),
        })
    );
}

// ── Task 114: a folder can leave out its subfolders ────────────────────

/// A folder `f` with `x.md` and `sub/y.md`, added and scanned by hand: rows
/// exist for both files. Returns its card id.
fn folder_with_a_subfolder(temp: &std::path::Path, deps: &AppDeps, app: &mut OrbokApp) -> String {
    let f = folder(temp, "f");
    let sub = folder(temp, "f/sub");
    std::fs::write(f.join("x.md"), "# x\n").unwrap();
    std::fs::write(sub.join("y.md"), "# y\n").unwrap();
    let _ = typed(app, deps, &f.to_string_lossy());
    let id = app.state.sources[0].source_id.clone();
    orbok_fs::Scanner::new(&deps.catalog)
        .scan(
            &orbok_fs::ScanRequest {
                source_id: orbok_core::SourceId::from_string(id.clone()),
                force_hash: false,
                enqueue_index_jobs: true,
            },
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
    id
}

fn file_count(deps: &AppDeps) -> i64 {
    deps.catalog
        .lock()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap()
}

/// §2.9: the confirmed narrowing's work runs off the update thread, as a real
/// task on its own connection. `route` returns promptly even with a reader
/// holding the database, one task is dispatched, and **nothing has been
/// erased when it returns** (the rows are still there).
#[test]
fn the_confirmed_narrowing_runs_off_the_update_thread() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let id = folder_with_a_subfolder(temp.path(), &deps, &mut app);
    assert_eq!(file_count(&deps), 2);
    let reader = hold_a_read_transaction(deps.catalog.path());

    let start = std::time::Instant::now();
    let task = route(&mut app, Message::NarrowFolderRequested(id), &deps);
    let elapsed = start.elapsed();
    reader.execute_batch("COMMIT;").unwrap();

    assert!(
        elapsed < std::time::Duration::from_millis(500),
        "route() must return promptly; took {elapsed:?}"
    );
    assert_eq!(task.units(), 1, "the erasure is dispatched as a real task");
    assert_eq!(file_count(&deps), 2, "nothing was erased inline");
    assert!(
        app.state.sources[0].covers_subfolders,
        "the card is unchanged"
    );
}

/// The question opens at once and its counted line is fetched by a task;
/// confirming (Enter or the button) dispatches the request, not the erasure.
#[test]
fn asking_fetches_the_count_and_confirming_dispatches_the_request() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let id = folder_with_a_subfolder(temp.path(), &deps, &mut app);

    let task = route(&mut app, Message::AskNarrowFolder(id.clone()), &deps);
    assert_eq!(
        app.state.confirm_narrow_source.as_deref(),
        Some(id.as_str())
    );
    assert_eq!(
        task.units(),
        1,
        "the count is fetched off the update thread"
    );
    // The line's number, from the same read the task does.
    assert_eq!(bootstrap::narrow_file_count(&deps.catalog, &id).unwrap(), 1);
    app.update(Message::NarrowCountReady(id.clone(), 1));
    assert_eq!(app.state.narrow_file_count, Some(1));

    let task = route(&mut app, Message::ConfirmNarrowFolder, &deps);
    assert_eq!(task.units(), 1, "the request is dispatched");
    assert_eq!(app.state.confirm_narrow_source, None, "the question closed");
    assert_eq!(file_count(&deps), 2, "and nothing was erased by confirming");
}

/// §1.4: a failure is visible -- the existing "cleanup didn't finish" notice
/// whose "Try again" re-opens the question (never the erasure) -- and the
/// cards are re-read either way.
#[test]
fn a_failed_narrowing_says_so_and_retrying_asks_again() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    // A folder the catalog does not hold: the erasure fails.
    let (outcome, cards, health) = crate::narrow_folder_and_reload(&deps.runtime, "no-such-folder");
    assert!(matches!(outcome, crate::NarrowOutcome::Failed));
    assert!(cards.is_some() && health.is_some(), "re-read either way");

    let messages = crate::narrow_outcome_messages("s1".into(), outcome, cards, health);
    match &messages[0] {
        Message::ShowNoticeWithAction { notice, action } => {
            assert_eq!(*notice, orbok_ui::notice::UserNotice::CleanupDidNotFinish);
            assert!(
                matches!(**action, Message::AskNarrowFolder(ref id) if id == "s1"),
                "Try again re-opens the question, got {action:?}"
            );
        }
        other => panic!("expected the failure notice, got {other:?}"),
    }
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::SourceCardsRefreshed(_)))
    );

    let done = crate::narrow_outcome_messages(
        "s1".into(),
        crate::NarrowOutcome::Narrowed,
        Some(Vec::new()),
        None,
    );
    assert!(matches!(&done[0], Message::FolderNarrowed(id) if id == "s1"));
    assert!(matches!(&done[1], Message::SourceCardsRefreshed(_)));
}

/// §2.5 / §2.6 through the router: widening asks nothing, prepares the
/// subfolders (a scan is queued), and over an added subfolder combines them
/// with Task 113's notice.
#[test]
fn widening_over_an_added_subfolder_combines_them_and_says_so() {
    use orbok_ui::notice::UserNotice;
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    let f = folder(temp.path(), "f");
    let sub = folder(temp.path(), "f/sub");
    let _ = typed(&mut app, &deps, &f.to_string_lossy());
    let f_id = app.state.sources[0].source_id.clone();
    orbok_db::repo::SourceRepository::new(&deps.catalog)
        .narrow_to_top_level(&orbok_core::SourceId::from_string(f_id.clone()))
        .unwrap();
    app.update(Message::SourcesLoaded(
        bootstrap::get_sources(&deps.catalog).unwrap(),
    ));
    assert!(!app.state.sources[0].covers_subfolders);
    let _ = typed(&mut app, &deps, &sub.to_string_lossy());
    assert_eq!(
        source_rows(&deps),
        2,
        "a subfolder of a this-folder-only folder is added"
    );

    let task = route(&mut app, Message::WidenFolder(f_id.clone()), &deps);

    assert_eq!(task.units(), 0, "nothing is asked and no dialog opens");
    assert_eq!(source_rows(&deps), 1, "the subfolder became part of it");
    assert_eq!(app.state.sources.len(), 1);
    assert!(app.state.sources[0].covers_subfolders, "the card says so");
    assert_eq!(
        app.state.notice,
        Some(UserNotice::FoldersCombined {
            folders: vec!["sub".into()],
            parent: "f".into(),
        })
    );
    let scans: i64 = deps
        .catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'scan' AND source_id = ?1",
            [&f_id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(scans >= 1, "the folder is scanned again");
}

// ── HANDOFF-039 follow-up: the switch decides, not the settings file ────
//
// `router::route`'s `SubmitSearchCompleted` arm used to decide whether to
// record a search by re-reading the settings file (`load_runtime_
// settings(...).unwrap_or_default()`), not by asking the switch the
// person sees. In the narrow window where the switch is turned Off but
// saving that fails, the switch shows Off while the file still says On --
// and with the file deciding, the next search was recorded anyway.

#[test]
fn a_search_is_not_recorded_when_the_switch_is_off_even_though_saving_it_failed() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let settings_path = temp.path().join("settings.json");
    std::fs::create_dir_all(&settings_path).unwrap();
    assert!(
        bootstrap::save_runtime_settings(&deps.runtime, &Default::default()).is_err(),
        "control: the settings file cannot be written"
    );

    let mut app = OrbokApp::with_state(AppState::default());
    backend_actions::toggle_remember_recent_searches(
        &deps.runtime,
        &deps.catalog,
        &mut app.state,
        false,
    );
    assert!(
        !app.state.remember_recent_searches,
        "the switch shows Off despite the failed save"
    );
    assert_eq!(
        app.state.notice,
        Some(orbok_ui::notice::UserNotice::SettingCouldNotBeSaved)
    );

    let task = route(
        &mut app,
        Message::SubmitSearchCompleted {
            query: "orbokfound".to_string(),
            outcome: Ok(vec![]),
        },
        &deps,
    );
    assert_eq!(task.units(), 0, "recording history is synchronous");

    assert!(
        history::load_history(&deps.catalog).is_empty(),
        "the switch shows Off, so nothing is recorded -- even though the \
         settings file on disk still says On"
    );
}

#[test]
fn a_search_is_recorded_when_the_switch_is_on_and_saved() {
    let temp = tempfile::tempdir().unwrap();
    let deps = test_deps(temp.path());
    let mut app = OrbokApp::with_state(AppState::default());
    backend_actions::toggle_remember_recent_searches(
        &deps.runtime,
        &deps.catalog,
        &mut app.state,
        true,
    );
    assert!(app.state.remember_recent_searches);
    assert_eq!(app.state.notice, None, "control: the setting saved cleanly");

    let task = route(
        &mut app,
        Message::SubmitSearchCompleted {
            query: "orbokfound".to_string(),
            outcome: Ok(vec![]),
        },
        &deps,
    );
    assert_eq!(task.units(), 0, "recording history is synchronous");

    let history = history::load_history(&deps.catalog);
    assert_eq!(history.len(), 1, "the search is recorded");
    assert_eq!(history[0].search_text, "orbokfound");
}
