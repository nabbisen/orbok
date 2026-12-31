//! Scanner tests (RFC-004 §19): discovery, change detection, missing
//! marking and restoration, policy skips, cancellation, idempotency,
//! job queueing.

use crate::tests::common::{register_dir_source, register_dir_source_with, scan};
use crate::{ScanRequest, ScanSummary, Scanner};
use orbok_core::{FileStatus, HiddenFilePolicy, JobStatus, SourceId, SymlinkPolicy};
use orbok_db::Catalog;
use orbok_db::repo::{FileRepository, IndexJobRepository};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn status_count(counts: &[(FileStatus, u64)], status: FileStatus) -> u64 {
    counts
        .iter()
        .find(|(s, _)| *s == status)
        .map(|(_, n)| *n)
        .unwrap_or(0)
}

/// **Cause found (Task 116).** The macOS failures of this test and of
/// `unsupported_types_cataloged` (run `36019073166`) were a file *seen during
/// the scan* being marked `missing`: timestamps were written with trailing
/// zeros trimmed, so `…29.123456Z` sorted before `…29.1234Z` although it is
/// later, and the missing check compared them as text. macOS clocks have
/// microsecond resolution, so trailing zeros are common there. Timestamps are
/// now fixed width and "seen by this scan" is a scan number, not a time
/// (`task116_time_and_events.rs` reproduces it on any platform). The snapshot
/// below is kept: it is cheap, and it is what would explain the next one.
///
/// Task 021: `new_files_discovered_and_jobs_queued` has flaked twice on
/// macOS CI, cleared both times on rerun, with the failing assertion's
/// own log unrecoverable afterward (GitHub serves the latest attempt's
/// log under the superseded attempt's job id). This renders everything
/// needed to explain **whichever of the test's six assertions trips** --
/// the log is gone, so which one failed is itself unknown -- from a
/// single failure, no second run required:
///
/// - The full `ScanSummary`, not just whichever count the failing
///   assertion happened to check.
/// - A recursive listing of the temp root with each entry's type, size
///   and mtime -- catches an unexpected extra/missing filesystem entry
///   directly (Review 181 §2: size/mtime are not decoration, since
///   `policy.rs`'s `max_file_size_bytes` skip and this suite's own
///   staleness detection both turn on them; an entry that is present but
///   has an unexpected size or timestamp is a live explanation for a
///   wrong `new_files` that a type-only listing would render invisible).
/// - The `files` row this scan actually wrote for each entry --
///   `canonical_path` (alongside the path the test itself computed via
///   `fs::canonicalize`, to catch a canonicalization mismatch: macOS's
///   `$TMPDIR` is a symlink into `/private/var/folders/...`), plus
///   `file_status` and whether `content_hash` is present (Review 181 §2:
///   without these the snapshot explained only the `new_files` and
///   directory-listing assertions -- two of six).
/// - The `index_jobs` rows for this source: job type and status per row
///   (Review 181 §2: covers the two job-count assertions, which the
///   original snapshot said nothing about at all).
fn diagnostic_context(
    catalog: &Catalog,
    source_id: &SourceId,
    root: &Path,
    summary: &ScanSummary,
) -> String {
    let mut ctx = String::new();
    let _ = writeln!(ctx, "ScanSummary: {summary:?}");

    let _ = writeln!(
        ctx,
        "temp root (as the test constructed it): {}",
        root.display()
    );
    match fs::canonicalize(root) {
        Ok(canonical) => {
            let _ = writeln!(
                ctx,
                "temp root (test-computed canonical form): {}",
                canonical.display()
            );
        }
        Err(error) => {
            let _ = writeln!(
                ctx,
                "temp root canonicalization failed in the test: {error}"
            );
        }
    }

    let _ = writeln!(ctx, "recursive directory listing:");
    list_dir_into(root, 1, &mut ctx);

    let _ = writeln!(
        ctx,
        "catalog `files` rows for this source (canonical_path as the scanner wrote it, display_path, file_status, has_content_hash):"
    );
    let conn = catalog.lock();
    match conn.prepare(
        "SELECT canonical_path, display_path, file_status, content_hash IS NOT NULL \
         FROM files WHERE source_id = ?1",
    ) {
        Ok(mut stmt) => {
            let rows = stmt.query_map([source_id.as_str()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            });
            match rows {
                Ok(rows) => {
                    for row in rows.flatten() {
                        let _ = writeln!(
                            ctx,
                            "  canonical_path={} display_path={} file_status={} has_content_hash={}",
                            row.0, row.1, row.2, row.3
                        );
                    }
                }
                Err(error) => {
                    let _ = writeln!(ctx, "  <query_map failed: {error}>");
                }
            }
        }
        Err(error) => {
            let _ = writeln!(ctx, "  <prepare failed: {error}>");
        }
    }

    let _ = writeln!(
        ctx,
        "catalog `index_jobs` rows for this source (job_type, status):"
    );
    match conn.prepare("SELECT job_type, status FROM index_jobs WHERE source_id = ?1") {
        Ok(mut stmt) => {
            let rows = stmt.query_map([source_id.as_str()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            });
            match rows {
                Ok(rows) => {
                    for row in rows.flatten() {
                        let _ = writeln!(ctx, "  job_type={} status={}", row.0, row.1);
                    }
                }
                Err(error) => {
                    let _ = writeln!(ctx, "  <query_map failed: {error}>");
                }
            }
        }
        Err(error) => {
            let _ = writeln!(ctx, "  <prepare failed: {error}>");
        }
    }

    ctx
}

