# Architecture Overview

orbok is a Rust workspace of twelve crates, grouped under `crates/` by domain.

## Crate Map

```
crates/
├── app/          orbok            — binary: bootstrap, --check mode, GUI launch
├── bench/        orbok-bench  — benchmark harness
├── core/         orbok-core   — typed IDs, error types, data-lifecycle classes
├── data/
│   ├── cache/    orbok-cache  — localcache wrapper for derived-data payloads
│   ├── db/       orbok-db     — SQLite catalog: migrations, repositories (RFC-002)
│   └── fs/       orbok-fs     — safe file access boundary, source policies, scanner (RFC-003/004)
├── pipeline/
│   ├── extract/  orbok-extract — extractor trait; text, Markdown, HTML, PDF and DOCX extractors; chunker (RFC-005/006/044)
│   └── workers/  orbok-workers — indexing jobs and scheduler, embedding, cleanup, recovery, model download (RFC-011/018/036/050)
├── search/
│   ├── embed/    orbok-embed  — inference backends: mock, ONNX via tract (RFC-021/046)
│   ├── engine/   orbok-search — keyword (FTS5 unicode61 + trigram), vector, hybrid RRF, excerpts, result trust (RFC-007/009/014/060)
│   └── models/   orbok-models — model traits, the download trust root and plan (RFC-012/029/050)
└── ui/           orbok-ui     — snora/iced shell, views, i18n, state (RFC-027/031)
```

## Key Design Rules

1. **orbok-ui never accesses the filesystem** (RFC-027).
2. **Every file read goes through PathGuard** (RFC-003 §8).
3. **The catalog is authoritative**; localcache payloads live in a separate DB (Appendix A §3).
4. **Cleanup runs only from a validated CleanupPlan** (RFC-001 §14).
5. **All user-visible strings live in orbok-ui/src/i18n** — backend crates have no display strings (RFC-031).
6. **orbok-ui uses the Snora Design system** (`snora` `design` feature).
   `AppState.tokens` holds the active `snora::design::Tokens` preset, chosen
   by **Theme** in Settings (`crates/ui/src/theme.rs`): Follow system, Light,
   Dark, High contrast light, High contrast dark. Light and Dark use snora's
   7:1 presets (`Tokens::light_aaa()`, `Tokens::dark_aaa()`, RFC-066);
   "Follow system" follows the system's light, dark or more-contrast choice
   (snora's `system-appearance` feature). Every preset sets a 44 px minimum
   target. No literal size or colour appears in a view: the design-token gate
   (`scripts/check-design-tokens.sh`) enforces it.
7. **The search path reads only folders the person added and has not
   paused**: excerpts and opening a result go through `searchable_path_guard`
   (RFC-060).
8. **The only network access is the model download**, after consent, from a
   pinned revision with every file's size and SHA-256 checked, and
   redirects limited to Hugging Face's hosts (RFC-050, Appendix B).
