# RFC-065: orbok on Flathub

**Project:** orbok\
**RFC:** 065\
**Title:** orbok on Flathub\
**Status:** Accepted\
**Accepted:** 2026-10-21 by the project owner, with the application ID (§3.1) and the summary line (§3.4)\
**Amended:** 2026-10-27, Amendment 1 (§9): Flathub's generative-AI policy; the AUR comes first. 2026-11-22, Amendment 2 (§10): the AUR is dropped; Flathub is orbok's Linux channel. 2026-12-23, Amendment 3 (§11): the Flatpak is built and linted on CI before each release, as evidence for the owner\
**Deferred:** 2026-11-08 by the project owner; **reopened 2026-11-22** by the owner (Amendment 2)\
**Target milestone:** Linux distribution (the release after 0.29.0)\
**Date:** 2026-10-21\
**Related RFCs:** RFC-017 (packaging and distribution); RFC-051 (the reviewed source archive); RFC-064 (every file belongs to one folder); RFC-041 (plain language)\
**Related tasks:** Task 129 (the AUR recipe, the desktop entry); Task 132 (the folder picker and its portal probe); Task 133 (release packages behind the owner's approval)

---

## 1. Summary

Publish orbok on **Flathub** as `io.github.nabbisen.orbok`, so that users
of any Linux distribution can install it from their software center.

- **Flathub builds it on its own servers,** from the reviewed source
  archive (RFC-051) and a vendored `Cargo.lock`. No binary built on a
  developer machine is distributed.
- **The sandbox is narrow:** read-only access to the home folder, network
  only for the optional model download, and nothing else beyond what a
  windowed app needs.
- **The owner writes and submits everything Flathub reads** (the
  manifest, the pull requests, the disclosure and the exception request),
  as Flathub's policy requires (Amendment 1, §9).

## 2. Motivation

- **Reach.** The AUR serves Arch users only. Flathub is available on
  nearly every desktop Linux distribution, and is the default software
  source on several of them.
- **The sandbox matches what orbok promises.** "Your files are never
  changed or deleted" becomes something the system enforces (read-only
  access), not only something orbok says.
- **One more channel must not mean one more process.** It reuses the
  archive, the checksum and the approval gate that already exist.

## 3. Decisions

### 3.1 The application ID: `io.github.nabbisen.orbok`

- **Approved by the owner, 2026-10-21.** It is permanent on Flathub.
- It is verified through the owner's GitHub account. No domain and no
  email address are involved.
- **One ID on every Linux package.** Flathub requires the desktop entry,
  the icons and the metadata file to be named by the ID, and the window's
  Wayland `app_id` to match the desktop entry. So:
  - `packaging/linux/orbok.desktop` becomes `io.github.nabbisen.orbok.desktop`;
  - the hicolor icons become `io.github.nabbisen.orbok.png`;
  - the window's `application_id` (`"orbok"` today, Task 129) becomes the
    ID, and `StartupWMClass` follows it.

  The AUR packages install the same renamed files. Two ways of naming
  orbok's window on Linux would be the kind of split standard the project
  avoids.
- **The command stays `orbok`.** Only desktop-facing names change.

### 3.2 The sandbox

| Permission | Why |
|---|---|
| `--filesystem=home:ro` | Folders are added by path and prepared again later, so orbok needs lasting read access to them. **Read-only**, because orbok never writes to the user's files. |
| `--share=network` | Only the optional model download, which asks first (`PRIVACY.md`). |
| `--socket=wayland`, `--socket=fallback-x11`, `--share=ipc`, `--device=dri` | A GPU-drawn window (iced/wgpu). |
| *(none)* | No `host` filesystem access, no session or system bus beyond the portals Flatpak always allows, no devices beyond the GPU. |

- **Outside the home folder** (external drives, `/mnt`), a folder is
  reached through the system folder picker, which grants access to that
  folder alone (§5.1).
- **Where orbok writes:** its own data lives in
  `~/.var/app/io.github.nabbisen.orbok/`, because `dirs::data_local_dir()`
  follows the sandbox. A support file goes wherever the user chooses, which
  the save dialog grants.
