//! RFC-056 Slice 1: tests against [`super::run_with_context`] directly --
//! the same function `main.rs`'s subscription wires unmodified into
//! `Subscription::run_with` (see `super::subscription`/`super::run_stream`).
//! This is the same "test the core function `run` thinly wraps" precedent
//! `download.rs`'s own tests already establish for `run_with_installer`
//! (RFC-056 Handoff §4).

use super::{ResourceObservation, run_with_context};
use crate::bootstrap;
use crate::bootstrap::embedding_resolution::EmbeddingWorkerParts;
use futures::channel::mpsc::{Receiver, Sender};
use orbok::runtime_context::{PlatformRuntimePaths, RuntimeContext, RuntimeSelection};
use orbok_core::{JobStatus, ModelId, OrbokError, OrbokResult};
use orbok_db::Catalog;
use orbok_models::{EmbeddingModel, MockEmbeddingModel};
use std::path::Path;
use std::time::{Duration, Instant};

/// A closed resource-observation channel, for every test that isn't
/// exercising RFC-057 §4.1 itself -- the sender half is dropped
/// immediately, so `try_recv` inside the loop always returns
/// `Err(Closed)`, the same as if nothing had ever signalled.
fn no_resource_signals() -> Receiver<ResourceObservation> {
    futures::channel::mpsc::channel(1).1
}

/// A resource-observation channel a test can send into while
/// `run_with_context` is running, plus the sender it uses to do so.
fn resource_signal_channel() -> (Sender<ResourceObservation>, Receiver<ResourceObservation>) {
    futures::channel::mpsc::channel(16)
}

/// A model that always fails to embed, with a stable, RFC-008 §15
/// `inference_error`-categorized error -- for RFC-036 §20.1's retry/
/// terminal split, this is a retryable category, so a job dispatched
/// through it must retry `MAX_JOB_ATTEMPTS` times before permanently
/// failing (Review 165 §5's bar: a test that makes a worker genuinely
/// fail, not one that only exercises the pre-dispatch `model_missing`
/// short-circuit).
struct AlwaysFailsEmbeddingModel;

impl EmbeddingModel for AlwaysFailsEmbeddingModel {
    fn name(&self) -> &str {
        "always-fails"
    }
    fn version(&self) -> &str {
        "v1"
    }
    fn dimension(&self) -> u32 {
        8
    }
    fn embed_batch(&self, _texts: &[&str]) -> OrbokResult<Vec<Vec<f32>>> {
        Err(OrbokError::Embedding {
            category: "inference_error",
            message: "AlwaysFailsEmbeddingModel always fails".to_string(),
        })
    }
}

/// A model whose `embed_batch` sleeps for a realistic per-document cost
/// before returning mock vectors -- creates a genuine contention window
/// deterministically, in CI, without needing `RFC048_MODEL_DIR` or the
/// real 449 MB model (Review 171 §3). `EmbeddingWorker` batches one file's
/// chunks into a single `embed_batch` call
/// (`crates/pipeline/workers/src/embedding.rs`), so sleeping once per call
/// approximates Task 011 Phase 2's measured ~144ms/document real-model
/// cost.
struct SlowEmbeddingModel;

impl EmbeddingModel for SlowEmbeddingModel {
    fn name(&self) -> &str {
        "slow"
    }
    fn version(&self) -> &str {
        "v1"
    }
    fn dimension(&self) -> u32 {
        8
    }
    fn embed_batch(&self, texts: &[&str]) -> OrbokResult<Vec<Vec<f32>>> {
        std::thread::sleep(Duration::from_millis(144));
        MockEmbeddingModel.embed_batch(texts)
    }
}

/// Register a model row for a mock-shaped embedding backend (dimension 8,
/// matching `MockEmbeddingModel`/`SlowEmbeddingModel`), returning its
/// `ModelId` -- shared by every test that wires a mock-shaped model
/// through `EmbeddingWorkerParts::for_test`, since `embeddings.model_id`
/// carries a foreign key to a real `models` row.
fn register_mock_model(catalog: &Catalog, name: &str) -> ModelId {
    use orbok_db::repo::{ModelRepository, ModelRole, ModelStatus, NewModel};
    ModelRepository::new(catalog)
        .insert(NewModel {
            role: ModelRole::Embedding,
            model_name: name.to_string(),
            model_version: "v1".to_string(),
            local_path: None,
            license_summary: None,
            size_bytes: None,
            backend: Some(name.to_string()),
            dimension: Some(8),
            status: ModelStatus::Available,
        })
        .unwrap()
        .model_id
}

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

fn seed_markdown_docs(source_dir: &Path, count: usize) {
    std::fs::create_dir_all(source_dir).unwrap();
    for i in 0..count {
        std::fs::write(
            source_dir.join(format!("doc{i}.md")),
            format!(
                "# Document {i}\n\n\
                 ## Install\n\n\
                 Run the installer and follow the on-screen prompts.\n\n\
                 ## Configure\n\n\
                 Edit the configuration file, then restart the service.\n"
            ),
        )
        .unwrap();
    }
}

/// Poll `check` until it returns `true` or `timeout` elapses. Panics with
/// `what` on timeout so a hung background loop fails the test instead of
/// the test runner itself hanging forever.
async fn wait_until(timeout: Duration, what: &str, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    loop {
        if check() {
            return;
        }
        if start.elapsed() > timeout {
            panic!("timed out after {timeout:?} waiting for: {what}");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn indexed_count(catalog: &Catalog) -> u64 {
    bootstrap::get_health(catalog).indexed
}

fn job_counts_by_status(catalog: &Catalog, status: JobStatus) -> u64 {
    use orbok_db::repo::IndexJobRepository;
    IndexJobRepository::new(catalog)
        .count_by_status()
        .unwrap_or_default()
        .into_iter()
        .find(|(s, _)| *s == status)
        .map(|(_, n)| n)
        .unwrap_or(0)
}

/// Every `job_type != 'scan'` row, regardless of status. `Scan` itself is
/// excluded: since the scan-routing follow-up (Review 162 §2),
/// `scan_and_index_source` enqueues exactly one `Scan` row per call by
/// design (RFC-056 §9's `scan_and_index_source` gate is a single insert,
/// not a scan) -- RFC-004's "unchanged source, no growth" guarantee (Task
/// 013) is about what a scan *discovers* downstream
/// (`Extract`/`Chunk`/`Embedding`/`KeywordIndex`), not about the `Scan`
/// job itself, which is expected to appear once per explicit re-scan.
fn non_scan_job_count(catalog: &Catalog) -> i64 {
    catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM index_jobs WHERE job_type != 'scan'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

/// RFC-056 §8.1/§8.2, Handoff Slice 1: jobs enqueued directly by
/// `Scanner::scan` (bypassing `Scheduler::enqueue` entirely) are picked up
/// by rehydration and driven to completion by the background loop, with no
/// worker invoked directly by the test.
#[tokio::test]
async fn background_loop_processes_directly_enqueued_jobs_to_indexed() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 10);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(Duration::from_secs(20), "all 10 files indexed", || {
        indexed_count(&ui_catalog) == 10
    })
    .await;

    // Every indexed file also gets a `GenerateEmbedding` job (RFC-008 §19),
    // which fails as `model_missing` here since this test passes `None`
    // for `embedding_parts` -- ten expected `failed` rows, not zero.
    // Non-embedding failures would mean extract/chunk itself broke, which
    // is what this asserts against.
    let non_embedding_failures: i64 = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM index_jobs WHERE status = 'failed' AND job_type != 'embedding'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(non_embedding_failures, 0);
    handle.abort();
}

/// Task 020 / Review 179 §4: `Scheduler::drain_events()` had zero
/// production callers, so `SchedulerEvent`s accumulated in `self.events`
/// for the process's entire lifetime -- measured at ~4 events/job, so a
/// large source grows the buffer without bound. `run_with_context` now
/// discards them once per iteration; this asserts the *retained* count
/// stays small across a real run, not merely that a drain call exists
/// somewhere in the source (a test asserting `drain_events()` returns
/// empty would pass against a buffer drained once just as readily as one
/// that discards every iteration -- it proves nothing about growth).
///
/// `event_count_probe` (test-only, `None` in production) records the
/// worst retained count `run_with_context` ever observed via
/// `fetch_max`, sampled at the same point the real drain happens --
/// the peak across the whole run, not an arbitrary single reading.
#[tokio::test]
async fn event_buffer_stays_bounded_regardless_of_work_done() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let file_count = 40;
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, file_count);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let event_count_probe = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        Some(event_count_probe.clone()),
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(Duration::from_secs(20), "all 40 files indexed", || {
        indexed_count(&ui_catalog) == file_count as u64
    })
    .await;

    // 40 files -> extract+chunk+keyword+embedding per file, ~4 events per
    // job dispatched (RFC-036 §9-§11's Queued/Started/Completed-or-Failed
    // plus one more) -- several hundred events total if never drained.
    // Bounded per-iteration draining should never retain more than a
    // small multiple of one iteration's worth.
    let peak = event_count_probe.load(std::sync::atomic::Ordering::Relaxed);
    assert!(
        peak < 50,
        "retained event count must not scale with total work done -- \
         observed a peak of {peak} events retained while processing \
         {file_count} files"
    );

    handle.abort();
}

/// RFC-056 §9 first acceptance criterion: adding a source of a few hundred
/// files returns control to the caller in under 2 seconds.
///
/// Review 162 §2: the Slice 1 version of this test loosened its ceiling to
/// tolerate a 2.06s Windows CI measurement, attributing it to cross-platform
/// I/O variance -- wrong. `scan_and_index_source` still called `Scanner::scan`
/// inline at the time, so the number scaled with source size, not a fixed
/// per-platform constant. Scanning is now itself a `JobKind::ScanSource` job
/// this function only enqueues (one row insert), so this needs no background
/// loop at all -- it is testing exactly the synchronous cost RFC-056 exists
/// to remove, restored to the RFC's literal figure.
///
/// Review 163 §2: the timing assertion alone cannot detect a revert to
/// inline scanning on a fast-enough CI runner -- 400 files scanned inline
/// measured ~37.8ms on Linux, comfortably under 2s, so the Fast/Release
/// gates (both Linux) would not have caught Slice 1's original defect; only
/// Windows's slower runner did, by coincidence of being the slowest
/// platform rather than by the test's own design. Structural assertions
/// alongside the timing one make the property platform-independent: no
/// files discovered yet, and the `Scan` job it enqueued is still `queued` --
/// both false the instant scanning runs inline instead of being deferred.
#[tokio::test]
async fn scan_and_index_source_returns_control_in_under_two_seconds() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 400);
    let (card, _) =
        bootstrap::add_source_expect_added(&catalog, &source_dir.to_string_lossy()).unwrap();

    let start = Instant::now();
    bootstrap::scan_and_index_source(&catalog, &card.source_id).unwrap();
    let elapsed = start.elapsed();

    println!("scan_and_index_source (enqueue-only, 400 files): {elapsed:?}");
    assert!(
        elapsed < Duration::from_secs(2),
        "scan_and_index_source took {elapsed:?}, must return control in under 2s (RFC-056 §9)"
    );

    let discovered_files: i64 = catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM files WHERE source_id = ?1",
            [card.source_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        discovered_files, 0,
        "no file discovery may have run yet -- scanning must be deferred, not inline"
    );

    let scan_job_status: String = catalog
        .lock()
        .query_row(
            "SELECT status FROM index_jobs WHERE job_type = 'scan' AND source_id = ?1",
            [card.source_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        scan_job_status, "queued",
        "the Scan job this call enqueued must still be queued -- the walk has not run"
    );
}

/// RFC-008 §15, carried into the hosting loop: with no model configured
/// (`embedding_parts: None`), `GenerateEmbedding` jobs fail as
/// `model_missing`, terminally -- not retried (RFC-036 §20.1's terminal
/// category set) -- and re-scanning the same unchanged source does not
/// grow the job table (RFC-004 change detection at the `Scanner` level),
/// exactly matching the guarantee Task 013/Review 161 established for the
/// legacy `run_pending` path.
#[tokio::test]
async fn no_model_configured_embedding_jobs_fail_as_model_missing_without_unbounded_growth() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 5);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(Duration::from_secs(20), "all 5 files indexed", || {
        indexed_count(&ui_catalog) == 5
    })
    .await;
    wait_until(
        Duration::from_secs(20),
        "no jobs left queued (embedding jobs resolved)",
        || job_counts_by_status(&ui_catalog, JobStatus::Queued) == 0,
    )
    .await;

    let embedding_failures: i64 = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'embedding' \
             AND status = 'failed' AND error_category = 'model_missing'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        embedding_failures, 5,
        "one model_missing failure per file, matching run_pending's existing behaviour"
    );

    let before = non_scan_job_count(&ui_catalog);
    // Re-scan the same, unchanged source -- the Scan job itself is a new
    // row by design (Review 162 §2), but must not discover anything new
    // downstream.
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();
    wait_until(
        Duration::from_secs(20),
        "the re-scan's Scan job resolves",
        || job_counts_by_status(&ui_catalog, JobStatus::Queued) == 0,
    )
    .await;
    let after = non_scan_job_count(&ui_catalog);
    assert_eq!(
        before, after,
        "re-scanning an unchanged source must not grow the non-Scan job table"
    );

    handle.abort();
}

/// RFC-036 §12 / RFC-019, RFC-056 Slice 3: `background_indexing = false`
/// pauses the loop before any job dispatches -- no file gets indexed, and
/// a `Scan` job already `queued` when the loop starts is marked `paused`
/// in the catalog (RFC-036 §12.2's "persist progress") rather than left
/// `queued` forever with nothing ever picking it up.
#[tokio::test]
async fn background_indexing_disabled_pauses_before_any_job_runs() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 5);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        false,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    // Several idle cycles (IDLE_POLL is 300ms), to prove the loop stays
    // paused rather than "hasn't gotten to it yet."
    tokio::time::sleep(Duration::from_millis(500)).await;

    assert_eq!(
        indexed_count(&ui_catalog),
        0,
        "no file may be indexed while background_indexing is disabled"
    );
    let scan_status: String = ui_catalog
        .lock()
        .query_row(
            "SELECT status FROM index_jobs WHERE job_type = 'scan' AND source_id = ?1",
            [card.source_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        scan_status, "paused",
        "the queued Scan job must be paused, not left queued forever"
    );

    handle.abort();
}

