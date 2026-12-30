# Implementation Handoff — RFC-048: Real-Model Benchmark Performance Recovery

**Project:** orbok\
**RFC:** 048\
**Lifecycle stage:** Accepted; measurement-first recovery sequence in progress (Owner Task 003)\
**Target milestone:** v1.0.0 benchmark readiness\
**Primary owners:** benchmark/search/embed pipeline\
**RFC:** [`../accepted/048-real-model-performance-recovery.md`](../accepted/048-real-model-performance-recovery.md)

> **Scope rule:** Start with measurement. Do not optimize, change thresholds,
> or reroute the release-candidate path until the benchmark identifies the
> dominant real-model bottleneck.

## 1. Trigger

The real-model benchmark evidence from RFC-047 failed:

- p99 search latency: 843.88 ms, target <= 200 ms;
- indexing throughput: 0.3659 files/s, target >= 10 files/s.

Recall@5 passed at 100%, so the immediate blocker is performance, not retrieval
quality.

## 2. Phase 1 — Benchmark Timing Breakdown

Touch likely files:

- `crates/bench/src/lib.rs`
- `crates/bench/src/metrics.rs`
- `crates/bench/src/report.rs`

Tasks:

1. Add structured timing fields to benchmark results.
2. Split indexing timing into:
   - corpus generation;
   - extraction/chunking/keyword indexing;
   - model load;
   - document embedding generation.
3. Split measured search timing where practical into:
   - query embedding;
   - vector scan;
   - result enrichment / total search.
4. Preserve existing top-level JSON fields so existing evidence readers still
   work.
5. Add unit tests for report serialization/Markdown output.
6. Run keyword-only benchmark smoke to prove existing mode still works.

Validation:

- `cargo fmt --all --check`
- `cargo test -p orbok-bench`
- `cargo run -p orbok-bench -- 10 target/orbok-bench/rfc048-smoke --expect-mode keyword-only`
- `git diff --check`

Review point:

- One implementation review package for timing breakdown only.

## 3. Phase 2 — Bottleneck Classification

After owner reruns the guarded real-model benchmark with timing breakdowns:

1. Review the timing evidence.
2. Classify the dominant bottleneck:
   - document embedding;
   - query embedding;
   - vector scan;
   - enrichment;
   - model load;
   - other.
3. Choose the next implementation handoff slice based on measured evidence.

Review point:

- One evidence review package for the timing run.

## 4. Phase 3 — Targeted Recovery

Potential work, selected only after Phase 2:

- Cross-file document embedding batching.
- Bounded embedding concurrency.
- Query embedding cache for repeated measured queries, if product semantics
  justify it.
- Runtime/model configuration adjustment.
- Exact-scan optimization only if scan dominates.
- Enrichment optimization only if enrichment dominates.

Each selected recovery change gets its own implementation review package.

## 5. Stop Conditions

Stop and return to design review if:

- the measured runtime cannot plausibly meet p99 <= 200 ms with the selected
  model/runtime;
- achieving indexing throughput >= 10 files/s requires changing model choice or
  benchmark policy;
- a proposed fix would change user-visible search semantics;
- release thresholds need amendment.

## 6. Non-goals

- Do not lower thresholds.
- Do not proceed to RC review with failing real-model evidence.
- Do not treat keyword-only evidence as passing real-model evidence.
- Do not implement ANN/HNSW unless measurement shows exact scan is the
  bottleneck.
- Do not change model selection in this handoff.

## 7. Definition of Done

RFC-048 is done when:

- timing breakdown implementation is reviewed and committed;
- measured evidence identifies and resolves the real-model performance
  bottleneck, or a later RFC supersedes the performance policy;
- RFC-047 real-model benchmark evidence passes or is formally superseded by a
  later accepted decision.

---

## Update 2026-12-30 (architect, documentation audit): the bench does not follow Amendment 1

Found by the audit of 2026-12-30
(`.git-exclude/reviewed/347-documentation-audit-2026-12-30.md`) and confirmed
by the architect at `724625a`. RFC-048 stays open.

**What is wrong.** RFC-048 Amendment 1 (§4a, owner decision 2026-09-16) says
the p99 gate is measured with the model **constructed once, before any
sample**, each sample through **production's search request path**, and
construction reported separately. `crates/bench/src/metrics.rs` still does
the opposite:

- `measure_search_timing` calls `construct_model` inside the measured loop
  (lines ~168-178) and in the warm-up, once per sample;
- it times `HybridSearchService::search_profile`, while production goes
  through `bootstrap::run_search` (`crates/app/src/bootstrap/search.rs:74`)
  → `HybridSearchService::search_request` (`crates/search/engine/src/hybrid.rs:207`);
- its doc comment still describes `bootstrap::run_search_with`, which no
  longer exists, and the per-search construction RFC-061 Slice 4 removed.

RFC-058 §4a.2 also asks for the sample count in the report; `LatencyMetrics`
(`metrics.rs:13-19`) has no count field (RFC-058 criterion 4).

**The last real-model evidence is a fail.** `orbok-bench-report.md` of
2026-08-11 (kept outside the tree, `.git-exclude/evidence/rfc048-instrumented/`):
p99 157.87 ms (pass) and **indexing 4.8 files/s (fail; gate ≥ 10)**. That run
predates Amendment 1, the e5 prefix fix
(`HANDOFF-012-follow-up-embeddings-know-their-model.md`) and Task 145's
keyword query, so none of its numbers describe the current product.

**Work.**

1. Construct the model once, before the warm-up; record its time in
   `model_construction_ms`, outside the p99.
2. Time each sample through the request path production uses. If the
   per-stage breakdown needs `search_profile`, make production's path and the
   profile one function with an optional timing sink, so the two cannot drift
   again.
3. Add the sample count to `LatencyMetrics` and to both report formats
   (RFC-058 criterion 4).
4. Fix the doc comments to describe what the code does.
5. After HANDOFF-012's follow-up lands (it changes what is embedded), the
   owner or a machine with the model runs the guarded command in
   `docs/src/maintainers/v1_0_readiness.md` and brings back the evidence the
   checklist there names. If indexing is still under 10 files/s, RFC-048 §6
   applies: a follow-up decision, not a relaxed gate.

Tests: a unit test that the measured loop constructs the model once (count
constructions through the existing `construct_model` seam), and that the
report carries the sample count. Mutation: move construction back into the
loop, and the test fails.