fn list_dir_into(dir: &Path, depth: usize, ctx: &mut String) {
    let Ok(entries) = fs::read_dir(dir) else {
        let _ = writeln!(ctx, "{}<unreadable: {}>", "  ".repeat(depth), dir.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let kind = if path.is_symlink() {
            "symlink"
        } else if path.is_dir() {
            "dir"
        } else if path.is_file() {
            "file"
        } else {
            "other"
        };
        let metadata = fs::symlink_metadata(&path).ok();
        let size = metadata
            .as_ref()
            .map(|m| m.len().to_string())
            .unwrap_or_else(|| "?".to_string());
        let mtime = metadata
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| format!("{}s", d.as_secs()))
            .unwrap_or_else(|| "?".to_string());
        let _ = writeln!(
            ctx,
            "{}{} [{kind}, size={size}, mtime={mtime}]",
            "  ".repeat(depth),
            path.display()
        );
        if path.is_dir() && !path.is_symlink() {
            list_dir_into(&path, depth + 1, ctx);
        }
    }
}

// RFC-004 §19 test 1: scan empty source.
#[test]
fn empty_source_scans_clean() {
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());

    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.seen_files, 0);
    assert_eq!(summary.new_files, 0);
    assert_eq!(summary.missing_files, 0);
    assert!(!summary.canceled);
}

// RFC-004 §19 test 2: new files discovered and recorded; §19 test 12:
// extract jobs queued for new files.
#[test]
fn new_files_discovered_and_jobs_queued() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.md"), "# A").unwrap();
    fs::create_dir(root.path().join("sub")).unwrap();
    fs::write(root.path().join("sub/b.txt"), "B").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());

    let summary = scan(&catalog, &source.source_id);
    // Task 021: captured once, right after the scan, and reused for
    // every assertion below -- nothing mutates the catalog or the temp
    // root between here and the end of the test, so one snapshot
    // describes the state every assertion below is checking.
    let ctx = diagnostic_context(&catalog, &source.source_id, root.path(), &summary);
    assert_eq!(summary.new_files, 2, "{ctx}");
    assert_eq!(summary.queued_index_jobs, 2, "{ctx}");

    let files = FileRepository::new(&catalog);
    let counts = files.count_by_status(&source.source_id).unwrap();
    assert_eq!(status_count(&counts, FileStatus::Discovered), 2, "{ctx}");

    // Records carry hash + display path.
    let canonical_root = fs::canonicalize(root.path()).unwrap();
    let expected_path = canonical_root.join("a.md");
    let rec = files
        .get_by_path(&source.source_id, &expected_path.to_string_lossy())
        .unwrap_or_else(|error| panic!("get_by_path query failed: {error}\n{ctx}"))
        .unwrap_or_else(|| {
            panic!(
                "get_by_path returned None for {}\n{ctx}",
                expected_path.display()
            )
        });
    assert!(rec.content_hash.is_some(), "{ctx}");
    assert_eq!(rec.display_path, "a.md", "{ctx}");

    let jobs = IndexJobRepository::new(&catalog);
    assert_eq!(jobs.list_queued(10).unwrap().len(), 2, "{ctx}");
    assert!(
        jobs.count_by_status()
            .unwrap()
            .contains(&(JobStatus::Queued, 2)),
        "{ctx}"
    );
}

