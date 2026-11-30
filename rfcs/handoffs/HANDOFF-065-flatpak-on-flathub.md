# Implementation Handoff — RFC-065: orbok on Flathub

**Project:** orbok\
**RFC:** 065\
**Lifecycle stage:** accepted; Amendment 2 (2026-11-22) dropped the AUR and made Flathub orbok's Linux channel. The AUR's removal landed (Task 152). The sandbox measurements (§2–§3 here) are next.\
**Primary owner:** `packaging/flatpak/`, `scripts/check-linux-metadata.sh`; the measurements touch `crates/app` only to report, not to change behaviour\
**RFC:** [`../accepted/065-flatpak-on-flathub.md`](../accepted/065-flatpak-on-flathub.md)

> **Flathub's AI policy (RFC-065 §9):** write nothing intended for Flathub.
> No manifest for submission, no pull request text, no exception request:
> those are the owner's own, by hand. The test manifest in
> `packaging/flatpak/test/` is for local measurement only and stays marked
> "never submitted".

---

## 1. What has landed

- **The shared application ID** `io.github.nabbisen.orbok` (Task 137 §1).
- **The AppStream metadata,** checked against `APP_ID` and the version in CI (`check-linux-metadata.sh`).
- **A never-submitted test manifest** (`packaging/flatpak/test/`).
- **Picked document-portal paths resolved to real paths** (Task 139).
- **The AUR's removal** (Task 152, `f5e9304`). The release archive is the only Linux artefact this repository produces.

**Before this starts,** the owner installs `flatpak` and `flatpak-builder` on the measuring machine.

## 2. The build, inside the project

`packaging/flatpak/test/build.sh` builds with `flatpak-builder --user --install`. A user installation writes to `~/.local/share/flatpak`, outside the project.
- **Set `FLATPAK_USER_DIR=$repo/.git-exclude/dev-fixtures/flatpak`.** That covers the runtime, the SDK, the rust-stable extension and the installed app. Keep the builder's state directory inside the project too.
- **`clean.sh`** removes exactly those; report the sizes.
- **Check the runtime:**
  - `org.freedesktop.Platform` 26.08's rust-stable meets the MSRV, 1.91. Report its version.
  - `finish-args` stay exactly RFC-065 §3.2's six.

## 3. The measurements (RFC-065 §5)

### 3.1 Without a window

Use `flatpak run --command=…`, or the app's own headless entry points.
- **§5.6:** the portal probe (Task 132) answers inside the sandbox.
- **§5.7:** the model download and a search by meaning, end to end. The headless real-download test's code path, or `--check` and the catalog.
- **§5.2:** a typed path under home is accepted. Outside home, orbok says plainly that it can't reach it. Measure through the add-folder field's own code.
- **§3.2's data location:** where the profile lands under the project-local Flatpak directory. Report it, and remove it afterwards.
- **§5.5, Japanese text:** a headless snapshot rendered inside the sandbox, if the test harness runs there. Otherwise this joins §3.2 below.

### 3.2 With a window (waits on the owner's decision under the GUI rule)

- **§5.1, the folder picker:** a folder under home and one outside it. A real path or a document-portal path? Confirm Task 139's resolution in the real sandbox.
- **§5.3:** opening a result and its folder (OpenURI).
- **§5.4:** the support file's save dialog.

**Don't size a window on the host desktop** (`gui-session.sh --host-resize`) until the owner allows it.

## 4. Recording

- **The results** go into RFC-065 §5, as a "Measured, <date>" block per item. These are results, not decisions.
- **A result that needs a behaviour change** (for example a portal path orbok can't use) is reported, not worked around (§5.1's own rule).
- **The reply to the architect** covers every item, the runtime and rust-stable versions, the disk used, and `clean.sh`'s result.

## 5. After the measurements (the owner's)

The owner writes the Flathub manifest, generates `cargo-sources.json`, and opens the submission with the AI disclosure and the `home:ro` exception request (RFC-065 §3.5). The architect hands over the archive URL, its `sha256`, and the measurements. The user guide gets its Flathub line after acceptance (§8.5).

## 6. Stop conditions

- **A measurement needs a permission beyond §3.2:** report it; don't add it.
- **Anything would write outside the project or `/tmp`.**
- **A needed sentence doesn't exist.**
