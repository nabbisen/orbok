//! Extraction types (RFC-005 §6–§8; RFC-044 hardening).

use orbok_core::{ErrorCategory, OrbokResult};
use orbok_fs::ValidatedPath;
use serde::{Deserialize, Serialize};

// ── Location semantics ──────────────────────────────────────────────────

/// What the position fields (`line_start` / `line_end`) on a segment
/// actually mean in the source format (RFC-044 §12).
///
/// The UI must use this field before deciding how to label a location —
/// never assume "line" for all formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocationKind {
    /// Position fields are 1-based line numbers.
    Lines,
    /// Position fields are 1-based page numbers.
    Pages,
    /// Position fields are 1-based paragraph indices.
    Paragraphs,
    /// Position fields are approximate block indices.
    Blocks,
    /// Position meaning is unknown or not applicable.
    Unknown,
}

impl LocationKind {
    /// Catalog string for `chunk_locations.location_kind` (RFC-060 §6).
    /// `parse` treats anything else -- including a `NULL` column on a row
    /// written before migration 0008 -- as [`LocationKind::Unknown`].
    pub fn as_str(self) -> &'static str {
        match self {
            LocationKind::Lines => "lines",
            LocationKind::Pages => "pages",
            LocationKind::Paragraphs => "paragraphs",
            LocationKind::Blocks => "blocks",
            LocationKind::Unknown => "unknown",
        }
    }

    /// The inverse of [`LocationKind::as_str`], total by construction.
    pub fn parse(s: &str) -> Self {
        match s {
            "lines" => LocationKind::Lines,
            "pages" => LocationKind::Pages,
            "paragraphs" => LocationKind::Paragraphs,
            "blocks" => LocationKind::Blocks,
            _ => LocationKind::Unknown,
        }
    }
}

// ── Segment classification ──────────────────────────────────────────────

/// Segment classification (RFC-005 §8; feeds RFC-006 chunking).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentKind {
    Heading,
    Paragraph,
    CodeBlock,
    ListItem,
    Table,
    Other,
}

/// How precise the recorded location is (RFC-006 §8 vocabulary, shared
/// here because extraction produces the locations).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocationQuality {
    Exact,
    Approximate,
    PageOnly,
    Unknown,
}

impl LocationQuality {
    /// Combine two segments' quality into the quality of a chunk spanning
    /// both: a chunk is only as trustworthy as its least trustworthy
    /// segment (RFC-060 Amendment 1 §4a.2).
    pub(crate) fn combine(self, other: LocationQuality) -> LocationQuality {
        use LocationQuality::*;
        match (self, other) {
            (Unknown, _) | (_, Unknown) => Unknown,
            (Approximate, _) | (_, Approximate) => Approximate,
            (PageOnly, _) | (_, PageOnly) => PageOnly,
            (Exact, Exact) => Exact,
        }
    }
}

/// Derive an [`ExtractedChunk`]'s `location_quality` string from the
/// [`LocationQuality`] of every segment it spans.
///
/// Before RFC-060 Amendment 1 §4a.2, `chunker.rs` read `location_kind` from
/// segments but never `location_quality` — every chunk's quality was a
/// bare literal chosen by which chunking function produced it, not by what
/// the extractor observed. This is the one conversion point that replaces
/// all five of those literals: `Exact` only when every spanned segment is
/// `Exact`; `Approximate`/`PageOnly` (not distinguished in the chunk-level
/// string — both mean "do not treat this as exact") when at least one
/// segment is either and none are `Unknown`; `Unknown` when there are no
/// segments at all, or any segment's quality is itself `Unknown`.
pub fn chunk_location_quality(
    segment_qualities: impl IntoIterator<Item = LocationQuality>,
) -> &'static str {
    let combined = segment_qualities
        .into_iter()
        .reduce(LocationQuality::combine);
    match combined {
        None => "unknown",
        Some(LocationQuality::Exact) => "exact",
        Some(LocationQuality::Approximate) | Some(LocationQuality::PageOnly) => "approximate",
        Some(LocationQuality::Unknown) => "unknown",
    }
}

// ── Resource limits ─────────────────────────────────────────────────────

