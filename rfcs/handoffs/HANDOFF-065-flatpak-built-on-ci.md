# HANDOFF-065 companion: the Flatpak built and linted on CI (RFC-065 Amendment 3)

**RFC:** [RFC-065](../accepted/065-flatpak-on-flathub.md) §11, Amendment 3, 2026-12-23.
**Written:** 2026-12-23, by the architect.
**Independent of** HANDOFF-065 §3.2 (it waits on Owner Task 007) **and of** HANDOFF-066-follow-up-snora-0.74. Do it in either order. Each is its own review request.

> **Flathub's AI policy (RFC-065 §9) still binds:**
> - nothing here is written for Flathub;
> - no Flathub token, no `flathub/*` remote with write access, no pull request, no comment;
> - the test manifest stays marked "never submitted".
>
> Reading Flathub's public tools and images is fine.

Background, worth reading once: logolig's letter, `.git-exclude/upstream/logolig/receive/logolig-to-app-teams-flathub-publication-and-update-2026-12-23.md`, §1.1, §2.2 and §2.5.

## §1 The fast gate validates the metadata (every change)

In `.github/workflows/ci.yml`'s fast gate, next to the Linux metadata gate:

1. `appstreamcli validate --strict --no-net packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml`. Warnings fail too, as Flathub's do. `--no-net` keeps the gate offline; §3 checks the URLs with the network.
2. `desktop-file-validate packaging/linux/io.github.nabbisen.orbok.desktop`.
3. **Screenshots at their tag or commit.** For each `<image>` URL in the metainfo of the form `https://raw.githubusercontent.com/nabbisen/orbok/<ref>/<path>`:
   - `<ref>` is a tag or a full 40-hex commit, never a branch;
   - it exists;
   - `git cat-file -e <ref>:<path>` succeeds.

   A full commit is allowed so that new pictures can be pinned to the commit that added them, before the release tag exists.

   Fetch the tags in the checkout (`fetch-depth: 0` or `fetch-tags`). Put this in `scripts/check-linux-metadata.sh` with a self-test case in `check-linux-metadata.test.sh`: a URL naming a missing tag, and one naming a missing file.

If today's metainfo fails 1 or 2, fix the metainfo or the desktop entry, not the gate. List every fix in the review request.

## §2 The generator is pinned

`packaging/flatpak/test/build.sh` (lines ~78–92) fetches `flatpak-cargo-generator.py` from `master` and installs its Python dependencies by range.

- Pin one commit of `flatpak/flatpak-builder-tools`: the newest at the time you do this. Fetch the generator's file from that commit's raw URL. Check its `sha256` before running it; a mismatch stops the script.
- Install the Python dependencies at exact versions, with `--require-hashes`.
- Keep the pins in **one** file, `packaging/flatpak/generator.lock` or similar: the commit, the file's `sha256`, and the requirements with hashes. `build.sh` and §3's job both read it, and the owner uses it too (RFC-065 §11.4).
- Say in that file, in one comment, how to move the pin: new commit, new `sha256`, and a rehearsal run.
- **Determinism.** Generate `cargo-sources.json` twice from the same `Cargo.lock`, in two fresh directories, and `cmp` the two. RFC-065 §11.4 relies on it. If the two differ, stop and report what differs.

## §3 The rehearsal builds and lints the Flatpak

A new job in `.github/workflows/release-checks.yml` (workflow_dispatch only; it is the release rehearsal), on the same candidate commit as the existing job. Use a matrix, `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64), with `fail-fast: false`.

1. **The archive:** `scripts/package.sh` at the candidate commit, then `verify-release-archive.sh`. Record its `sha256`. The release uploads the same bytes (RFC-051 reproducibility), so the report's `sha256` is the one the owner's manifest will name.
2. **`cargo-sources.json`:** from the candidate's `Cargo.lock`, with §2's pinned generator.
3. **The build:** `flatpak-builder`, offline, from that archive and that file, with `packaging/flatpak/test/io.github.nabbisen.orbok.yml`, into an OSTree repository.
   - **The manifest's source.** Make it able to name the archive by path, as `build.sh` already does. Do not add a second manifest.
   - **The tooling.** Flathub's own container image or `flatpak/flatpak-github-actions` are both fine. Pin either by digest or full commit, not by a moving tag.
   - **Location.** logolig's lesson: keep the repository under the job's work directory, not `/tmp` (the linter's sandbox cannot see `/tmp`).
4. **The lint:** `flatpak-builder-lint manifest` and `flatpak-builder-lint repo`, from Flathub's `org.flatpak.Builder`, pinned.
   - Commit the expected findings to `packaging/flatpak/lint-expected.txt`: one finding code per line, each with its reason. `home:ro` is expected (its exception is the owner's request to Flathub, RFC-065 §3.5.1).
   - Anything not on the list fails the job. Anything on the list that did not appear is reported as no longer expected.
   - Run the AppStream check with the network here. It is where the screenshot URLs are fetched for real.
5. **The artifact:** `flathub-evidence-<version>-<arch>`, holding:
   - `cargo-sources.json`;
   - `report.txt` with:
     - the candidate commit;
     - the archive's `sha256`;
     - the `sha256` of `cargo-sources.json`;
     - the generator's commit;
     - the runtime and its rust-stable `rustc` version;
     - the build result;
     - the lint findings (expected and unexpected);
     - the architecture.
6. **The release date.** The newest `<release date>` in the metainfo lies within 3 days of the candidate commit's date. Unlike §1, this belongs here: at release time, not on every change.
7. **Evidence only (RFC-065 §11.5).** The new job does not change the existing job's result, and the existing job does not change the new job's. Write it in the job summary, at the top: the per-architecture result and the two `sha256` values.

**If aarch64 fails to build,** do not fix it in this task. Report the first error. RFC-065 §11.6 makes the owner's submission x86_64-only until a later task fixes it.

## §4 Proof

- **One `release-checks.yml` run on `main`** after §1–§3: its run id, both architectures' results, and the report's two `sha256` values. Put that first in the review request.
- §1's gate failing on purpose, on CI or locally (cheap):
  - a metainfo with a strict-only warning;
  - a screenshot URL naming a missing tag.
  Restore both byte-identical (`cmp`).
- §2: a generator file whose `sha256` is wrong stops `build.sh` before anything runs. The two-run `cmp` output.
- §3: one lint finding outside the expected list fails the job. One way: a test run that empties the list.

## Local machine

**No local Flatpak build is needed for this task.** That is its point: the 642-crate build moves to CI. §1 and §2 are scripts and can be run locally. Do not run `build.sh` locally to check §2; the CI job exercises the same pins. If you must, use `.git-exclude/tools/cool-run.sh`, and only when the load average shows no other build.

## Done when

- [ ] §1 in the fast gate, with self-test cases. Today's metainfo and desktop entry pass, or are fixed.
- [ ] §2: one pin file; `sha256` checked; hashed requirements; determinism shown.
- [ ] §3: the rehearsal builds and lints on x86_64 and aarch64 and uploads the evidence. The expected-findings list has its reasons.
- [ ] §4's proofs in the review request. CI run ids are first.
- [ ] `rfcs/handoffs/README.md` row updated to "landed" when accepted.
