# Testing

## Running tests

```sh
# Workspace formatting gate
cargo fmt --all --check

# Standard workspace library gate
cargo test --workspace --lib

# App binary gate — RFC-049 isolation and denial-harness matrix. This is
# the only command that reaches it: the app crate's tests live in its
# binary target (main.rs), not its library target, so neither
# `--workspace --lib` above nor `cargo test -p orbok --lib` runs them.
cargo test -p orbok --bin orbok --locked

# Strict clippy gate
cargo clippy --workspace --all-targets -- -D warnings

# Current feature-matrix gate
cargo check -p orbok-embed --features tract
cargo test -p orbok-embed --features tract --lib

# RFC lifecycle integrity gate
bash scripts/check-rfc-lifecycle.sh

# Design-token gate (RFC-032/052 §5) -- no literal font size, padding,
# spacing, radius, or colour in crates/ui/src/{views.rs, views/*.rs,
# shell.rs, components.rs}
bash scripts/check-design-tokens.sh
bash scripts/check-design-tokens.test.sh   # self-test: clean + planted-violation fixtures

# i18n literal-copy gate (RFC-052 §6) -- every designated UI/platform-
# integration file routes visible copy through the typed catalog; see
# scripts/check-i18n-literals.sh's own header for the exact designated
# directories and SCAN_FILES/EXCLUDED_FILES classification
bash scripts/check-i18n-literals.sh
bash scripts/check-i18n-literals.test.sh   # self-test: fixtures + discovery/classification exhaustiveness

# Exhaustive (Locale, MessageKey) catalog tests (RFC-052 §4 rule 2) --
# already included in "Standard workspace library gate" above; scoped
# separately here for the fast gate, which excludes orbok-ui otherwise
cargo test -p orbok-ui --lib tests::i18n

# Strict supply-chain audit gate
cargo audit --deny warnings

# Keyword-only benchmark evidence
cargo run -p orbok-bench --release -- \
  1000 target/orbok-bench/results --expect-mode keyword-only

# Real-model benchmark evidence, using a local recommended model directory
cargo run -p orbok-bench --release --features orbok-embed/tract -- \
  1000 target/orbok-bench/results-real-model \
  --model-dir /path/to/multilingual-e5-small \
  --expect-mode hybrid-real-model

# Headless backend gate, using a fresh scratch data directory
rm -rf .git-exclude/tmp/orbok-check
ORBOK_DATA_DIR=.git-exclude/tmp/orbok-check cargo run -p orbok -- --check

# All non-GUI crates (fast — no iced compile)
cargo test --workspace --exclude orbok --exclude orbok-ui --exclude orbok-bench

# Single crate
cargo test -p orbok-workers

# Specific test category
cargo test -p orbok-workers security
cargo test -p orbok-workers benchmark

# With logging
RUST_LOG=debug cargo test -p orbok-workers -- --nocapture
```

## The embedding model for development

Real-model tests (`RFC013_MODEL_DIR`, the real-model benchmark above, a
manual pass that includes search by meaning) need `multilingual-e5-small`
on disk. It lives at, project-root relative:

```
.git-exclude/dev-fixtures/models/multilingual-e5-small/
```

(Review Request 319b §5: files the team creates live inside the project
or under `/tmp`, never elsewhere, so this replaced an earlier
`~/.cache/orbok-dev/` choice.) This is a development fixture, not a
profile:

- **Not the production data directory** (`~/.local/share/orbok/…`). That
  is a real profile, which the GUI rule file keeps every test out of.
- **Not tracked.** `.gitignore` excludes all of `/.git-exclude/`, and the
  release archive is built only from tracked files (`git archive`), so
  this never reaches a commit or a shipped archive despite living inside
  the project tree.

**To fill it**, use orbok's own verified download rather than fetching
the files by hand: run the built binary once with a scratch
`ORBOK_DATA_DIR` (the GUI rule file's isolation applies, same as any
other manual pass), go through the wizard's model download, and let it
verify every file against Appendix B's pinned checksums. Then move the
two files it downloads (`tokenizer.json` and `onnx/model.onnx` —
`orbok_workers::model_verifier::REQUIRED_MODEL_FILES`) from that scratch profile's
`models/multilingual-e5-small/generations/<id>/` into the fixture path
above, flat (no `generations/<id>/` level, no `COMPLETE` or
`trusted-manifest.json`), and remove the scratch profile.

