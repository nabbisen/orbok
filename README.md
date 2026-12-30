<p align="center">
  <img src="https://github.com/nabbisen/orbok/raw/0.32.0/packaging/linux/icons/hicolor/256x256/apps/io.github.nabbisen.orbok.png" alt="orbok icon" width="128" height="128">
</p>

# orbok

[![crates.io](https://img.shields.io/crates/v/orbok?label=rust)](https://crates.io/crates/orbok)
[![Rust Documentation](https://docs.rs/orbok/badge.svg?version=latest)](https://docs.rs/orbok)
[![Dependency Status](https://deps.rs/crate/orbok/latest/status.svg)](https://deps.rs/crate/orbok)
[![License](https://img.shields.io/github/license/nabbisen/orbok)](LICENSE)

**Local-first AI document search — private and storage-aware.**

---

## Overview

orbok searches your local files by combining exact keyword retrieval
and dense vector (semantic) search, fused with Reciprocal Rank Fusion.
Everything runs on your computer. Document contents are never sent to an
external server.

Supported document types (current): plain text, Markdown, HTML, PDF, DOCX, CSV,
and common source-code files.

---

## Why orbok

| Need | orbok |
|---|---|
| Search by exact identifier or error code | Keyword index (FTS5) |
| Search by meaning or concept | Local embedding model |
| Privacy — no cloud upload | All processing is local by default |
| Mixed Japanese and English documents | A second, trigram keyword index for Japanese and partial words |
| Understand what is stored | Storage dashboard with cleanup controls |

---

## Quick Start

orbok is published on crates.io, and as a source archive on each
[GitHub release](https://github.com/nabbisen/orbok/releases).

```sh
# Install from crates.io (requires Rust 1.91+)
cargo install orbok

# Or, inside an unpacked release archive
cargo install --path crates/app --locked

# Launch the GUI
orbok

# Validate the backend without a display (CI / headless)
ORBOK_DATA_DIR=/tmp/orbok-test orbok --check
```

On first launch, orbok asks you to add a folder. It scans that folder and
prepares it for search.

Semantic search requires a local embedding model; keyword search
works with no models installed at all.

---

## Design Notes

### Local-first by design

orbok does not copy your source files. It stores derived indexes
(chunk offsets, FTS5 tokens, embeddings) and metadata.

It also caches the **extracted text** of each indexed document in
`orbok-cache.sqlite3`, so that changing the embedding model does not require
re-parsing every PDF. That cache has a 90-day freshness limit — an entry older
than that is never served, forcing a fresh extraction — and both
**"Reset saved app data..."** and the Storage view's **"Clear extracted text"** erase it
outright, on demand, regardless of age (RFC-059).

Data is classified into three lifecycle layers (RFC-001):

- **Persistent catalog** — source registrations, settings, file metadata.
  Never deleted by routine cleanup.
- **Rebuildable indexes** — keyword index, embedding vectors. Deletable
  and rebuildable from source files at any time.
- **Ephemeral cache** — the extracted text above. Rebuildable from source
  files. It has the 90-day freshness limit, an on-demand full erase, and a
  20,000-entry bound applied automatically when indexing goes idle, least
  recently used first (RFC-059).

### Security boundary

The Rust backend enforces a strict source allowlist (RFC-003): the frontend
requests data through typed service calls and never reads arbitrary filesystem
paths. Every file read, including the excerpts shown in results and opening a
result, goes through that guard, and a folder that is paused or removed is no
longer readable (RFC-060).

### Keyword search

SQLite FTS5, with two indexes: unicode61 for words and identifiers, and a
trigram index for Japanese and other CJK text and for partial words
(RFC-014). Both are contentless: tokens are indexed, the text is not kept.
Excerpts are read from the source file by line (text, Markdown, code) or from
the extracted-text cache (PDF, DOCX, HTML) (RFC-060).

### Semantic search (optional)

Local dense embedding with `multilingual-e5-small`, run in pure Rust by
`tract` (ONNX). orbok downloads it only when you agree, from a pinned
revision, and checks every file's size and SHA-256 before using it (RFC-050).
Model files stay on your machine.

Known limitations, tracked in [`ROADMAP.md`](ROADMAP.md): searches and
documents are not yet given the `query: ` / `passage: ` prefixes the model
expects, and a model chosen from your own files is recorded as the default
model, so its vectors are not kept apart.

### Disk use

orbok keeps separate databases: `orbok-catalog.sqlite3` for the
authoritative catalog and `orbok-cache.sqlite3` for the localcache
payload store (per Appendix A of the RFC set). The **Storage** view shows
what each part uses and how to clear it.

---

## More Detail

Full documentation is in `docs/` (mdbook):

- [Features and tutorials](docs/src/users/features.md)
- [Architecture overview](docs/src/maintainers/architecture.md)
- [RFC index](rfcs/README.md)
- [Roadmap and open work](ROADMAP.md)
- [Privacy policy](PRIVACY.md)

## License

orbok is licensed under [Apache-2.0](LICENSE). Dependencies are checked
against the RustSec advisory database with `cargo-audit`, and their
licences and sources with `cargo-deny`, on every change.
