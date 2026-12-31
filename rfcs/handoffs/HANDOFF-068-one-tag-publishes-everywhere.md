# Implementation Handoff — RFC-068: One tag publishes everywhere

**RFC:** [`../accepted/068-one-tag-publishes-everywhere.md`](../accepted/068-one-tag-publishes-everywhere.md)\
**Written:** 2026-12-26, by the architect\
**Starts:** now. RFC-068 was accepted by the owner on 2026-12-26. Trusted publishing is configured for all 11 crates (Owner Task 012).\
**Read first:** omriss's letter, `.git-exclude/upstream/omriss/receive/omriss-to-app-teams-release-pipeline-2026-12-24.md`, all of it. Its §4.5 and §6 are where the cost was paid.

> **What you must not do in this task:**
> - push a tag;
> - set `STORE_PUBLISH`;
> - change an environment, a secret or a variable;
> - run anything that signs in to the Store or crates.io.
>
> The architect does the environment rules and the probe (§6). The owner does crates.io's trusted publishers. Dry runs only.

## §1 `release.yml`

`.github/workflows/release.yml`, `on: push: tags: ['[0-9]+.[0-9]+.[0-9]+']` and `workflow_dispatch` (no inputs). Use `permissions: {}` at the top and grant per job.

The jobs are RFC-068 §3.2's, with these orbok specifics:

- **`verify`**:
  - Read the version from `Cargo.toml`'s `[workspace.package]`. Compare it with the tag (on a tag), `packaging/windows/AppxManifest.xml`'s `Version="X.Y.Z.0"`, and the metainfo's newest `<release>`. Reuse `check-store-manifest.sh` and `check-linux-metadata.sh` where they already do this.
  - Check the CHANGELOG's dated section for the version.
  - On a tag:
    - the tag is annotated (`git cat-file -t` is `tag`);
    - its message has a line `Authorized: <date> (Owner Task NNN)`;
    - `git merge-base --is-ancestor <tag commit> origin/main`.
  - **The rehearsal:** with `GITHUB_TOKEN` (`actions: read`), require a `release-checks.yml` run with `conclusion: success` whose candidate commit is the tagged commit. If `release-checks.yml` does not record its candidate commit in a way the API can read, make it (its run name, or a job output). On a dry run, report the result as a notice, not a failure.
  - Output the version.
- **`archive`:** `scripts/package.sh`, then `scripts/verify-release-archive.sh`, then `checksum.sh`. Upload `orbok-X.Y.Z.tar.gz` and `.sha256`.
- **`msix`:** on `windows-latest`. `cargo build --release --locked -p orbok`, then pack exactly as `ci.yml`'s "pack MSIX" step does. Move that step's body into one script used by both, so they cannot drift. Upload `orbok-X.Y.Z.msix`.
- **`flathub-evidence`:** RFC-065 Amendment 3's job (`HANDOFF-065-flatpak-built-on-ci.md` §3), called here too. If that handoff has not landed, leave a placeholder job that says so. Nothing `needs` it.
- **`store-check`, `release`, `crates`, `publish`:** as RFC-068 §3.2. Each needs **every** check directly (`verify`, `archive`, `msix`), plus the job before it.
- **`release`:**
  - the title is the bare version;
  - the notes are the CHANGELOG section;
  - the assets are the archive and its `.sha256`, as 0.32.0 had;
  - it uses `gh release create`, or skips with a notice if the release exists with both assets;
  - if the release exists without them, it fails and says so.
- **`crates`:**
  - `scripts/publish-crates.sh X.Y.Z`, the 11 crates in the order `docs/src/maintainers/release_readiness.md` gives (core → models → db → embed → fs → cache → extract → search → ui → workers → orbok);
  - each crate: crates.io answers 200 → skip; 404 → `cargo publish -p <crate> --locked`; anything else → stop (omriss §3.3);
  - run `check-publishable-deps.sh` first;
  - `orbok-bench` is never published.

## §2 The Store scripts

Adapt from omriss at `0549785`:
- `install-msstore.sh` with `msstore-cli.pin`;
- `store-check.sh`;
- `store-release-notes.sh`;
- `test-store-release-notes.sh`.

For each adapted file:
- **A header line** naming the source file and commit, and Apache-2.0.
- **The product name and "What's new" text:** RFC-068 §3.5, both languages, built from the tag.
- **The CLI's pin:** verify it yourself, three ways, as omriss did (lesson 4): your own hash, GitHub's `digest` for the asset, and the release's `.sha256.txt`. Record all three in the review request. Use the same CLI version unless a newer one is out; if so, say why you chose it.
- **Run the tests on `windows-latest` in the dry run,** as well as on Linux, with the fakes. Include the one real `curl` to an address that cannot answer.