- **Flathub shows these permissions on the app's page.** They must read as
  what they are: "read-only access to your home folder" and "network
  access". No wording of ours changes that.

### 3.3 The build

- **Source:** the GitHub release's `orbok-<version>.tar.gz`, by URL and
  `sha256`. It is the same archive the AUR's `orbok` builds from.
- **Rust dependencies:** `cargo-sources.json`, generated from `Cargo.lock`
  by `flatpak-cargo-generator`. Flathub builds offline.
- **Runtime:** the current `org.freedesktop.Platform`, with the
  `rust-stable` SDK extension. It must meet the MSRV (1.91); check the
  extension's version, do not assume it.
- **The Flathub manifest is the owner's, written by hand,** and lives in
  `flathub/io.github.nabbisen.orbok` (Amendment 1). This repository keeps
  only a **test manifest** (`packaging/flatpak/test/`), marked as never
  submitted, used to build orbok locally in the sandbox and measure §5.

### 3.4 The metadata (AppStream)

`io.github.nabbisen.orbok.metainfo.xml`:
- the name, a summary and a description in English and Japanese, taken
  from the Store listing the owner approved;
- screenshots (the Store's, served from a tagged commit's raw URL);
- the releases, from the CHANGELOG;
- OARS content rating: none;
- the license (Apache-2.0), the homepage and the issue tracker.

**No email address.** `update_contact` is optional and is left out. The
developer is `nabbisen`.

The summary, new copy (AppStream wants about 35 characters), is
**approved by the owner, 2026-10-21:** "Search your documents by meaning" /
「意味から文書を検索」. Every other sentence is already approved.

### 3.5 Publishing (Amendment 1)

1. **First submission:** the owner writes the manifest and opens the pull
   request to `flathub/flathub` from their GitHub account (Owner Task 006),
   with:
   - **the disclosure:** development is AI-assisted, and every change is
     verified by the owner;
   - **the `home:ro` exception request,** in the owner's own words.

   After acceptance, Flathub creates `flathub/io.github.nabbisen.orbok`
   and gives the owner maintainer access.
2. **Each release:** the owner updates the manifest (version, `sha256`)
   and regenerates `cargo-sources.json` with `flatpak-cargo-generator`
   (a deterministic tool, run by the owner), then opens the pull request.
   Flathub builds it, and the owner merges it.
3. **No CI job opens, writes or automates a Flathub pull request,** and no
   Flathub token is stored anywhere. Flathub's policy forbids AI tools
   from automating submissions, and this project's automation is
   AI-written.
4. **The architect's release cycle tells the owner** when a release is
   ready for Flathub, with the archive's URL and checksum.

## 4. What does not change

- **orbok's behaviour.** Nothing in the app branches on "am I in a
  Flatpak", except where §5 measures that it must.
- **The AUR packages.** They change only the renamed desktop entry and
  icon files (§3.1).
- **The Windows and Store packaging.**

## 5. To measure before acceptance closes (the implementing task)

1. **The folder picker inside the sandbox.**
   - For a folder under the home folder, does the FileChooser portal
     return the **real path** (the app can already read it), or a
     document-portal path (`/run/user/<uid>/doc/…`)?
   - Outside the home folder, is the document-portal path stable across
     restarts, and does it keep working?
   - A document-portal path for a folder inside an added one would defeat
     RFC-064's overlap check, which compares canonical paths. If real paths
     are not returned, report it before any workaround.
   - **Measured, 2026-10-27** (Task 137, Review 317): a folder under
     home comes back as a document-portal path, not the real one (the
     FileChooser portal has no read-only option and always exports
     through the document store). Task 139 resolves it on the app's own
     side (`GetHostPaths`, needing Documents portal version ≥ 5).
   - **Measured, 2026-12-06** (HANDOFF-065 §3.1, headless): the
     Documents portal answers `(<uint32 5>,)` inside this sandbox
     (`gdbus call --session … org.freedesktop.portal.Documents
     version`), so Task 139's fix (which needs version ≥ 5) has what it
     needs here. The actual pick (real system picker, a folder outside
     home, restart stability) still needs a real window — waits on Owner
     Task 007, with §3, §4 below.