/// RFC-056 §9 criterion 4 (Review 174 §3, required): *"turning it on
/// resumes it"* -- the second half of the criterion, which the previous
/// test alone leaves untested and which was previously false:
/// `Scheduler::resume` had zero callers anywhere. The round trip, not
/// resume in isolation: a test that only asserted "resume un-pauses"
/// would pass against a `resume` nothing calls, the exact shape §1.3's
/// self-caught gap in the review request had. Two separate
/// `run_with_context` spawns, matching how
/// `interrupted_running_job_is_recovered_and_completes_after_restart`
/// already simulates a restart -- a real restart always constructs a
/// fresh `Scheduler`, so this is the scenario that actually matters, not
/// pause/resume on one live instance.
#[tokio::test]
async fn background_indexing_off_then_on_pauses_then_resumes() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 5);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    // Off: the queued Scan job is paused, nothing indexes.
    {
        let loop_catalog = bootstrap::open_catalog(&context).unwrap();
        let loop_cache = bootstrap::cache_service(&context).unwrap();
        let (tx, rx) = futures::channel::mpsc::channel(64);
        let handle = tokio::spawn(run_with_context(
            loop_catalog,
            loop_cache,
            super::EmbeddingSource::fixed(None),
            false,
            true,
            no_resource_signals(),
            tx,
            None,
        ));
        drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)
        tokio::time::sleep(Duration::from_millis(500)).await;
        handle.abort();
    }
    assert_eq!(
        indexed_count(&ui_catalog),
        0,
        "nothing may index while paused"
    );
    let scan_status: String = ui_catalog
        .lock()
        .query_row(
            "SELECT status FROM index_jobs WHERE job_type = 'scan' AND source_id = ?1",
            [card.source_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(scan_status, "paused");

    // On, via a fresh `Scheduler` (a real restart constructs one): the
    // rows the previous run paused must be resumed, not left stranded.
    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(
        Duration::from_secs(20),
        "all 5 files indexed after resuming",
        || indexed_count(&ui_catalog) == 5,
    )
    .await;

    handle.abort();
}

/// RFC-057 §4.2, HANDOFF-057 §3.1: the scheduling consequence, not the
/// mode field. A live `UserActive` signal must make `queue.rs:222`'s
/// existing skip actually fire -- an embedding job must not dispatch
/// while the signal keeps arriving -- and going idle must let it resume.
/// Asserted against `embeddings` table rows, not `scheduler.resource_mode()`
/// (which this test has no access to anyway, running through the real
/// `run_with_context` per RFC-056 §8.8, not a bare `Scheduler`).
///
/// **Multi-threaded runtime, deliberately.** On `#[tokio::test]`'s single
/// thread, the loop's scan, extract and chunk work runs synchronously with no
/// real await between jobs (`report_health` to a dropped receiver completes
/// immediately), so `keep_active` below cannot run. If that stretch outlasts
/// `USER_IDLE_TIMEOUT`, the loop sees no recent activity and dispatches
/// embedding -- the test's producer starved, not the product's deferral. It
/// failed that way on a Windows CI runner (run 35104129457, `left: 4`), and
/// was reproduced by slowing extraction by 2.5 s: `left: 4` on one thread,
/// passing on two. Real producers (the UI's `update`, the battery poller)
/// never share the loop's thread.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn user_active_signal_defers_embedding_and_idle_resumes_it() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 1);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "mock");
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(MockEmbeddingModel),
        model_id.clone(),
    ));
    let (mut signal_tx, signal_rx) = resource_signal_channel();

    // `tokio::spawn` only schedules: the signaller may not be polled
    // before the loop's first iteration. Queue one observation
    // synchronously, on this thread, so the channel is non-empty before
    // the loop can possibly drain it -- spawn order alone does not
    // guarantee this (Task 026; Review 185 §5).
    signal_tx.try_send(ResourceObservation::UserActive).unwrap();

    // Keep the scheduler continuously "user active" -- well inside
    // `USER_IDLE_TIMEOUT` -- for the rest of the sustained window below.
    let keep_active = tokio::spawn(async move {
        loop {
            let _ = signal_tx.try_send(ResourceObservation::UserActive);
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });

    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        true,
        signal_rx,
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    let embedding_row_count = |catalog: &Catalog, model_id: &ModelId| -> i64 {
        catalog
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM embeddings WHERE model_id = ?1",
                [model_id.as_str()],
                |row| row.get(0),
            )
            .unwrap()
    };

    wait_until(
        Duration::from_secs(20),
        "the file is indexed (extract+chunk unaffected by UserActive)",
        || indexed_count(&ui_catalog) == 1,
    )
    .await;

    // Sustained window while still signalling active: embedding must not
    // have run.
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        embedding_row_count(&ui_catalog, &model_id),
        0,
        "embedding must defer to a live UserActive signal (RFC-036 §9.2, queue.rs:222)"
    );

    // Stop signalling; once idle, embedding resumes.
    keep_active.abort();
    wait_until(
        Duration::from_secs(20),
        "embedding resumes once the user goes idle",
        || embedding_row_count(&ui_catalog, &model_id) > 0,
    )
    .await;

    handle.abort();
}

/// RFC-057 §4.3c / §6.2 item 6, through the real application path: the
/// interleaving that motivated deriving the mode instead of mutating it
/// per source. A per-source-mutation design (Slice 1's shape, before
/// Amendment 1) would pass right up to the point the user goes idle and
/// fail there -- `notify_user_idle` returned unconditionally to `Normal`,
/// dropping the still-true battery observation and letting embedding
/// resume while genuinely still on battery. The `OnBattery(true)`
/// observation below is sent exactly once, before the loop even spawns
/// (same race-avoidance as the deferral test above) -- it is
/// level-triggered state, not an edge like `UserActive`, so nothing needs
/// to repeat it for the derivation to keep honoring it.
#[tokio::test]
async fn low_impact_survives_a_user_activity_interleaving_through_the_app() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 1);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "mock");
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(MockEmbeddingModel),
        model_id.clone(),
    ));
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    signal_tx
        .try_send(ResourceObservation::OnBattery(true))
        .unwrap();

    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        true,
        signal_rx,
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    let embedding_row_count = |catalog: &Catalog, model_id: &ModelId| -> i64 {
        catalog
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM embeddings WHERE model_id = ?1",
                [model_id.as_str()],
                |row| row.get(0),
            )
            .unwrap()
    };

    wait_until(
        Duration::from_secs(20),
        "the file is indexed (extract+chunk unaffected by LowImpact)",
        || indexed_count(&ui_catalog) == 1,
    )
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(
        embedding_row_count(&ui_catalog, &model_id),
        0,
        "embedding must defer on battery (RFC-057 §4.3a, queue.rs:222)"
    );

    // User types for a while, still on battery -- embedding stays deferred
    // either way (UserActive and LowImpact impose the identical
    // restriction, §4.3c).
    for _ in 0..10 {
        let _ = signal_tx.try_send(ResourceObservation::UserActive);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(
        embedding_row_count(&ui_catalog, &model_id),
        0,
        "embedding must still defer while the user is active"
    );

    // User goes idle (no further UserActive signals, and the battery
    // observation is never repeated). Hold well past USER_IDLE_TIMEOUT: if
    // the derivation dropped the battery state on the idle transition and
    // fell back to Normal, embedding would run here.
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(
        embedding_row_count(&ui_catalog, &model_id),
        0,
        "embedding must still defer once idle -- still on battery (RFC-057 §4.3c)"
    );

    // Off battery: only now does embedding run.
    let _ = signal_tx.try_send(ResourceObservation::OnBattery(false));
    wait_until(
        Duration::from_secs(20),
        "embedding resumes once off battery and idle",
        || embedding_row_count(&ui_catalog, &model_id) > 0,
    )
    .await;

    handle.abort();
}

/// RFC-057 §4.4: `pause_embedding_on_battery_enabled = false` means the
/// user opted out of the reduction -- an `OnBattery(true)` observation
/// must not defer embedding at all, proving the gate suppresses the
/// *effect*, not merely a differently-labeled mode that still restricts
/// scheduling the same way.
#[tokio::test]
async fn on_battery_does_not_defer_embedding_when_the_setting_is_disabled() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 1);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "mock");
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(MockEmbeddingModel),
        model_id.clone(),
    ));
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    signal_tx
        .try_send(ResourceObservation::OnBattery(true))
        .unwrap();

    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        false, // pause_embedding_on_battery_enabled: disabled
        signal_rx,
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    let embedding_row_count = |catalog: &Catalog, model_id: &ModelId| -> i64 {
        catalog
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM embeddings WHERE model_id = ?1",
                [model_id.as_str()],
                |row| row.get(0),
            )
            .unwrap()
    };

    wait_until(
        Duration::from_secs(20),
        "embedding completes despite being on battery, since the setting is disabled",
        || embedding_row_count(&ui_catalog, &model_id) > 0,
    )
    .await;

    handle.abort();
}

/// RFC-037 §10.1, RFC-057 §4.3a, Task 035 §5.6: the startup rescan
/// (`bootstrap::load_initial_state`'s new Task 035 §4.1 loop, not
/// `scan_and_index_source` called directly, unlike every other test in
/// this file) is just another caller of the same `scan_and_index_source`
/// → one `Scan` row path -- there is no startup-specific enqueue route to
/// have accidentally skipped RFC-057's resource policy. On battery with
/// `pause_embedding_on_battery` enabled, the scan it triggers must still
/// extract, chunk, and keyword-index the file (unaffected, same as every
/// other on-battery test above) while embedding alone defers.
#[tokio::test]
async fn startup_rescan_extracts_and_chunks_on_battery_but_defers_embedding() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 1);
    // Registered, but never scanned by this test directly -- the only scan
    // this file ever gets is the one `load_initial_state` triggers below.
    bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();

    let model_id = register_mock_model(&ui_catalog, "mock");
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(MockEmbeddingModel),
        model_id.clone(),
    ));
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    signal_tx
        .try_send(ResourceObservation::OnBattery(true))
        .unwrap();

    // The real startup entry point -- this is what enqueues the Scan job,
    // not this test calling `scan_and_index_source` itself.
    bootstrap::load_initial_state(&context).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        true,
        signal_rx,
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    let embedding_row_count = |catalog: &Catalog, model_id: &ModelId| -> i64 {
        catalog
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM embeddings WHERE model_id = ?1",
                [model_id.as_str()],
                |row| row.get(0),
            )
            .unwrap()
    };
    let active_keyword_rows = |catalog: &Catalog| -> i64 {
        catalog
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM keyword_index_records WHERE status = 'active'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };

    wait_until(
        Duration::from_secs(20),
        "the startup-triggered scan extracts, chunks, and keyword-indexes the file",
        || indexed_count(&ui_catalog) == 1 && active_keyword_rows(&ui_catalog) > 0,
    )
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(
        embedding_row_count(&ui_catalog, &model_id),
        0,
        "embedding must defer on battery even when the scan that produced \
         the work came from startup, not a manual/initial scan"
    );

    // Off battery: only now does embedding run -- proves deferral, not loss.
    let _ = signal_tx.try_send(ResourceObservation::OnBattery(false));
    wait_until(
        Duration::from_secs(20),
        "embedding runs once off battery",
        || embedding_row_count(&ui_catalog, &model_id) > 0,
    )
    .await;

    handle.abort();
}

/// RFC-057 §3.2 / HANDOFF-057 §3.2: a live, repeated `UserActive` signal
/// must not resume a scheduler the user paused via `background_indexing`
/// -- unlike `background_indexing_disabled_pauses_before_any_job_runs`,
/// which never sends anything, this actually exercises the new channel
/// path while paused.
///
/// **What this does not isolate:** in this exact scenario -- `pause()`
/// runs at startup, before anything is ever rehydrated -- the in-memory
/// queue is empty the whole time, so `rehydrate`'s own refusal to
/// discover `paused` catalog rows would produce the same passing result
/// even with `notify_user_active`'s `Paused` guard removed (confirmed:
/// breaking the guard here did not fail this test). This is a real,
/// valid end-to-end regression guard for the startup-pause path, but it
/// is not proof of the guard specifically. Two complementary tests cover
/// what this one cannot (Review 177 §3):
/// `notify_user_active_does_not_override_paused_with_a_job_already_queued`
/// in `rfc036_scheduler.rs` isolates the guard alone at the `Scheduler`
/// level (a job already sitting in memory when `pause()` runs, which the
/// guard is the only thing standing between it and dispatch), and
/// `user_active_does_not_resume_paused_with_work_enqueued_after_pause`
/// below isolates it through the real application path -- work enqueued
/// *after* the pause is written `queued`, not `paused`, so `rehydrate`
/// can find it the moment a broken guard lets the mode leave `Paused`,
/// which is exactly the scenario a user actually reaches (turn indexing
/// off, keep using the app, add a folder).
#[tokio::test]
async fn user_active_signal_does_not_override_paused() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        false, // background_indexing off -> Paused before the loop starts
        true,
        signal_rx,
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    for _ in 0..10 {
        let _ = signal_tx.try_send(ResourceObservation::UserActive);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    assert_eq!(
        indexed_count(&ui_catalog),
        0,
        "a UserActive signal must not un-pause a scheduler the user paused (background_indexing=false)"
    );

    handle.abort();
}

/// RFC-057 §3.2 / Review 177 §3: the scenario a user actually reaches --
/// turn `background_indexing` off, keep using the app, add a folder --
/// isolated through the real application path. `user_active_signal_does_not_override_paused`
/// (above) cannot catch a broken guard here: `pause()` runs before
/// anything exists to enqueue, so every catalog row it touches is already
/// `paused`, and `rehydrate` never discovers `paused` rows regardless of
/// mode. Enqueuing *after* the pause is settled writes fresh rows as
/// `queued`, giving a broken guard something real to dispatch: if a
/// `UserActive` signal wrongly leaves `Paused`, `rehydrate` finds these
/// rows and they run.
#[tokio::test]
async fn user_active_does_not_resume_paused_with_work_enqueued_after_pause() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        false, // paused at startup
        true,
        signal_rx,
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    // Let the loop reach its paused steady state first.
    tokio::time::sleep(Duration::from_millis(500)).await;

    // NOW enqueue fresh work: these rows are written `queued`, not
    // `paused`, so `rehydrate` can find them the moment the mode leaves
    // `Paused` for any reason.
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    for _ in 0..10 {
        let _ = signal_tx.try_send(ResourceObservation::UserActive);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    assert_eq!(
        indexed_count(&ui_catalog),
        0,
        "user activity must not resume a paused scheduler, even for work enqueued after the pause"
    );
    handle.abort();
}

/// RFC-036 §20.1 / Review 165 §5: a worker that genuinely fails -- not the
/// pre-dispatch `model_missing` short-circuit every test above exercises --
/// must retry up to the attempt limit, then permanently fail with its own
/// RFC-008 §15 category recorded in the catalog. This is the concrete bar
/// Review 165 §5 set for Slice 2: the seven fail mutants that survived
/// mutation testing did so because nothing before this exercised
/// `Scheduler::fail`/`scheduler_host::run` against a worker that actually
/// errors mid-embed.
#[tokio::test]
async fn embedding_worker_that_always_fails_is_retried_then_permanently_failed() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 2);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(AlwaysFailsEmbeddingModel),
        ModelId::from_string("always-fails_v1".to_string()),
    ));
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(
        Duration::from_secs(20),
        "both embedding jobs permanently fail",
        || job_counts_by_status(&ui_catalog, JobStatus::Failed) == 2,
    )
    .await;

    let categories: Vec<String> = {
        let conn = ui_catalog.lock();
        let mut stmt = conn
            .prepare(
                "SELECT error_category FROM index_jobs \
                 WHERE job_type = 'embedding' AND status = 'failed'",
            )
            .unwrap();
        stmt.query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(categories.len(), 2);
    assert!(
        categories.iter().all(|c| c == "inference_error"),
        "must carry the worker's real RFC-008 §15 category, not model_missing: {categories:?}"
    );

    handle.abort();
}