/// Per-extraction resource limits (RFC-044 §9).
///
/// Conservative defaults keep extraction bounded on any machine.
/// Values are configurable by the app layer; do not hard-code them
/// in extractors.
#[derive(Debug, Clone)]
pub struct ExtractLimits {
    /// Maximum file size to read at all.
    pub max_file_bytes: u64,
    /// Maximum total extracted characters across all segments.
    pub max_extracted_chars: u64,
    /// Maximum number of segments to produce.
    pub max_segments: usize,
    /// Maximum PDF pages to process.
    pub max_pdf_pages: usize,
    /// Maximum uncompressed size of a single DOCX ZIP entry.
    pub max_docx_xml_bytes: u64,
    /// Maximum uncompressed size of any ZIP entry.
    pub max_zip_entry_bytes: u64,
    /// Maximum HTML file size.
    pub max_html_bytes: u64,
}

impl Default for ExtractLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 64 * 1024 * 1024, // 64 MiB
            max_extracted_chars: 5_000_000,
            max_segments: 20_000,
            max_pdf_pages: 1_000,
            max_docx_xml_bytes: 32 * 1024 * 1024,  // 32 MiB
            max_zip_entry_bytes: 64 * 1024 * 1024, // 64 MiB
            max_html_bytes: 32 * 1024 * 1024,      // 32 MiB
        }
    }
}

/// Context passed into every extractor call (RFC-044 §9.3).
#[derive(Debug, Clone, Default)]
pub struct ExtractContext {
    pub limits: ExtractLimits,
}

// ── Structured warnings ─────────────────────────────────────────────────

/// Warnings about partial or degraded extraction (RFC-044 §10).
///
/// A non-empty `warnings` list means the output is honest but incomplete.
/// The UI maps these to plain-language messages; raw variant names must
/// not appear in default user-facing copy.
///
/// **Do not add `#[serde(tag = "...")]` (an internal tag) to this enum, or to
/// any type that is stored in the extraction cache.** The cache's codec is
/// bincode, which is not self-describing: an internally tagged enum can be
/// written but not read back (`Serde(AnyNotSupported)`). Until Task 077 this
/// enum was internally tagged, so an extraction that produced *any* warning --
/// a document over its size limit, a scanned PDF -- wrote a cache entry that
/// the chunk job then failed to read, and the file never became searchable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractWarning {
    /// Generic content was skipped; `reason` is for logs only.
    SomeContentSkipped { reason: String },
    /// These PDF pages could not be read.
    SomePagesUnreadable { pages: Vec<u32> },
    /// PDF has pages but no extractable text — likely scanned.
    PossiblyScannedPdf,
    /// A resource limit stopped extraction early.
    SizeLimitReached { limit_name: String },
    /// File uses an encoding orbok could not read.
    EncodingUnsupported,
    /// A document part (e.g. footnotes, embedded object) was skipped.
    UnsupportedDocumentPart { part: String },
    /// Location fields are approximate, not exact.
    ApproximateLocationOnly,
    /// Malformed content was partially recovered and included.
    MalformedContentRecovered,
}

// ── Core segment and output types ───────────────────────────────────────

/// One extracted, normalized segment with source location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtractedSegment {
    pub kind: SegmentKind,
    /// Normalized text (norm-v1).
    pub text: String,
    /// 1-based inclusive position range; meaning depends on `location_kind`.
    pub line_start: u32,
    pub line_end: u32,
    /// What the position fields represent for this format (RFC-044 §12).
    pub location_kind: LocationKind,
    /// Heading trail ("Guide > Install > Linux"), when structure exists.
    pub heading_path: Option<String>,
    pub location_quality: LocationQuality,
}

/// Extraction result for one file (RFC-005 §7; RFC-044 §10.3).
///
/// This payload is cached under the `extract-segments:v2` namespace
/// (Appendix A §7). The cache's codec is bincode, which reads fields in
/// order and cannot skip a missing one, so `#[serde(default)]` on `warnings`
/// does **not** make an older payload readable: a change to this shape needs
/// a new namespace (Task 077 moved it from `:v1` to `:v2`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtractOutput {
    pub extractor_name: String,
    pub extractor_version: String,
    pub normalization_version: String,
    pub segments: Vec<ExtractedSegment>,
    pub char_count: u64,
    /// Structured warnings about partial or degraded extraction.
    /// Empty means the file was fully and cleanly processed.
    #[serde(default)]
    pub warnings: Vec<ExtractWarning>,
}