**To use it,** from the project root: `RFC013_MODEL_DIR=$PWD/.git-exclude/dev-fixtures/models/multilingual-e5-small`
for the model-backed tests; the wizard's "Point orbok at the folder" with
the same path for a manual pass. orbok only reads from this directory —
it never writes into it.

**To remove it** when no longer needed: `rm -rf .git-exclude/dev-fixtures/`.
The next task that needs the model fills it again the same way; that is
the only cost.

## Test organisation

Each crate's tests live in `src/tests.rs` (module) or `src/tests/`
(subdirectory). Tests validate design specs from the RFCs, not merely
the written code. Every test that exercises a security property is
labelled `// RFC-NNN §N test N: ...`.

## Test categories

| Category | Location | Coverage |
|---|---|---|
| Unit | Per-crate `tests.rs` | RFC acceptance criteria |
| Integration | `orbok-workers/src/tests/` | End-to-end pipeline |
| Security | `v05_features::security` | RFC-015 §19 |
| Benchmark smoke | `v05_features::benchmark` | RFC-016 §17 |

## RFC-049 isolation and denial testing

`cargo test -p orbok --bin orbok --locked` runs the Standard/Portable
two-way isolation matrix
(`runtime_isolation_tests::standard_and_portable_startup_check_recovery_and_later_access_stay_isolated`)
and its supporting tests, in `crates/app/src/runtime_isolation_tests.rs`.

The matrix runs under an armed OS-level denial boundary around the
*inactive* profile — not just a before/after snapshot comparison, which
cannot detect a read-only access:

- **Unix/macOS:** `chmod 000` on the inactive profile's data and settings
  roots.
- **Windows:** an `icacls` deny ACE, deliberately excluding write-DAC so the
  same (denied) account retains the right to remove its own ACE on
  teardown.

Both self-check that the denial actually took effect — a known sentinel
read must fail — immediately after arming, and fail loudly rather than
silently pass if it cannot arm (`assert_denial_armed`). A green run on a
runner that cannot actually deny anything (e.g. an unexpectedly privileged
container) would be caught by this check, not mistaken for isolation
evidence.

`physical_bind_mount_identity_alias_is_rejected` (Linux only) additionally
needs unprivileged user-namespace creation (`bwrap --unshare-user`), which
some CI runners restrict. It probes this capability first; if unavailable,
it skips and writes a notice **directly to the stderr file descriptor**
(`emit_capability_skip_notice`, not `eprintln!` — libtest captures
`eprintln!`/`println!` output for a passing test and would silently drop
the notice). The skip is visible in plain `cargo test` output without
`--nocapture`, and is exercised deliberately by
`bind_mount_probe_skip_is_visible_without_nocapture`, which forces the
branch with a fake `bwrap` and asserts the notice appears in captured child
output.

## The headless UI layout matrix

`crates/ui/src/tests/task148_layout_matrix.rs`: renders Search (with a
result), Folders, Settings, the wizard's first screen, and the notice
through the real shell (`OrbokApp::view`), across every text size
(`TextScale::ALL`), both locales (`Locale::ALL`), and the narrowest
window this crate tests against (450x1400) plus the GUI rule file's own
1280x720 manual-capture default — asserting, for each combination:

- every **named** element (a sidebar group name, a tab-bar label, a
  choice option the test lists by hand) is present and fully visible;
- **every rendered text, named or not** (Review 325 §4.1): inside the
  window, not squeezed to zero width, and not clipped sideways (hidden
  only because it scrolled below the window's bottom is allowed — every
  page here scrolls). This is the check that actually catches a real
  regression: in iced, a row given too little space squeezes or clips a
  child rather than pushing it past the window, so the named list alone
  only ever checks what it happens to name.

It also exposes a `min` check for a control's hit area (Task 140's house
44 px rule), proven against the file's own red-first tests rather than
asserted against today's controls, which do not meet it yet.