/// The success-path complement to the test above: `EmbeddingWorker` (the
/// mock model standing in for a loaded backend -- the *dispatch path* is
/// real, the model is not, see the name) actually embeds and persists
/// vectors through the hosting loop, not just terminates jobs.
///
/// Review 171 §4: asserts RFC-056 §9 criterion 2 literally --
/// `embeddings` non-zero *and equal to the chunk count* -- rather than
/// merely non-zero, which would still pass if only one of the three
/// seeded files had embedded.
#[tokio::test]
async fn embedding_worker_persists_embeddings_through_the_real_dispatch_path() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "mock");
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(MockEmbeddingModel),
        model_id.clone(),
    ));
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(Duration::from_secs(20), "all 3 files indexed", || {
        indexed_count(&ui_catalog) == 3
    })
    .await;
    wait_until(
        Duration::from_secs(20),
        "no jobs left queued (embedding jobs resolved)",
        || job_counts_by_status(&ui_catalog, JobStatus::Queued) == 0,
    )
    .await;

    let embedding_rows: i64 = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM embeddings WHERE model_id = ?1",
            [model_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    let active_chunks: i64 = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM chunks c JOIN files f ON c.file_id = f.file_id \
             WHERE f.source_id = ?1 AND c.chunk_status = 'active'",
            [card.source_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        active_chunks > 0,
        "the seeded documents must have produced at least one chunk"
    );
    assert_eq!(
        embedding_rows, active_chunks,
        "RFC-056 §9 criterion 2: embeddings must be non-zero and equal the chunk count"
    );
    assert_eq!(
        job_counts_by_status(&ui_catalog, JobStatus::Failed),
        0,
        "a working model must not produce any failed jobs"
    );

    handle.abort();
}

/// RFC-036 §16 / RFC-056 §9: a job left `running` by an abrupt exit is
/// reset to `queued` by the existing RFC-018 startup recovery (unchanged
/// by this slice, already running at real app startup) and then picked up
/// by a freshly constructed `Scheduler`'s rehydration pass -- exactly what
/// happens on an actual restart, since a new process always starts with an
/// empty in-memory queue. `check_catalog_integrity` (RFC-018 §16 test 7)
/// confirms no orphaned/partial state resulted from the interruption.
#[tokio::test]
async fn interrupted_running_job_is_recovered_and_completes_after_restart() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 6);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    // Simulate a crash mid-job: force one queued job to `running`, as if
    // the (now-dead) previous session's loop had popped it via `tick()`
    // but never reached `complete`/`fail` before the process died.
    {
        use orbok_db::repo::IndexJobRepository;
        let jobs = IndexJobRepository::new(&ui_catalog);
        let queued = jobs.list_queued(1).unwrap();
        let stuck = queued.first().expect("at least one job was enqueued");
        jobs.set_status(&stuck.job_id, JobStatus::Running).unwrap();
    }
    assert_eq!(job_counts_by_status(&ui_catalog, JobStatus::Running), 1);

    // "Restart": the same recovery step `bootstrap::load_initial_state`
    // runs before any UI or hosting loop exists, against a fresh process.
    let cache_db_path = temp.path().join(orbok_db::CACHE_FILE_NAME);
    let report = orbok_workers::run_startup_recovery(&ui_catalog, &cache_db_path).unwrap();
    assert_eq!(report.jobs_reset, 1);
    assert_eq!(job_counts_by_status(&ui_catalog, JobStatus::Running), 0);

    // A fresh process constructs a fresh `Scheduler` with empty queues --
    // rehydration is what makes the reset-to-queued job reachable again.
    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    wait_until(
        Duration::from_secs(20),
        "all 6 files indexed after recovery",
        || indexed_count(&ui_catalog) == 6,
    )
    .await;

    let integrity = orbok_workers::check_catalog_integrity(&ui_catalog).unwrap();
    assert!(
        integrity.is_clean(),
        "interrupted job must leave no orphaned/partial state: {integrity:?}"
    );

    handle.abort();
}

/// RFC-036 §20.2: a `blocked` row -- the honest state `Scheduler::fail`'s
/// retry branch records when its in-memory push is skipped for lack of
/// room, rather than falsely `queued` -- is recovered by `rehydrate` once
/// room exists, its catalog status corrected back to `queued`. Calls
/// `super::rehydrate` directly (a private fn, reachable from this child
/// module): it is the real function `run_with_context`'s loop calls, not a
/// reimplementation of its logic, matching how `dispatch.rs`'s own unit
/// tests exercise `Scheduler::fail` without going through this module at
/// all -- triggering genuine backpressure through the full application
/// path would need thousands of files against `Scheduler::with_defaults`'s
/// real capacities.
#[test]
fn rehydrate_recovers_a_blocked_job_once_queue_room_exists() {
    use orbok_core::{
        HiddenFilePolicy, IndexMode, JobType, PersistenceMode, SourceType, SymlinkPolicy,
    };
    use orbok_db::repo::{IndexJobRepository, NewSource, SourceRepository};
    use orbok_workers::{IndexJob, JobKind, JobState, QueueCapacity, Scheduler, SchedulerConfig};
    use std::collections::HashSet;

    let catalog = Catalog::open_in_memory().unwrap();
    let source = SourceRepository::new(&catalog)
        .insert(NewSource {
            source_type: SourceType::Directory,
            persistence_mode: PersistenceMode::Persistent,
            display_name: None,
            original_path: "/tmp/rehydrate-blocked-test".to_string(),
            canonical_path: "/tmp/rehydrate-blocked-test".to_string(),
            index_mode: IndexMode::Balanced,
            include_patterns: vec![],
            exclude_patterns: vec![],
            hidden_file_policy: HiddenFilePolicy::Exclude,
            symlink_policy: SymlinkPolicy::Ignore,
            max_file_size_bytes: None,
        })
        .unwrap();

    let capacity = QueueCapacity {
        extract_queue_max: 1,
        ..QueueCapacity::default()
    };
    let mut sched = Scheduler::new(SchedulerConfig {
        capacity,
        ..SchedulerConfig::default()
    });
    let mut known = HashSet::new();
    let jobs = IndexJobRepository::new(&catalog);

    // job_a fills the single extract slot, seeded directly the way a real
    // rehydrate() pass would (catalog row + in-memory copy + `known`).
    let job_a_id = orbok_core::JobId::generate();
    jobs.enqueue_with_priority(
        &job_a_id,
        JobType::Extract,
        Some(&source.source_id),
        None,
        0,
    )
    .unwrap();
    known.insert(job_a_id.clone());
    assert!(sched.load_persisted(IndexJob {
        id: job_a_id.clone(),
        file_id: None,
        source_id: source.source_id.clone(),
        kind: JobKind::ExtractFile,
        priority: JobKind::ExtractFile.default_priority(),
        state: JobState::Pending,
        attempt_count: 0,
        last_error_kind: None,
    }));

    // job_b's retry has nowhere to go while job_a still occupies the
    // queue's one slot -- `sched.fail` records it `blocked` (RFC-036
    // §20.2, verified directly against `Scheduler::fail` in
    // `rfc036_scheduler.rs`).
    let job_b_id = orbok_core::JobId::generate();
    jobs.enqueue_with_priority(
        &job_b_id,
        JobType::Extract,
        Some(&source.source_id),
        None,
        0,
    )
    .unwrap();
    let job_b = IndexJob {
        id: job_b_id.clone(),
        file_id: None,
        source_id: source.source_id.clone(),
        kind: JobKind::ExtractFile,
        priority: JobKind::ExtractFile.default_priority(),
        state: JobState::Pending,
        attempt_count: 0,
        last_error_kind: None,
    };
    sched.fail(job_b, "worker_error", None, &catalog).unwrap();
    assert_eq!(
        jobs.status_of(&job_b_id).unwrap(),
        Some(JobStatus::Blocked),
        "precondition: job_b must be blocked before recovery is attempted"
    );

    // Room now exists: job_a is popped (simulating dispatch), freeing the
    // one extract slot.
    let popped = sched.tick().expect("job_a must still be dispatchable");
    assert_eq!(popped.id, job_a_id);

    super::rehydrate(&mut sched, &catalog, &mut known);

    assert_eq!(
        jobs.status_of(&job_b_id).unwrap(),
        Some(JobStatus::Queued),
        "a recovered blocked row's catalog status must be corrected back to queued"
    );
    assert!(
        known.contains(&job_b_id),
        "a recovered blocked row must be tracked in `known` like any other in-memory job"
    );
    let recovered = sched
        .tick()
        .expect("job_b must be dispatchable again after recovery");
    assert_eq!(recovered.id, job_b_id);
}

/// RFC-037 §14, Task 035 §5.5: a change storm -- `Scanner::scan` calling
/// `IndexJobRepository::enqueue` directly for thousands of files in one
/// pass, all landing as fresh `queued` rows `rehydrate`'s first loop (over
/// `list_queued`, not `list_blocked`) has never seen before -- must not
/// silently lose jobs once the in-memory queue is at capacity.
///
/// Before this test's fix, that first loop unconditionally inserted every
/// row's id into `known` regardless of whether `load_persisted` actually
/// found room, so a job that arrived at the *same* rehydrate pass that
/// filled the queue (not a later one -- `rehydrate_recovers_a_blocked_job_once_queue_room_exists`
/// above only covers a job that was already `blocked` from a prior pass)
/// was marked "already handled" while still sitting `queued` in the
/// catalog with no in-memory copy: every later rehydrate's `known.contains`
/// check would skip it forever, and it would never dispatch. Fixed by only
/// inserting into `known` when `load_persisted` succeeds, and marking the
/// row `blocked` otherwise -- mirroring exactly what `Scheduler::fail`'s
/// retry branch already does for the same "no room" condition, so the
/// existing `list_blocked` recovery loop picks it up unchanged.
///
/// A tiny capacity override reproduces the shape without needing the
/// thousands of real files a full application-level repro would (see the
/// comment on the blocked-job test above for why that test uses the same
/// approach).
#[test]
fn a_change_storm_exceeding_queue_capacity_does_not_lose_jobs() {
    use orbok_core::{
        HiddenFilePolicy, IndexMode, JobStatus, JobType, PersistenceMode, SourceType, SymlinkPolicy,
    };
    use orbok_db::repo::{IndexJobRepository, NewSource, SourceRepository};
    use orbok_workers::{QueueCapacity, Scheduler, SchedulerConfig};
    use std::collections::HashSet;

    let catalog = Catalog::open_in_memory().unwrap();
    let source = SourceRepository::new(&catalog)
        .insert(NewSource {
            source_type: SourceType::Directory,
            persistence_mode: PersistenceMode::Persistent,
            display_name: None,
            original_path: "/tmp/change-storm-test".to_string(),
            canonical_path: "/tmp/change-storm-test".to_string(),
            index_mode: IndexMode::Balanced,
            include_patterns: vec![],
            exclude_patterns: vec![],
            hidden_file_policy: HiddenFilePolicy::Exclude,
            symlink_policy: SymlinkPolicy::Ignore,
            max_file_size_bytes: None,
        })
        .unwrap();

    let capacity = QueueCapacity {
        extract_queue_max: 1,
        ..QueueCapacity::default()
    };
    let mut sched = Scheduler::new(SchedulerConfig {
        capacity,
        ..SchedulerConfig::default()
    });
    let mut known = HashSet::new();
    let jobs = IndexJobRepository::new(&catalog);

    // Both rows land `queued` directly, the way `Scanner::process_file`
    // writes them mid-scan -- neither has ever been seen by `sched` or
    // `known` before this call, unlike the blocked-job test's job_a/job_b.
    let job_a_id = jobs
        .enqueue(JobType::Extract, Some(&source.source_id), None)
        .unwrap();
    let job_b_id = jobs
        .enqueue(JobType::Extract, Some(&source.source_id), None)
        .unwrap();

    super::rehydrate(&mut sched, &catalog, &mut known);

    // Capacity is 1: exactly one of the two must have made it into the
    // in-memory queue.
    let dispatched = sched
        .tick()
        .expect("one of the two jobs must fit in the single extract slot");
    let (dispatched_id, other_id) = if dispatched.id == job_a_id {
        (job_a_id, job_b_id)
    } else {
        (job_b_id, job_a_id)
    };
    assert_eq!(
        jobs.status_of(&dispatched_id).unwrap(),
        Some(JobStatus::Queued),
        "the dispatched job's catalog row is untouched by rehydrate itself"
    );
    assert_eq!(
        jobs.status_of(&other_id).unwrap(),
        Some(JobStatus::Blocked),
        "the job that didn't fit on first sight must be marked blocked, \
         not left queued-but-untracked where it would never be retried"
    );
    assert!(
        !known.contains(&other_id),
        "an id must only enter `known` once it actually has an in-memory copy"
    );

    // Room now exists (the dispatched job was popped above); the same
    // recovery path the blocked-job test proves must reach this one too.
    super::rehydrate(&mut sched, &catalog, &mut known);
    assert_eq!(
        jobs.status_of(&other_id).unwrap(),
        Some(JobStatus::Queued),
        "recovered once room exists, exactly like a retry-caused blocked row"
    );
    let recovered = sched
        .tick()
        .expect("the previously-blocked job must be dispatchable now");
    assert_eq!(recovered.id, other_id);
}

/// `job_is_still_queued` directly -- the exact check the dispatch loop
/// makes before running a popped job (RFC-036 §12.3). Proven at the
/// function level because the integration test below cannot distinguish
/// this fix from the pre-existing graceful degradation a stale job
/// already gets via `FileNotFound`/`SourceNotFound` errors and retry
/// exhaustion: both converge on "no crash, catalog ends up clean" without
/// this check, so that test alone would pass identically with or without
/// it (verified while writing it -- see the review request).
#[test]
fn job_is_still_queued_reflects_the_catalog_row_honestly() {
    use orbok_core::{
        HiddenFilePolicy, IndexMode, JobType, PersistenceMode, SourceType, SymlinkPolicy,
    };
    use orbok_db::repo::{IndexJobRepository, NewSource, SourceRepository};

    let catalog = Catalog::open_in_memory().unwrap();
    let source = SourceRepository::new(&catalog)
        .insert(NewSource {
            source_type: SourceType::Directory,
            persistence_mode: PersistenceMode::Persistent,
            display_name: None,
            original_path: "/tmp/job-is-still-queued-test".to_string(),
            canonical_path: "/tmp/job-is-still-queued-test".to_string(),
            index_mode: IndexMode::Balanced,
            include_patterns: vec![],
            exclude_patterns: vec![],
            hidden_file_policy: HiddenFilePolicy::Exclude,
            symlink_policy: SymlinkPolicy::Ignore,
            max_file_size_bytes: None,
        })
        .unwrap();
    let jobs = IndexJobRepository::new(&catalog);

    let id = orbok_core::JobId::generate();
    jobs.enqueue_with_priority(&id, JobType::Extract, Some(&source.source_id), None, 0)
        .unwrap();
    assert!(
        super::job_is_still_queued(&catalog, &id),
        "a freshly enqueued row is queued"
    );

    jobs.set_status(&id, JobStatus::Canceled).unwrap();
    assert!(
        !super::job_is_still_queued(&catalog, &id),
        "a canceled row is not queued"
    );

    // Deleted entirely -- RFC-036 §12.3's actual production path, source
    // removal cascade-deleting via the FK on `sources`, not a status
    // update.
    SourceRepository::new(&catalog)
        .delete_with_all_data(&source.source_id)
        .unwrap();
    assert!(
        !super::job_is_still_queued(&catalog, &id),
        "a row deleted out from under it is not queued"
    );
}

