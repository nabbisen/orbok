//! # orbok-search
//!
//! orbok's retrieval layer: keyword search over two contentless SQLite FTS5
//! indexes (`chunk_fts`, unicode61, RFC-007; `chunk_fts_trigram`, for CJK and
//! partial words, RFC-014), exact vector search, hybrid fusion by Reciprocal
//! Rank Fusion (RFC-009), excerpts, and result trust (RFC-038, RFC-060).
//!
//! Design properties:
//! - **no retrievable text in the index**: both FTS5 tables are contentless
//!   (RFC-007 §8.1); excerpts are read from the source file by line, or from
//!   the extracted-text cache for PDF, DOCX and HTML (RFC-060 §6);
//! - **only searchable folders are read**: excerpts go through a path guard
//!   that admits only registered, unpaused folders (RFC-060);
//! - **safe query building**: user input is converted into quoted FTS5
//!   phrase terms, never spliced into MATCH syntax (RFC-015 §13);
//! - **engine behind a trait**: another keyword engine can replace FTS5
//!   (RFC-007 §6) without touching callers.
//!
//! Built for the orbok application; the API is not promised to be stable.

pub mod filter;
mod fts5;
pub mod hybrid;
pub mod multilingual;
mod query;
pub mod result_trust;
pub mod rrf;
pub mod service;
pub mod snippet;
pub mod vector;

#[cfg(test)]
mod tests;

pub use filter::{
    ActiveFilter, ChangedFilter, KindFilter, LanguageFilter, ReadyFilter, SearchStyle,
    SuggestedFilter,
};
pub use fts5::Fts5KeywordEngine;
pub use hybrid::{HybridSearchService, SearchMode, SearchProfile, SearchRequest, SearchTiming};
pub use multilingual::{MultilingualKeywordEngine, contains_cjk, normalize_query};
pub use query::build_match_expression;
pub use result_trust::{
    ResultRecoveryAction, ResultTrustState, ResultWarningSummary, SearchResultTrust,
};
pub use rrf::{FusedCandidate, rrf_fuse, rrf_fuse_keyword_lists};
pub use service::{MatchBadge, SearchResult, SearchService};
pub use vector::ExactVectorSearch;

use orbok_core::{ChunkId, FileId, OrbokResult};

/// One document handed to the keyword indexer (normalized chunk text,
/// RFC-007 §9). The text is consumed for indexing and never stored.
#[derive(Debug, Clone)]
pub struct KeywordDocument {
    pub chunk_id: ChunkId,
    pub title: Option<String>,
    pub heading_path: Option<String>,
    pub normalized_text: String,
}

/// One keyword retrieval candidate (RFC-007 §10): rank is 1-based.
/// RRF fusion (RFC-009) consumes ranks, not scores.
///
/// `score`'s meaning depends on which path produced this candidate, and
/// the two disagree (Review 197 §6): `Fts5KeywordEngine::search` writes
/// the engine-native BM25 relevance (lower = better, FTS5's `bm25()`
/// convention) for a non-CJK query; `rrf_fuse_keyword_lists` writes a
/// fused RRF score (higher = better) for a CJK query, which
/// `multilingual.rs`'s own doc on that function already warns callers
/// not to treat as one. Inert today — nothing sorts on `score` after it
/// reaches `SearchResult.keyword_score` (`hybrid.rs`'s only other writer,
/// the reranker's own score inside `rerank_results`, was deleted in
/// Task 040) — but do not add a new comparison against this field
/// without resolving the inversion first.
#[derive(Debug, Clone)]
pub struct KeywordCandidate {
    pub chunk_id: ChunkId,
    pub file_id: FileId,
    pub rank: u32,
    pub score: f64,
}

/// The keyword engine boundary (RFC-007 §6).
pub trait KeywordSearchEngine {
    /// Index (or reindex) documents. Existing entries for the same
    /// chunk are replaced.
    fn index(&self, documents: &[KeywordDocument]) -> OrbokResult<()>;

    /// Remove chunks from the index.
    fn delete(&self, chunk_ids: &[ChunkId]) -> OrbokResult<()>;

    /// Retrieve the top `limit` candidates for a raw user query.
    fn search(&self, query: &str, limit: u32) -> OrbokResult<Vec<KeywordCandidate>>;
}