2. **A typed path** under the home folder works. Outside it, orbok says
   plainly that it cannot reach the path, and does not fail silently.
   - **Measured, 2026-12-06** (HANDOFF-065 §3.1, headless): rather than
     driving the add-folder field itself (no headless entry point calls
     it without a window), this measured the sandbox-side premise that
     code path relies on directly — raw file access under the installed
     app's own `home:ro` permission (`flatpak run --command=cat`/`sh`):
     a file under home **reads**; the same folder is **not writable**
     (`Read-only file system`), confirming `home:ro` is genuinely
     read-only, not read-write; a file outside home is **unreachable**
     (`No such file or directory` — indistinguishable from "not there,"
     which is exactly the condition orbok's own typed-path code turns
     into its plain "can't reach it" message, already covered by unit
     tests outside the sandbox). Stating the substitution plainly, as
     Task 137's AT-SPI one was.
3. **Opening a result and its folder** goes through the OpenURI portal
   (`xdg-open` inside the runtime).
   - **Measured, 2026-12-06** (HANDOFF-065 §3.1, headless, partial): the
     OpenURI portal answers `(<uint32 5>,)` inside this sandbox. Actually
     opening a result through it needs a real window — waits on Owner
     Task 007, with §1 and §4.
4. **The support file:** the save dialog's path is writable.
   - **Not yet measured:** needs a real window and the save dialog — waits
     on Owner Task 007, with §1 and §3.
5. **Japanese text renders.** Host fonts reach the sandbox; check with no
   CJK font in the runtime.
   - **Not yet measured.** HANDOFF-065 §3.1's own fallback: the headless
     snapshot harness (`iced_test`) was not built into this measurement
     pass (a second, test-enabled build step the never-submitted test
     manifest does not have), so this joins the real-window items below,
     once Owner Task 007 is decided.
6. **The portal probe (Task 132)** answers inside the sandbox.
   - **Measured, 2026-12-06** (HANDOFF-065 §3.1, headless): the exact
     D-Bus call `folder_picker_probe`/`linux_portal_file_chooser_is_
     available` makes — `org.freedesktop.portal.FileChooser`'s `version`
     property, read directly with `gdbus call --session … org.freedesktop.
     DBus.Properties.Get org.freedesktop.portal.FileChooser version` —
     answers inside this sandbox: `(<uint32 4>,)`.
7. **The model download, and search by meaning end to end,** inside the
   sandbox.
   - **Measured, 2026-12-06** (HANDOFF-065 §3.1, headless, partial):
     `--check` runs headless and reports the sandboxed data location and
     an opened, migrated catalog (§3.2 below). Network reachability to
     the real download host was measured directly: a full, real fetch of
     `multilingual-e5-small`'s own `tokenizer.json` (the pinned commit,
     the exact URL `download::run` uses) through `--share=network`
     succeeded end to end, including the live CDN redirect
     (`huggingface.co` → `us.aws.cdn.hf.co`), `http_code=200`, 17,082,730
     bytes delivered. **Not measured in this pass:** installing the
     downloaded generation as the active model and a live search by
     meaning against it — the shipped binary has no headless entry point
     for that (only `--check`), and no test binary was built into this
     measurement pass to drive `download::run`/`run_search` directly (the
     heavier alternative HANDOFF-065 §3.1 names). Outside the sandbox,
     this exact path is already exercised for real by the committed,
     CI-run `the_real_model_download_installs_and_searches` — what is new
     here is specifically the sandbox's network and filesystem behaviour,
     which the two measurements above cover.

## 6. Consequences

- **A user who moves from the AUR package to the Flatpak** starts with a
  new profile, because the data lives in a different place. They add
  their folders again, and the user guide says so. orbok does not import
  another installation's profile: one profile, one owner of its data.
- **The desktop entry's file name changes for AUR users.** Menus pick it
  up automatically. A launcher pinned to the old entry has to be pinned
  again, which the CHANGELOG says.
- **One more approval per release** for the owner, in the same place as
  the AUR's.

## 7. Alternatives considered