/// RFC-036 §12.3, RFC-056 Slice 3: removing a source mid-flight -- its
/// `index_jobs` rows cascade-deleted by the FK on `sources`
/// (`bootstrap::remove_source`) -- does not crash or wedge the hosting
/// loop. The dispatch-time freshness check in `scheduler_host.rs` skips
/// any popped job whose catalog row is no longer `queued`, so the loop
/// keeps processing an unrelated source added afterward. (This test alone
/// cannot prove the freshness check specifically did the work -- see
/// `job_is_still_queued_reflects_the_catalog_row_honestly` above for that;
/// this one guards the surrounding system against a real crash/wedge
/// regardless of cause.)
#[tokio::test]
async fn removing_a_source_mid_flight_does_not_crash_or_wedge_the_loop() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let doomed_dir = temp.path().join("doomed");
    seed_markdown_docs(&doomed_dir, 50);
    let (doomed_card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &doomed_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &doomed_card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    // Let the loop actually start discovering/dispatching this source's
    // jobs before removing it out from under it -- a genuine race, not a
    // removal before anything existed to race with.
    wait_until(
        Duration::from_secs(20),
        "at least one job exists for the doomed source",
        || non_scan_job_count(&ui_catalog) > 0,
    )
    .await;

    bootstrap::remove_source(
        &ui_catalog,
        &bootstrap::cache_service(&context).unwrap(),
        doomed_card.source_id.as_str(),
    )
    .unwrap();

    // Prove the loop is still alive and functioning: a second, unrelated
    // source added afterward is indexed normally. Robust to how far the
    // doomed source got before removal -- the cascade delete removes any
    // of its already-`indexed` `files` rows too, so they cannot inflate
    // this count.
    let survivor_dir = temp.path().join("survivor");
    seed_markdown_docs(&survivor_dir, 3);
    let (survivor_card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &survivor_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &survivor_card.source_id).unwrap();

    wait_until(
        Duration::from_secs(20),
        "the survivor source's 3 files are indexed",
        || indexed_count(&ui_catalog) == 3,
    )
    .await;

    let doomed_rows: i64 = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM sources WHERE source_id = ?1",
            [doomed_card.source_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(doomed_rows, 0, "the removed source's row must be gone");

    let integrity = orbok_workers::check_catalog_integrity(&ui_catalog).unwrap();
    assert!(
        integrity.is_clean(),
        "a source removed mid-flight must leave no orphaned/partial state: {integrity:?}"
    );

    handle.abort();
}

async fn index_via_background_loop(
    context: &RuntimeContext,
    ui_catalog: &Catalog,
    file_count: u64,
) {
    let loop_catalog = bootstrap::open_catalog(context).unwrap();
    let loop_cache = bootstrap::cache_service(context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)
    wait_until(
        Duration::from_secs(90),
        &format!("all {file_count} files indexed"),
        || indexed_count(ui_catalog) == file_count,
    )
    .await;
    handle.abort();
}

/// Baseline: how long the background loop alone takes to index 300 files
/// with no concurrent catalog access, for comparison against the
/// concurrent-search measurement below (HANDOFF §3.2).
#[tokio::test]
async fn background_indexing_baseline_with_no_concurrent_access() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 300);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let start = Instant::now();
    index_via_background_loop(&context, &ui_catalog, 300).await;
    println!(
        "background indexing, 300 files, no concurrent access: {:?}",
        start.elapsed()
    );
}

/// HANDOFF §3.2: measure whether a concurrent UI search is stalled by the
/// hosting loop's own catalog operations while it is actively indexing --
/// and, since both connections contend at the SQLite level, whether
/// sustained concurrent access instead slows *indexing* down.
///
/// RFC-061 §2b (2026-09-10): this comment previously said `catalog.rs` sets
/// no `busy_timeout`, so a contended write returned an immediate `Err`. That
/// was false and it is the origin of the claim -- rusqlite calls
/// `sqlite3_busy_timeout(db, 5000)` on every open (`catalog.rs:24-28`), so a
/// loser waits up to 5 s. It propagated from here into the external audit's
/// S-04, RFC-061 §1, and HANDOFF-061 before anyone read the library.
/// Reported, not gated on a strict threshold -- per the handoff, a
/// measurable regression is a finding to report, not something to work
/// around speculatively in this slice.
///
/// Review 171 §3: Slice 1's version of this test passed `None` for
/// `embedding_parts`, so the loop's own work was extract/chunk only -- too
/// fast (whole 300-file run in ~1.1s) to create a meaningful contention
/// window, leaving HANDOFF §3.2's question unanswered through two more
/// slices ("re-run that measurement in Slice 2 with embedding's ~144ms
/// per document in the loop", Review 164 §3). `SlowEmbeddingModel` puts
/// that realistic per-document cost in the loop so the question is
/// finally asked against something slow enough to matter.
/// `flavor = "multi_thread"`: the background loop and the search-sampling
/// loop must run on genuinely separate OS threads for
/// `SlowEmbeddingModel`'s `std::thread::sleep` to block only the loop's
/// own work rather than starving the search task outright on a
/// single-threaded executor -- the same pattern `model_delivery.rs`'s
/// tests already use where genuine concurrency matters.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_latency_while_background_indexing_is_running() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();

    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 300);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "slow");
    let embedding_parts = Some(EmbeddingWorkerParts::for_test(
        Box::new(SlowEmbeddingModel),
        model_id,
    ));
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(embedding_parts),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx); // never drained in tests: sends must fail-fast, not block (see report_health's comment)

    let search_catalog = bootstrap::open_catalog(&context).unwrap();
    let mut latencies = Vec::new();
    let overall_start = Instant::now();
    // Loop until every job -- Scan, Extract, Chunk, and (this test's whole
    // point) Embedding -- has reached a terminal state, not merely until
    // `indexed_count` hits 300: `indexed` is set at the chunk stage,
    // before embedding even starts (RFC-008 §19's job is a separate,
    // later queue entry), so gating on it alone would let this loop exit
    // before `SlowEmbeddingModel`'s sleeps ever ran -- exactly the gap
    // that made the first cut of this fix measure ~1.1s, identical to the
    // no-embedding baseline, despite the slow model being wired in.
    //
    // RFC-061 §3: this used to wrap the loop in
    // `tokio::time::timeout(Duration::from_secs(300))` and read
    // `overall_start.elapsed()` *after* `.await` returned -- so on a
    // timeout the reading was ~300s by construction, not a measurement.
    // Two Windows runs two days apart reported 300.0358954s and
    // 300.037572s, two milliseconds apart: a ceiling, not variance. Gone
    // uncensored, the same shape as `background_indexing_baseline_with_no_concurrent_access`
    // above it: drain to completion and read `elapsed()` once the loop
    // actually exits. The timeout stays only as a generous hang-detector
    // (an hour -- can only fire on a genuine wedge, never on realistic
    // indexing time for 300 files) so a real deadlock still fails the test
    // instead of hanging CI forever; it is no longer what the reported
    // number comes from.
    //
    // 300 files * ~144ms/doc of simulated embedding cost alone is ~43s,
    // serialized through the loop's one-job-at-a-time dispatch; measured
    // ~45s locally, in isolation. Windows CI's worker threads share the
    // runner with every other test in the same binary running concurrently
    // (`cargo test` doesn't serialize test functions) -- the same
    // cross-platform I/O/scheduling variance Review 162 §2.2 already found
    // for scanning -- which is real variance this reading should reflect,
    // not something to hide behind a ceiling.
    tokio::time::timeout(Duration::from_secs(3600), async {
        while job_counts_by_status(&ui_catalog, JobStatus::Queued) > 0 {
            let start = Instant::now();
            let _ = bootstrap::run_search(
                &search_catalog,
                None,
                None,
                "install",
                orbok_search::SearchMode::Auto,
                20,
                orbok_core::SearchScope::default(),
            );
            latencies.push(start.elapsed());
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect(
        "300 files did not finish indexing within an hour while a concurrent search ran \
         every 10ms -- this is a hang, not a slow measurement; see HANDOFF §3.2",
    );
    let overall = overall_start.elapsed();
    handle.abort();

    let max = latencies.iter().max().copied().unwrap_or_default();
    let sum: Duration = latencies.iter().sum();
    let avg = sum
        .checked_div(latencies.len().max(1) as u32)
        .unwrap_or_default();
    println!(
        "300 files indexed with a ~144ms/doc simulated embedding cost and concurrent \
         search sampling every 10ms: total {overall:?} ({} search samples, avg {avg:?}, \
         max {max:?} per search) -- HANDOFF §3.2",
        latencies.len()
    );

    // §3.2b (HANDOFF-056, Review 172 §3): settle what the during-indexing
    // average actually is. The loop above only exits once every job is
    // terminal, and the background task is now stopped, so this samples
    // the identical search against a full catalog with no concurrent
    // writes. If this stays near the during-indexing average, the cost is
    // catalog size, not contention; if it falls back toward Slice 1's
    // ~270µs no-embedding baseline, the concurrent writes during indexing
    // are the real cost.
    let post_indexing_latencies: Vec<Duration> = (0..20)
        .map(|_| {
            let start = Instant::now();
            let _ = bootstrap::run_search(
                &search_catalog,
                None,
                None,
                "install",
                orbok_search::SearchMode::Auto,
                20,
                orbok_core::SearchScope::default(),
            );
            start.elapsed()
        })
        .collect();
    let post_max = post_indexing_latencies
        .iter()
        .max()
        .copied()
        .unwrap_or_default();
    let post_sum: Duration = post_indexing_latencies.iter().sum();
    let post_avg = post_sum
        .checked_div(post_indexing_latencies.len().max(1) as u32)
        .unwrap_or_default();
    println!(
        "post-indexing (full catalog, no concurrent writes), {} search samples: \
         avg {post_avg:?}, max {post_max:?} -- compare against the during-indexing \
         figure above to settle §3.2b",
        post_indexing_latencies.len()
    );
}

// ── Task 034 §6 (audit P-02): health-report throttling ─────────────────

// `should_report_health` must allow the first report (no prior report to
// throttle against), then throttle a second call within the interval, then
// allow another once the interval has genuinely elapsed. Deterministic --
// no real scheduler loop or background task, a short interval and a real
// sleep are enough.
#[test]
fn should_report_health_throttles_then_recovers() {
    use super::{HEALTH_REPORT_MIN_INTERVAL, should_report_health};
    let interval = Duration::from_millis(20);

    assert!(
        should_report_health(None, interval),
        "the first report must never be throttled"
    );

    let just_reported = Instant::now();
    assert!(
        !should_report_health(Some(just_reported), interval),
        "a report immediately after the last one must be throttled"
    );

    std::thread::sleep(Duration::from_millis(30));
    assert!(
        should_report_health(Some(just_reported), interval),
        "a report must be allowed again once the interval has elapsed"
    );

    // Sanity: the production constant is a real, positive interval, not
    // zero (which would make throttling a no-op).
    assert!(HEALTH_REPORT_MIN_INTERVAL > Duration::ZERO);
}

// ── RFC-059 Amendment 2 §2b, criterion 10: the extraction-cache bound at idle ──

/// Write one `ExtractSegments` entry over a real file named `name` under
/// `temp/cached/`, returning its canonical path -- localcache stores the
/// canonical form (macOS's `/var` is a symlink to `/private/var`).
fn add_extraction_cache_entry(
    temp: &Path,
    context: &RuntimeContext,
    catalog: &Catalog,
    name: &str,
) -> std::path::PathBuf {
    let cache = bootstrap::cache_service(context).unwrap();
    let ns = orbok_cache::OrbokCacheNamespace::ExtractSegments;
    let engine = cache
        .engine::<Vec<u8>>(catalog, &ns, ns.default_engine_options())
        .unwrap();
    let dir = temp.join("cached");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, format!("cached text for {name}")).unwrap();
    let path = std::fs::canonicalize(&path).unwrap();
    engine.set(&path, &b"payload".to_vec()).unwrap();
    path
}

/// Seed `count` entries with staggered last-use times (entry `i` at unix
/// second `i + 1`), returning canonical paths oldest first. The backdating
/// is raw SQL on the cache file -- test setup only, the same precedent as
/// `orbok-workers`' `rfc059_cache_lifetime.rs`; the production trim uses
/// localcache's public API (Review 214 §2). Each update is asserted to hit
/// exactly one row, so a path mismatch fails here rather than silently
/// leaving every entry tied.
///
/// Task 141 / Task 145 §4: localcache 0.26.2's schema v6 renamed the
/// column this writes to -- `last_accessed_at` (unix seconds) is now
/// `last_used_us` (unix microseconds; schema-dumped directly from a fresh
/// 0.26.2 database, not assumed). `CacheEntryMeta::last_accessed_at`, the
/// *public* field `extraction_cache_paths`/`trim_engine_namespace_to`
/// read, kept its old name and unit -- only this raw-SQL write needed to
/// change.
fn seed_extraction_cache(
    temp: &Path,
    context: &RuntimeContext,
    catalog: &Catalog,
    count: usize,
) -> Vec<std::path::PathBuf> {
    let paths: Vec<_> = (0..count)
        .map(|i| add_extraction_cache_entry(temp, context, catalog, &format!("cached-{i}.md")))
        .collect();
    let raw = rusqlite::Connection::open(temp.join(orbok_db::CACHE_FILE_NAME)).unwrap();
    let ns = orbok_cache::OrbokCacheNamespace::ExtractSegments.as_namespace();
    for (i, path) in paths.iter().enumerate() {
        let updated = raw
            .execute(
                "UPDATE files SET last_used_us = ?1 WHERE namespace = ?2 AND path = ?3",
                rusqlite::params![(i + 1) as i64 * 1_000_000, ns, path.to_string_lossy()],
            )
            .unwrap();
        assert_eq!(updated, 1, "backdating must match exactly one cache row");
    }
    paths
}

fn extraction_cache_paths(context: &RuntimeContext, catalog: &Catalog) -> Vec<std::path::PathBuf> {
    let cache = bootstrap::cache_service(context).unwrap();
    let ns = orbok_cache::OrbokCacheNamespace::ExtractSegments;
    let engine = cache
        .engine::<Vec<u8>>(catalog, &ns, ns.default_engine_options())
        .unwrap();
    let mut paths: Vec<_> = engine
        .list_entries()
        .unwrap()
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    paths.sort();
    paths
}

/// RFC-059 criterion 10, first half: with more than the cap in the
/// extraction cache and nothing indexing, the idle loop trims to the cap,
/// least recently accessed first -- once per transition to idle, not once
/// per poll. The second check is stronger than "a later idle poll evicts
/// nothing" (which a re-trim at the cap would also satisfy): it grows the
/// cache past the cap again with no job dispatched in between, and asserts
/// several polls later that the extra entry is still there.
#[tokio::test]
async fn idle_loop_trims_extraction_cache_to_cap_once_per_transition() {
    const CAP: usize = 3;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let seeded = seed_extraction_cache(temp.path(), &context, &ui_catalog, CAP + 2);

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(super::IDLE_TRIM_CAP_OVERRIDE.scope(
        CAP,
        run_with_context(
            loop_catalog,
            loop_cache,
            super::EmbeddingSource::fixed(None),
            true,
            true,
            no_resource_signals(),
            tx,
            None,
        ),
    ));
    drop(rx);

    wait_until(
        Duration::from_secs(10),
        "extraction cache trimmed to the cap at idle",
        || extraction_cache_paths(&context, &ui_catalog).len() == CAP,
    )
    .await;
    let mut expected = seeded[2..].to_vec();
    expected.sort();
    assert_eq!(
        extraction_cache_paths(&context, &ui_catalog),
        expected,
        "the two least recently accessed entries must be the ones evicted"
    );

    add_extraction_cache_entry(temp.path(), &context, &ui_catalog, "after-trim.md");
    tokio::time::sleep(super::IDLE_POLL * 4).await;
    assert_eq!(
        extraction_cache_paths(&context, &ui_catalog).len(),
        CAP + 1,
        "no second trim without a transition: the loop must trim once per \
         transition to idle, not on every idle poll"
    );
    handle.abort();
}

/// RFC-059 criterion 10, second half -- the one to break deliberately: with
/// an index job pending, nothing is evicted however many entries are
/// present. Background indexing starts disabled, the deterministic form of
/// "pending": `pause` rewrites the queued job to `paused`, `tick()` returns
/// `None` on every poll, and the loop sits in its idle branch the whole time
/// with the job still unfinished in `index_jobs`. That is exactly the state
/// in which HANDOFF-059 Slice 6 §2's "second `None` means idle" placement
/// would trim. Once the job leaves the queue, the next idle poll trims.
#[tokio::test]
async fn pending_index_job_blocks_the_idle_trim_until_it_leaves_the_queue() {
    use orbok_core::{
        FileStatus, HiddenFilePolicy, IndexMode, JobType, PersistenceMode, SourceType,
        SymlinkPolicy,
    };
    use orbok_db::repo::{
        FileRepository, IndexJobRepository, NewFile, NewSource, ObservedMetadata, SourceRepository,
    };
    const CAP: usize = 3;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    seed_extraction_cache(temp.path(), &context, &ui_catalog, CAP + 2);

    // One Extract job for a file that does not exist on disk
    // (`index_jobs.file_id` references `files`, so the catalog row is real).
    let missing = temp.path().join("never-written.md");
    let source = SourceRepository::new(&ui_catalog)
        .insert(NewSource {
            source_type: SourceType::Directory,
            persistence_mode: PersistenceMode::Persistent,
            display_name: None,
            original_path: temp.path().to_string_lossy().to_string(),
            canonical_path: temp.path().to_string_lossy().to_string(),
            index_mode: IndexMode::Balanced,
            include_patterns: vec![],
            exclude_patterns: vec![],
            hidden_file_policy: HiddenFilePolicy::Exclude,
            symlink_policy: SymlinkPolicy::Ignore,
            max_file_size_bytes: None,
        })
        .unwrap();
    let file = FileRepository::new(&ui_catalog)
        .insert(NewFile {
            source_id: source.source_id.clone(),
            original_path: missing.to_string_lossy().to_string(),
            canonical_path: missing.to_string_lossy().to_string(),
            display_path: "never-written.md".into(),
            extension: Some("md".into()),
            metadata: ObservedMetadata {
                file_size_bytes: 0,
                modified_at: None,
                platform_file_key: None,
                content_hash: None,
            },
            status: FileStatus::Discovered,
        })
        .unwrap();
    let jobs = IndexJobRepository::new(&ui_catalog);
    jobs.enqueue(
        JobType::Extract,
        Some(&source.source_id),
        Some(&file.file_id),
    )
    .unwrap();
    let job_id = jobs.list_queued(10).unwrap()[0].job_id.clone();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(super::IDLE_TRIM_CAP_OVERRIDE.scope(
        CAP,
        run_with_context(
            loop_catalog,
            loop_cache,
            super::EmbeddingSource::fixed(None),
            false,
            true,
            no_resource_signals(),
            tx,
            None,
        ),
    ));
    drop(rx);

    wait_until(Duration::from_secs(10), "the queued job paused", || {
        matches!(jobs.status_of(&job_id), Ok(Some(JobStatus::Paused)))
    })
    .await;
    tokio::time::sleep(super::IDLE_POLL * 5).await;
    assert_eq!(
        extraction_cache_paths(&context, &ui_catalog).len(),
        CAP + 2,
        "with an index job pending, the idle loop must evict nothing"
    );

    jobs.set_status(&job_id, JobStatus::Canceled).unwrap();
    wait_until(
        Duration::from_secs(10),
        "extraction cache trimmed once the pending job left the queue",
        || extraction_cache_paths(&context, &ui_catalog).len() == CAP,
    )
    .await;
    handle.abort();
}

// ── Task 055: an installed model takes effect ─────────────────────────

/// Active chunks with no active embedding under `model_id` -- the
/// quantity Task 055's backfill exists to drive to zero.
fn chunks_without_embedding(catalog: &Catalog, model_id: &ModelId) -> i64 {
    catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM chunks c WHERE c.chunk_status = 'active' \
             AND NOT EXISTS (SELECT 1 FROM embeddings e WHERE e.chunk_id = c.chunk_id \
             AND e.model_id = ?1 AND e.status = 'active')",
            [model_id.as_str()],
            |row| row.get(0),
        )
        .unwrap()
}