// ── Neutral chunk type (RFC-044 §14 Option B) ───────────────────────────

/// A chunk ready for the pipeline, with no dependency on `orbok-db`.
///
/// The pipeline layer (`orbok-workers`) maps this to
/// `orbok_db::repo::ChunkSpec`. This keeps `orbok-extract` free of any
/// database dependency (RFC-044 §14.6).
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedChunk {
    pub chunk_kind: &'static str,
    pub chunk_ordinal: u32,
    pub heading_path: Option<String>,
    pub title: Option<String>,
    pub normalized_text: String,
    pub location_kind: LocationKind,
    pub line_start: u32,
    pub line_end: u32,
    pub byte_start: Option<u64>,
    pub byte_end: Option<u64>,
    pub location_quality: &'static str,
    pub parent_idx: Option<usize>,
}

// ── DocumentExtractor trait ─────────────────────────────────────────────

/// A document extractor (RFC-005 §6; RFC-044 §9.3 / §18.4).
///
/// Implementations must:
/// - read only through the [`ValidatedPath`] they are given;
/// - honour the limits in [`ExtractContext`];
/// - return typed failure categories, never panic on malformed input;
/// - populate `location_kind` correctly for their format.
pub trait DocumentExtractor: Send + Sync {
    /// Stable name recorded in `extraction_records.extractor_name`.
    fn name(&self) -> &'static str;
    /// Version recorded for staleness detection (RFC-005 §9).
    fn version(&self) -> &'static str;
    /// Extensions (lowercase, no dot) this extractor handles.
    fn supported_extensions(&self) -> &'static [&'static str];

    /// Extract and normalize, honoring resource limits.
    ///
    /// This is the primary entry point. The default implementation
    /// delegates to [`extract_legacy`] for backward compatibility during
    /// the migration period; built-in extractors override this directly.
    fn extract_with_context(
        &self,
        path: &ValidatedPath,
        context: &ExtractContext,
    ) -> OrbokResult<ExtractOutput> {
        // Default: forward to the legacy signature.
        // Remove once all built-in extractors are migrated.
        let _ = context; // context used by overrides
        self.extract(path)
    }

    /// Legacy entry point (no limits). Kept for the migration period;
    /// callers should prefer [`extract_with_context`].
    fn extract(&self, path: &ValidatedPath) -> OrbokResult<ExtractOutput>;
}

// ── Helper ──────────────────────────────────────────────────────────────

/// Classify a read failure (RFC-005 §13).
pub fn read_error_category(e: &std::io::Error) -> ErrorCategory {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => ErrorCategory::PermissionDenied,
        std::io::ErrorKind::NotFound => ErrorCategory::SourceMissing,
        _ => ErrorCategory::ReadError,
    }
}

// HANDOFF-066 follow-up: moved to the end of the file -- a newer clippy
// (`items_after_test_module`) flags every non-test item that follows a
// `#[cfg(test)]` module, and this one used to sit between two of them.
#[cfg(test)]
mod location_quality_tests {
    use super::*;

    #[test]
    fn all_exact_segments_yield_exact() {
        assert_eq!(
            chunk_location_quality([LocationQuality::Exact, LocationQuality::Exact]),
            "exact"
        );
    }

    #[test]
    fn any_approximate_or_page_only_yields_approximate() {
        assert_eq!(
            chunk_location_quality([LocationQuality::Exact, LocationQuality::PageOnly]),
            "approximate"
        );
        assert_eq!(
            chunk_location_quality([LocationQuality::Exact, LocationQuality::Approximate]),
            "approximate"
        );
    }

    #[test]
    fn any_unknown_yields_unknown_even_alongside_exact() {
        assert_eq!(
            chunk_location_quality([LocationQuality::Exact, LocationQuality::Unknown]),
            "unknown"
        );
    }

    #[test]
    fn no_segments_yields_unknown() {
        assert_eq!(chunk_location_quality([]), "unknown");
    }
}
