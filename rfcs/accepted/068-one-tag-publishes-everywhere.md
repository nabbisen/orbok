# RFC-068: One tag publishes everywhere

**Project:** orbok\
**RFC:** 068\
**Title:** One tag publishes everywhere\
**Status:** Accepted\
**Accepted:** 2026-12-26 by the project owner. The tag-only environment rule is authorized, and trusted publishing is configured by the owner for all 11 crates (Owner Task 012)\
**Date:** 2026-12-26\
**Author:** the architect\
**Related RFCs:** RFC-017 (packaging and distribution); RFC-051 (the reviewed source archive); RFC-065 (Flathub, and its Amendment 3: the Flatpak built on CI); RFC-067 (dependency licences and sources)\
**Source:** omriss's letter, `.git-exclude/upstream/omriss/receive/omriss-to-app-teams-release-pipeline-2026-12-24.md`. omriss is the first of the owner's applications to publish everywhere from one tag. Its 0.19.0 did so on 2026-12-26.

---

## 1. Summary

A pushed release tag `X.Y.Z` runs one workflow, `release.yml`, which:
1. checks everything that can fail;
2. then publishes, in order:
   - the GitHub Release, with the reviewed source archive;
   - the 11 crates on crates.io, by trusted publishing (no token stored anywhere);
   - the MSIX to the Microsoft Store, with its "What's new" line.

**The owner's one act stays the same:** authorizing the version in words. Nothing is typed, uploaded or clicked after the tag. A manual run of the same workflow is always a dry run.

## 2. Motivation

Today, after the owner authorizes a release, the architect:
- builds the archive locally;
- uploads it to a GitHub Release;
- runs `cargo publish` 11 times from this machine, with a crates.io token stored on it;
- tells the owner to pack and submit the MSIX by hand on Windows (`docs/src/maintainers/release_readiness.md`, "Publish to the Microsoft Store").

Each step has failed once:
- **crates.io:** publishing stopped silently for two releases (Task 089), and `orbok`'s dev-dependency on the unpublished `orbok-bench` broke 0.32.0's publish (Task 159).
- **The workflows:** publishing a release started the tag's old workflow (0.30.0, 0.31.0).
- **The Store:** a step the owner does by hand, on another machine.
- **The machine:** local builds heat it.

omriss has shown the whole path working, and its letter gives the samples. The owner has created the `microsoft-store` environment with its five secrets (2026-12-26).

## 3. Decisions

### 3.1 Triggers and the dry run

- **Only a pushed tag matching `X.Y.Z` publishes.** Every publishing job, and `store-check`, carries
  `if: github.event_name == 'push' && github.ref_type == 'tag'`.