/// Index `count` markdown files with **no** model, until every embedding
/// job has failed terminally as `model_missing` -- the ordinary first run
/// Task 055 §0 describes (folders added before the model is installed).
async fn index_without_a_model(context: &RuntimeContext, temp: &Path, count: usize) -> Catalog {
    let ui_catalog = bootstrap::open_catalog(context).unwrap();
    let source_dir = temp.join("source");
    seed_markdown_docs(&source_dir, count);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(context).unwrap(),
        bootstrap::cache_service(context).unwrap(),
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    wait_until(Duration::from_secs(20), "every file indexed", || {
        indexed_count(&ui_catalog) == count as u64
    })
    .await;
    wait_until(
        Duration::from_secs(20),
        "every embedding job failed as model_missing",
        || {
            ui_catalog
                .lock()
                .query_row(
                    "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'embedding' \
                     AND status = 'failed' AND error_category = 'model_missing'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap()
                == count as i64
        },
    )
    .await;
    handle.abort();
    let _ = handle.await;
    ui_catalog
}

/// Task 055 §2 test 1 / test 3: documents indexed before a model existed
/// get embeddings once the host holds one -- here, a host started with a
/// model on a catalog whose chunks have none, without any file changing.
#[tokio::test]
async fn a_host_started_with_a_model_embeds_documents_indexed_without_one() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = index_without_a_model(&context, temp.path(), 3).await;

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "mock");
    assert!(
        chunks_without_embedding(&ui_catalog, &model_id) > 0,
        "fixture: the chunks start with no embeddings"
    );
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        bootstrap::cache_service(&context).unwrap(),
        super::EmbeddingSource::fixed(Some(EmbeddingWorkerParts::for_test(
            Box::new(MockEmbeddingModel),
            model_id.clone(),
        ))),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    wait_until(
        Duration::from_secs(10),
        "every active chunk has an active embedding, with no file changed",
        || chunks_without_embedding(&ui_catalog, &model_id) == 0,
    )
    .await;
    handle.abort();
}

/// Task 055 §2 test 1, in the form §0 describes: the host starts with no
/// model, the files are indexed, and a model is installed mid-session. Only
/// `EmbeddingModelChanged` arrives -- no file changes, no restart -- and every
/// active chunk must end up with an active embedding.
#[tokio::test]
async fn a_model_installed_mid_session_embeds_documents_indexed_before_it() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let model_id = register_mock_model(&ui_catalog, "mock");
    let resolver_model_id = model_id.clone();
    let resolver: super::EmbeddingResolver = std::sync::Arc::new(move || {
        Some(EmbeddingWorkerParts::for_test(
            Box::new(MockEmbeddingModel),
            resolver_model_id.clone(),
        ))
    });
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(&context).unwrap(),
        bootstrap::cache_service(&context).unwrap(),
        super::EmbeddingSource::resolving(None, resolver),
        true,
        true,
        signal_rx,
        tx,
        None,
    ));
    drop(rx);

    wait_until(
        Duration::from_secs(20),
        "every embedding job failed as model_missing before the install",
        || {
            ui_catalog
                .lock()
                .query_row(
                    "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'embedding' \
                     AND status = 'failed' AND error_category = 'model_missing'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap()
                == 3
        },
    )
    .await;
    assert!(chunks_without_embedding(&ui_catalog, &model_id) > 0);

    signal_tx
        .try_send(ResourceObservation::EmbeddingModelChanged)
        .unwrap();
    wait_until(
        Duration::from_secs(10),
        "every active chunk has an active embedding after a mid-session install",
        || chunks_without_embedding(&ui_catalog, &model_id) == 0,
    )
    .await;
    handle.abort();
}

/// Task 055 §2 test 2: the backfill is idempotent -- a file with an
/// unfinished embedding job is not queued again.
#[tokio::test]
async fn embedding_backfill_enqueues_nothing_the_second_time() {
    use orbok_db::repo::IndexJobRepository;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = index_without_a_model(&context, temp.path(), 3).await;
    let model_id = register_mock_model(&catalog, "mock");
    let jobs = IndexJobRepository::new(&catalog);
    assert_eq!(
        jobs.enqueue_embedding_backfill(&model_id).unwrap(),
        3,
        "one job per file whose chunks lack embeddings"
    );
    assert_eq!(
        jobs.enqueue_embedding_backfill(&model_id).unwrap(),
        0,
        "the queued jobs from the first run must suppress a second"
    );
}

/// Task 057 §3 test 4: when the host cannot load a model after
/// `EmbeddingModelChanged`, the UI is told exactly once.
#[tokio::test]
async fn a_model_the_host_cannot_load_is_reported_once() {
    use futures::StreamExt as _;
    use orbok_ui::notice::UserNotice;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let resolver: super::EmbeddingResolver = std::sync::Arc::new(|| None);
    let (mut signal_tx, signal_rx) = resource_signal_channel();
    let (tx, mut rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(&context).unwrap(),
        bootstrap::cache_service(&context).unwrap(),
        super::EmbeddingSource::resolving(None, resolver),
        true,
        true,
        signal_rx,
        tx,
        None,
    ));
    signal_tx
        .try_send(ResourceObservation::EmbeddingModelChanged)
        .unwrap();

    // Two halves with different shapes, because they ask different questions.
    // "The notice arrives" is an event: wait for it, with a deadline far past
    // any honest latency (it arrives after one `IDLE_POLL`, ~300 ms), so a
    // stalled runner is slow rather than wrong. A fixed 3 s observation here
    // -- what this test used to do -- reads "nothing arrived in the window" as
    // "nothing was sent" whenever the single-threaded runtime stalls for 3 s,
    // a stall that makes the timer and the notice ready together and lets
    // `select!` pick the timer (a Windows CI failure, `left: 0`).
    let is_the_notice = |message: &orbok_ui::Message| -> bool {
        match message {
            orbok_ui::Message::ShowNoticeWithAction {
                notice: UserNotice::ModelCouldNotBeLoaded,
                action,
            } => {
                assert!(
                    matches!(**action, orbok_ui::Message::RetryModelLoad),
                    "Task 060: its Try again loads the model again"
                );
                true
            }
            _ => false,
        }
    };
    let first = tokio::time::timeout(Duration::from_secs(30), async {
        while let Some(message) = rx.next().await {
            if is_the_notice(&message) {
                return true;
            }
        }
        false
    })
    .await;
    assert!(
        matches!(first, Ok(true)),
        "a model the host cannot load must be reported to the UI"
    );

    // "...and only once" is an absence, which can only be shown over a window
    // -- but measured from the first notice, so the window is always about ten
    // idle polls of repeat-watching however long the first one took.
    let mut repeats = 0;
    let window = tokio::time::sleep(Duration::from_secs(3));
    tokio::pin!(window);
    loop {
        tokio::select! {
            () = &mut window => break,
            message = rx.next() => match message {
                Some(message) if is_the_notice(&message) => repeats += 1,
                Some(_) => {}
                None => break,
            },
        }
    }
    handle.abort();
    assert_eq!(
        repeats, 0,
        "one failed load produces one notice, not one per poll"
    );
}

// ── Task 056: a job whose extracted text is gone re-extracts ───────────

/// Run the host with a mock model over `context` until `done` holds.
async fn run_host_until(
    context: &RuntimeContext,
    model_id: &ModelId,
    what: &str,
    mut done: impl FnMut() -> bool,
) {
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(context).unwrap(),
        bootstrap::cache_service(context).unwrap(),
        super::EmbeddingSource::fixed(Some(EmbeddingWorkerParts::for_test(
            Box::new(MockEmbeddingModel),
            model_id.clone(),
        ))),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    wait_until(Duration::from_secs(20), what, &mut done).await;
    handle.abort();
    let _ = handle.await;
}

/// Task 056 §3 test 1: after "Clear extracted text", documents whose
/// embeddings are gone get them back. The backfill queues embedding jobs;
/// each finds no extracted text and must re-queue extraction rather than
/// succeed with nothing written.
#[tokio::test]
async fn documents_embed_again_after_extracted_text_was_cleared() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();
    let model_id = register_mock_model(&ui_catalog, "mock");

    run_host_until(
        &context,
        &model_id,
        "the first indexing embeds every chunk",
        || {
            indexed_count(&ui_catalog) == 3
                && chunks_without_embedding(&ui_catalog, &model_id) == 0
                && job_counts_by_status(&ui_catalog, JobStatus::Queued) == 0
                && job_counts_by_status(&ui_catalog, JobStatus::Running) == 0
        },
    )
    .await;

    // The same function the Storage view's "Clear extracted text" calls.
    bootstrap::clean_temporary_extraction(
        &ui_catalog,
        &bootstrap::cache_service(&context).unwrap(),
    )
    .unwrap();
    ui_catalog
        .lock()
        .execute("DELETE FROM embeddings", [])
        .unwrap();
    assert!(chunks_without_embedding(&ui_catalog, &model_id) > 0);

    run_host_until(
        &context,
        &model_id,
        "every active chunk is embedded again after the extracted text was cleared",
        || chunks_without_embedding(&ui_catalog, &model_id) == 0,
    )
    .await;
    // Passing for the right reason: the embedding jobs reported the miss and
    // extraction ran again, rather than the text surviving the clear.
    assert!(
        failed_with_category(&ui_catalog, "embedding", "extraction_cache_missing") > 0,
        "the backfilled embedding jobs must have failed as extraction_cache_missing"
    );
    assert!(
        succeeded_extractions(&ui_catalog) > 3,
        "extraction must have run again after the clear"
    );
}

fn failed_with_category(catalog: &Catalog, job_type: &str, category: &str) -> i64 {
    catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM index_jobs WHERE job_type = ?1 AND status = 'failed' \
             AND error_category = ?2",
            [job_type, category],
            |row| row.get(0),
        )
        .unwrap()
}

fn succeeded_extractions(catalog: &Catalog) -> i64 {
    catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM extraction_records WHERE status = 'succeeded'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

fn nothing_unfinished(catalog: &Catalog) -> bool {
    job_counts_by_status(catalog, JobStatus::Queued) == 0
        && job_counts_by_status(catalog, JobStatus::Running) == 0
        && job_counts_by_status(catalog, JobStatus::Blocked) == 0
}

/// Task 056 §3 test 2: a chunk job whose extracted text is gone leads to a
/// re-extraction and ends with active chunks -- never `parser_error`.
#[tokio::test]
async fn a_chunk_job_with_its_extracted_text_gone_re_extracts() {
    use orbok_db::repo::IndexJobRepository;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 1);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();
    let model_id = register_mock_model(&ui_catalog, "mock");
    run_host_until(
        &context,
        &model_id,
        "the file is indexed and embedded",
        || {
            indexed_count(&ui_catalog) == 1
                && chunks_without_embedding(&ui_catalog, &model_id) == 0
                && nothing_unfinished(&ui_catalog)
        },
    )
    .await;

    bootstrap::clean_temporary_extraction(
        &ui_catalog,
        &bootstrap::cache_service(&context).unwrap(),
    )
    .unwrap();
    let file_id: String = ui_catalog
        .lock()
        .query_row("SELECT file_id FROM files", [], |row| row.get(0))
        .unwrap();
    let source_id = orbok_core::SourceId::from_string(card.source_id.clone());
    IndexJobRepository::new(&ui_catalog)
        .enqueue(
            orbok_core::JobType::Chunk,
            Some(&source_id),
            Some(&orbok_core::FileId::from_string(file_id)),
        )
        .unwrap();

    run_host_until(
        &context,
        &model_id,
        "the chain re-extracts and settles",
        || succeeded_extractions(&ui_catalog) == 2 && nothing_unfinished(&ui_catalog),
    )
    .await;
    assert_eq!(
        failed_with_category(&ui_catalog, "chunk", "parser_error"),
        0,
        "a missing cache entry is not a parser error"
    );
    assert_eq!(
        failed_with_category(&ui_catalog, "chunk", "extraction_cache_missing"),
        1
    );
    let active_chunks: i64 = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM chunks WHERE chunk_status = 'active'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(active_chunks > 0, "the chain ends with chunks present");
    assert_eq!(chunks_without_embedding(&ui_catalog, &model_id), 0);
}