// RFC-004 §19 test 3 + 11: rescan without changes is a no-op
// (idempotent); unchanged via metadata fast path.
#[test]
fn unchanged_rescan_is_idempotent() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.md"), "# A").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());

    scan(&catalog, &source.source_id);
    let second = scan(&catalog, &source.source_id);
    assert_eq!(second.new_files, 0);
    assert_eq!(second.unchanged_files, 1);
    assert_eq!(second.stale_files, 0);
    assert_eq!(second.missing_files, 0);
    // No duplicate rows.
    let counts = FileRepository::new(&catalog)
        .count_by_status(&source.source_id)
        .unwrap();
    let total: u64 = counts.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 1);
}

// RFC-004 §19 test 4: modified file detected as stale and re-queued.
#[test]
fn modified_file_marked_stale() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a.md");
    fs::write(&path, "v1").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    scan(&catalog, &source.source_id);

    // Pretend the first version was indexed.
    let files = FileRepository::new(&catalog);
    let canonical = fs::canonicalize(&path).unwrap();
    let rec = files
        .get_by_path(&source.source_id, &canonical.to_string_lossy())
        .unwrap()
        .unwrap();
    files.set_status(&rec.file_id, FileStatus::Indexed).unwrap();

    // Modify content (size change guarantees the fast check trips).
    fs::write(&path, "version two, longer").unwrap();
    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.stale_files, 1);
    assert!(summary.queued_index_jobs >= 1);

    let rec = files
        .get_by_path(&source.source_id, &canonical.to_string_lossy())
        .unwrap()
        .unwrap();
    assert_eq!(rec.file_status, FileStatus::Stale);
}

// Same size + same content but touched mtime: hash confirms unchanged
// (RFC-004 §9.1/§9.2 hash confirmation step).
#[test]
fn touched_but_identical_content_stays_unchanged() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a.md");
    fs::write(&path, "same").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    scan(&catalog, &source.source_id);

    // Force a metadata difference with identical content.
    let future = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    let file = fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(future).unwrap();
    drop(file);

    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.stale_files, 0);
    assert_eq!(summary.unchanged_files, 1);
}

// RFC-004 §19 tests 5 + 6: deleted file -> missing (never deleted);
// restored file -> back from missing.
#[test]
fn deleted_then_restored_file_round_trip() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a.md");
    fs::write(&path, "content").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    scan(&catalog, &source.source_id);

    fs::remove_file(&path).unwrap();
    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.missing_files, 1);

    let files = FileRepository::new(&catalog);
    let canonical_root = fs::canonicalize(root.path()).unwrap();
    let key = canonical_root.join("a.md");
    let rec = files
        .get_by_path(&source.source_id, &key.to_string_lossy())
        .unwrap()
        .unwrap();
    assert_eq!(rec.file_status, FileStatus::Missing);

    // Restore identical content: record leaves missing without re-queue
    // when the hash still matches — scanner treats it as a change check.
    fs::write(&path, "content").unwrap();
    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.missing_files, 0);
    let rec = files
        .get_by_path(&source.source_id, &key.to_string_lossy())
        .unwrap()
        .unwrap();
    assert_ne!(rec.file_status, FileStatus::Missing);
}

// RFC-004 §19 test 7: hidden files excluded under default policy; test
// 8: excluded directories not descended.
#[test]
fn hidden_and_excluded_components_skipped() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join(".hidden.md"), "h").unwrap();
    fs::create_dir(root.path().join(".git")).unwrap();
    fs::write(root.path().join(".git/config.md"), "g").unwrap();
    fs::create_dir(root.path().join("node_modules")).unwrap();
    fs::write(root.path().join("node_modules/pkg.md"), "n").unwrap();
    fs::write(root.path().join("visible.md"), "v").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    let summary = scan(&catalog, &source.source_id);

    assert_eq!(summary.seen_files, 1);
    assert_eq!(summary.new_files, 1);
}