Theme is deliberately not part of the matrix — nothing here lays out
differently by theme (color tokens, not typography or spacing); "Follow
system" resolving to the right concrete theme is covered separately by
`task138_follow_system_follows_the_system.rs`.

```sh
cargo test -p orbok-ui --lib task148_layout_matrix
```

This is part of `orbok-ui`'s own test suite, which the Fast gate excludes
entirely for build-time reasons (compiling `orbok-ui`'s `iced`/`wgpu`/
`snora` dependency tree costs much more than running any one test module
inside it) — not because of this matrix's own runtime, which is a couple
of seconds. It runs on `main` (the Release gate's workspace library
tests) and on all three OSes (the Cross-platform smoke job's own
`orbok-ui` step), the same two places the rest of `orbok-ui`'s tests
already run.

## Headless snapshots

`crate::tests::task148_layout_matrix::snapshot` (`pub(crate)`, not a
test itself) renders a page through `iced_test::Simulator::snapshot`
and compares it against a stored PNG under
`.git-exclude/evidence/<task>/<name>.png`
(`Snapshot::matches_image`) — writing the file the first time, rather
than failing, so recording a new baseline is just: delete the old file,
run the test once. No window, no compositor, no host to size one on —
this answers most "does it look right" / "does it read well in
Japanese" questions the layout matrix above cannot (it checks bounds,
not pixels), **by default**, per Review 325 §3's decision: until the
owner's `.git-exclude/tasks/owner/007-sizing-the-nested-compositor-window.md`
is settled, nothing sizes a window on the host.

