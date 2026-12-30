# v1.0.0 Readiness Ledger

This ledger tracks the remaining evidence required before a v1.0.0 release
decision. It is intentionally narrow: it does not open new product scope, add
new RFC requirements, or promote advisory checks.

Controlling scope:

- RFC-019: release readiness gates and manual QA.
- RFC-016: benchmark and retrieval evidence.
- ROADMAP: v1.0.0 requires explicit project-owner confirmation.

Status as of 2026-12-30 (verified against the code at `724625a`). The gate
itself is stated in [`ROADMAP.md`](https://github.com/nabbisen/orbok/blob/main/ROADMAP.md),
"v1.0.0 Gate"; this page holds the commands and the evidence templates.

## Current State

| Area | State | Evidence source |
|---|---|---|
| RFC implementation set | Each RFC's state, including open work, is in the RFC index | [`rfcs/README.md`](https://github.com/nabbisen/orbok/blob/main/rfcs/README.md) |
| Repository-verifiable release gates | In CI on every push; listed with their jobs | [`release_readiness.md`](release_readiness.md) |
| Keyword-only benchmark evidence | Last recorded for v0.23 — before Task 145 rewrote the keyword query and SQLite moved to 3.54, so it no longer measures the current path. CI's `benchmark smoke (10 docs)` runs on every push but is not evidence for the gate | [`benchmark_report.md`](benchmark_report.md) |
| `tract` feature build | Blocking (`release` job, `feature matrix (tract)`) | [`release_readiness.md`](release_readiness.md) |
| Dependency advisories, licences and sources | Blocking: `cargo audit --deny warnings`, and `cargo deny check licenses sources` (RFC-067) | [`dep_audit.md`](dep_audit.md) |

## Remaining v1.0.0 Evidence

| Item | Required evidence | Current state |
|---|---|---|
| Real-model benchmark | `orbok-bench-results.json` with `"mode": "hybrid-real-model"` and non-null `model`; recall@5 >= 0.75; p99 <= 200 ms; indexing throughput >= 10 files/s | **Failing.** Last run 2026-08-11: p99 157.87 ms (pass), indexing 4.8 files/s (fail). The bench must first follow RFC-048 Amendment 1 (model built once), and the e5 prefixes must be fixed before recall is re-measured — HANDOFF-048's update and HANDOFF-012's follow-up |
| Manual QA: Linux | Completed checklist from [`release_readiness.md`](release_readiness.md), including accessibility items | Pending owner sign-off |
| Manual QA: Windows | Completed checklist from [`release_readiness.md`](release_readiness.md) | Pending owner sign-off |
| macOS | Automated coverage only, by owner decision (2026-08-15); see [`release_readiness.md`](release_readiness.md), "Platform scope" | No manual pass required |
| Release publication evidence | Archive, checksum, changelog, tag and release notes | Automated by `release.yml` from 0.33.0 (RFC-068); the owner authorizes each tag |
| Owner release decision | Explicit project-owner confirmation to cut v1.0.0 | Pending |

## Real-Model Benchmark Command

Use the guarded command so a keyword-only run cannot accidentally satisfy the
real-model evidence slot:

```sh
cargo run -p orbok-bench --release --features orbok-embed/tract -- \
  1000 target/orbok-bench/results-real-model \
  --model-dir /path/to/multilingual-e5-small \
  --expect-mode hybrid-real-model
```

Archive both generated files for release review:

- `orbok-bench-results.json`
- `orbok-bench-report.md`

## RFC-048 Timing Evidence Checklist

Use this checklist when rerunning the real-model benchmark for RFC-048 Phase 2
bottleneck classification.

Pre-run:

- Confirm the model directory contains `onnx/model.onnx` and `tokenizer.json`.
- Use a fresh output directory, for example
  `target/orbok-bench/results-real-model-rfc048`.
- Record the commit hash or release tag used for the run.
- Record host OS/hardware and runner name.
- Record the model artifact name; do not record a private full filesystem path
  if it is sensitive.

Run:

```sh
cargo run -p orbok-bench --release --features orbok-embed/tract -- \
  1000 target/orbok-bench/results-real-model-rfc048 \
  --model-dir /path/to/multilingual-e5-small \
  --expect-mode hybrid-real-model
```

Required generated files:

- `target/orbok-bench/results-real-model-rfc048/orbok-bench-results.json`
- `target/orbok-bench/results-real-model-rfc048/orbok-bench-report.md`

Gate checks:

- `mode` is `hybrid-real-model`.
- `model` is non-null and records `model_id`, `name`, `version`, and
  `dimension`.
- `recall_at_k.recall >= 0.75`.
- `search_latency_ms.p99_ms <= 200`.
- `indexing_files_per_sec >= 10`.

Timing fields to inspect:

- `timing_ms.corpus_generation_ms`
- `timing_ms.extraction_chunking_keyword_index_ms`
- `timing_ms.model_load_ms`
- `timing_ms.document_embedding_ms`
- `timing_ms.search.query_embedding_ms.p99_ms`
- `timing_ms.search.vector_scan_ms.p99_ms`
- `timing_ms.search.enrichment_ms.p99_ms`
- `timing_ms.search.total_ms.p99_ms`

Evidence to bring back for RFC-048 review:

- command used;
- terminal summary line;
- generated artifact paths;
- key JSON values for mode, model identity, recall, p99 search latency,
  indexing throughput, and the full `timing_ms` object.

## Real-Model Benchmark Evidence Template

Record one entry for the accepted real-model run. This template is for release
evidence capture; it does not change the thresholds in
[`release_readiness.md`](release_readiness.md).

```text
Run date:
Runner:
Host OS / hardware:
orbok version / commit:
Command:
Output directory:

Generated artifacts:
- orbok-bench-results.json:
- orbok-bench-report.md:

JSON evidence:
- mode: hybrid-real-model
- model.model_id:
- model.name:
- model.version:
- model.dimension:

Gate results:
- recall@5:
- p99 search latency:
- indexing throughput:

Result:
- [ ] Pass
- [ ] Fail

Blocking issues:
- None / list issue references

Notes:
-
```

## Manual QA Evidence Template

Record one entry per platform. This template is for owner evidence capture; it
does not replace the checklist in [`release_readiness.md`](release_readiness.md)
or add new release gates.

```text
Platform:
OS version:
orbok version / commit:
Build or archive tested:
Date:
Tester:

Checklist source:
- docs/src/maintainers/release_readiness.md
- docs/src/maintainers/accessibility.md

Result:
- [ ] Pass
- [ ] Pass with notes
- [ ] Fail

Evidence summary:
- First launch:
- Search:
- Storage:
- Models:
- Settings:
- Privacy:
- Accessibility:

Blocking issues:
- None / list issue references

Notes:
-

Owner sign-off:
- [ ] This platform is accepted for v1.0.0 release readiness.
```

## Stop Rule

Do not start new product/design implementation from this ledger. If new work is
needed, open or select an RFC first. If a finding only affects evidence clarity,
make it a separate review unit.