/// Task 056 §3 test 3 (Review 232's loop guard): a cache that never keeps
/// what extraction writes produces a bounded number of jobs -- one extra
/// extraction -- and a terminal `extraction_cache_unavailable`.
///
/// **The host runs on its own thread and runtime, and this test polls
/// synchronously.** Without the guard the chain re-queues forever with no
/// real await, so a host sharing the test's runtime starves the timeout and
/// the test hangs instead of failing -- observed when the guard was mutated
/// out. On a detached thread, a regression fails at the deadline; the thread
/// is left to the end of the test process, since a loop that never yields
/// cannot be aborted.
#[test]
fn a_cache_that_keeps_nothing_stops_after_one_re_extraction() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 1);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let host_context = context.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let (tx, _rx) = futures::channel::mpsc::channel(64);
            super::ERASE_EXTRACTED_TEXT_AFTER_EXTRACTION
                .scope(
                    (),
                    run_with_context(
                        bootstrap::open_catalog(&host_context).unwrap(),
                        bootstrap::cache_service(&host_context).unwrap(),
                        super::EmbeddingSource::fixed(None),
                        true,
                        true,
                        no_resource_signals(),
                        tx,
                        None,
                    ),
                )
                .await;
        });
    });

    // The verdict is the extraction count, checked on every poll: an
    // unguarded chain re-extracts again and again, so a third extraction
    // fails at once, however fast or slow the machine. The deadline is only
    // a backstop for a host that never finishes at all. It used to be a
    // 20 s verdict, and failed on a loaded Windows runner (CI run
    // 35173241129) with 1 extraction -- the setup's own -- that is, before
    // the host had done any work, not after it had looped.
    let deadline = Instant::now() + Duration::from_secs(300);
    while !(failed_with_category(&ui_catalog, "chunk", "extraction_cache_unavailable") == 1
        && nothing_unfinished(&ui_catalog))
    {
        let extractions = succeeded_extractions(&ui_catalog);
        assert!(
            extractions <= 2,
            "unbounded: {extractions} extractions -- the original plus more than one \
             re-extraction"
        );
        assert!(
            Instant::now() < deadline,
            "backstop: the host did not finish within 300 s (extractions so far: \
             {extractions}); this is a hang, not the loop guard's verdict"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let settled = non_scan_job_count(&ui_catalog);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(
        non_scan_job_count(&ui_catalog),
        settled,
        "the job count must stop growing"
    );
    assert_eq!(
        succeeded_extractions(&ui_catalog),
        2,
        "bounded: the original extraction plus exactly one re-extraction"
    );
    assert_eq!(
        failed_with_category(&ui_catalog, "chunk", "extraction_cache_missing"),
        1
    );
}

/// Review 232 §2's amendment: a file repaired once is repairable again in
/// the same session -- clear, rebuild successfully, clear again, and the
/// second clear is repaired too rather than declared unavailable.
#[tokio::test]
async fn a_second_clear_in_the_same_session_is_repaired_too() {
    use orbok_db::repo::IndexJobRepository;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let cache = bootstrap::cache_service(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 2);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();
    let model_id = register_mock_model(&ui_catalog, "mock");

    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(&context).unwrap(),
        bootstrap::cache_service(&context).unwrap(),
        super::EmbeddingSource::fixed(Some(EmbeddingWorkerParts::for_test(
            Box::new(MockEmbeddingModel),
            model_id.clone(),
        ))),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    let settled_and_embedded = || {
        indexed_count(&ui_catalog) == 2
            && chunks_without_embedding(&ui_catalog, &model_id) == 0
            && nothing_unfinished(&ui_catalog)
    };
    wait_until(
        Duration::from_secs(20),
        "first indexing",
        settled_and_embedded,
    )
    .await;

    for round in 1..=2 {
        bootstrap::clean_temporary_extraction(&ui_catalog, &cache).unwrap();
        ui_catalog
            .lock()
            .execute("DELETE FROM embeddings", [])
            .unwrap();
        IndexJobRepository::new(&ui_catalog)
            .enqueue_embedding_backfill(&model_id)
            .unwrap();
        wait_until(
            Duration::from_secs(20),
            &format!("clear #{round} in the same session is repaired"),
            settled_and_embedded,
        )
        .await;
    }
    handle.abort();
    assert_eq!(
        failed_with_category(&ui_catalog, "embedding", "extraction_cache_unavailable"),
        0,
        "a legitimate second clear must not be declared unavailable"
    );
}

/// Task 108 §2.1: a folder card follows preparation as it happens. Add a
/// folder of three files through the same functions the router uses, run the
/// hosted scheduler, and feed every message it sends to the UI state. The
/// card must reach "Ready 3" with no Prepare again and no restart.
#[tokio::test]
async fn a_folder_card_follows_preparation_without_a_restart() {
    use orbok_ui::AppState;
    use orbok_ui::state::Message;

    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let mut state = AppState::default();
    state.update(&Message::SourceAdded(card));
    // What the router does right after it queues the scan.
    state.update(&Message::SourceCardsRefreshed(
        bootstrap::get_sources(&ui_catalog).unwrap(),
    ));
    assert_eq!(
        state.sources[0].state_label_key(),
        orbok_ui::i18n::MessageKey::SourceStatePreparing,
        "while its jobs are queued, the card says Preparing"
    );

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, mut rx) = futures::channel::mpsc::channel(256);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));

    // Two questions, asked separately (the shape of Task 101's fix). A fixed
    // wall-time window cannot tell "the card never followed" from "the card
    // has not been told yet" on a loaded runner, so the first wait is for the
    // *state* -- preparation is finished in the catalog -- with a generous
    // deadline, feeding the window every message as it arrives.
    let source_id = orbok_core::SourceId::from_string(state.sources[0].source_id.clone());
    let unfinished = || {
        orbok_db::repo::IndexJobRepository::new(&ui_catalog)
            .count_unfinished_for_source(&source_id)
            .unwrap()
    };
    let start = Instant::now();
    while indexed_count(&ui_catalog) != 3 || unfinished() != 0 {
        while let Ok(message) = rx.try_recv() {
            state.update(&message);
        }
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "preparation did not finish within 60 s ({} of 3 files, {} jobs unfinished)",
            indexed_count(&ui_catalog),
            unfinished()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // Second: once preparation is over the loop goes idle and flushes its
    // last report within IDLE_POLL plus one throttle interval, so the card
    // must follow within a few seconds of *that moment*. Here a timeout is a
    // real failure of what this task promises.
    let finished_at = Instant::now();
    while (state.sources[0].indexed != 3 || state.sources[0].is_preparing())
        && finished_at.elapsed() < Duration::from_secs(5)
    {
        while let Ok(message) = rx.try_recv() {
            state.update(&message);
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    handle.abort();
    assert_eq!(
        state.sources[0].indexed, 3,
        "the card still says Ready {} five seconds after preparation finished",
        state.sources[0].indexed
    );
    let card = &state.sources[0];
    assert_eq!(
        card.state_label_key(),
        orbok_ui::i18n::MessageKey::SourceStateReady
    );
    let c = card;
    assert_eq!(
        orbok_ui::i18n::source_summary(
            orbok_ui::i18n::Locale::En,
            c.indexed,
            c.stale,
            c.failed,
            c.no_text_found
        ),
        "Ready 3"
    );
}

/// Task 108 §4: the "Preparing" state attributes work to a folder through
/// `index_jobs.source_id`. That is only honest if no job type leaves it null:
/// add a folder, run everything it queues, and look for a row without one.
#[tokio::test]
async fn every_job_a_folder_creates_carries_that_folder() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();

    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        loop_catalog,
        loop_cache,
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    wait_until(Duration::from_secs(20), "all 3 files indexed", || {
        indexed_count(&ui_catalog) == 3
    })
    .await;
    handle.abort();

    let (total, unattributed, types): (i64, i64, String) = ui_catalog
        .lock()
        .query_row(
            "SELECT COUNT(*), SUM(source_id IS NULL), \
             group_concat(DISTINCT job_type) FROM index_jobs",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert!(total > 3, "the run created jobs of several types: {types}");
    assert_eq!(
        unattributed, 0,
        "every job carries its folder; types seen: {types}"
    );
}

// ── Task 111: progress reaches the window as it happens ─────────────────

/// A model whose `embed_batch` announces that it has started and then blocks
/// until the test opens the gate -- a job that is "still running" for exactly
/// as long as the test says, with no timing involved.
struct GatedEmbeddingModel {
    gate: Gate,
    entered: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// Closed until the test opens it (`open_gate`).
type Gate = std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>;

impl GatedEmbeddingModel {
    fn new() -> (Self, Gate, std::sync::Arc<std::sync::atomic::AtomicBool>) {
        let gate = std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
        let entered = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        (
            Self {
                gate: gate.clone(),
                entered: entered.clone(),
            },
            gate,
            entered,
        )
    }
}

fn open_gate(gate: &(std::sync::Mutex<bool>, std::sync::Condvar)) {
    *gate.0.lock().unwrap() = true;
    gate.1.notify_all();
}

impl EmbeddingModel for GatedEmbeddingModel {
    fn name(&self) -> &str {
        "gated"
    }
    fn version(&self) -> &str {
        "v1"
    }
    fn dimension(&self) -> u32 {
        8
    }
    fn embed_batch(&self, texts: &[&str]) -> OrbokResult<Vec<Vec<f32>>> {
        self.entered
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let (lock, cv) = &*self.gate;
        let mut open = lock.lock().unwrap();
        while !*open {
            open = cv.wait(open).unwrap();
        }
        MockEmbeddingModel.embed_batch(texts)
    }
}

/// A profile with a few documents, added and scanned, and the loop's
/// arguments with a gated embedding model wired in.
struct GatedRun {
    _temp: tempfile::TempDir,
    loop_catalog: Catalog,
    loop_cache: orbok::runtime_storage::ProfileCache,
    parts: EmbeddingWorkerParts,
    gate: Gate,
    entered: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

fn gated_run() -> GatedRun {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let ui_catalog = bootstrap::open_catalog(&context).unwrap();
    let source_dir = temp.path().join("source");
    seed_markdown_docs(&source_dir, 3);
    let (card, _) =
        bootstrap::add_source_expect_added(&ui_catalog, &source_dir.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&ui_catalog, &card.source_id).unwrap();
    let loop_catalog = bootstrap::open_catalog(&context).unwrap();
    let loop_cache = bootstrap::cache_service(&context).unwrap();
    let model_id = register_mock_model(&loop_catalog, "gated");
    let (model, gate, entered) = GatedEmbeddingModel::new();
    let parts = EmbeddingWorkerParts::for_test(Box::new(model), model_id);
    GatedRun {
        _temp: temp,
        loop_catalog,
        loop_cache,
        parts,
        gate,
        entered,
    }
}

/// §2.1: a progress message reaches the window **while a job is still
/// running** -- proven by an event, not a clock. A job blocks on a gate the
/// test holds shut; the test receives a progress message from the stream and
/// only then opens the gate. If delivery waits for the loop to go idle, the
/// message cannot arrive (the loop cannot finish without the gate), and the
/// test fails at a generous deadline saying so.
///
/// The stream is polled on its own thread and forwarded over a std channel:
/// with the loop inside the stream's future (the old wiring) polling it
/// *blocks* whoever polls, so a timeout on the same thread would never fire.
#[test]
fn a_progress_message_reaches_the_window_while_a_job_is_still_running() {
    use futures::StreamExt;
    let run = gated_run();
    let gate = run.gate.clone();
    let entered = run.entered.clone();
    let (seen_tx, seen_rx) = std::sync::mpsc::channel::<orbok_ui::state::Message>();
    let poller = std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let stream = super::loop_stream(move |output| {
                run_with_context(
                    run.loop_catalog,
                    run.loop_cache,
                    super::EmbeddingSource::fixed(Some(run.parts)),
                    true,
                    true,
                    no_resource_signals(),
                    output,
                    None,
                )
            });
            futures::pin_mut!(stream);
            while let Some(message) = stream.next().await {
                if seen_tx.send(message).is_err() {
                    break;
                }
            }
        });
    });

    let arrived = loop {
        match seen_rx.recv_timeout(Duration::from_secs(30)) {
            Ok(orbok_ui::state::Message::HealthUpdated(_)) => break true,
            Ok(_) => continue,
            Err(_) => break false,
        }
    };
    let job_was_running = entered.load(std::sync::atomic::Ordering::SeqCst);
    // Whatever happened, let the loop finish so the thread can end.
    open_gate(&gate);
    drop(seen_rx);
    let _ = poller.join();

    assert!(
        arrived,
        "no progress message reached the window within 30 s: it is delivered only when the \
         loop goes idle, and the loop cannot go idle while a job it is running is blocked \
         (the embedding job had started: {job_was_running})"
    );
}

/// §2.2: the window closing ends the loop, **after the job it is in**: the
/// job is not aborted (it is blocked on the gate the test holds), and once it
/// finishes the thread exits. Joined with a deadline, so a loop that ignored
/// the closed channel fails instead of hanging.
#[test]
fn the_window_closing_ends_the_loop_after_the_running_job() {
    let run = gated_run();
    let gate = run.gate.clone();
    let entered = run.entered.clone();
    let (rx, handle) = super::spawn_loop_thread(move |output| {
        super::run_loop(
            run.loop_catalog,
            run.loop_cache,
            super::EmbeddingSource::fixed(Some(run.parts)),
            true,
            true,
            no_resource_signals(),
            output,
            None,
            true,
        )
    });
    let start = Instant::now();
    while !entered.load(std::sync::atomic::Ordering::SeqCst) {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "the embedding job never started"
        );
        std::thread::sleep(Duration::from_millis(10));
    }

    // The window closes while the job is running.
    drop(rx);
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = handle.expect("the thread started").join();
        let _ = done_tx.send(());
    });
    assert!(
        done_rx.recv_timeout(Duration::from_millis(300)).is_err(),
        "the running job is not abandoned: the thread is still in it"
    );

    // The job finishes; the loop notices the closed channel and returns.
    open_gate(&gate);
    assert!(
        done_rx.recv_timeout(Duration::from_secs(30)).is_ok(),
        "the loop did not stop after the window closed"
    );
}

/// §2.3: exactly one loop. The subscription's identity is fixed (`portable`
/// only), so iced builds the stream once; and a second build of the stream
/// finds the resource receiver already taken and panics **before** it could
/// start a second thread.
#[test]
fn a_second_build_of_the_stream_cannot_start_a_second_loop() {
    use std::hash::{Hash, Hasher};
    let data = |portable: bool| super::SchedulerSubscriptionData {
        portable,
        resource_signals: std::sync::Arc::new(std::sync::Mutex::new(Some(
            futures::channel::mpsc::channel(1).1,
        ))),
        resource_signal_tx: futures::channel::mpsc::channel(1).0,
    };
    let hash = |d: &super::SchedulerSubscriptionData| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        d.hash(&mut h);
        h.finish()
    };
    assert_eq!(
        hash(&data(false)),
        hash(&data(false)),
        "the same identity, however many times `.subscription()` is evaluated"
    );

    let spent = super::SchedulerSubscriptionData {
        portable: false,
        resource_signals: std::sync::Arc::new(std::sync::Mutex::new(None)),
        resource_signal_tx: futures::channel::mpsc::channel(1).0,
    };
    let second = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = super::run_stream(&spent);
    }));
    assert!(
        second.is_err(),
        "a second build must fail before it starts a thread"
    );
}

