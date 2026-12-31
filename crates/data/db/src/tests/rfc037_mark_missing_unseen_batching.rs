//! RFC-037 §19a rule 5, batched (Review 358): `mark_missing_unseen`'s
//! `UPDATE ... IN (...)` binds one parameter per newly missing path, and
//! the bundled SQLite refuses a statement past `SQLITE_MAX_VARIABLE_NUMBER`
//! (32,766) parameters. A large deletion -- a whole archive folder, or
//! rule 7's emptied drive -- must not make the scan fail, and fail the
//! same way on every scan after that.

use crate::Catalog;
use crate::repo::{FileRepository, NewFile, NewSource, ObservedMetadata, SourceRepository};
use orbok_core::{
    FileStatus, HiddenFilePolicy, IndexMode, PersistenceMode, SourceType, SymlinkPolicy,
};

const FILE_COUNT: usize = 40_000;

#[test]
fn forty_thousand_files_missing_at_once_are_all_marked_in_one_call() {
    let catalog = Catalog::open_in_memory().unwrap();
    let sources = SourceRepository::new(&catalog);
    let src = sources
        .insert(NewSource {
            source_type: SourceType::Directory,
            persistence_mode: PersistenceMode::Persistent,
            display_name: None,
            original_path: "/archive".into(),
            canonical_path: "/archive".into(),
            index_mode: IndexMode::Balanced,
            include_patterns: vec!["*.md".into()],
            exclude_patterns: vec![],
            hidden_file_policy: HiddenFilePolicy::Exclude,
            symlink_policy: SymlinkPolicy::Ignore,
            max_file_size_bytes: Some(1024 * 1024),
        })
        .unwrap();
    let files = FileRepository::new(&catalog);
    for i in 0..FILE_COUNT {
        let path = format!("/archive/{i}.md");
        files
            .insert(NewFile {
                source_id: src.source_id.clone(),
                original_path: path.clone(),
                canonical_path: path.clone(),
                display_path: path,
                extension: Some("md".into()),
                metadata: ObservedMetadata {
                    file_size_bytes: 10,
                    modified_at: Some("2026-01-01T00:00:00Z".into()),
                    platform_file_key: None,
                    content_hash: Some("abc".into()),
                },
                status: FileStatus::Discovered,
            })
            .unwrap();
    }

    // None of the 40,000 are seen by the next scan: the whole archive was
    // deleted at once.
    let cutoff = sources.begin_scan(&src.source_id).unwrap();
    let newly_missing = files
        .mark_missing_unseen(&src.source_id, cutoff, &[])
        .unwrap();
    assert_eq!(
        newly_missing.len(),
        FILE_COUNT,
        "one call marks every one of them missing, not just the first batch"
    );

    let missing_count = files
        .count_for_source_with_status(&src.source_id, FileStatus::Missing)
        .unwrap();
    assert_eq!(
        missing_count, FILE_COUNT as u64,
        "the transaction commits: every row's status actually changed"
    );
}
