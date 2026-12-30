# HANDOFF-012 follow-up: vectors know which model made them, and e5 gets its prefixes

**RFCs:** [RFC-012](../done/012-model-registry-and-installation-workflow.md)
§11.1 and acceptance criterion 5 ("Embedding model change marks embeddings
stale"), and [RFC-021](../done/021-default-embedding-model-selection.md) (the
default model is `intfloat/multilingual-e5-small`).
**Written:** 2026-12-30, by the architect, from the documentation audit of
that date (`.git-exclude/reviewed/347-documentation-audit-2026-12-30.md`).
**Lands in:** the release after 0.33.0. No version number is created by this work.

## Why

Two defects in search by meaning. Both were confirmed by the architect in the
code at `724625a`.

### 1. e5 is used without the prefixes its model card requires

`multilingual-e5-small` is trained so that each text starts with `query: ` (a
search) or `passage: ` (a document). Its model card says to do this "even for
non-English texts", or quality drops. orbok sends neither:

- query: `crates/search/engine/src/hybrid.rs:256` embeds the raw query;
- documents: `crates/pipeline/workers/src/embedding.rs:149-156` embeds
  `heading\ntext` with no prefix.

The only `query: ` in the code is the startup check
(`crates/pipeline/workers/src/model_lifecycle.rs:377`). The 2026-09-01 audit
found this and it was recorded in `ROADMAP.md` only, so it was never assigned.
The recall figure in the v1.0.0 gate was measured without the prefixes.

### 2. Every model is recorded as the same model

`bootstrap/embedding_resolution.rs:104-131` registers whatever model it loads
under `RECOMMENDED_MODEL_NAME`/`RECOMMENDED_MODEL_VERSION`
(`multilingual-e5-small`/`v1`, `crates/search/embed/src/lib.rs:54-55`), because
`recommended_config_from_model_dir` fills them in for **any** folder. A person
who uses "Files you already have" with a different 384-dimension model gets the
same `model_id`, so vectors from two different models are compared with each
other and search by meaning ranks by noise. A model of another dimension fails
safely (`tract_backend.rs:366`, dimension mismatch).

RFC-012 §11.1 requires a model change to mark the old vectors stale. The two
functions for it (`mark_embedding_dependents_stale`, `mark_stale_for_model`)
have no production caller, so RFC-012 carries an unmet criterion while in
`done/`.

What already works and must keep working: vectors are stored per `model_id`
(`repo/embeddings.rs:56`), search reads only the current `model_id`
(line 91), and on a model change or at startup `backfill_embeddings`
(`scheduler_host.rs:709`) queues every chunk that has no vector under the
current `model_id` (Task 055).

## The rule

1. **One place defines how a model's inputs are written.** For e5: queries
   start with `query: `, document chunks with `passage: `. Both the indexing
   path and the search path go through that one place; neither can embed text
   without it. (A shape that makes this impossible to forget, such as
   `embed_query` and `embed_passages` on the model in place of callers using
   `embed_batch` directly, is preferred over a convention.)
2. **A vector's model identity changes whenever its numbers would.** That is
   when the model files change, or when the way inputs are written changes.
   - The managed download: its identity comes from the trusted manifest
     (`DEFAULT_TRUSTED_MODEL.manifest_id`, `crates/search/models/src/trust.rs:43`)
     plus the input-recipe version.
   - A folder the person chose: its identity comes from the content of its
     two files (`onnx/model.onnx`, `tokenizer.json`) plus the input-recipe
     version. Hash at "Use this model". At startup, re-hash only when a
     file's size or modification time differs from what was recorded, so
     startup does not read 470 MB every time.
3. **When the identity changes, the old vectors are erased**, not kept as
   stale. They can never be used again and they are rebuildable. The
   existing backfill then prepares every chunk again under the new identity,
   in the background. Keyword search is unaffected while that runs.

This release therefore prepares search by meaning again, once, for every
existing library: the vectors made without prefixes are erased under rule 3.
That is the intended effect, and the CHANGELOG says so.

## What to build

1. The input recipe (rule 1) in `orbok-embed`, used by
   `crates/pipeline/workers/src/embedding.rs` and
   `crates/search/engine/src/hybrid.rs`. The startup check
   (`model_lifecycle.rs:377`) uses it too, in place of its literal.
2. The identity (rule 2), replacing the fixed name/version in
   `ensure_embedding_model_registered`. Where the chosen folder's hash and
   file stamps are stored is your choice. The catalog's `models` table already
   has `local_path`, `size_bytes`, and `model_version`; a migration is
   acceptable under RFC-062's rules.
3. Erasure on identity change (rule 3): wire it where the scheduler host
   acquires a model (`scheduler_host.rs:390, 467`), before
   `backfill_embeddings`. Remove `mark_embedding_dependents_stale` /
   `mark_stale_for_model` if nothing else needs them. The Storage view's
   numbers then drop by what was erased.
4. `orbok-bench`: the same recipe and identity (it calls the search service
   directly). Coordinate with HANDOFF-048's update of 2026-12-30.

## Tests (each observed failing before its fix)

1. Both paths' inputs carry their prefix. Use a recording test double of the
   model through the real indexing worker and the real search service, not a
   unit test of a string function.
2. A folder model whose files differ from the managed one gets a different
   `model_id`. The same files in two folders get the same one.
3. Changing the model (or bumping the recipe version) erases the old
   identity's vectors, and the backfill queues every chunk again. Extend
   `a_model_installed_mid_session_embeds_documents_indexed_before_it`
   (`scheduler_host/tests.rs`).
4. With the real model (`release-checks.yml`'s model-backed tests): a
   Japanese and an English query each find their target document with the
   prefixes. Report recall@5 before and after on the bench corpus in the
   review request.
5. Mutations to report: drop the query prefix (test 1 fails); register a
   folder model under the fixed name again (test 2 fails); skip the erasure
   (test 3 fails).

## Definition of done

- [ ] Built; tests green in CI. Test 4 green in a `release-checks.yml` run.
- [ ] Mutations observed failing, restored byte-identical.
- [ ] RFC-012's index row and RFC-021's notes updated with the evidence.
- [ ] `docs/src/users/models.md` "Changing the embedding model" rewritten to
      what is now true, and README's "Semantic search" paragraph checked.
- [ ] CHANGELOG `[Unreleased]`: "Search by meaning now writes searches and
      documents the way its model expects, and finds better matches. It is
      prepared again once, in the background, after updating; keyword search
      works throughout." Also: "A model you choose from your own files is
      recognised as a different model."
- [ ] Review request in `.git-exclude/review-request/`.