// ── Task 113: every file belongs to one folder ─────────────────────────

/// Write `rel` under `root` with a word every file shares (`orbokfound`) and
/// one of its own, so one query finds all of them and each is recognisable.
fn write_doc(root: &Path, rel: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let stem = path.file_stem().unwrap().to_string_lossy().to_string();
    std::fs::write(
        &path,
        format!("# {stem}\n\norbokfound and the private word {stem}word.\n"),
    )
    .unwrap();
}

/// `rel` (written with `/`) below `base` with the platform's own separators,
/// as a canonical path has them.
fn native_path(base: &Path, rel: &str) -> std::path::PathBuf {
    rel.split('/')
        .fold(base.to_path_buf(), |path, part| path.join(part))
}

/// Prepare with no model until `expected` files are indexed and nothing is
/// queued: keyword search is all these tests need.
async fn prepare_files(context: &RuntimeContext, catalog: &Catalog, expected: u64) {
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(context).unwrap(),
        bootstrap::cache_service(context).unwrap(),
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    let dump = |catalog: &Catalog| -> String {
        let conn = catalog.lock();
        let mut stmt = conn
            .prepare(
                "SELECT 'file', file_status, COUNT(*) FROM files GROUP BY 2 UNION ALL \
                 SELECT 'job:' || job_type, status || ' ' || COALESCE(error_category, ''), COUNT(*) \
                 FROM index_jobs GROUP BY 1, 2",
            )
            .unwrap();
        stmt.query_map([], |r| {
            Ok(format!(
                "{} {} = {}",
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect::<Vec<_>>()
        .join("; ")
    };
    let start = Instant::now();
    while !(indexed_count(catalog) == expected && nothing_unfinished(catalog)) {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "{expected} files were not indexed and nothing queued within 60 s: {}",
            dump(catalog)
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    handle.abort();
    let _ = handle.await;
}

fn found_paths(
    catalog: &Catalog,
    query: &str,
    folder: Option<orbok_core::FolderScope>,
) -> Vec<String> {
    let scope = orbok_core::SearchScope {
        extensions: Vec::new(),
        folder,
    };
    let mut paths: Vec<String> = bootstrap::run_search(
        catalog,
        None,
        None,
        query,
        orbok_search::SearchMode::Exact,
        50,
        scope,
    )
    .unwrap()
    .into_iter()
    .map(|r| {
        std::path::Path::new(&r.canonical_path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string()
    })
    .collect();
    paths.sort();
    paths
}

/// §2.2, §2.6, §2.7: `b` is prepared, then `a` above it is added. Its
/// prepared chunks are kept (same chunk ids, so embeddings stay valid), the
/// keyword index still matches its records, no chunk belongs to a file row
/// that is gone, and a search finds every file exactly once.
#[tokio::test]
async fn a_folder_added_above_a_prepared_one_keeps_what_was_prepared() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    write_doc(&docs, "a/x.md");
    write_doc(&docs, "a/b/y.md");
    write_doc(&docs, "a/b/c/z.md");

    let (b, _) =
        bootstrap::add_source_expect_added(&catalog, &native_path(&docs, "a/b").to_string_lossy())
            .unwrap();
    bootstrap::scan_and_index_source(&catalog, &b.source_id).unwrap();
    prepare_files(&context, &catalog, 2).await;
    let chunk_ids = |catalog: &Catalog| -> Vec<String> {
        let conn = catalog.lock();
        let mut stmt = conn
            .prepare("SELECT chunk_id FROM chunks ORDER BY chunk_id")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let before = chunk_ids(&catalog);
    assert!(before.len() >= 2, "b's files have chunks");

    let outcome = bootstrap::add_source(&catalog, None, &docs.join("a").to_string_lossy()).unwrap();
    let bootstrap::AddSourceOutcome::Added {
        card: a, combined, ..
    } = outcome
    else {
        panic!("`a` is above `b` and must be added: {outcome:?}");
    };
    assert_eq!(combined.len(), 1);

    let kept = chunk_ids(&catalog);
    assert_eq!(
        kept, before,
        "combining changed no chunk: b's files were not prepared again"
    );
    bootstrap::scan_and_index_source(&catalog, &a.source_id).unwrap();
    prepare_files(&context, &catalog, 3).await;

    let after = chunk_ids(&catalog);
    for id in &before {
        assert!(after.contains(id), "chunk {id} survived the combine");
    }
    let counts = orbok_db::repo::ChunkRepository::new(&catalog)
        .keyword_index_counts()
        .unwrap();
    assert_eq!(counts.violation(), None, "the erasure invariant holds");
    let orphans: i64 = catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM chunks c LEFT JOIN files f ON f.file_id = c.file_id \
             WHERE f.file_id IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 0, "no chunk belongs to a file row that is gone");

    assert_eq!(
        found_paths(&catalog, "orbokfound", None),
        ["x.md", "y.md", "z.md"],
        "search everywhere finds each file once"
    );
}

/// §2.5 / §2.6 / §2.7 for a profile that already holds an overlapping pair,
/// both prepared: after the combine each file has one row, one set of chunks,
/// and the index matches.
#[tokio::test]
async fn combining_an_overlapping_pair_leaves_one_prepared_copy_of_each_file() {
    use orbok_core::{HiddenFilePolicy, IndexMode, PersistenceMode, SourceType, SymlinkPolicy};
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    write_doc(&docs, "a/x.md");
    write_doc(&docs, "a/b/y.md");
    let mut ids = Vec::new();
    // The inner folder first: it is prepared first, so the *outer* folder's
    // copy of `y.md` is the one that fails, and the combine must keep the
    // inner's prepared row rather than the outer's.
    for rel in ["a/b", "a"] {
        let path = native_path(&docs, rel).to_string_lossy().to_string();
        let source = orbok_db::repo::SourceRepository::new(&catalog)
            .insert(orbok_db::repo::NewSource {
                source_type: SourceType::Directory,
                persistence_mode: PersistenceMode::Persistent,
                display_name: None,
                original_path: path.clone(),
                canonical_path: path,
                index_mode: IndexMode::Balanced,
                include_patterns: vec![],
                exclude_patterns: vec![],
                hidden_file_policy: HiddenFilePolicy::Exclude,
                symlink_policy: SymlinkPolicy::Ignore,
                max_file_size_bytes: None,
            })
            .unwrap();
        bootstrap::scan_and_index_source(&catalog, source.source_id.as_str()).unwrap();
        ids.push(source.source_id);
    }
    // `y.md` is registered under both folders. Preparing it twice does not
    // work today: the second copy's chunk job fails (`worker_error`), so one
    // of the two rows is `failed` and only two are indexed.
    prepare_files(&context, &catalog, 2).await;
    let status_count = |status: &str| -> i64 {
        catalog
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM files WHERE file_status = ?1",
                [status],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(status_count("failed"), 1, "the second copy of y failed");
    assert_eq!(status_count("indexed"), 2);

    let combined = bootstrap::combine_overlapping_folders(&catalog).unwrap();
    assert_eq!(combined.len(), 1);

    let files: i64 = catalog
        .lock()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap();
    assert_eq!(files, 2, "one row per file");
    assert_eq!(
        status_count("indexed"),
        2,
        "and the prepared copy was the one kept"
    );
    assert_eq!(status_count("failed"), 0);
    let counts = orbok_db::repo::ChunkRepository::new(&catalog)
        .keyword_index_counts()
        .unwrap();
    assert_eq!(counts.violation(), None, "the erasure invariant holds");
    let orphans: i64 = catalog
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM chunks c LEFT JOIN files f ON f.file_id = c.file_id \
             WHERE f.file_id IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 0);
    assert_eq!(
        found_paths(&catalog, "orbokfound", None),
        ["x.md", "y.md"],
        "search finds each file once"
    );
}

/// §2.4: searching in a subfolder of an added folder finds only the files
/// under it, by path components (`b2` is not under `b`), and "only" counts
/// from the subfolder.
#[tokio::test]
async fn a_search_limited_to_a_subfolder_finds_only_files_under_it() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    for rel in ["a/x.md", "a/b/y.md", "a/b/c/z.md", "a/b2/w.md"] {
        write_doc(&docs, rel);
    }
    let (a, _) =
        bootstrap::add_source_expect_added(&catalog, &docs.join("a").to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&catalog, &a.source_id).unwrap();
    prepare_files(&context, &catalog, 4).await;

    let limit = native_path(&docs, "a/b").to_string_lossy().to_string();
    let scope = |limit: Option<&str>, include_subfolders: bool| orbok_core::FolderScope {
        source_id: a.source_id.clone(),
        limit_path: limit.map(str::to_string),
        include_subfolders,
    };
    assert_eq!(
        found_paths(&catalog, "orbokfound", Some(scope(None, true))),
        ["w.md", "x.md", "y.md", "z.md"]
    );
    assert_eq!(
        found_paths(&catalog, "orbokfound", Some(scope(Some(&limit), true))),
        ["y.md", "z.md"],
        "the subfolder and what is under it, not the sibling `b2`"
    );
    assert_eq!(
        found_paths(&catalog, "orbokfound", Some(scope(Some(&limit), false))),
        ["y.md"],
        "\"only\" is counted from the subfolder"
    );
    assert_eq!(
        found_paths(&catalog, "orbokfound", Some(scope(None, false))),
        ["x.md"],
        "and from the added folder when there is no limit"
    );
}

// ── Task 114: a folder can leave out its subfolders ────────────────────

fn count_where(catalog: &Catalog, sql: &str) -> i64 {
    catalog.lock().query_row(sql, [], |r| r.get(0)).unwrap()
}

/// How many extraction-cache entries exist for `path`'s file (0 or 1).
fn cached_extractions(context: &RuntimeContext, catalog: &Catalog, path: &Path) -> usize {
    let cache = bootstrap::cache_service(context).unwrap();
    let engine = cache
        .engine::<Vec<u8>>(
            catalog,
            &orbok_cache::OrbokCacheNamespace::ExtractSegments,
            orbok_cache::OrbokCacheNamespace::ExtractSegments.default_engine_options(),
        )
        .unwrap();
    usize::from(engine.check_status(path).unwrap() != localcache::CacheStatus::Missing)
}

/// §2.2: prepare the whole tree (with embeddings), then narrow. For the files
/// below the top level nothing is left: no `files` row, chunk, keyword row,
/// embedding or cache entry; the RFC-059 invariant holds; nothing is shown as
/// File not found; startup queues nothing for them; and search finds only what
/// is still in the folder.
#[tokio::test]
async fn narrowing_erases_everything_prepared_below_the_top_level() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    for rel in ["f/x.md", "f/sub/y.md", "f/sub/deep/z.md"] {
        write_doc(&docs, rel);
    }
    let (f, _) =
        bootstrap::add_source_expect_added(&catalog, &native_path(&docs, "f").to_string_lossy())
            .unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();
    let model_id = register_mock_model(&catalog, "mock");
    run_host_until(&context, &model_id, "the whole tree prepared", || {
        indexed_count(&catalog) == 3
            && chunks_without_embedding(&catalog, &model_id) == 0
            && nothing_unfinished(&catalog)
    })
    .await;
    let y = native_path(&docs, "f/sub/y.md");
    let z = native_path(&docs, "f/sub/deep/z.md");
    let x = native_path(&docs, "f/x.md");
    assert_eq!(
        cached_extractions(&context, &catalog, &y),
        1,
        "prepared, cached"
    );
    assert_eq!(cached_extractions(&context, &catalog, &z), 1);
    assert!(count_where(&catalog, "SELECT COUNT(*) FROM embeddings") >= 3);

    bootstrap::narrow_source(
        &catalog,
        &bootstrap::cache_service(&context).unwrap(),
        &f.source_id,
    )
    .unwrap();

    let by_path = |p: &Path| {
        format!(
            "canonical_path = '{}'",
            p.to_string_lossy().replace('\'', "''")
        )
    };
    for gone in [&y, &z] {
        let cond = by_path(gone);
        assert_eq!(
            count_where(
                &catalog,
                &format!("SELECT COUNT(*) FROM files WHERE {cond}")
            ),
            0,
            "no files row for {gone:?}"
        );
        assert_eq!(
            cached_extractions(&context, &catalog, gone),
            0,
            "no cache entry"
        );
    }
    assert_eq!(
        count_where(&catalog, "SELECT COUNT(*) FROM files"),
        1,
        "only x.md"
    );
    assert_eq!(
        cached_extractions(&context, &catalog, &x),
        1,
        "x.md is untouched"
    );
    // Nothing below the top level is left in any table that hangs off a file.
    assert_eq!(
        count_where(&catalog, "SELECT COUNT(*) FROM chunks"),
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunks c JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%x.md'"
        )
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM embeddings e LEFT JOIN chunks c ON c.chunk_id = e.chunk_id \
             WHERE c.chunk_id IS NULL"
        ),
        0,
        "no embedding without its chunk"
    );
    let counts = orbok_db::repo::ChunkRepository::new(&catalog)
        .keyword_index_counts()
        .unwrap();
    assert_eq!(counts.violation(), None, "the erasure invariant holds");
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM files WHERE file_status IN ('missing','deleted')"
        ),
        0,
        "nothing is File not found: the files are out of the folder"
    );
    assert_eq!(
        found_paths(&catalog, "orbokfound", None),
        ["x.md"],
        "search finds only what is still in the folder"
    );

    // Startup recovery queues nothing for the files that left.
    let state = bootstrap::load_initial_state(&context).unwrap();
    assert_eq!(state.sources.len(), 1);
    assert!(!state.sources[0].covers_subfolders);
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM index_jobs WHERE file_id IS NOT NULL AND file_id NOT IN (SELECT file_id FROM files)"
        ),
        0
    );
    assert_eq!(count_where(&catalog, "SELECT COUNT(*) FROM files"), 1);
}