// Hidden policy Include admits dotfiles.
#[test]
fn hidden_policy_include_admits_dotfiles() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join(".notes.md"), "h").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source_with(
        &catalog,
        root.path(),
        HiddenFilePolicy::Include,
        SymlinkPolicy::Ignore,
    );
    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.new_files, 1);
}

// RFC-004 §19 test 9: symlinks ignored under default policy.
#[cfg(unix)]
#[test]
fn symlinks_ignored_by_default() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("target.md"), "t").unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("target.md"),
        root.path().join("link.md"),
    )
    .unwrap();
    fs::write(root.path().join("real.md"), "r").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.new_files, 1, "only the real file");
}

// RFC-004 §19 test 10: max file size respected.
#[test]
fn oversized_files_skipped() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("small.md"), "ok").unwrap();
    fs::write(root.path().join("big.md"), vec![b'x'; 4096]).unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let mut source = register_dir_source(&catalog, root.path());
    // Tighten the limit directly in the catalog row.
    {
        let conn = catalog.lock();
        conn.execute(
            "UPDATE sources SET max_file_size_bytes = 1024 WHERE source_id = ?1",
            [source.source_id.as_str()],
        )
        .unwrap();
    }
    source.max_file_size_bytes = Some(1024);

    let summary = scan(&catalog, &source.source_id);
    assert_eq!(summary.new_files, 1);
}

// Unsupported types cataloged as unsupported, not failed (RFC-004 §10).
#[test]
fn unsupported_types_cataloged() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("photo.jpg"), [0xFFu8, 0xD8]).unwrap();
    fs::write(root.path().join("doc.md"), "ok").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    let summary = scan(&catalog, &source.source_id);

    assert_eq!(summary.new_files, 1);
    assert_eq!(summary.unsupported_files, 1);
    let counts = FileRepository::new(&catalog)
        .count_by_status(&source.source_id)
        .unwrap();
    assert_eq!(status_count(&counts, FileStatus::Unsupported), 1);
    // No extract job for the unsupported file.
    assert_eq!(summary.queued_index_jobs, 1);
}

// RFC-004 §19 test 13: cancel mid-scan leaves a valid catalog and does
// not mark unseen files missing.
#[test]
fn cancellation_leaves_catalog_valid() {
    let root = tempfile::tempdir().unwrap();
    for i in 0..20 {
        fs::write(root.path().join(format!("f{i}.md")), format!("{i}")).unwrap();
    }
    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());

    // First, a full scan so files exist.
    scan(&catalog, &source.source_id);

    // Cancel immediately: nothing is touched, nothing marked missing.
    let scanner = Scanner::new(&catalog);
    let cancel = AtomicBool::new(true);
    let summary = scanner
        .scan(
            &ScanRequest {
                source_id: source.source_id.clone(),
                force_hash: false,
                enqueue_index_jobs: true,
            },
            &cancel,
        )
        .unwrap();
    assert!(summary.canceled);
    assert_eq!(summary.missing_files, 0);

    let counts = FileRepository::new(&catalog)
        .count_by_status(&source.source_id)
        .unwrap();
    assert_eq!(status_count(&counts, FileStatus::Missing), 0);
}