- **`workflow_dispatch` is the dry run.** It runs every job that needs no secret. There is no "dry run" input, because a box that can be unticked is a hazard.
- **No reviewer environment, and no approval click.** The owner authorizes in words before the tag (today's Owner Task "authorize X.Y.Z"). The architect writes that authorization, with its date and the owner task's number, into the annotated tag's message.

### 3.2 Jobs

| Job | What it does, or what it refuses |
|---|---|
| `verify` | Refuses the release unless all of these hold: the tag equals the workspace version, `AppxManifest.xml`'s `X.Y.Z.0`, and the metainfo's newest `<release>`; the tag is annotated and its message has the authorization line; the tagged commit is an ancestor of `origin/main`; the CHANGELOG has the version's dated section; **a successful `release-checks.yml` run exists for the same commit** (the rehearsal: model download, model-backed tests, upgrade pass, Flatpak evidence). |
| `archive` | `scripts/package.sh` and `verify-release-archive.sh` at the tag, then the archive and its `.sha256` uploaded as an artifact. The archive is reproducible (RFC-051), so it is the same bytes the rehearsal reported. |
| `msix` | Builds `orbok.exe` at the tag on `windows-latest` and packs the MSIX (today's `ci.yml` step), as an artifact. |
| `flathub-evidence` | RFC-065 Amendment 3's job, on the tag. **Never blocks** anything. |
| `store-check` (env `microsoft-store`) | Reads only: the five secrets are present (each missing one named), sign-in works, the app ID is the Store's, and **no submission is pending**. `msstore publish` would delete a pending draft. |
| `release` (env `github-release`) | The GitHub Release, titled `X.Y.Z`, with notes from the CHANGELOG section, the archive and its `.sha256`. Skips if it already exists, complete. |
| `crates` (env `crates-io`) | Trusted publishing, `id-token: write` here alone. The 11 crates in dependency order; each one already on crates.io is skipped; any other answer from crates.io stops the job. |
| `publish` (env `microsoft-store`) | Only if the repository variable `STORE_PUBLISH` is `true`: the MSIX submitted, "What's new" set, committed, and its status read to the end with a time limit (omriss §4.5's order and checks). |

**Order:** `release` needs every check; `crates` needs `release`; `publish` needs `crates`. Rerunning any job is safe: it skips what already exists, or says why a rerun would not be safe (a Store failure after its commit).

### 3.3 Environments and secrets

- **Three environments,** `github-release`, `crates-io` and `microsoft-store`, each with **no reviewers** and a **deployment rule that accepts tags matching `[0-9]*.[0-9]*.[0-9]*` only.**
- **Before every tag,** the architect reads them back (omriss §2.3).
- **Once, before the first release,** the rule is proven by a probe on a branch named `0.0.0-env-probe` that the three environments must refuse (omriss §2.2). Every trace of the probe is removed afterwards.
- **The Store's five secrets** live on `microsoft-store` only: `AZURE_AD_TENANT_ID`, `AZURE_AD_APPLICATION_CLIENT_ID`, `AZURE_AD_APPLICATION_SECRET`, `SELLER_ID`, `STORE_PRODUCT_ID`.
- **`STORE_PUBLISH`** is a repository variable, because a job's `if` cannot read a secret. It is set only after the first green dry run.
- **No crates.io token** exists anywhere once trusted publishing is configured. The token on this machine is then revoked by the owner.

### 3.4 Supply chain

- **Every action is pinned to a full commit SHA,** with its version in a comment.
- **The Microsoft Store CLI** is installed by a script at a fixed version, with its SHA-256 compared to a hash kept in the repository. It is not installed by `microsoft/microsoft-store-apppublisher`, which fetches `latest`. That program receives the Store secret.
- **Every secret is passed as an environment variable,** never as expression text inside a script. `FileUploadUrl` is masked as soon as it is read, and the CLI's stdout is never printed.
- **Scripts may be adapted from omriss's** (Apache-2.0, `nabbisen/omriss` at `0549785`): `install-msstore.sh`, `store-check.sh`, `store-release-notes.sh`, and their tests. Each adapted file says where it came from.

### 3.5 "What's new"

One line, set by the release, in each listing language orbok has:
- en-us: `orbok X.Y.Z. Release notes: https://github.com/nabbisen/orbok/releases/tag/X.Y.Z`
- ja-jp: `orbok X.Y.Z。リリースノート: https://github.com/nabbisen/orbok/releases/tag/X.Y.Z`

Nothing else in the listing is changed by CI. The listing itself stays the owner's.

### 3.6 Tests that keep the workflow honest

A CI test parses `release.yml` and fails on each of these:
- a publishing job reachable by a manual run;
- a publishing job that stops needing one of the checks;
- the order broken;
- a `dry_run` input;
- a reviewer environment;
- `id-token: write` outside `crates`;
- `always()`;
- a new trigger;
- `store-check` running anything but sign-in and `apps get`;
- an action not pinned to a SHA.

Every rule is proven by a mutation of a copy of the file. The scripts are tested against a fake `msstore`, a fake upload and a faked crates.io, run on `windows-latest` as well as Linux (CRLF, path rewriting: omriss §6, lessons 6 and 12). The YAML is checked to parse, not only matched by patterns.

## 4. What does not change

- The owner authorizes each release in words, and the architect schedules it and pushes the tag.
- `release-checks.yml` stays the rehearsal, run by hand before the tag. `verify` now requires its success.
- **Flathub stays the owner's by hand** (RFC-065 §3.5, §9). This workflow writes nothing to Flathub.
- The Store listing's text and pictures are the owner's.
- GitHub release titles are the bare version.

## 5. Consequences

- **One crates.io token fewer** on the owner's machine, and no local release builds.
- A release that fails a check publishes nothing. A release that fails after `release` leaves a GitHub Release without its crates, or crates without the Store. A rerun completes it, because every step skips what exists.
- **The Store submission follows the GitHub Release by minutes,** not by an owner's session on Windows. Certification still takes Microsoft's time.
- **The first tag is also the first real Store run.** `store-check` proves sign-in and "nothing pending" before anything is published. The "What's new" step is proven on fakes, and then by that first tag.

## 6. Alternatives considered

- **An approval click (an environment with a required reviewer):** it repeats the owner's authorization, and omriss's owner refused it for that reason. Rejected.
- **`microsoft/microsoft-store-apppublisher`:** it installs the CLI at `latest`. Rejected (§3.4).
- **A crates.io token as a secret:** a long-lived secret, where trusted publishing needs none. Rejected.
- **Keep the release by hand:** every failure in §2 came from a hand step. Rejected.

## 7. Acceptance criteria

1. A dry run on `main` is green in every job that needs no secret, and skips the others by the event.
2. The probe shows the three environments refuse a branch.
3. The structural test and its mutations are green in CI.
4. The first release tag after this lands publishes, with nothing done by hand after the tag:
   - the GitHub Release;
   - all 11 crates;
   - the Store submission.
   The owner confirms the submission in Partner Center.
5. The crates.io token on the owner's machine is revoked after criterion 4.
6. `docs/src/maintainers/release_readiness.md` describes the workflow. The by-hand sections remain only as a fallback for when the workflow cannot run, marked as such.
