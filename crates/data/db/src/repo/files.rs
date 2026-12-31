//! File catalog repository (RFC-002 §7.3, RFC-004).
//!
//! The scanner drives these operations: upsert on discovery, metadata
//! comparison for change detection, missing-marking for unseen files.
//! File catalog records are persistent catalog data (RFC-001 §5.3) and
//! survive index cleanup.

use crate::catalog::{Catalog, db_err};
use orbok_core::{FileId, FileStatus, OrbokError, OrbokResult, SourceId, now_iso8601};
use rusqlite::{Row, params};

/// A cataloged file.
#[derive(Debug, Clone)]
pub struct FileRecord {
    pub file_id: FileId,
    pub source_id: SourceId,
    pub original_path: String,
    pub canonical_path: String,
    pub display_path: String,
    pub extension: Option<String>,
    pub file_size_bytes: u64,
    pub modified_at: Option<String>,
    pub platform_file_key: Option<String>,
    pub content_hash: Option<String>,
    pub hash_algorithm: Option<String>,
    pub file_status: FileStatus,
    pub last_seen_at: String,
    pub last_indexed_at: Option<String>,
}

/// Parameters for inserting a newly discovered file.
#[derive(Debug, Clone)]
pub struct NewFile {
    pub source_id: SourceId,
    pub original_path: String,
    pub canonical_path: String,
    pub display_path: String,
    pub extension: Option<String>,
    pub metadata: ObservedMetadata,
    pub status: FileStatus,
}

/// Metadata observed on disk during a scan (RFC-004 §9.1 fast check).
#[derive(Debug, Clone, Default)]
pub struct ObservedMetadata {
    pub file_size_bytes: u64,
    pub modified_at: Option<String>,
    pub platform_file_key: Option<String>,
    pub content_hash: Option<String>,
}

const COLUMNS: &str = "file_id, source_id, original_path, canonical_path, display_path, \
     extension, file_size_bytes, modified_at, platform_file_key, content_hash, hash_algorithm, \
     file_status, last_seen_at, last_indexed_at";

/// Repository over the `files` table.
pub struct FileRepository<'a> {
    catalog: &'a Catalog,
}

impl<'a> FileRepository<'a> {
    pub fn new(catalog: &'a Catalog) -> Self {
        Self { catalog }
    }