// RFC-037 §14, Task 035 §5.5: a several-thousand-file change storm.
// `Scanner::scan` writes one `index_jobs` row per new/changed file
// directly (`IndexJobRepository::enqueue`, O(1) per file, no in-memory
// accumulation of the whole batch) -- capacity enforcement is the
// *scheduler*'s job at dispatch time
// (`scheduler_host::tests::a_change_storm_exceeding_queue_capacity_does_not_lose_jobs`
// covers that half directly, since reproducing real backpressure here
// would need `SchedulerConfig::default()`'s real 1,000/2,000 caps' worth
// of files run through actual extraction). What this test measures, on a
// 3,000-file corpus (comfortably "several thousand" without the minutes a
// real end-to-end extraction/embedding run over that many files would
// cost): the scan itself -- discovery, hashing, and enqueueing -- finishes
// promptly and every file is accounted for in the catalog, rather than
// the walk itself becoming the bottleneck or losing files under volume.
#[test]
fn change_storm_of_several_thousand_files_scans_promptly_and_queues_everything() {
    const FILE_COUNT: usize = 3_000;
    let root = tempfile::tempdir().unwrap();
    for i in 0..FILE_COUNT {
        fs::write(root.path().join(format!("doc{i:05}.md")), "# Doc").unwrap();
    }

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());

    let started = std::time::Instant::now();
    let summary = scan(&catalog, &source.source_id);
    let elapsed = started.elapsed();

    assert_eq!(summary.new_files, FILE_COUNT as u64);
    assert_eq!(summary.queued_index_jobs, FILE_COUNT as u64);
    assert_eq!(summary.failed_files, 0);
    assert!(
        elapsed < std::time::Duration::from_secs(15),
        "a {FILE_COUNT}-file scan took {elapsed:?} -- the walk itself must not \
         become the bottleneck a change storm creates"
    );

    let jobs = IndexJobRepository::new(&catalog);
    let queued = jobs.list_queued(u32::MAX).unwrap();
    assert_eq!(
        queued.len(),
        FILE_COUNT,
        "every file's Extract job must land in the catalog -- the DB-level \
         queue is deliberately unbounded; only the in-memory scheduler caps \
         concurrency (RFC-036 §10.3)"
    );
}

// ── RFC-037 §19a rules 5-7 (Review 356): only a complete listing confirms
// a file gone ─────────────────────────────────────────────────────────

/// Rule 2: a file the listing shows but cannot itself be read (`chmod 000`
/// on the file, not its folder) is seen -- it shows the permission status,
/// never `missing`, and nothing prepared from an earlier scan is touched.
/// Skipped when the process can still read a mode-000 file (running as
/// root), so a root CI container cannot produce a false pass.
#[cfg(unix)]
#[test]
fn a_listed_file_that_cannot_be_read_is_not_marked_missing() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a.md");
    fs::write(&path, "content").unwrap();

    // `stat` (so `metadata()`, and the scanner's own fast unchanged-metadata
    // check) needs no permission bits on the file itself, only on its
    // ancestor directories -- only actually opening it to read fails. A
    // file never scanned before always reads it once, to compute its first
    // hash, so this has to be its first scan.
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable_anyway = std::fs::metadata(&path).is_ok() && fs::read(&path).is_ok();
    if readable_anyway {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        eprintln!("skipped: a mode-000 file is readable (running as root)");
        return;
    }
    struct RestorePerms(std::path::PathBuf);
    impl Drop for RestorePerms {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o644));
        }
    }
    let _restore = RestorePerms(path.clone());

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    let summary = scan(&catalog, &source.source_id);
    assert_eq!(
        summary.missing_files, 0,
        "a listed file never becomes missing"
    );

    let canonical_root = fs::canonicalize(root.path()).unwrap();
    let key = canonical_root.join("a.md");
    let files = FileRepository::new(&catalog);
    let rec = files
        .get_by_path(&source.source_id, &key.to_string_lossy())
        .unwrap()
        .unwrap();
    assert_eq!(
        rec.file_status,
        FileStatus::PermissionDenied,
        "it shows the permission status, not missing"
    );
}

/// Component boundary: an unreadable `a` must not protect a deleted file in
/// a sibling whose name merely starts with the same characters (`ab`) --
/// path components, not a string prefix. Skipped when the process can
/// still read a mode-000 directory (running as root).
#[cfg(unix)]
#[test]
fn an_unreadable_folder_does_not_protect_a_sibling_whose_name_is_a_string_prefix_match() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("a")).unwrap();
    fs::create_dir_all(root.path().join("ab")).unwrap();
    fs::write(root.path().join("a").join("inside.md"), "content").unwrap();
    let deleted = root.path().join("ab").join("gone.md");
    fs::write(&deleted, "content").unwrap();

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    scan(&catalog, &source.source_id);
    let files = FileRepository::new(&catalog);
    let canonical_root = fs::canonicalize(root.path()).unwrap();
    // The scanner alone never reaches `Indexed`; set it directly (as this
    // file's own stale-detection tests already do) to stand in for a file
    // the pipeline had already finished preparing.
    let inside_id = files
        .get_by_path(
            &source.source_id,
            &canonical_root.join("a/inside.md").to_string_lossy(),
        )
        .unwrap()
        .unwrap()
        .file_id;
    files.set_status(&inside_id, FileStatus::Indexed).unwrap();

    let locked_dir = root.path().join("a");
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
    let _restore = RestorePerms(locked_dir.clone());

    fs::remove_file(&deleted).unwrap();
    let summary = scan(&catalog, &source.source_id);

    assert_eq!(
        files
            .get_by_path(
                &source.source_id,
                &canonical_root.join("a/inside.md").to_string_lossy()
            )
            .unwrap()
            .unwrap()
            .file_status,
        FileStatus::Indexed,
        "the unreadable folder's own file keeps its status, untouched"
    );
    assert_eq!(
        files
            .get_by_path(
                &source.source_id,
                &canonical_root.join("ab/gone.md").to_string_lossy()
            )
            .unwrap()
            .unwrap()
            .file_status,
        FileStatus::Missing,
        "a string-prefix-matching sibling is not protected: its deleted file is confirmed gone"
    );
    assert_eq!(
        summary.missing_files, 1,
        "exactly the one genuinely deleted file is marked missing"
    );
    assert_eq!(
        summary.erased_files, 1,
        "what was prepared from it is erased in the same pass"
    );
}