- **Snap:** tied to one store and one vendor's infrastructure, and its
  confinement for a desktop app on non-Ubuntu systems is weaker. Flathub
  reaches more distributions with less.
- **AppImage:** no sandbox, no updates, and a binary built by us. That
  goes against the rule that no distributed binary comes from a developer
  machine, unless it gets its own build pipeline. Flathub's review and
  sandbox are worth more here.
- **Portal-only file access (no `home:ro`):** fewer permissions on paper.
  But every folder would become a document-portal path, typed paths would
  stop working, and RFC-064's canonical-path rule would be at risk. Left
  out unless §5.1 shows that portal paths are real paths.
- **Flathub's automatic update PRs (external-data checker):** cannot
  update the vendored Cargo sources (§3.5).

## 8. Acceptance criteria

1. orbok installs from Flathub as `io.github.nabbisen.orbok` and runs with
   exactly §3.2's permissions.
2. Every item in §5 is measured inside the sandbox and recorded, and any
   behaviour change it required is reviewed.
3. A release reaches Flathub only through a manifest and a pull request
   the owner wrote, and the owner's merge.
4. The AUR packages and the Flatpak share one ID, desktop entry and icon
   set.
5. The user guide has a Flathub install line, written after the first
   publication.

## 9. Amendment 1 — 2026-10-27: Flathub's generative-AI policy, and the AUR first

**Why.** Task 137 stopped at Flathub's linter (Review 315). Flathub's
requirements, read at the source on 2026-10-21, say:
- manifests "must not contain AI-generated or AI-assisted content";
- AI tools "must not open or automate" submission pull requests;
- AI-generated material in the app must be disclosed, and reviewers
  decide;
- the `home` exception is not granted "if there are signs of LLM usage in
  the software or in the exception PR".

The policy is not applied retroactively, which is why apps already on
Flathub include AI-assisted ones. Exceptions for mature, well-maintained
projects are reported, without published criteria.

**The owner's position.** What counts is who confirms and verifies the
work, and the owner does both for every change. Read-only home access is
not negotiable: without it, orbok cannot work properly (folders added by
path, prepared again later). So portal-only access is out.

**Decided (the owner, 2026-10-27):**
1. **The AUR comes first.** The Flathub work does not delay the AUR's
   first publication or any AUR fix.
2. **Measure, then submit.** The dev team measures §5 on a local test
   build with `home:ro`, which is never submitted. The owner then writes
   and submits the manifest, the disclosure and the `home:ro` exception
   request (§3.5).
3. **If Flathub declines,** the Flatpak goes out from this project's own
   repository instead: a signed Flatpak repository on GitHub Pages, with
   `home:ro`, outside Flathub's review. That would be a further
   amendment.

**Superseded:** §1's third bullet, §3.3's last bullet, §3.5 (the
`flathub-publish` job, the `flathub` environment and its token), and
§8.3. Everything else stands.

## 10. Amendment 2 — 2026-11-22: the AUR is dropped; Flathub is orbok's Linux channel

**Decided (the owner, 2026-11-22):** "I dropped AUR support idea.
Alternatively, we will publish on Flathub."

**Why the AUR ended.** The AUR placeholders `orbok` and `orbok-bin`
(registered 2026-10-20) were deleted before any release reached them, and
restoring them would have needed requests to the AUR. The owner chose to
put that effort into Flathub instead.

**What changes:**
1. **Flathub is orbok's Linux channel.** The deferral of 2026-11-08 is
   lifted. The work resumes at §5 (measure, on a local test build that is
   never submitted), then §3.5 (the owner writes and submits the manifest,
   the disclosure and the `home:ro` exception request).
2. **The AUR recipes and their automation are removed** from this
   repository: both `PKGBUILD`s, `aur-prepare.sh`, the AUR known-hosts
   file, and the release workflow's AUR jobs. Checks that also guard the
   Flatpak (the AppStream `<id>` and newest release against `APP_ID` and
   the version) are kept, under a name that no longer says "PKGBUILD".
3. **The GitHub release carries the reviewed source archive** (RFC-051)
   and its checksum. The prebuilt Linux binary existed for `orbok-bin`;
   with the AUR gone it goes too, rather than becoming a bare download
   with no desktop entry, icons or updates. Flathub builds orbok from the
   source archive (§3.3).