## §3 The structural test

`scripts/check-release-workflow.py` (or `.sh` calling Python with `-I`), run in CI's fast gate, implementing RFC-068 §3.6.
- It must parse the YAML with a real parser.
- Each rule gets a mutation: the test edits a copy, and the check must go red and name the rule.
- List the rules and the mutation count in the review request.

## §4 Docs

`docs/src/maintainers/release_readiness.md`:
- **The release section** describes the workflow:
  - what the owner does (authorize);
  - what the architect does (rehearsal, tag with the authorization line, read the environments back);
  - what runs.
- **"Publish to crates.io" and "Publish to the Microsoft Store (by hand)"** stay, under a heading saying they are the fallback when the workflow cannot run.

## §5 Proof (dry runs only)

- **A `workflow_dispatch` run on `main`:**
  - every job that needs no secret is green;
  - `store-check`, `release`, `crates` and `publish` are skipped by the event, not failed;
  - the run id comes first in the review request.
- **The structural test's mutations**, all caught.
- **The script tests** on Linux and `windows-latest`.
- **`release-checks.yml`'s candidate commit** readable by `verify`, shown by a dry run that finds the latest rehearsal.

## §6 Not yours: the architect's (done 2026-12-26)

**Done:** the tag-only rule is on all three environments, and the probe (run `51955992006`) showed all three refusing a branch. Every trace of it is removed. The architect still reads the environments back before each tag. The text below is kept as the record.

- **The tag-only rule** on `github-release`, `crates-io` and `microsoft-store`. The first two are created at the same time, so that no job ever names an environment that does not exist.
- **The probe on `0.0.0-env-probe`**, then removing every trace of it.
- **Reading the environments back** before each tag.

## Local machine

Nothing here needs a local build. Write scripts and run their tests locally only if they are light (fakes, no cargo). CI is the evidence.

## Done when

- [ ] `release.yml` as §1, with the MSIX packing shared with `ci.yml`.
- [ ] The Store scripts adapted, with their source named; the pin checked three ways.
- [ ] The structural test and its mutations in CI.
- [ ] Docs as §4.
- [ ] §5's proofs, in a review request.

## Update 2026-12-31: the Store check confirms whose product it is

**What happened.** The first real tag (0.33.0, run `52776253851`) published
the GitHub Release and the crates. It then submitted to the Store under a
`STORE_PRODUCT_ID` that belonged to **another app** (omriss). `store-check.sh
app` passed, because it checks only that the product answers and that no
submission is pending. `msstore publish --noCommit` then created a draft on
that other product, uploaded orbok's MSIX into it, and wrote orbok's notes
into its listings. Only the Store's own commit-time check refused it
(`Invalid package identity name: nabbisen.orbok (expected:
nabbisen.omriss)`). Nothing went live, but by then a draft existed on
another app's product. RFC-068 §3.6 requires every check that can fail to
run before the first public step. This one could fail, and it did not run.

**Do:**

1. **`store-check.sh app` refuses a product that is not orbok's.**
   - Read the package identity name from the application JSON that
     `msstore apps get` already prints. Confirm the key against the pinned
     msstore-cli's own source, as was done for `PendingApplicationSubmission`;
     the Partner Center application resource calls it `packageIdentityName`.
   - Compare it with `Identity/@Name` in `packaging/windows/AppxManifest.xml`.
     Read it from the file, so the two can never disagree.
   - On a mismatch, or if the key is missing, exit non-zero with a message
     naming both values. The product ID itself is a secret: never print it.
   - Because `store-check` runs before `release`, a wrong ID now stops the
     release before anything is published.
2. **`store-check.test.sh`:** add a fake `apps get` answer whose identity is
   another app's, and check that it is refused. Add one with the key absent,
   also refused. Add one whose identity is `nabbisen.orbok`, accepted.
   **Mutation:** remove the comparison; the other-app case must fail.
   Restore the file byte-identical.
3. **`check-release-workflow.py`:** the existing `store-check-overreach` rule
   limits what `store-check` may run. Make sure the identity comparison
   stays allowed under it (it is a read), and add a case if the rule needs
   to change.
4. **Docs:** in `docs/src/maintainers/release_readiness.md`, add the
   identity check to the Store row.

**Done when:** CI is green; the mutation is observed and restored; there is
a review request in `.git-exclude/review-request/`. Nothing here needs a
local cargo build.