/// RFC-037 §19a (HANDOFF-059 follow-up §2), criterion 11: with a reachable
/// folder prepared and one file holding a distinctive term, deleting that
/// file from disk and scanning the folder leaves no chunk, no `chunk_fts`
/// row, no `chunk_fts_trigram` row and no vector for it, and no
/// extracted-text cache entry; a search for the term returns nothing; and
/// putting the file back and scanning again finds it. Unlike narrowing
/// (above), the `files` row itself stays, as `missing` -- a sibling file
/// is untouched throughout, and the RFC-059 erasure invariant holds
/// afterward (the same `keyword_index_counts().violation()` check the
/// invariant's own test widens to this as a sixth operation).
#[tokio::test]
async fn a_missing_file_s_prepared_data_is_erased_and_restored_from_scratch() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    write_doc(&docs, "a.md");
    write_doc(&docs, "b.md");
    let (f, _) = bootstrap::add_source_expect_added(&catalog, &docs.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();
    let model_id = register_mock_model(&catalog, "mock");
    run_host_until(&context, &model_id, "both files prepared", || {
        indexed_count(&catalog) == 2
            && chunks_without_embedding(&catalog, &model_id) == 0
            && nothing_unfinished(&catalog)
    })
    .await;
    let a = native_path(&docs, "a.md");
    assert_eq!(cached_extractions(&context, &catalog, &a), 1, "baseline");
    assert_eq!(found_paths(&catalog, "aword", None), ["a.md"], "baseline");

    std::fs::remove_file(&a).unwrap();
    bootstrap::check_and_refresh_source(&catalog, &f.source_id).unwrap();
    run_host_until(&context, &model_id, "a.md erased, missing, b.md untouched", || {
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM files WHERE display_path = 'a.md' AND file_status = 'missing'",
        ) == 1
            && nothing_unfinished(&catalog)
    })
    .await;

    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM files WHERE display_path = 'a.md'"
        ),
        1,
        "the file's own row stays, as missing -- not deleted"
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunks c JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%a.md'"
        ),
        0,
        "no chunk"
    );
    assert_eq!(
        count_where(&catalog, "SELECT COUNT(*) FROM chunks"),
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunks c JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%b.md'"
        ),
        "only b.md's chunks are left"
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM embeddings e LEFT JOIN chunks c ON c.chunk_id = e.chunk_id \
             WHERE c.chunk_id IS NULL"
        ),
        0,
        "no embedding without its chunk (a.md's own vectors went with its chunks)"
    );
    let counts = orbok_db::repo::ChunkRepository::new(&catalog)
        .keyword_index_counts()
        .unwrap();
    assert_eq!(counts.violation(), None, "the erasure invariant holds");
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunk_fts WHERE chunk_fts MATCH 'aword'"
        ),
        0,
        "no chunk_fts row matches its distinctive term, queried directly"
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunk_fts_trigram WHERE chunk_fts_trigram MATCH 'aword'"
        ),
        0,
        "no chunk_fts_trigram row matches its distinctive term, queried directly"
    );
    assert_eq!(
        cached_extractions(&context, &catalog, &a),
        0,
        "no extracted-text cache entry"
    );
    assert!(
        found_paths(&catalog, "aword", None).is_empty(),
        "a search for its distinctive term returns nothing"
    );
    assert_eq!(
        found_paths(&catalog, "orbokfound", None),
        ["b.md"],
        "b.md, untouched, is still findable"
    );

    // Put it back: prepared again from scratch, like a new one.
    write_doc(&docs, "a.md");
    bootstrap::check_and_refresh_source(&catalog, &f.source_id).unwrap();
    run_host_until(&context, &model_id, "a.md prepared again", || {
        indexed_count(&catalog) == 2
            && chunks_without_embedding(&catalog, &model_id) == 0
            && nothing_unfinished(&catalog)
    })
    .await;

    assert_eq!(found_paths(&catalog, "aword", None), ["a.md"]);
    assert_eq!(cached_extractions(&context, &catalog, &a), 1);
}

/// RFC-037 §19a rules 5-7 (Review 356): an unreadable subfolder protects
/// everything below it, exactly as the whole root being unreadable does --
/// its chunk, both FTS tables' rows, its vector and its cached text all
/// stay, and its term is still found, because the scan never actually
/// listed it this time (`Scanner::scan`'s own `read_dir(&dir)` failing adds
/// `dir` to its `protected` set before `mark_missing_unseen` ever runs).
/// Readable again, nothing below it needed preparing again: no new
/// `Extract` job is queued for a file nothing about it ever called into
/// question.
#[cfg(unix)]
#[tokio::test]
async fn an_unreadable_subfolder_protects_everything_below_it() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    write_doc(&docs, "top.md");
    write_doc(&docs, "locked/inside.md");
    let (f, _) = bootstrap::add_source_expect_added(&catalog, &docs.to_string_lossy()).unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();
    let model_id = register_mock_model(&catalog, "mock");
    run_host_until(&context, &model_id, "both files prepared", || {
        indexed_count(&catalog) == 2
            && chunks_without_embedding(&catalog, &model_id) == 0
            && nothing_unfinished(&catalog)
    })
    .await;
    let inside = native_path(&docs, "locked/inside.md");
    let locked_dir = native_path(&docs, "locked");
    assert_eq!(
        cached_extractions(&context, &catalog, &inside),
        1,
        "baseline"
    );
    let extract_jobs_before = count_where(
        &catalog,
        "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'extract'",
    );
    let chunks_before = count_where(
        &catalog,
        "SELECT COUNT(*) FROM chunks c JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%inside.md'",
    );
    let embeddings_before = count_where(
        &catalog,
        "SELECT COUNT(*) FROM embeddings e JOIN chunks c ON c.chunk_id = e.chunk_id \
         JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%inside.md'",
    );
    assert!(chunks_before > 0, "control: inside.md produced chunks");
    assert_eq!(
        embeddings_before, chunks_before,
        "control: every chunk has its vector"
    );

    std::fs::set_permissions(&locked_dir, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable_anyway = std::fs::read_dir(&locked_dir).is_ok();
    if readable_anyway {
        std::fs::set_permissions(&locked_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        eprintln!("skipped: a mode-000 directory is readable (running as root)");
        return;
    }
    struct RestorePerms(std::path::PathBuf);
    impl Drop for RestorePerms {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }
    let restore = RestorePerms(locked_dir.clone());

    bootstrap::check_and_refresh_source(&catalog, &f.source_id).unwrap();
    run_host_until(
        &context,
        &model_id,
        "scan finished with the subfolder unreadable",
        || nothing_unfinished(&catalog),
    )
    .await;

    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM files WHERE file_status = 'missing'"
        ),
        0,
        "nothing below the unreadable subfolder is marked missing"
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunks c JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%inside.md'"
        ),
        chunks_before,
        "its chunks are untouched"
    );
    assert!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunk_fts WHERE chunk_fts MATCH 'insideword'"
        ) > 0,
        "its chunk_fts row is untouched, queried directly"
    );
    assert!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM chunk_fts_trigram WHERE chunk_fts_trigram MATCH 'insideword'"
        ) > 0,
        "its chunk_fts_trigram row is untouched, queried directly"
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM embeddings e JOIN chunks c ON c.chunk_id = e.chunk_id \
             JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%inside.md'"
        ),
        embeddings_before,
        "its vectors are untouched"
    );
    assert_eq!(
        found_paths(&catalog, "insideword", None),
        ["inside.md"],
        "still found"
    );

    // `cached_extractions` stats the real file to check freshness, which a
    // locked `locked_dir` itself refuses -- restore first, then confirm the
    // cache entry is still exactly the one from before, never evicted.
    drop(restore);
    assert_eq!(
        cached_extractions(&context, &catalog, &inside),
        1,
        "its cached text was never evicted while the subfolder was locked"
    );
    bootstrap::check_and_refresh_source(&catalog, &f.source_id).unwrap();
    run_host_until(&context, &model_id, "readable again", || {
        nothing_unfinished(&catalog)
    })
    .await;
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'extract'"
        ),
        extract_jobs_before,
        "nothing below it needed preparing again"
    );
}

// ── Task 120: what orbok skips is precise ───────────────────────────────

/// §2.5: a profile from before Task 120 holds prepared files under a folder
/// that is now skipped. The rescan erases their rows and their extraction-cache
/// entries; it neither marks them missing nor leaves search able to find them.
#[tokio::test]
async fn a_folder_that_becomes_skipped_is_erased_from_the_cache_too() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    for rel in ["f/x.md", "f/target/built.md"] {
        write_doc(&docs, rel);
    }
    let (f, _) =
        bootstrap::add_source_expect_added(&catalog, &native_path(&docs, "f").to_string_lossy())
            .unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();
    let model_id = register_mock_model(&catalog, "mock");
    run_host_until(&context, &model_id, "both files prepared", || {
        indexed_count(&catalog) == 2 && nothing_unfinished(&catalog)
    })
    .await;
    let built = native_path(&docs, "f/target/built.md");
    assert_eq!(cached_extractions(&context, &catalog, &built), 1);

    // The folder becomes a tool's output, and the folder is scanned again.
    std::fs::write(
        native_path(&docs, "f/target").join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n",
    )
    .unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();
    run_host_until(&context, &model_id, "the skipped folder erased", || {
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM files WHERE canonical_path LIKE '%built.md'",
        ) == 0
            && nothing_unfinished(&catalog)
    })
    .await;

    assert_eq!(
        cached_extractions(&context, &catalog, &built),
        0,
        "the cache entry left with the row"
    );
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM files WHERE file_status IN ('missing','deleted')"
        ),
        0,
        "erased, not File not found"
    );
    let counts = orbok_db::repo::ChunkRepository::new(&catalog)
        .keyword_index_counts()
        .unwrap();
    assert_eq!(counts.violation(), None, "the erasure invariant holds");
    assert_eq!(found_paths(&catalog, "orbokfound", None), ["x.md"]);
}

/// §2.4: narrow while the subfolders' files are being prepared -- the scan is
/// running and jobs are queued. Whatever the interleaving, afterwards no file
/// below the top level has a row or a job, and the host drains with only the
/// top level prepared.
#[tokio::test]
async fn narrowing_mid_preparation_leaves_no_job_and_no_row() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    write_doc(&docs, "f/x.md");
    for i in 0..150 {
        write_doc(&docs, &format!("f/nested{}/n{i}.md", i % 5));
    }
    let (f, _) =
        bootstrap::add_source_expect_added(&catalog, &native_path(&docs, "f").to_string_lossy())
            .unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();

    // The host is running (the scan and the extraction jobs are in flight).
    let (tx, rx) = futures::channel::mpsc::channel(64);
    let handle = tokio::spawn(run_with_context(
        bootstrap::open_catalog(&context).unwrap(),
        bootstrap::cache_service(&context).unwrap(),
        super::EmbeddingSource::fixed(None),
        true,
        true,
        no_resource_signals(),
        tx,
        None,
    ));
    drop(rx);
    wait_until(Duration::from_secs(30), "preparation is under way", || {
        count_where(&catalog, "SELECT COUNT(*) FROM files") > 1
    })
    .await;

    let cache = bootstrap::cache_service(&context).unwrap();
    let narrowing = {
        let catalog = bootstrap::open_catalog(&context).unwrap();
        let id = f.source_id.clone();
        tokio::task::spawn_blocking(move || bootstrap::narrow_source(&catalog, &cache, &id))
    };
    narrowing.await.unwrap().unwrap();

    wait_until(Duration::from_secs(60), "the host drains", || {
        nothing_unfinished(&catalog)
    })
    .await;
    handle.abort();
    let _ = handle.await;

    let below = |table_sql: &str| count_where(&catalog, table_sql);
    assert_eq!(
        below("SELECT COUNT(*) FROM files WHERE canonical_path LIKE '%nested%'"),
        0,
        "no row below the top level"
    );
    assert_eq!(
        below(
            "SELECT COUNT(*) FROM index_jobs j JOIN files f ON f.file_id = j.file_id \
             WHERE f.canonical_path LIKE '%nested%'"
        ),
        0,
        "and no job for one"
    );
    assert_eq!(
        below(
            "SELECT COUNT(*) FROM chunks c JOIN files f ON f.file_id = c.file_id WHERE f.canonical_path LIKE '%nested%'"
        ),
        0
    );
    let counts = orbok_db::repo::ChunkRepository::new(&catalog)
        .keyword_index_counts()
        .unwrap();
    assert_eq!(counts.violation(), None);
    assert_eq!(
        below("SELECT COUNT(*) FROM files"),
        1,
        "x.md is the only file"
    );
}

/// §2.5: widening prepares the subfolders without a question, and Task 113's
/// one-folder rule holds for a folder that was added inside in the meantime.
#[tokio::test]
async fn widening_prepares_the_subfolders() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    for rel in ["f/x.md", "f/sub/y.md"] {
        write_doc(&docs, rel);
    }
    let (f, _) =
        bootstrap::add_source_expect_added(&catalog, &native_path(&docs, "f").to_string_lossy())
            .unwrap();
    orbok_db::repo::SourceRepository::new(&catalog)
        .narrow_to_top_level(&orbok_core::SourceId::from_string(f.source_id.clone()))
        .unwrap();
    bootstrap::scan_and_index_source(&catalog, &f.source_id).unwrap();
    prepare_files(&context, &catalog, 1).await;
    assert_eq!(found_paths(&catalog, "orbokfound", None), ["x.md"]);

    let combined = bootstrap::widen_source(&catalog, &f.source_id).unwrap();
    assert!(combined.is_empty());
    prepare_files(&context, &catalog, 2).await;

    assert_eq!(found_paths(&catalog, "orbokfound", None), ["x.md", "y.md"]);
}

/// §2.4, deterministic: narrow while the subfolders' files are **queued**
/// (scanned, their jobs waiting; the host not yet running). Their rows and
/// jobs go with the narrowing; the host then starts, prepares only what is
/// left, and runs no job for a file that left.
#[tokio::test]
async fn narrowing_while_subfolder_files_are_queued_cancels_their_jobs() {
    let temp = tempfile::tempdir().unwrap();
    let context = test_context(temp.path());
    let catalog = bootstrap::open_catalog(&context).unwrap();
    let docs = temp.path().canonicalize().unwrap().join("docs");
    write_doc(&docs, "f/x.md");
    for i in 0..40 {
        write_doc(&docs, &format!("f/sub/n{i}.md"));
    }
    let (f, _) =
        bootstrap::add_source_expect_added(&catalog, &native_path(&docs, "f").to_string_lossy())
            .unwrap();
    orbok_fs::Scanner::new(&catalog)
        .scan(
            &orbok_fs::ScanRequest {
                source_id: orbok_core::SourceId::from_string(f.source_id.clone()),
                force_hash: false,
                enqueue_index_jobs: true,
            },
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
    let queued_extracts = |c: &Catalog| {
        count_where(
            c,
            "SELECT COUNT(*) FROM index_jobs WHERE job_type = 'extract' AND status = 'queued'",
        )
    };
    assert_eq!(queued_extracts(&catalog), 41, "one queued job per file");

    bootstrap::narrow_source(
        &catalog,
        &bootstrap::cache_service(&context).unwrap(),
        &f.source_id,
    )
    .unwrap();

    assert_eq!(count_where(&catalog, "SELECT COUNT(*) FROM files"), 1);
    assert_eq!(
        queued_extracts(&catalog),
        1,
        "the jobs for the 40 files that left are gone; x.md's stays"
    );
    prepare_files(&context, &catalog, 1).await;
    assert_eq!(
        count_where(
            &catalog,
            "SELECT COUNT(*) FROM index_jobs WHERE status = 'failed' \
             AND job_type != 'embedding'"
        ),
        0,
        "nothing ran for a file that left, so nothing failed (x.md's embedding \
         fails as `model_missing`: no model is configured)"
    );
    assert_eq!(found_paths(&catalog, "orbokfound", None), ["x.md"]);
}

/// Task 111 follow-up (Review 289 §3): the OS refusing a thread must not take
/// the window down. With the spawner refusing, the stream yields the one
/// `IndexingCouldNotStart` notice and ends, and no loop was ever built.
#[test]
fn a_refused_thread_becomes_a_notice_not_a_panic() {
    use futures::StreamExt;
    let built = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let built_in_make = built.clone();
    let (rx, handle) = super::spawn_loop_thread_with(
        move |_output| {
            built_in_make.store(true, std::sync::atomic::Ordering::SeqCst);
            async {}
        },
        |_body| Err(std::io::Error::other("resource limit")),
    );
    assert!(handle.is_none(), "there is no thread to join");
    let messages: Vec<orbok_ui::state::Message> = futures::executor::block_on(rx.collect());
    assert!(
        matches!(
            messages.as_slice(),
            [orbok_ui::state::Message::ShowNotice(
                orbok_ui::notice::UserNotice::IndexingCouldNotStart
            )]
        ),
        "one notice, then the stream ends: {messages:?}"
    );
    assert!(
        !built.load(std::sync::atomic::Ordering::SeqCst),
        "no loop was built"
    );
}