/// Rule 7: an empty folder that can still be listed is a complete answer --
/// every file that was in it is confirmed gone, not protected as if the
/// listing itself had failed, and the folder is not reported as
/// unreachable.
#[test]
fn an_emptied_but_still_listable_folder_erases_everything_that_was_in_it() {
    let root = tempfile::tempdir().unwrap();
    for name in ["a.md", "b.md"] {
        fs::write(root.path().join(name), "content").unwrap();
    }

    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    let first = scan(&catalog, &source.source_id);
    assert_eq!(first.new_files, 2, "control: both files prepared");

    fs::remove_file(root.path().join("a.md")).unwrap();
    fs::remove_file(root.path().join("b.md")).unwrap();
    assert!(
        fs::read_dir(root.path()).unwrap().next().is_none(),
        "control: the folder is empty, not gone"
    );

    let summary = scan(&catalog, &source.source_id);
    assert_eq!(
        summary.missing_files, 2,
        "both files are confirmed gone from a complete, empty listing"
    );
    assert_eq!(
        summary.erased_files, 2,
        "what was prepared from them is erased in the same pass"
    );

    let files = FileRepository::new(&catalog);
    let canonical_root = fs::canonicalize(root.path()).unwrap();
    for name in ["a.md", "b.md"] {
        assert_eq!(
            files
                .get_by_path(
                    &source.source_id,
                    &canonical_root.join(name).to_string_lossy()
                )
                .unwrap()
                .unwrap()
                .file_status,
            FileStatus::Missing,
            "{name}'s row stays, as missing -- not deleted"
        );
    }
}

#[test]
fn a_file_type_error_is_recorded_as_a_failure_never_left_unseen() {
    // RFC-037 §19a rule 6, the walk's own entry (Review 358):
    // `DirEntry::file_type()` cannot be forced to fail through a real
    // directory portably (it needs no permission bits on the entry
    // itself, only on its ancestors, same as `stat`), so this drives
    // `Scanner::classify_entry_file_type` directly with a canned `Err`,
    // the way the walk loop would receive one.
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::open_in_memory().unwrap();
    let source = register_dir_source(&catalog, root.path());
    let files = FileRepository::new(&catalog);
    let scanner = Scanner::new(&catalog);
    let mut summary = ScanSummary::default();

    let canonical_root = fs::canonicalize(root.path()).unwrap();
    let path = canonical_root.join("unreadable-entry.md");
    let result: std::io::Result<std::fs::FileType> =
        Err(std::io::Error::other("simulated file_type() failure"));

    let outcome = scanner
        .classify_entry_file_type(&source, &files, &path, &mut summary, result)
        .unwrap();
    assert!(
        outcome.is_none(),
        "the caller is told to skip past this entry, not to use a file type"
    );
    assert_eq!(summary.failed_files, 1);

    let rec = files
        .get_by_path(&source.source_id, &path.to_string_lossy())
        .unwrap()
        .unwrap();
    assert_eq!(
        rec.file_status,
        FileStatus::Failed,
        "the listed file is recorded with a status, never left unseen"
    );
}