Loads the real icon font (`crate::LUCIDE_FONT_BYTES`, the same constant
`orbok`'s own `main.rs` passes to `.font(..)`) — without it, every icon
in the snapshot is a placeholder box.

A task that needs one calls `snapshot(..)` from its own test file, in a
test marked `#[ignore]` (this crate's existing convention for anything
that needs more than a plain `cargo test` — see `RFC013_MODEL_DIR`'s own
model-backed tests): CI must never write an evidence file as a side
effect of an ordinary run.

```sh
cargo test -p orbok-ui --lib <the ignored test's name> -- --ignored
```

## The real-UI session script

`scripts/gui-session.sh` is the one reusable setup for a pass that needs
an actual rendered window (what the layout matrix above cannot reach —
font rendering, "does it read well", anything needing human eyes). It
starts a nested niri compositor sized for the request, isolates every
directory the app reads (`ORBOK_DATA_DIR`, `XDG_CONFIG_HOME`,
`XDG_STATE_HOME`, `XDG_CACHE_HOME`) under a scratch directory inside
`.git-exclude/`, launches one binary inside it, captures its window, and
tears everything down:

```sh
scripts/gui-session.sh <task> <width> <height> <capture-name.png> <binary> [args...]
# for example:
scripts/gui-session.sh task150 1280 720 en-default.png target/release/orbok
```

The capture lands at `.git-exclude/evidence/<task>/<capture-name.png>`.
See the script's own header for what it verified about niri (a nested
compositor's outer window is still owned by the *host's* tiling layout
and must be floated and resized there, not configured from inside; the
host's output scale changes the arithmetic between the outer window size
and the nested app's logical size) and for which input channel
(`wtype`/`xdotool`) reaches the session once it is up — driving that
input is the caller's job, not this script's.

`scripts/gui-session.test.sh` is its self-test (skips, rather than
failing, on a machine with no niri session running).

## The previous release's build

An upgrade pass needs the previous release's binary. Rebuilding it from
a worktree every time (as every pass before this one did) costs a full
release build per pass. Instead, it is kept at, project-root relative:

```
.git-exclude/dev-fixtures/bin/orbok-<version>
```

with its commit and checksum recorded beside it in
`orbok-<version>.sha256`. Not tracked, same reasoning as the embedding
model fixture above: `.gitignore` excludes all of `/.git-exclude/`.

**To fill it**, from a clean worktree at the release tag:

```sh
git worktree add /tmp/orbok-prev-release <tag>
(cd /tmp/orbok-prev-release && cargo build --release -p orbok)
mkdir -p .git-exclude/dev-fixtures/bin
cp /tmp/orbok-prev-release/target/release/orbok \
   .git-exclude/dev-fixtures/bin/orbok-<version>
sha256sum .git-exclude/dev-fixtures/bin/orbok-<version> \
   > .git-exclude/dev-fixtures/bin/orbok-<version>.sha256   # add the tag and commit as comments
git worktree remove --force /tmp/orbok-prev-release
```

Built once per release, on the release commit (the same "once per
release" rule the next section states for the upgrade pass itself).

**To remove it** when no longer needed: `rm -rf .git-exclude/dev-fixtures/bin/`.

## The real model download

Task 150 §4.1: `the_real_model_download_installs_and_searches`
(`crates/app/src/wired_application_tests.rs`), `#[ignore]`'d. Where the
manual pass used to go through the wizard's download screen by hand,
this runs the exact same production code headlessly instead:

```sh
cargo test -p orbok --bin orbok --features orbok-embed/tract --release \
  the_real_model_download_installs_and_searches -- --ignored --nocapture
```

It calls `crate::download::run` — the function `router.rs` spawns when
the wizard starts a download, not a copy of it — against a scratch
profile (by default a `tempfile::tempdir()`, removed automatically when
the test ends; see below for overriding this). From there it:

1. downloads the pinned `multilingual-e5-small` generation for real,
   from the live Hugging Face endpoint;
2. checks both files' SHA-256 and size against Appendix B's pinned
   values itself, independently of `model_delivery`'s own internal
   integrity check;
3. resolves the embedding model through the ordinary (no manual
   override) path — the same resolution `main.rs` and the hosted
   scheduler use — which can only succeed by reading the managed
   generation the download just wrote;
4. seeds one small document, indexes it, and runs one search by
   meaning against it, asserting a result comes back.

Needs a real network connection and downloads the full ~490 MB model
every run; that is the download this pass exists to prove, so there is
no fixture shortcut here the way `RFC013_MODEL_DIR`'s tests take.

**`ORBOK_RELEASE_CHECKS_PROFILE_DIR`** (Task 155 §1): set it to make the
test write into that directory instead of a `tempfile::tempdir()`, and
leave it there instead of cleaning up — what
`.github/workflows/release-checks.yml`'s own first step does, so its
later "the model-backed tests" step can point `RFC013_MODEL_DIR` at the
same generation without downloading it twice. The test always prints
`ORBOK_MODEL_DOWNLOAD_DEST_DIR=<path>` (with `--nocapture`, on both the
default and the overridden path) naming exactly where the generation
landed.

## The upgrade pass, committed

Task 155 §2: `task155_upgrade_pass` (`crates/app/src/
task155_upgrade_pass.rs`), `#[ignore]`'d. Task 150 §4.2 did this by hand
each release (a worktree build, a temporary test, both removed before
that task's own commit); this is the same check, kept, driven by two
environment variables so CI and a person run exactly the same thing:

```sh
ORBOK_UPGRADE_OLD_PROFILE_DIR=/path/to/old-profile \
ORBOK_UPGRADE_OLD_RESULTS_FILE=/path/to/old-results.json \
  cargo test -p orbok --bin orbok task155_upgrade_pass:: -- --ignored --nocapture
```

It opens a **copy** of the given profile (never the original: the
candidate's own startup code migrates files in place) through
`bootstrap::load_initial_state` — the exact function `main.rs` calls
before ever creating a window — and asserts:

1. the cache's own `PRAGMA user_version` never goes backward, and
   equals the version a *fresh* cache the candidate creates in its own
   scratch directory ends up at (Review 331 §3.1: "migrated or opened"
   means exactly that the upgrade reaches the candidate's own schema
   version, not merely "higher than before" -- which would pass even if
   a due migration silently didn't run, not a re-derived "equals N"
   from `localcache`'s own private `CURRENT_VERSION`);
2. the catalog's own `files`/`chunks`/`sources` row counts are
   unchanged;
3. a fixed keyword query (`orbok_bench_lib::queries::LABELED_QUERIES[1]`,
   `"ERR-4042"`) returns the same files, in the same order, as the
   `ORBOK_UPGRADE_OLD_RESULTS_FILE` fixture records;
4. a `settings.json` with `"text_scale": "larger"` loads as
   `TextScale::Larger` through the real settings-loading path (not
   `TextScale::parse` called on its own — that already has its own unit
   coverage; this proves a real file, read through the real loader,
   reaches it).

**To produce the two inputs by hand** (what
`.github/workflows/release-checks.yml` does automatically, on dispatch):

```sh
git worktree add /tmp/orbok-prev-release <previous-release-tag>
cd /tmp/orbok-prev-release
# A small integration test, written into this worktree only -- never
# committed, never touching the tracked repository (`git worktree
# remove` below discards it with everything else).
mkdir -p crates/bench/tests
cat > crates/bench/tests/release_checks_fixture.rs <<'RUST'
#[test]
fn generate_fixture() {
    let profile_dir = std::path::PathBuf::from(
        std::env::var("RELEASE_CHECKS_PROFILE_DIR").unwrap());
    std::fs::create_dir_all(&profile_dir).unwrap();
    orbok_bench_lib::run_bench_with_options(50, &profile_dir, Default::default()).unwrap();
    let catalog = orbok_db::Catalog::open(profile_dir.join("bench-catalog.sqlite3")).unwrap();
    let query = orbok_bench_lib::queries::LABELED_QUERIES[1].query;
    let results = orbok_search::HybridSearchService::keyword_only(&catalog)
        .search(query, orbok_search::SearchMode::Auto, 20).unwrap();
    let paths: Vec<String> = results.into_iter().map(|r| r.canonical_path).collect();
    std::fs::write(
        std::env::var("RELEASE_CHECKS_RESULTS_FILE").unwrap(),
        serde_json::to_string_pretty(&paths).unwrap(),
    ).unwrap();
    std::fs::write(profile_dir.join("settings.json"), r#"{"text_scale": "larger"}"#).unwrap();
}
RUST
RELEASE_CHECKS_PROFILE_DIR=/tmp/orbok-prev-release-profile \
RELEASE_CHECKS_RESULTS_FILE=/tmp/orbok-prev-release-profile/results.json \
  cargo test --release -p orbok-bench --test release_checks_fixture -- --nocapture
mv /tmp/orbok-prev-release-profile/bench-catalog.sqlite3 \
   /tmp/orbok-prev-release-profile/orbok-catalog.sqlite3
cd -
git worktree remove --force /tmp/orbok-prev-release
```

Then run the test above with `ORBOK_UPGRADE_OLD_PROFILE_DIR=/tmp/orbok-prev-release-profile`
and `ORBOK_UPGRADE_OLD_RESULTS_FILE=/tmp/orbok-prev-release-profile/results.json`.

**If the previous release's own `orbok-bench` can't build this way** (a
dependency it needs was removed, its own `Cargo.toml` predates one of
`orbok_db`/`orbok_search`/`serde_json` being a dependency at all): that
is a stop condition for this pass specifically, not a reason to patch
around it — report which release and why, the same way Task 150 §4.1
reported a live run not completing rather than silently skipping it.

## When the expensive checks run

(`.git-exclude/rules/project-instructions-gui-common.md`'s "Don't repeat
an expensive pass on unchanged code" rule, restated for this project's
own three passes):

- **The upgrade pass** (the previous release's binary opens a profile
  this release wrote, or vice versa): when a migration, the settings
  format, or the cache format changed since the last pass.
- **The real model download** (`the_real_model_download_installs_and_searches`
  above, not a test against the fixture): when the download or trust
  code changed.
- **Otherwise**, the model-backed tests with the fixture
  (`RFC013_MODEL_DIR`) plus the headless UI layout matrix above — both
  cheap enough to run every time regardless.

Each of the first two still runs at least once per release, on the
release commit, whether or not its own trigger fired since the last one.

**Since Task 155, all three run together on CI** (`.github/workflows/
release-checks.yml`, `workflow_dispatch` only — dispatched by hand
before tagging a release, never automatically; see
`release_readiness.md`), instead of locally through
`.git-exclude/tools/cool-run.sh`. Run them locally only when CI can't
(no network egress from a sandboxed environment, debugging a failure
CI itself cannot explain) — through `cool-run.sh`, per the Local
Machine Resource Rules, not bare.

## CI gates

See [`docs/src/maintainers/release_readiness.md`](release_readiness.md)
for the full CI gate definition.