    /// Fetch a file record by its primary key.
    pub fn get_by_id(&self, id: &FileId) -> OrbokResult<Option<FileRecord>> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare(&format!("SELECT {COLUMNS} FROM files WHERE file_id = ?1"))
            .map_err(db_err)?;
        let mut rows = stmt
            .query_map(params![id.as_str()], row_to_record)
            .map_err(db_err)?;
        match rows.next() {
            Some(r) => Ok(Some(r.map_err(db_err)??)),
            None => Ok(None),
        }
    }

    /// Find a file by the tail of its display_path (test convenience).
    pub fn get_by_path_str(&self, display_path_tail: &str) -> OrbokResult<Option<FileRecord>> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM files WHERE display_path LIKE ?1 LIMIT 1"
            ))
            .map_err(db_err)?;
        let mut rows = stmt
            .query_map(
                rusqlite::params![format!("%{display_path_tail}")],
                row_to_record,
            )
            .map_err(db_err)?;
        match rows.next() {
            Some(r) => Ok(Some(r.map_err(db_err)??)),
            None => Ok(None),
        }
    }

    /// Look up a file by its identity key (source, canonical path).
    pub fn get_by_path(
        &self,
        source_id: &SourceId,
        canonical_path: &str,
    ) -> OrbokResult<Option<FileRecord>> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM files WHERE source_id = ?1 AND canonical_path = ?2"
            ))
            .map_err(db_err)?;
        let mut rows = stmt
            .query_map(params![source_id.as_str(), canonical_path], row_to_record)
            .map_err(db_err)?;
        match rows.next() {
            Some(r) => Ok(Some(r.map_err(db_err)??)),
            None => Ok(None),
        }
    }

    /// HANDOFF-038: the file a search result names, by its canonical path
    /// alone. A result carries no file id, and a file under two nested
    /// sources has a row in each; either is the same file on disk, so the
    /// first is returned.
    pub fn find_by_canonical_path(&self, canonical_path: &str) -> OrbokResult<Option<FileRecord>> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM files WHERE canonical_path = ?1 LIMIT 1"
            ))
            .map_err(db_err)?;
        let mut rows = stmt
            .query_map(params![canonical_path], row_to_record)
            .map_err(db_err)?;
        match rows.next() {
            Some(r) => Ok(Some(r.map_err(db_err)??)),
            None => Ok(None),
        }
    }

    /// Insert a newly discovered file.
    pub fn insert(&self, new: NewFile) -> OrbokResult<FileRecord> {
        let id = FileId::generate();
        let now = now_iso8601();
        let hash_algorithm = new.metadata.content_hash.as_ref().map(|_| "sha256");
        let conn = self.catalog.lock();
        conn.execute(
            "INSERT INTO files (file_id, source_id, original_path, canonical_path, display_path, \
             extension, file_size_bytes, modified_at, platform_file_key, content_hash, \
             hash_algorithm, file_status, last_seen_at, last_scanned_at, created_at, updated_at, \
             seen_generation) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?13,?13,?13, \
                     (SELECT scan_generation FROM sources WHERE source_id = ?2))",
            params![
                id.as_str(),
                new.source_id.as_str(),
                new.original_path,
                new.canonical_path,
                new.display_path,
                new.extension,
                new.metadata.file_size_bytes as i64,
                new.metadata.modified_at,
                new.metadata.platform_file_key,
                new.metadata.content_hash,
                hash_algorithm,
                new.status.as_str(),
                now,
            ],
        )
        .map_err(db_err)?;
        drop(conn);
        self.get_by_path_id(&id)
    }

    /// Insert a newly discovered file that lies **below** its folder's top
    /// level, but only while the folder still covers its subfolders (Task
    /// 114). The check and the insert are one statement, so narrowing the
    /// folder to "this folder only" (which erases the rows below the top
    /// level in one transaction) cannot be followed by a scan that had
    /// already started writing one: a scan that read the folder before it was
    /// narrowed gets `None` here and writes nothing.
    pub fn insert_below_top_level(&self, new: NewFile) -> OrbokResult<Option<FileRecord>> {
        let id = FileId::generate();
        let now = now_iso8601();
        let hash_algorithm = new.metadata.content_hash.as_ref().map(|_| "sha256");
        let conn = self.catalog.lock();
        let inserted = conn
            .execute(
                "INSERT INTO files (file_id, source_id, original_path, canonical_path, \
                 display_path, extension, file_size_bytes, modified_at, platform_file_key, \
                 content_hash, hash_algorithm, file_status, last_seen_at, last_scanned_at, \
                 created_at, updated_at, seen_generation) \
                 SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?13,?13,?13, \
                        (SELECT scan_generation FROM sources WHERE source_id = ?2) \
                 WHERE EXISTS (SELECT 1 FROM sources \
                               WHERE source_id = ?2 AND covers_subfolders = 1)",
                params![
                    id.as_str(),
                    new.source_id.as_str(),
                    new.original_path,
                    new.canonical_path,
                    new.display_path,
                    new.extension,
                    new.metadata.file_size_bytes as i64,
                    new.metadata.modified_at,
                    new.metadata.platform_file_key,
                    new.metadata.content_hash,
                    hash_algorithm,
                    new.status.as_str(),
                    now,
                ],
            )
            .map_err(db_err)?;
        drop(conn);
        if inserted == 0 {
            return Ok(None);
        }
        self.get_by_path_id(&id).map(Some)
    }

    fn get_by_path_id(&self, id: &FileId) -> OrbokResult<FileRecord> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare(&format!("SELECT {COLUMNS} FROM files WHERE file_id = ?1"))
            .map_err(db_err)?;
        let mut rows = stmt
            .query_map(params![id.as_str()], row_to_record)
            .map_err(db_err)?;
        match rows.next() {
            Some(r) => r.map_err(db_err)?,
            None => Err(OrbokError::FileNotFound),
        }
    }

    /// Touch a file confirmed unchanged by the metadata check.
    pub fn touch_seen(&self, id: &FileId) -> OrbokResult<()> {
        let now = now_iso8601();
        let conn = self.catalog.lock();
        conn.execute(
            "UPDATE files SET last_seen_at = ?2, last_scanned_at = ?2, updated_at = ?2, \
             seen_generation = (SELECT scan_generation FROM sources WHERE source_id = files.source_id) \
             WHERE file_id = ?1",
            params![id.as_str(), now],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Record changed on-disk metadata and the resulting status
    /// transition (RFC-004 §12 stale detection).
    pub fn update_observed(
        &self,
        id: &FileId,
        metadata: &ObservedMetadata,
        status: FileStatus,
    ) -> OrbokResult<()> {
        let now = now_iso8601();
        let hash_algorithm = metadata.content_hash.as_ref().map(|_| "sha256");
        let conn = self.catalog.lock();
        conn.execute(
            "UPDATE files SET file_size_bytes = ?2, modified_at = ?3, platform_file_key = ?4, \
             content_hash = COALESCE(?5, content_hash), \
             hash_algorithm = COALESCE(?6, hash_algorithm), file_status = ?7, \
             last_seen_at = ?8, last_scanned_at = ?8, updated_at = ?8, \
             seen_generation = (SELECT scan_generation FROM sources WHERE source_id = files.source_id) \
             WHERE file_id = ?1",
            params![
                id.as_str(),
                metadata.file_size_bytes as i64,
                metadata.modified_at,
                metadata.platform_file_key,
                metadata.content_hash,
                hash_algorithm,
                status.as_str(),
                now,
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Set status only. A plain status write: it does **not** say the scanner
    /// saw the file (Task 116 follow-up), so the chunk worker's
    /// `no_text_found` write during a scan cannot save a file the scan never
    /// saw from being marked missing.
    pub fn set_status(&self, id: &FileId, status: FileStatus) -> OrbokResult<()> {
        let conn = self.catalog.lock();
        conn.execute(
            "UPDATE files SET file_status = ?2, updated_at = ?3 WHERE file_id = ?1",
            params![id.as_str(), status.as_str(), now_iso8601()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// The scanner saw this file and could only record a status for it (it is
    /// `permission_denied`, say): the status write **and** the scan's number.
    /// Only the scanner's status-only path calls this; "seen" means the scanner
    /// saw it and nothing else.
    pub fn set_status_seen(&self, id: &FileId, status: FileStatus) -> OrbokResult<()> {
        let conn = self.catalog.lock();
        conn.execute(
            "UPDATE files SET file_status = ?2, updated_at = ?3, \
             seen_generation = (SELECT scan_generation FROM sources WHERE source_id = files.source_id) \
             WHERE file_id = ?1",
            params![id.as_str(), status.as_str(), now_iso8601()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// RFC-004 §11: mark files of `source_id` that the scan numbered
    /// `generation` did not see as Missing -- never Deleted (drives may be
    /// disconnected). Returns the newly missing files' canonical paths
    /// (RFC-037 §19a, HANDOFF-059 follow-up §2: the caller erases what was
    /// prepared from them, including their extraction-cache entries, which
    /// are outside the catalog and addressed by path).
    ///
    /// **An event, not a time (Task 116).** Every file a scan sees records the
    /// folder's current `scan_generation` (`SourceRepository::begin_scan`), so
    /// "not seen by this scan" is `seen_generation < generation`. Before it was
    /// `last_seen_at < <scan start>`, two clock readings compared as text, which
    /// a clock stepping backwards (or trailing-zero-trimmed fractions) got wrong.
    ///
    /// **Only a complete listing confirms a file gone (RFC-037 §19a rule 5,
    /// Review 356).** `protected_prefixes` names every directory `Scanner::scan`
    /// could not fully list this generation (its own `read_dir` failed, or its
    /// entry iterator broke off partway). A candidate under one of them was
    /// never actually seen one way or the other -- it keeps its current status,
    /// exactly as if this scan had not reached it, rather than erasure mistaking
    /// "not listed" for "confirmed gone". Compared by path component
    /// (`Path::starts_with`), not by string prefix: `/a/b` must not protect
    /// `/a/bc`.
    pub fn mark_missing_unseen(
        &self,
        source_id: &SourceId,
        generation: i64,
        protected_prefixes: &[String],
    ) -> OrbokResult<Vec<String>> {
        let mut conn = self.catalog.lock();
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(db_err)?;
        let condition =
            "source_id = ?1 AND seen_generation < ?2 AND file_status NOT IN ('missing', 'deleted')";
        let candidates: Vec<String> = {
            let mut stmt = tx
                .prepare(&format!(
                    "SELECT canonical_path FROM files WHERE {condition}"
                ))
                .map_err(db_err)?;
            stmt.query_map(params![source_id.as_str(), generation], |r| r.get(0))
                .map_err(db_err)?
                .collect::<Result<_, _>>()
                .map_err(db_err)?
        };
        let newly_missing: Vec<String> = candidates
            .into_iter()
            .filter(|path| {
                !protected_prefixes.iter().any(|prefix| {
                    std::path::Path::new(path).starts_with(std::path::Path::new(prefix))
                })
            })
            .collect();
        if !newly_missing.is_empty() {
            let source_id_str = source_id.as_str().to_string();
            let now = now_iso8601();
            // Review 358: one statement per path would blow past SQLite's
            // bound-parameter limit (32,766) on a large deletion -- the
            // scan would then fail, and fail the same way on every later
            // scan. A fixed batch size keeps each statement's parameter
            // count constant no matter how many files went missing.
            const BATCH_SIZE: usize = 500;
            for batch in newly_missing.chunks(BATCH_SIZE) {
                let placeholders: String = (0..batch.len())
                    .map(|i| format!("?{}", i + 3))
                    .collect::<Vec<_>>()
                    .join(",");
                let sql = format!(
                    "UPDATE files SET file_status = 'missing', updated_at = ?2 \
                     WHERE source_id = ?1 AND canonical_path IN ({placeholders})"
                );
                let mut binds: Vec<&dyn rusqlite::ToSql> = Vec::with_capacity(batch.len() + 2);
                binds.push(&source_id_str);
                binds.push(&now);
                for p in batch {
                    binds.push(p);
                }
                tx.execute(&sql, binds.as_slice()).map_err(db_err)?;
            }
        }
        tx.commit().map_err(db_err)?;
        Ok(newly_missing)
    }

    /// Status counts for one source (Indexing/Sources view summaries).
    pub fn count_by_status(&self, source_id: &SourceId) -> OrbokResult<Vec<(FileStatus, u64)>> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare(
                "SELECT file_status, COUNT(*) FROM files WHERE source_id = ?1 GROUP BY file_status",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![source_id.as_str()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for row in rows {
            let (status, count) = row.map_err(db_err)?;
            out.push((FileStatus::parse(&status)?, count as u64));
        }
        Ok(out)
    }

    /// Count files with a specific status across all sources.
    pub fn count_with_status(&self, status: FileStatus) -> OrbokResult<u64> {
        let conn = self.catalog.lock();
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM files WHERE file_status = ?1",
                rusqlite::params![status.as_str()],
                |r| r.get(0),
            )
            .map_err(crate::catalog::db_err)?;
        Ok(n as u64)
    }

    /// The ids of one source's files whose preparation failed (Review 281 §3), for
    /// the folder's Prepare again to ask again for them.
    pub fn failed_file_ids(&self, source_id: &orbok_core::SourceId) -> OrbokResult<Vec<FileId>> {
        let conn = self.catalog.lock();
        let mut stmt = conn
            .prepare("SELECT file_id FROM files WHERE source_id = ?1 AND file_status = 'failed'")
            .map_err(crate::catalog::db_err)?;
        stmt.query_map(params![source_id.as_str()], |r| {
            r.get::<_, String>(0).map(FileId::from_string)
        })
        .map_err(crate::catalog::db_err)?
        .collect::<Result<_, _>>()
        .map_err(crate::catalog::db_err)
    }

    /// Count files for a specific source with a specific status.
    pub fn count_for_source_with_status(
        &self,
        source_id: &orbok_core::SourceId,
        status: FileStatus,
    ) -> OrbokResult<u64> {
        let conn = self.catalog.lock();
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM files WHERE source_id = ?1 AND file_status = ?2",
                rusqlite::params![source_id.as_str(), status.as_str()],
                |r| r.get(0),
            )
            .map_err(crate::catalog::db_err)?;
        Ok(n as u64)
    }
}

fn row_to_record(row: &Row<'_>) -> rusqlite::Result<OrbokResult<FileRecord>> {
    let status: String = row.get(11)?;
    let size: i64 = row.get(6)?;
    Ok((|| {
        Ok(FileRecord {
            file_id: FileId::from_string(row.get::<_, String>(0).map_err(db_err)?),
            source_id: SourceId::from_string(row.get::<_, String>(1).map_err(db_err)?),
            original_path: row.get(2).map_err(db_err)?,
            canonical_path: row.get(3).map_err(db_err)?,
            display_path: row.get(4).map_err(db_err)?,
            extension: row.get(5).map_err(db_err)?,
            file_size_bytes: size as u64,
            modified_at: row.get(7).map_err(db_err)?,
            platform_file_key: row.get(8).map_err(db_err)?,
            content_hash: row.get(9).map_err(db_err)?,
            hash_algorithm: row.get(10).map_err(db_err)?,
            file_status: FileStatus::parse(&status)?,
            last_seen_at: row.get(12).map_err(db_err)?,
            last_indexed_at: row.get(13).map_err(db_err)?,
        })
    })())
}