4. **Until Flathub accepts orbok,** Linux users install from crates.io
   (`cargo install orbok`) or build from the release archive. The user
   guide says so, and gains its Flathub line after the first publication
   (§8.5).

**Superseded:**
- Amendment 1, decision 1 ("the AUR comes first");
- §3.3, "It is the same archive the AUR's `orbok` builds from";
- §4, "The AUR packages" bullet;
- §6, the first two bullets (moving from the AUR package; the AUR
  desktop entry's rename);
- §6, "One more approval per release … the same place as the AUR's":
  the owner's per-release step is the Flathub pull request (§3.5.2);
- §8.4, now: "the release archive and the Flatpak share one ID, desktop
  entry and icon set."

Everything else stands, including Amendment 1's decisions 2 and 3.

## 11. Amendment 3 — 2026-12-23: the Flatpak is built and linted on CI, as evidence

**Why.** logolig, the first of the owner's applications on Flathub, shared what its first submission and its updates taught it
(`.git-exclude/upstream/logolig/receive/logolig-to-app-teams-flathub-publication-and-update-2026-12-23.md`). Four of its lessons
apply to orbok:
- Flathub's check fails on AppStream warnings, not only errors.
- An unpinned `flatpak-cargo-generator` is a supply-chain hole. orbok's `packaging/flatpak/test/build.sh` fetches it from
  `master`.
- Flathub builds for x86_64 and aarch64 unless the app says otherwise.
- A rehearsal that does not build the Flatpak cannot catch a Flatpak defect. logolig's first CI-prepared update failed on the
  real release for exactly that reason.

The fourth also matters here for heat: building 642 crates in `flatpak-builder` is the heaviest thing a release could ask of
the owner's machine.

**Decided (the architect, 2026-12-23):**
1. **Every change** validates the AppStream metadata with `appstreamcli validate --strict` and the desktop entry with
   `desktop-file-validate`, in CI's fast gate.
2. **The generator is pinned:** one commit of `flatpak/flatpak-builder-tools`, its file's `sha256` checked before it runs, and
   its Python dependencies at exact versions. The same pin is what the owner uses (decision 4).
3. **`release-checks.yml`, the release rehearsal, builds the Flatpak** on x86_64 and on aarch64:
   - from the candidate commit's release archive (RFC-051's archive is reproducible, so its `sha256` is the published one);
   - with `cargo-sources.json` generated from that commit's `Cargo.lock`;
   - offline, with the test manifest's six permissions (§3.2).
   It then lints the manifest and the built repository with Flathub's `flatpak-builder-lint`. Any finding that is not on a
   committed list of expected ones, each with its reason (the `home:ro` exception first), fails the job.
   The job uploads one artifact, `flathub-evidence-<version>`:
   - `cargo-sources.json`;
   - a report with the archive's `sha256`, the `cargo-sources.json` `sha256`, the generator's commit, the lint findings, and
     the result per architecture.
4. **The owner's steps in §3.5.2 do not change.** The owner still writes the manifest, generates `cargo-sources.json` with the
   pinned generator, opens the pull request and merges it. The report adds one check: the owner's `cargo-sources.json` has
   the report's `sha256`. If it does, the owner's file is one that CI has already built and linted. If it does not, something
   differs, and the owner stops.
5. **Evidence only.** The job writes nothing to Flathub and holds no token (§3.5.3 stands). A red Flatpak job is a finding
   for the architect, not a release blocker by itself: the architect decides whether the release waits.
6. **The aarch64 result decides `flathub.json`.** If aarch64 does not build, the owner's submission carries
   `only-arches: [x86_64]` until it does. The report says which.
7. **The metainfo's screenshots** must exist at the tag or full commit their URLs name, never a branch; checked in the fast gate with `git cat-file`. The
   newest `<release>` date must lie within 3 days of the release commit's date; checked in the rehearsal.

**Unchanged:** §3.2's permissions, §3.3's source (the archive by URL and `sha256`), §3.5 and §9: nothing intended for Flathub
is written by anyone but the owner.

