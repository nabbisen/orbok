# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Changed

- `Tab`/`Shift+Tab` now go round: past the last control they return to
  the first, and past the first they return to the last, instead of
  leaving nothing focused.

### Fixed

- Tab now moves between the controls on the model-setup screens again.
  In 0.33.0 it did nothing there, so a keyboard user had only Enter and
  Escape on those screens.
- Removing a folder now also removes the text orbok extracted from its
  files.
- A file you delete is removed from orbok's search data the next time
  its folder is checked.
- With "Remember recent searches" off, a search could still be recorded
  if the setting could not be saved.

### For maintainers

- `snora` is updated to 0.78.
- `store-check` refuses a Store product whose own package identity name
  does not match orbok's (`packaging/windows/AppxManifest.xml`), before
  anything is published, checked before the pending-submission check so a
  wrong `STORE_PRODUCT_ID` on another app's product with a pending draft
  is never reported as our own pending draft (Review 351 §2). The first
  0.33.0 tag's run submitted a draft to another app's product after
  `STORE_PRODUCT_ID` was set to the wrong value; only the Store's own
  commit-time check caught it, and only after a draft already existed
  there.

## [0.33.0] — 2026-12-29

### Security

- `zbus` is updated to 5.19.2 (RUSTSEC-2026-0724, RUSTSEC-2026-0740), and
  `zvariant` to 5.15.2 (RUSTSEC-2026-0741): a D-Bus message could cut
  orbok off from D-Bus or use up its memory.

### Changed

- **Choices answer the arrow keys again.** Theme, text size, language,
  search mode, the folder offer and a folder's own coverage move with
  the arrow keys, as they did before 0.32.0. "By meaning", without a
  model configured, is shown in its place as unavailable, and the arrow
  keys skip over it.
- Disabled buttons, chips and controls are drawn legibly, with a slash,
  not faded.
- A pressed control shows a ring.
- Tab now reaches the Close button in the startup-failure window too.
- Toasts grow with larger text and move aside from the control the
  keyboard is on.
- **"Follow system" uses a high-contrast theme** when the system itself
  asks for more contrast.

### Fixed

- Controls that did not fit (a dialog taller than the window, a row too
  narrow) were invisible but could still be pressed. Dialogs and side
  bars now scroll, and long names are shown whole.
- The settings reference named keys `settings.json` does not have.
- The documentation said several things that were no longer true. The
  README (also the crates.io page), the user guide, the store and Flathub
  descriptions ("three text sizes": there are four) and the RFC index are
  corrected, and the defects the review found are recorded in `ROADMAP.md`.
- The warning shown when a system or app-data folder is added as a source
  no longer writes that folder's path to the log.

### For maintainers

- The Flatpak is built and linted on CI, for x86_64 and aarch64 (RFC-065
  Amendment 3).
- A release tag now publishes the GitHub Release, the crates and the
  Store submission (RFC-068).
- The release workflow re-fetches the pushed tag before reading its
  authorization line: `actions/checkout` leaves a lightweight ref in its
  place, which made the first tagged run of 0.33.0 stop before publishing
  anything.
- CI's security-test step fails when its filter matches no test (it had
  matched only an empty placeholder). The model download client is built
  from `PRODUCTION_HTTP_CLIENT_POLICY`, and a test proves a redirect to
  another host drops `Authorization`, `Cookie` and `Referer`.
- `orbok-models` no longer exports `redirect_header_disposition` and
  `HeaderDisposition`, which nothing called.
- `.claude/` is kept out of the release archive.

## [0.32.0] — 2026-12-15

### Security

- `url` is updated to 2.5.9 (RUSTSEC-2026-0592), a stack overflow in
  `Url::origin()` on nested `blob:` URLs.

### Changed

- **Every control can now be reached and used by keyboard alone.**
  Icon-only actions, a search result's own card, every choice (theme,
  text size, language, search mode, the folder offer, a folder's own
  coverage), the folder card's cleanup actions and every screen of the
  setup wizard are each one real Tab stop. Enter and Space press them,
  the same as a click; each control keeps the look it already had. An
  option that isn't available yet (search by meaning, before a model is
  configured) is shown but is not a Tab stop, the same as a disabled
  button anywhere else.
  The on/off switches ("Reduce motion", "Remember recent searches",
  "Advanced view") are backed by a keyboard-reachable toggle control.
- 0.31.0 said two kinds of label stayed below 7:1; with snora 0.67
  every label reaches it. Fixed upstream, not by anything added here.
- Toasts and notices now show their kind with a small mark beside the
  text (an error, a warning, information, success), so the kind is never
  told by colour alone.
- When the keyboard moves focus to a control outside the visible part of
  a page, the page scrolls to show it.
- snora 0.57 → 0.69.

### Fixed

- At the largest text size, a tab's name could be squeezed until it
  couldn't be read in a narrow window. orbok's minimum window width
  grows from 450 to 550 px, so every name fits.

### Removed

- The Arch Linux (AUR) recipes and the release workflow that would have
  published them; orbok was never published on the AUR. On Linux, install
  with `cargo install orbok`, or from the release's source archive; the
  install guide says how.

### For maintainers

- Dependency licences and sources are checked with `cargo-deny` on every
  change (RFC-067): MPL-2.0 and permissive licences only, never GPL or
  LGPL; crates.io only. (Shipped in 0.32.0; this line was added here on
  2026-12-30, after the release notes were published without it.)

## [0.31.0] — 2026-11-18

### Security

- rustix and quinn-udp are updated for their advisories (RUSTSEC-2026-0486,
  RUSTSEC-2026-0538).
- localcache (0.26.2) and rusqlite (0.41.1) are updated. The bundled
  SQLite moves to 3.54.1, which fixes CVE-2026-119375 (RUSTSEC-2026-0459).
  The flaw needs a crafted database file, with its `-wal` file, placed in
  orbok's own data folder, which only orbok writes to; the fix applies
  either way.
- `chrono` (unmaintained, RUSTSEC-2026-0543) is no longer built: orbok
  never used the PDF library's date features, which pulled it in.

### Changed

- Keyword search evaluates the full-text match once per search, instead
  of once per indexed chunk, so it no longer slows down as the library
  grows.
- The cache moves to a newer format (localcache 0.26.2). This release
  converts it the first time it opens a profile. An older orbok can't use
  the converted cache: your folders, settings and the catalog open as
  before, but preparing files reports an error until the cache file
  (`orbok-cache.sqlite3` in orbok's data folder) is deleted. The cache
  holds only data orbok can rebuild.
- **Easier to read and to use:**
  - The "Large" and "Larger" text sizes grow further (×1.25 and ×1.5,
    previously ×1.15 and ×1.3), to read as one even progression together
    with the new Largest.
  - Page headings and card titles (a result's own title, a folder's name)
    are semibold; body text is unchanged.
  - "Choose a folder" and "Choose another folder" are links now, not
    buttons.
  - Light and Dark use higher-contrast text: orbok's own text reaches
    7:1 (WCAG AAA). Two kinds of label drawn by the interface library
    stay below 7:1 until orbok's next update brings its fix: the names
    of tabs not currently open (6.1:1 in Light), and some button labels
    while hovered or pressed (at least 4.5:1).
  - Every control is at least 44 × 44 px, in every theme.
  - orbok's own window now has a minimum size (450×360); it previously had
    none.

### Fixed

- Pressing Search before choosing where to search now says so; with only
  one folder added, it is chosen for you.
- A text input's placeholder now uses this theme's own secondary text
  colour, not an unrelated one iced derived on its own.
- "Or type a path manually…", previously only in the add-folder field's
  placeholder (gone the moment you start typing), is now a visible label
  above the field too.

### Added

- A fourth, larger text size, "Largest" (×2.0). The setup wizard's first
  screen now offers Language and Text size too, so either can be fixed
  before reading the rest of the wizard.

## [0.30.0] — 2026-11-11

### Security

- Updated tokio (1.54.1), for an advisory about `AsyncFd::new` and related
  constructors violating I/O safety.
- Updated zstd-sys (2.1.2), for an advisory about a WebAssembly allocator
  shim corrupting memory on allocation failure.
- Updated clipboard-win (5.4.3): 5.4.1 was yanked.
- Updated wasmtimer (0.4.5), which drops the unmaintained `pin-utils`.
- Updated async-executor (1.14.1), replacing a yanked release.
- Updated localcache (0.21.6). The compression library the cache uses
  (zstd) is updated along with it, which clears thirteen advisories that
  did not affect how orbok used it.
- The bundled SQLite is not yet updated to the release that fixes
  CVE-2026-119375: that update slowed keyword search down, and the
  slowdown is still being fixed. orbok is not exposed by the version it
  ships: the flaw needs a crafted database file (with a matching `-wal`
  file) planted in orbok's own data folder, which only orbok itself
  writes to. The update returns once search no longer slows down.

### Changed

- **On Linux, the menu entry's file name changed** to
  `io.github.nabbisen.orbok.desktop` (from `orbok.desktop`), so every
  Linux package shares one application ID. Menus pick this up
  automatically; a launcher pinned to the old entry has to be pinned
  again.
- **The sidebar shows each place's name under its icon, not only on
  hover** (snora 0.57).

### Fixed

- **The search model can be downloaded again.** Hugging Face began sending
  downloads to a regional server, which orbok refused. The download is
  still checked file by file against the pinned checksums.
- **A refused download now says so**, instead of "could not connect".
- **"Follow system" now follows the system's light or dark setting**, including
  when it changes while orbok is open; before, it always used the light theme
  (Task 138).
- **Inside a sandbox (Flatpak), a folder chosen with the system picker is
  kept by its real location**, so choosing it or typing its path gives the
  same folder.

### Added

- AppStream metadata, so software centers can describe orbok.

## [0.29.0] — 2026-10-21

### Security

- Updated the TLS library used to download the search model (rustls
  0.23.46, rustls-webpki 0.103.16, webpki-roots 1.0.10), for advisories
  including a downgrade to classical key exchange and TLS secrets exposed
  in debug output (Task 134).
- Updated the ZIP library used to read `.docx` files (zip 9.0.5), for
  advisories about symlink targets and permission bits escaping the
  extraction directory during `extract()` -- a method orbok never calls,
  but the crate is patched rather than left on a flagged version (Task 134).
- Updated an unused, orphaned entry in the dependency lockfile (quinn-proto
  0.11.19), reported by the security audit although no orbok build
  compiles it (Task 134).

### Changed

- **Folders you added can be chosen directly when searching** (Task 132):
  "Choose a folder" now offers them by name, in the order the Folders page
  shows them, instead of only opening the system's folder picker to browse
  for something already registered.

### Fixed

- **A folder picker that never opens no longer blocks searching** (Task 132):
  on Linux, without a portal backend installed, the system folder picker
  could fail to open at all -- and every later attempt did nothing, with no
  explanation, until orbok was restarted. It now gives up after a few
  seconds, tells you, and lets you try again.
- The text size setting now reaches buttons, the search box, search results
  and folder cards; before, they stayed at the default size (Task 136).

### Added

- **Release packages for Arch Linux** (Task 133): `orbok` and `orbok-bin`
  are published to the AUR automatically with each release, after the
  owner's approval.

## [0.28.0] — 2026-10-03

### Added

- A privacy policy, `PRIVACY.md` (Task 130).

- Arch Linux packaging files and publishing guides (Task 129): a PKGBUILD
  template, a desktop entry and icons, and `packaging/linux/aur-prepare.sh`
  for preparing a verified AUR submission by hand.

### Fixed

- **Choosing a language in Settings now actually saves it** (Task 131):
  picking 日本語 or English changed the app at once, but the choice was
  never written to disk, so it silently reverted to the system language
  on the next start. Found while checking that 0.28.0's upgrade keeps
  your settings; present since the language choice was added, not caused
  by anything in this release.

- **The window itself now shows orbok's icon** (Task 130): an unpackaged
  run showed a generic icon on Windows, and nothing at all in an X11 title
  bar. Native Wayland and macOS take their icon from elsewhere already
  (the desktop entry, and the `.app` bundle) and are unaffected.

- **Search results show each heading once, and snippets end at a whole
  word** (Task 128): a result's title, its heading line, and the snippet's
  own first line used to repeat the same heading up to three times, and a
  long snippet was cut mid-word with nothing to show it had been. The
  heading line now appears only when it says more than the title, and a
  snippet that needs cutting ends at a word boundary, marked with "…".

- **Text size now reaches the tab bar, the sidebar's tooltips, the notice
  banner and the search row's folder chip** (Task 127): they used to stay at
  a fixed size no matter what Default, Large or Larger was set to; now they
  follow it, like the rest of the app. A long, unbroken folder name or path
  in a notice now wraps instead of running off the edge.

- **The folder list keeps its order** (Task 126): reloading the Folders page
  (Prepare again, Check again, a startup check) used to show the newest
  folder first, while adding one appended it, so the cards could swap order
  under your pointer. It is now always the order the folders were added,
  oldest first.

- **The Models page no longer lists a reranker** (Task 128): orbok has
  never had one to offer (Task 040 kept the reranker's contract as a seam,
  deleted the only wiring to it), so the "Reranker: Missing" line read as a
  broken feature rather than one that was never built.

- **Storage sizes use a readable unit** (Task 128): the total used to round
  to three decimal places of GiB, which could show "0.000 GiB total" for a
  real, small amount of data directly above a category line correctly
  showing it in MiB. Every size on the page now picks bytes, KiB, MiB or
  GiB, whichever keeps the number at 1 or more.

- **On Linux, orbok's window now carries its own identity** (Task 129): a
  desktop environment had nothing to match it to `orbok.desktop` by, so no
  icon appeared in the task bar or dock. Windows and macOS are unaffected.

### Changed

- A new app icon, everywhere orbok shows one (Task 130).
- snora 0.52 (Task 127).

## [0.27.0] — 2026-09-29

**Upgrading.** The first start after upgrading rewrites orbok's stored data
(RFC-062); once it has, an older orbok cannot open it again — it shows a
"newer data" page instead. Your settings are kept. Nothing is prepared again
because of the upgrade: your folders' files keep the state they were already in.

### Added

- **A folder can leave out its subfolders** (Task 114): each card on the
  Folders view shows whether it covers "This folder and subfolders" or "This
  folder only" and changes it. Choosing "This folder only" asks first and
  removes what orbok prepared for the subfolders' files (your files are never
  touched).

- **Storage now offers "Prepare keyword search again" and "Prepare search
  by meaning again"** (Task 099, Advanced view). Deleting either search
  index used to be unreachable — the button existed nowhere, and the one
  code path that could run it returned a misleading "would touch
  persistent data" error. Both now ask first, say how many files will be
  prepared again, and — once confirmed — remove what was prepared and
  start preparing it again by themselves; search may be incomplete until
  that finishes. Deleting one never affects the other.

### Fixed

- **A file could be marked missing, and dropped from search, during the scan
  that saw it** (Task 116): stored times were written with a varying number of
  digits, so text comparison could order a later moment before an earlier one
  (seen on macOS, whose clocks tick in microseconds). Times are now one fixed
  width, existing values are rewritten by an upgrade, and "seen by this scan" no
  longer depends on the clock at all.

- **Upgrading no longer resets your settings** (Task 117): a settings file that
  lacks a setting a newer version added, or holds one bad value, keeps
  everything else; a file that cannot be read at all is kept as
  `settings.json.unreadable` instead of being overwritten, and orbok says so once. Three settings
  nothing read (index mode, reranking, clear previews on exit) are removed.

- **"Database is locked" failures** (Task 119): a catalog write that reads
  first (queueing a file to be prepared again, and the other read-then-write
  steps) no longer fails when the background scheduler writes at the same
  moment; every catalog write now takes the write lock first and waits for it.

- **A folder inside another is no longer prepared twice** (Task 113): adding
  a folder that an added folder already covers now says "Folder already
  included" instead of listing it again, choosing a subfolder to search in
  no longer adds it, and adding a folder above added ones combines them into
  it, keeping what was prepared. Folders that overlap in an existing profile
  are combined once at startup.

- **On Windows and macOS, orbok no longer prepares files the system keeps
  hidden** (Task 120): `AppData` and `Library`, and anything else marked
  Hidden or System (Windows) or hidden (macOS), are skipped, and files
  already prepared from them are removed the next time the folder is
  checked. Adding `AppData` or `Library` itself asks first, like other
  private folders.

- **The top tab bar and the sidebar's labels draw cleanly** (Task 121): a
  straight underline under the active tab, a rule under the bar only, the
  hover kept inside the tab, and a sidebar tooltip with its own background.
  On the software renderer (used when the graphics driver cannot start, as
  in some virtual machines), the active tab's label is readable again.

- **Controls stay reachable in a narrow window** (Task 106): with a narrow
  window and larger text, rows of buttons (the theme choices in Settings, the
  Search button, the Add folder box and others) now wrap onto the next line
  instead of running off the edge.

- **Preparation progress shows as it happens** (Task 111): the counts on the
  Folders and Preparing pages now rise while a folder is being prepared, instead
  of jumping to their final values when preparation finishes. Background
  preparation runs on its own thread.

- **Typing a folder's path and pressing Enter now adds it** (Task 105); before
  it opened the folder picker and ignored what you typed. A path that is not a
  folder is refused, and a path that could not be added stays in the box so you
  can correct it.
- **"Choose a folder" on the search page is now a button** (Task 105), so after
  cancelling the picker there is something to press; it opens the picker again.

- **A file orbok cannot prepare is shown as failed** (Task 103), and it is no
  longer retried at every start. Before, it stayed "waiting" for ever and the
  "Failed" counts on the Folders and Preparing pages were always zero. A
  folder's **Prepare again** also tries again that folder's own failed files,
  so fixing the cause (a permission, a reconnected drive) is enough.
- **A problem notice goes away once the action it reported later succeeds**
  (Task 105): "Folder was not added", "Folder not removed" and the others
  used to stay on screen even after a retry worked; only two of them did
  before.
- **Folder cards show preparation as it happens** (Task 108): a folder says
  "Preparing" while it has work to do, and its counts rise until it says
  "Ready", instead of showing "Ready 0" until the next restart.
- **Resetting saved app data now actually gives the space back, and never
  freezes the window** (Tasks 095/096/097). A reset deleted every row but
  never shrank either database file on disk — deleting a 600 MB catalog
  left it 600 MB — and the delete itself ran on the window's own thread,
  so confirming a reset on a large profile could freeze the window for a
  real, size-dependent amount of time right after pressing a destructive
  button. A confirmed reset's entire own work — deleting, then compacting
  both files (only when the disk has enough free room to do it safely;
  if there isn't enough, or compaction itself fails, the reset still
  succeeds regardless — the data is gone either way, and nothing about
  compaction is shown to the user), then measuring what's left — now runs
  off the window's own thread and on its own connection, so it cannot
  freeze the window even when another background task is briefly
  contending for the database at the same moment.
- **Resetting saved app data now actually clears recent searches** (Task
  094). The warning has always said a reset removes "all search data",
  but the recent-searches list survived a reset untouched, in the catalog
  and on screen. A reset now clears it in both places; the "Remember
  recent searches" setting itself is unaffected. The reset dialog's own
  line gains a third clause, "...and your recent searches.", shown only
  when the setting is on and there is something to clear.

### Changed

- **Folders, Preparing and Models are under AI; Storage is under Settings**
  (Task 124). AI opens on Folders; every page shows its group's tab bar, Search
  included (a single "Search" tab). `Ctrl/Cmd+1`..`6` follow the same order:
  Search, Folders, Preparing, Models, Settings, Storage.

- The model setup pages say what is true and let you go back (Task 123): the ready
  page says the model is ready to use, not that search is on, and has **Back**; the
  first page names the download once; two technical phrases are in plain words.

- The search row's folder chip works as drawn in the design (Review 299): pressing
  the folder's name chooses another folder, and the **×** clears it and keeps your
  search text; the **×** has a "Clear this folder" tooltip.

- **The model folder can be chosen with the folder picker** and is checked as
  soon as it is chosen (Task 122); there is no Validate button. Typing a path
  and pressing Enter checks it too.

- snora 0.51 (Task 121). A notice's dismiss control is now a close icon with a
  "Dismiss" tooltip.

- **Folders named `build`, `dist` or `target` are skipped only when they are a
  tool's output** (Task 120): beside a `package.json`, `Cargo.toml` or
  `pom.xml`, or holding a `CACHEDIR.TAG`. Your own folder with one of those
  names is prepared. `node_modules` and `__pycache__` are still skipped by
  name.

- **Every setting shows what it is set to** (Task 118): a choice (language,
  theme, text size, search mode, a folder's coverage, a search's scope) marks
  the chosen option with a check mark and never draws it disabled, and each
  on/off setting is a switch instead of an "On"/"Off" button. A filled
  button now means only a chosen option or the page's main action; every other
  action ("Clear recent searches", the folder chip, Skip, Cancel) is outlined.

- **The model download screen uses plain words** (Task 115): "Version" where it
  said "Immutable revision", and "Vocabulary" where it said "Tokenizer".

- **orbok asks before adding a folder that may contain private files** (Task
  110), such as `.ssh` or `.aws`: nothing is saved or prepared until you choose
  "Add anyway". Before, the folder was added and prepared first, and a notice
  told you afterwards.
- **The reset-catalog dialog now asks a question, and its button names the
  action** (Task 091). The dialog previously repeated "Reset saved app
  data..." as both its title and its confirm button; the title now reads
  "Reset saved app data?" and the button reads "Reset", matching how the
  folder-removal confirmation already asks-then-answers. The Storage
  page's own button that opens the dialog is unchanged.
- **The reset-catalog dialog now says what it will remove** (Task 092): a
  line naming the number of registered folders and prepared files, counted
  fresh from the catalog each time the dialog opens. Reset itself never
  waits on the count; if it cannot be read, the dialog shows no line
  rather than a guess.
- **One word per thing: the two search methods and the promise about your
  files each now have a single name, in both languages** (Task 100). The
  keyword method was called "Basic search", "Keyword search" and "Keyword"
  depending on where you were; the meaning method was "Conceptual" in the
  mode picker but "By meaning" and "search by meaning" everywhere else.
  Both are now "keyword search" (short: "Keyword") and "search by meaning"
  (short: "By meaning") everywhere — the mode picker, notices, hints and
  the FAQ. Five different sentences reassuring you that your files are
  never changed also become one: "Your files are never changed or
  deleted." Nothing about what orbok actually does has changed — this is
  copy only.
- **The folder list and the preparation page now use the same words**
  (Task 104): "Ready", "Needs update", "Failed", "No text", the same on
  both, with a folder's line showing only the counts that are not zero.
- **The user guide now names things as the app does** (Task 101): Keyword
  and By meaning, not Exact, Conceptual or semantic.
- **The user guide matches the app's pages and controls** (Task 107): it
  names the Folders and Preparing pages and the buttons the app really shows.
- **The user guide no longer describes settings orbok does not offer**
  (Task 109): adding a single file, per-folder hidden-file and symlink
  settings, storage modes and a Fast search mode. Japanese: the folder card
  now says 準備完了 and 要更新 like the rest of the app.

### Removed

- **An unused privacy mode setting** (Task 115): `settings.json` no longer has
  `privacy_mode`. Nothing in the app could set it; a file that still says
  `"strict"` keeps recent searches off. Remember recent searches is the one
  privacy control.

## [0.26.1] — 2026-09-22

### Changed

- **Internal crate dependencies now require an exact version match**
  (Task 089). If you depend on `orbok-core`, `orbok-db`, `orbok-fs`,
  `orbok-cache`, `orbok-extract`, `orbok-models`, `orbok-search`,
  `orbok-embed`, `orbok-workers` or `orbok-ui` directly, its requirement on
  its own orbok siblings is now the exact published version rather than
  any `0.x`. This is the fix, not a new restriction to route around: the
  loose requirement could silently resolve to a stale sibling.

## [0.26.0] — 2026-09-22

### Added

- **Each search result shows how far to trust it, and what to do about it
  (HANDOFF-038, RFC-038 slices 1 and 2).**
  - **A trust badge on the result card.** A result that is not ready shows
    *Needs update*, *File not found*, *Still being prepared*, *Partly prepared* or
    *Cannot open*, each with its own icon and label, so the state is not
    carried by colour alone. A ready result shows nothing.
  - **A button for what orbok can do.** *Prepare again* queues the file to be
    read again and relabels the row *Still being prepared* only once the job is in
    the catalog. *Check folder* runs the same check as the folder's own
    button. *Remove from results* drops the row and keeps the selection and
    the count consistent. *View details* (or the Advanced view) says in plain
    words why the result is in this state.
  - **A failure says so.** If the catalog cannot be written, the row is left
    as it was and a notice offers to try the same action again.
  - **`Open file anyway` and `Show in folder` now appear on the row too**
    (Task 082), for a result that needs an update or cannot be opened.
    Both go through the same validated path as the selected result's own
    *Open file* and *Show in folder* buttons, so a refusal (the file
    moved, or orbok may not read it) reaches the same truthful notice
    either way.

- **Microsoft Store readiness (Task 061).**
  - **No console window on Windows.** `orbok.exe` is now a Windows GUI
    program, so starting it from the Start menu or the Store no longer opens
    a console window behind the app. `--version`, `--help`, `--check` and
    argument errors still print in the terminal they were typed in, by
    attaching to that terminal; output redirected to a file or pipe is
    unchanged. One difference: `cmd` and PowerShell no longer wait for
    `orbok.exe` to finish, so the output can appear after the next prompt.
  - **`--portable` is refused in the Store version,** whose install folder
    cannot be written to: orbok says so, exits with status 2, and creates or
    opens nothing. Other builds are unchanged.
  - **The package manifest** now carries the real version (`0.25.0.0`) and
    declares Japanese as well as English. A new gate,
    `scripts/check-store-manifest.sh` (with its self-test, in the fast CI
    job), fails when the manifest's version is not the workspace version
    with `.0` appended.
  - **CI packs the MSIX** on the Windows runner with the SDK's MakeAppx,
    unsigned and never installed, so an invalid manifest or layout fails on
    push.
  - **User guide:** uninstalling the Store version also removes orbok's
    saved data and prepared search.

- **Removing a folder asks first (Task 062).** Removing a folder erases
  everything orbok prepared to search it, and it used to happen at once:
  from the folder card's button, or even from a stray Enter on a selected
  folder. Now the button, now labelled "Remove from orbok", and the Delete
  key (Backspace on Mac keyboards) open a confirmation naming the folder:
  "Your files stay where they are. orbok removes what it prepared to search
  this folder, and prepares it again if you add it back." Enter or Remove
  confirms, and Escape or Cancel keeps the folder. Enter on a selected folder
  no longer does anything by itself. If a removal fails, the notice's "Try
  again" opens this confirmation again.

- **Microsoft Store packaging assets.** `packaging/windows/` holds the MSIX
  `AppxManifest.xml` (a full-trust desktop app, `mediumIL`, Windows 10 2004
  or later, x64) and its four logo assets, sized to the names the manifest
  references. These are the first binary files the repository tracks, so
  `.gitattributes` now declares `*.png binary` explicitly rather than relying
  on `text=auto`'s content detection, and its comment saying no binary files
  were tracked is corrected. The manifest is committed with LF line endings,
  as `eol=lf` requires.

- **Open a found document, or show it in its folder (HANDOFF-041).** Before
  this, orbok could find a file but not open it: selecting a result only
  highlighted it. The selected result now offers **Open file** and **Show in
  folder**, and Enter opens it when you are not typing in the search box.
  RFC-038's "Open file anyway" and "Show in folder" recovery actions use the
  same two operations. This is the first time orbok launches anything outside
  itself, so:
  - the path is checked immediately beforehand against the folders you added
    and are searching (a paused folder's files, a deleted file, or a path
    outside every folder are refused with the existing "files may have
    moved" notice);
  - the system opener is used directly and never through a shell:
    `xdg-open` or `open` with the path as a single argument, and on Windows
    the `ShellExecuteW` API to open and `explorer.exe /select,"<path>"`, always
    quoted, to show in folder (an unquoted path containing a comma was split
    by Explorer; Review 230);
  - a launch can only use a path a search returned, since the request carries
    the result's position, not a path.
  The `opener` crate was not used: on Linux it falls back to running `sh`
  with a bundled script. A dead `OpenSourceFile(String)` message, which
  carried a raw path, was removed. On Linux, Show in folder opens the
  containing folder without selecting the file.

### Fixed

- **"Remember recent searches" in Settings said "Advanced view: On/Off"
  (Task 088).** Its toggle button reused the Advanced-view toggle's own
  label by mistake, so switching it read as if it changed a different
  setting. Both toggles now show only their own state, "On" or "Off",
  beside their own name.

- **The Storage page now shows what orbok actually stores (Task 081).**
  It always read "0.000 GiB total", on every profile, with buttons beside
  it that delete real data -- nothing ever measured anything. It now shows
  real, freshly measured numbers: the catalog file, the keyword and
  vector indexes inside it, cached extracted text and previews, old
  search results, and model files. A category orbok cannot measure shows
  *Unknown*, never a false zero. Numbers refresh when you open Storage,
  after any cleanup, and after a reset.

- **A file orbok read but found no text in says so, instead of looking
  stuck forever (Task 080).** A scanned PDF is the common case: every step
  used to finish successfully, but the file stayed listed as "Waiting"
  with no further sign of activity. It now shows *No text found*, and a
  folder's line names how many such files it has, for example "3 with no
  text" -- shown only when the count is not zero. If the file later gains
  real text (a scan is replaced with a real document, say), it is prepared
  and found normally.

- **Space used by an old version's prepared text is reclaimed (Task 079).**
  A payload-format change (Task 077) left behind a generation of cached
  extracted text that nothing removed -- invisible, and never freed. It is
  now purged automatically the next time orbok starts, and also by
  *Clear temporary extraction* in Settings.

- **Files missed by an earlier version are prepared again on the next
  start (Task 078).** Before Task 077, a document that produced a warning
  during preparation never became searchable; it stayed listed as
  "Waiting" with no further attempt. orbok now retries such a file
  automatically the next time it starts, with no action needed. The same
  retry also covers a file whose preparation exhausts its attempts for any
  other reason.

- **Long documents and scanned PDFs are no longer missing from search
  results (Task 077).** A document longer than orbok's size limit, or a PDF
  with no selectable text, was read, but its saved reading could not be
  loaded back when orbok went on to index it, so it never became
  searchable, with no message: the Folders view still counted it as a file.
  These files are now indexed and found. A long document shows the *Partly
  prepared* badge, with *View details* saying only part of it was read.
  On an existing profile, a file already stuck this way is picked up
  automatically at the next start (Task 078, above) -- no folder check,
  removal or re-add needed.
  - **A scanned PDF** now finishes its indexing step without an error, but
    has no text to find, so a search cannot return it.

- **Task 075: some actions failed silently, or said they had worked.**
  - **Clearing recent searches** announced "Recent searches cleared" even
    when nothing was cleared. It now says so only once they are cleared.
    Otherwise it shows "Recent searches not cleared", with Try again, which
    asks for confirmation again.
  - **Removing one recent search** that failed made the entry vanish and
    reappear with no explanation. It now shows "Recent search not removed",
    with Try again.
  - **A reset that failed** emptied the folder list even though the folders
    were still registered. The list now changes only once the reset has
    finished. If it fails, orbok shows what is still saved. If even that
    cannot be read, the list stays as it was.
  - **Saving the language or "Remember recent searches"** could fail
    silently. It now shows "Setting not saved", with Try again.
  - **A Safe cleanup that failed** looked like the button did nothing. It now
    shows "Cleanup didn't finish", with Try again.
  - **Checking a folder for changes** that failed now shows "Folder not
    checked", with Try again.
- **Task 073: a folder that could not be removed disappeared from the list.**
  If removing a folder failed, the notice said "Folder not removed" while the
  Folders page said "No folders added"; pressing Try again then opened a
  confirmation that was not on screen, which Enter could still confirm. The
  list now changes only after the folder is really removed: on failure it
  stays listed and selected, and Try again or Delete opens its confirmation
  as usual. Once a retried removal succeeds, the "Folder not removed" notice
  goes away.
- **Task 071: when orbok could not start, nothing appeared.** If its data
  folder could not be used (for example, on a disconnected drive), or its
  data was created by a newer version, orbok printed the reason only to a
  terminal, which a desktop launch never shows; on Windows the app simply
  did not appear. Now a small window says "orbok could not start" with the
  reason:
  - the data folder could not be used, naming the folder, so you can check
    the drive;
  - the data was created by a newer version of orbok, so update orbok;
  - otherwise, that orbok could not open its data.

  Close or Escape exits. `orbok --check` still reports the problem as text
  and opens no window.

- **Task 070: two failure messages said something untrue.**
  - **A failed model download** was headed "Download did not finish. Please
    check your connection and try again." for every failure, including ones
    the connection had nothing to do with: the model source was unavailable,
    the downloaded files failed their check, or they could not be saved on
    this computer. The heading is now "Download did not finish"; the line
    below it, unchanged, gives the advice for the actual cause.
  - **A result that orbok refused to open** for any reason other than a
    missing file still said "Files may have moved". Now:
    - **orbok may not open it** (a folder rule, or no permission): "This
      file could not be opened. orbok isn't allowed to open it.", with no
      button.
    - **orbok could not check it** (its data could not be read): "This file
      could not be opened. orbok could not check this file just now. Try again
      in a moment.", with **Try again** repeating the same open or
      show-in-folder.

    "Files may have moved" is gone. A new search clears both notices, like
    the other open failures.
- **Task 069: Enter could confirm a destructive action that was no longer on
  screen.** Removing a folder, resetting saved app data and clearing recent
  searches each ask first, but a confirmation stayed open after moving to
  another page, where Enter still confirmed it. For example, press Delete on
  a folder, click Settings in the sidebar, press Enter: the folder was
  removed. Now changing page closes any confirmation, and Enter confirms only
  the one you can see.
- **Task 068: a first search through the folder picker never finished.** On
  a new profile, typing a query and pressing Search opens the "choose a
  folder" dialog; after picking a folder, the page said "Searching…" forever
  with the Search button disabled. After an earlier search it instead ran
  the *earlier* query, while the box showed the new one, and it never
  recorded the search in history. Now the query in the box when the dialog
  opened runs once a folder is picked, through the same path as any other
  search, and is recorded in history. Cancelling the dialog still does
  nothing.
- **Task 065: after a result did not open, orbok now says why.** Both cases
  used to say "Files may have moved", even when the file was right there and
  simply had no app to open it.
  - **The file is gone** (moved, renamed, deleted, or outside the folders
    orbok searches): "This file could not be found", with **Go to Folders**.
  - **The file is there but no app opened it:** "This file could not be
    opened", with **Show in folder** for that same file. If showing it in
    its folder is what failed, there is no button.

  A new search clears these notices, so Show in folder can never point at a
  different file. A new search also no longer clears unrelated problem
  notices.
- **Task 064: notices were only visible on the Search and Folders pages.** A
  failure on Storage or Settings, or while model setup was open, showed
  nothing where it happened; the notice appeared later, detached from its
  cause, when the user went to Search or Folders. Notices now appear at the
  top of every page and over model setup.
  - **Problems** ("Folder not removed", "Setting not saved", …) stay until
    dismissed or acted on, even when you move to another page.
  - **Confirmations** ("Folder added", "… cleared") go away when you change
    pages.
  - A confirmation never hides a problem that is still showing.
- **Task 063: a model download that could not start showed "Downloading"
  forever.** If orbok could not use the model folder when a download began,
  the setup page stayed on "Downloading" with nothing downloading, and only
  a notice with no way forward appeared. It now shows the download-failed
  page ("The model store is busy or unavailable. Try again.") with its Try
  again and Skip.
- **Task 060: nine notice buttons only closed the notice.** "Try again",
  "Choose another folder" and "Create diagnostics file" on problem notices
  all just dismissed, whatever the label said. A notice's action button now
  does what its label says, or is not shown:
  - **Try again after a failed search** re-runs *that* search, even if
    something else has been typed since.
  - **Choose another folder** opens the picker that failed: add-folder, or
    choose-a-folder-for-search.
  - **Try again after a setting could not be saved** saves that setting
    again.
  - **Try again after a cleanup could not reach storage** runs that cleanup
    again.
  - **Create diagnostics file** creates it again.
  - **Try again after a failed reset** re-opens the reset confirmation; it
    never resets directly.
  - **After a result could not be opened**, the button now says "Check
    folders" and goes to Sources, instead of the untrue "Choose another
    folder".
  - **No button** after a failed folder removal (removal had no
    confirmation to re-open, and retrying would remove directly). Task 062
    has since added that confirmation, and its "Try again" opens it.

  The never-raised "Download did not finish" notice was removed.
- **Task 059: a model that would not save or load left no way out of setup.**
  Both pages offered only a retry, and Escape did nothing there, so a model
  that kept failing kept the user on that page. Both pages now also offer
  "Skip — use keyword search only", and Escape does the same. A skipped
  model that was saved stays saved, and the next start tries to load it
  again. The "model could not be loaded" notice also gains its own title
  ("Model could not be loaded"), instead of repeating its sentence as title
  and body.
- **Task 056: after "Clear extracted text", documents could silently never
  become searchable by meaning.** Embedding and chunking read a file's text
  only from the extracted-text store. When it had been cleared (or trimmed at
  idle):
  - an embedding job reported success with nothing written;
  - a chunk job retried as a parser error until it gave up.

  Neither extracted the file again, and since Task 055 the backfill re-queued
  those embedding jobs at every startup, to no effect. Now a job that finds
  the text missing queues the file's extraction again, which rebuilds the
  text and re-runs chunking and embedding, as the Storage page already
  promised ("rebuilt automatically the next time a file needs it").

  If the text is missing again before any job has read it successfully, the
  store is not keeping what extraction writes. The job then stops as
  `extraction_cache_unavailable` rather than re-extracting forever: at most
  one extra extraction per file until a read succeeds (Review 232).
- **Task 057: a model that was saved but could not be loaded said "this
  choice could not be saved".** Since Task 055 saving and loading are
  separate steps, and a load failure reused the save failure's wording and
  its "Try saving again" button, which saved again and did not load. The
  wizard now says "The model was saved, but it could not be loaded." with
  **Try again**, which loads it again. When background preparation cannot
  load a newly installed model, it no longer only writes a log line: the same
  message appears once as a notice, and its **Try again** asks it to load the
  model again.
- **Task 055: documents indexed before a model was installed never became
  searchable by meaning.** Their embedding jobs failed as `model_missing`,
  and nothing ever queued them again: not a restart, and not a rescan, which
  only re-queues files whose content changed. So on the ordinary first run
  (install the model, add folders), search by meaning silently covered only
  documents added or changed after a later restart. Separately, a model
  installed mid-session was not used by search or by indexing until orbok
  restarted, even though the UI said search by meaning was available.
  - Whenever background preparation holds a model (at startup, and when one
    is installed), it now queues embeddings for every file whose chunks lack
    them.
  - An installed model is resolved for both search and indexing without a
    restart, off the UI thread.
  - Search by meaning is reported as available only once search actually
    holds the model.
- **Task 053: the Advanced search-mode selector did nothing.** Auto, Exact
  and Conceptual rendered and recorded the choice, but every search was
  built with a hardcoded `Auto`, so the engine's per-mode behaviour (Exact
  without the vector half, Conceptual without the keyword half) never ran.
  The selected mode now reaches the query. On an install with no embedding
  model, Conceptual could only return nothing, so its button is disabled
  there (still visible), and falling back to keyword-only search resets a
  Conceptual selection to Auto. The search itself has no silent fallback.
- **Task 051: `orbok --help`, or a mistyped option, opened and migrated the
  default profile.** Only `--version`, `--portable` and `--check` were
  recognised; any other argument was ignored and startup carried on --
  resolving the profile, opening its catalog and running pending
  migrations. Since RFC-062 an older build refuses a catalog recorded at a
  newer schema, so on a newer build a command meant to change nothing could
  leave a profile the user's usual build can no longer open. It is how an
  `orbok --help` migrated a real catalog during 0.25.0 QA. Arguments are now
  parsed before any profile is resolved: `--help` / `-h` prints usage to
  stdout and exits 0, and an unrecognised argument is named on stderr with
  the usage and exits 2. Neither creates or opens anything, which the new
  end-to-end test asserts directly -- a fresh `ORBOK_DATA_DIR` must still be
  empty afterwards. With the old fall-through restored, both runs left
  `settings.json`, `orbok-catalog.sqlite3` and `models` behind.

- **RFC-060 Slice 2: a paused folder's files were still searched, and still
  opened from disk.** `SourceState::is_searchable` existed with no caller, so
  nothing at the query layer knew a folder was paused, missing or
  permission-denied: its chunks stayed in the keyword, trigram and vector
  candidate sets, and the snippet path then opened the file to render an
  excerpt. All four retrieval sites now join `sources` and filter on status
  **in SQL** -- post-filtering would shrink the result set below the requested
  limit and make "no results" ambiguous (RFC-041 §25.5). The searchable set
  has one definition (`SourceStatus::is_searchable` and
  `SEARCHABLE_SOURCE_STATUS_SQL` in `orbok-core`, kept in step by a test)
  rather than a literal repeated four times.
- **The snippet path read files without passing the source boundary.**
  `snippet.rs` called `std::fs::File::open` on the catalog's stored path,
  with no `PathGuard` in the module, while `path_guard.rs`'s own doc requires
  a `ValidatedPath` before any backend read and the README claims the backend
  never reads arbitrary paths. `load_snippet` now validates against a guard
  built from the searchable sources, and returns an error -- not file
  contents -- for a path outside every registered source. A rejected path is
  logged and the result is still shown without a snippet. **The TOCTOU window
  is recorded, not closed** (RFC-060 §9 accepts it as separate): the guard
  canonicalises and checks membership, then the file is opened by path, so a
  path swapped for a symlink in between still escapes.
- **RFC-060 Slice 3: PDF, DOCX and HTML results now carry a real snippet
  instead of none.** The extractor records what a chunk's stored positions
  mean -- line numbers for text and Markdown, page numbers for PDF,
  paragraph indices for DOCX, block indices for HTML -- and that field was
  dropped at the database boundary, so the snippet path read every stored
  range as file line numbers. For a PDF that returned `%PDF-1.5` object
  syntax; after Task 034's interim guard it returned nothing at all.
  Migration 0008 adds `chunk_locations.location_kind` (a new column, not an
  edit to a released migration), the pipeline carries the value through to
  the catalog, and only `lines` now reads the file. Pages, paragraphs and
  blocks render from the cached extraction segments, which the search path
  reaches with the same cache handle the indexing side uses. **The snippet
  path never extracts** (RFC-060 Amendment 3): with no cached entry the
  snippet is absent and the result is still shown, and rows written before
  0008 read as `unknown`, which renders nothing rather than the wrong bytes.
- **RFC-060 Slice 5: one file could fill most of the result list.** The
  handoff offered two fixes -- exclude the whole-file "document" chunk from
  retrieval, or cap results per file -- and asked for a measurement first.
  Measured against this repository's own `rfcs/` tree (113 files, 15
  queries, top 20 each): **174 of 300 returned slots were a repeat of a
  file already shown**, 14 of 15 queries repeated at least one file, and
  the worst single file took **18 of 20 slots**. Only **11 of 300** results
  were the document chunk, so excluding it would have reclaimed 11 slots
  and left the rest: the duplication is mostly section chunks of one file
  competing with each other. A search now returns at most one result per
  file, in rank order. The keyword candidate pool is fetched five times
  wider when that cap applies, because the previous sizing assumed one
  candidate becomes one result; without that, capping starved the list
  (126 results across the same 15 queries instead of 209). After the
  change: **0 duplicate slots, and 209 distinct-file results where there
  were 126 before.** A query whose candidates come from fewer than twenty
  files still returns fewer than twenty results, which is honest rather
  than padded. Benchmark p99 is unchanged (~140 ms against a 200 ms
  budget) and Recall@5 stays at 88%.
- **RFC-060 Slice 4: the filter UI did not filter, and the chosen folder
  did not scope.** `run_search(catalog, model, query, limit)` had no
  parameter for either, which is also why RFC-058 §6's rows 3 and 4 could
  not be written. Searches now carry a request with a scope: the active
  kind filters expand to file extensions, and a chosen folder restricts to
  its source, honouring "this folder only" versus "and subfolders". The
  scope is applied **in SQL at all three candidate sources** -- unicode61
  keyword, trigram keyword and the vector scan -- so fusion cannot
  reintroduce what one of them excluded, and the result set is not
  quietly trimmed below the requested limit afterwards (RFC-041 §25.5).
  Both new tests go through the same conversion the UI uses, and rows 3
  and 4 of RFC-058 §6 are now writable.
- **RFC-060 Slice 4: every search result claimed to be trustworthy.**
  `bootstrap/search.rs` filled in `ResultTrustDisplay::default()` -- state
  `Ready`, no recovery actions -- on every result, whatever the file behind
  it was doing, while `SearchResultTrust::from_catalog` sat unused. Results
  now carry a real trust state and its recovery actions: needs update,
  still being prepared, partly prepared (from the extraction warnings in
  the same cached payload the snippet comes from, so no extra read), cannot
  open, or file not found. A file deleted from disk is reported as not
  found even while the catalog still calls it indexed, which it does until
  a rescan runs -- the window RFC-058 §6 row 2 was written to occupy. That
  row's `#[should_panic]` wrapper is removed.
- **RFC-058 §6 row 6's `#[should_panic]` wrapper is removed** too: a
  three-page PDF's result now contains text from the matched page and no
  object syntax. A new test covers DOCX and HTML the same way.
- **RFC-058 §6 row 5's `#[should_panic]` wrapper is removed**, by the change
  RFC-058 named as the one that would remove it.
  `a_paused_source_contributes_no_search_results` asserted the defect rather
  than the fix, failing loudly on every push so it could not be forgotten;
  it now asserts the fix directly.

### Docs

- **`HANDOFF-041-opening-results`: orbok could not open a document it
  found.** Pressing a result only selected it; nothing in the application
  opened a file or revealed it in a file manager, although RFC-041 §10.4 and
  RFC-038 §9.3 both specify it. The handoff sets the boundary before the
  button: validate the result's path through the path guard immediately before
  launching, never launch through a shell, and accept only paths that came
  from a result. Owner priority 2 of the re-ordered list, after a model
  installed mid-session taking effect.

- **RFC-058 and RFC-048 amended for the benchmark's shape; RFC-038 gets a
  handoff.** Owner decision: the benchmark builds the embedding model once,
  as production has since RFC-061 Slice 4, times each search through
  production's request path, and reports construction separately. RFC-048's
  p99 gate is measured that way, with its thresholds unchanged. RFC-058's
  criteria 1 and 2 are re-worded to the mutation discipline every task now
  uses, criterion 4 gains "and states that count", and criterion 6's CI
  test-count mechanism is withdrawn. `HANDOFF-038-rendering-trust-and-recovery`
  renders the trust badge that has been computed and never shown, and wires
  four recovery actions; the two that open files through the operating system
  are held back, because orbok has no way to open a file at all. (The hold
  was lifted by Task 082, above, once HANDOFF-041 gave orbok that way.)

- **RFC-062 and RFC-063 stamped `0.25.0`, and RFC-063's open questions marked
  resolved.** Both RFCs' implementing commits (`125ba7e`, `b85faa9`,
  `cd0d445`; `60985a6`) are contained in the `0.25.0` tag, so "release
  pending" understated them. `3878420`, which emptied the migration allowlist
  after the tag, is release housekeeping the checklist requires, not the
  implementation of any RFC-062 criterion. RFC-063 §12's three questions were
  settled when the RFC was accepted and built, and now say so.

- **Closure sweep of the seven RFCs left in `accepted/`: two close, five stay
  open with index rows that say what is missing.** Every row was evidenced by
  running its test, not by reading code.
  - **RFC-062** (migration integrity) closes: all six criteria were run,
    including the real binary refusing a catalog stamped one version ahead.
  - **RFC-063** (closure records) closes, through the gate it defines. Its
    criterion 1 was re-checked by removing the missing-record check and
    watching the gate's self-test go red.
  - **RFC-038** (trust badges) stays open: trust is computed on every result,
    but nothing renders it. (Closed since: HANDOFF-038 and Task 082 render it
    and wire every recovery action; see "Each search result shows how far to
    trust it", above.)
  - **RFC-041** (narrow, browse around) stays open: filters reach the query,
    but no view sets them, and the browse-around actions have no handler.
  - **RFC-058** (verifying the wired application) stays open: two criteria
    can no longer be observed as worded, and one has no evidence mechanism.
  - **RFC-061** (catalog access) stays open: criterion 4's notice for an
    unopenable catalog does not exist, and the latency benchmark still
    rebuilds the model per search, which production no longer does.
  - **RFC-048** (real-model performance) stays open by design: its subject is
    the real-model p99 gate. The row now names the benchmark run that would
    close it.
  - RFC-038's row also stops claiming every result is hardcoded `Ready`.
    That stopped being true with RFC-060 Slice 4a.
- **RFC-060 moves to `done/` with a closure record naming criteria 0–9.**
  Criteria 0a and 7 are evidenced only where a real embedding model is
  available: both assertions exist and are `#[ignore]`d with a documented
  run recipe, which the record states in its own "Criteria not met"
  section rather than leaving a reader to find. The i18n literal gate's
  header now says it enumerates tracked files, so a new file must be staged
  before a local run means anything -- that shape cost a red CI run twice.
- **RFC-060 Amendment 3: both open questions closed, and a handoff for what is
  left.** The owner ruled that when the extraction cache holds no segments for
  a result, the snippet is simply absent and the result is still shown — the
  snippet path never extracts. Re-extracting on demand was rejected for two
  reasons: it re-opens and re-parses a user's file at query time, immediately
  after RFC-059's erase may have removed exactly that text, and it puts
  unbounded file I/O on the search path. §8's reranker question is closed as
  already executed rather than decided: `with_reranker` was deleted, the mock
  is test-only, RFC-010 sits in `proposed/`, and the README says plainly that
  no production reranker exists. Amendment 3 also records what Slice 1 and
  Amendment 2 closed, including §10's two ranking defects, so the remaining
  scope is not over-read. `HANDOFF-060-slices2-5` covers it: source status at
  the query layer with the path guard, `location_kind` persisted and snippets
  rendered by kind, the search request struct, and document-chunk
  duplication.


### Changed

- **snora 0.49 → 0.50: the sidebar buttons are square and their icons
  centred (Task 076).** The navigation rail's buttons were narrow 32 × 48
  pills with the icon sitting high; they are now 48 × 48 with the icon in the
  middle. Nothing else on the page moves. The rail width is unchanged, and a
  pixel comparison of the page beside it found no difference. The only other
  dependency change is snora's own crates.
  - **Tests:** `.cargo/config.toml` now selects iced_test's CPU (tiny-skia)
    renderer, as snora's migration guide advises. Parallel UI simulators have
    crashed with SIGSEGV here before. The UI test suite also runs in about
    1 s instead of 13 s.

- **Task 072: icons, labels and controls line up.** Across every page,
  icons now sit on the same centre line as their labels, and controls placed
  side by side line up.
  - **Search:** the Search button is the same height as the search box
    (it used to hang about 10 px below it), and its icon is centred on its
    label.
  - **"Search in":** the label lines up with the folder chips, and the
    chips use the app's own style with proper icons: an X to remove the
    folder, and arrows to switch between "and subfolders" and "only".
  - **Other icons** that were drawn as text characters are now real icons:
    the selected-result marker, the reduced-motion checkmark, the model
    file check marks, and Back.
  - **Notices with an action** ("Folder not removed — Try again") now also
    show the × to close them, as every other notice does.

- **Japanese: "folder" is spelled one way, 「フォルダー」 (Task 066).** The
  navigation and the Folders page already said 「フォルダー」, but 27 other
  Japanese messages said 「フォルダ」: the model setup pages, folder notices,
  "search in this folder", "all folders", diagnostics options and others.
  All now say 「フォルダー」, and a test keeps the shorter spelling from
  coming back.

- The edited-migration allowlist is empty: 0.25.0 ships `0001_baseline.sql`
  and `0003_scheduler.sql` as its released baseline, so neither needs an
  exemption (RFC-062 §7).

## [0.25.0] — 2026-09-16

This release closes:

- **PDF text extraction returned nothing** on essentially every real PDF
  (RFC-060 Amendment 1).
- **Search by meaning never returned a result.** Hybrid search looked vectors
  up under a fixed model name that never matched the stored model id, and
  silently fell back to keyword-only (RFC-060 Amendment 2).
- **Reset left the keyword index and extracted text behind, and Remove folder
  left that folder's index.** Both now erase them; extracted text is never
  served after 90 days, and is trimmed to 20,000 entries whenever indexing is
  idle (RFC-059).
- **A released migration had been edited in place.** It is restored, the
  repair ships forward as migration 0007, and a CI gate now fails on any edit
  to a released migration (RFC-062).
- **"Add folder" could register the same folder twice** (Task 047).

Eleven RFCs are recorded as implemented in this release; see
[`rfcs/README.md`](rfcs/README.md).

### Added

- **RFC-058 implementation handoff: the reachability test grows to 9 of its
  8 rows, the benchmark measures model construction, and two new,
  previously-unknown defects surfaced along the way.** Rows 2 (deleted-file
  trust), 5 (paused-source, source-level half), 6 (PDF snippet), and 8
  (Japanese ranking) added to `wired_application_tests.rs`, each observed
  failing (2, 5, 6 wrapped in `#[should_panic]`, naming the RFC-060
  criterion that removes the wrapper; 8's fix already landed in Task 034,
  proven by mutation — the comparator flipped, the test went red naming the
  wrong order, restored). Row 7 (fusion-order determinism) is written but
  needs a real hybrid search with genuine RRF score ties to exercise, which
  needs a real embedding model neither CI nor this environment has —
  `#[ignore]`d with a manual-run recipe, the same pattern
  `measure_scan_and_index_blocking_time_with_a_real_model` already
  established, not executed as part of this task. Rows 3 and 4 (kind
  filter, folder scope) are not written at all: the search entry point has
  no parameter surface for either, and adding one is RFC-060 §7's own job,
  not an instrument change — reported per the handoff's stop condition
  rather than force-written.

  **Two defects found while building row 6's PDF fixture, neither fixed
  here.** `crates/pipeline/extract/src/pdf.rs`'s extraction loop calls
  `lopdf::Document::extract_text(&[*obj_id])` with each page's *object*
  ID; `extract_text` takes 1-based *page numbers*. For a page whose object
  ID doesn't equal its page number — true of essentially any real PDF,
  since fonts, the page tree, and content streams all consume object
  numbers too — extraction silently returns zero text for every page. The
  existing extractor-level test tolerated this already (its own comment:
  "may or may not extract text... depending on lopdf version"), which is
  why nothing caught it. Separately, `chunker.rs`'s whole-file "document"
  chunk hardcodes `location_quality: "exact"` regardless of the segments
  it spans, so Task 034's interim snippet guard (`location_quality !=
  "exact"` → no snippet) never applies to it — a real PDF's rank-1 result
  (the document chunk, RFC-060 §10) still returns raw `%PDF-1.5` / `1 0
  obj` syntax as its snippet today, not `None` as previously believed.

- **The benchmark measures the cost the shipped application actually pays
  per search (RFC-058 §7).** `crates/bench`'s search-timing loop used to
  build the embedding model once and reuse it across every measured
  search; `bootstrap::run_search_with` resolves and constructs the model
  **inside every search call**, with no caching across calls, so the
  harness was blind to the single largest cost in a real search — the
  reason keyword-only p99 has been green while real-model p99 fails by 4×
  since v0.20.0. `measure_search_timing` now reconstructs the model fresh
  for every sample (`model_construction_ms`, a new field alongside
  `keyword_ms`/`fusion_ms`/etc., zero in keyword-only mode where there is
  no model to construct) — the same shape production pays, not a shape a
  harness chose for convenience. Sample count raised from 9 queries × 3
  runs = 27 (already corrected in RFC-058 §7's own text: "the maximum
  observation," not a real p99) to 9 × 12 = 108, clearing the ≥ 100 floor.
  `latency_metrics(vec![])` no longer panics (`latencies_ms[0]` on an empty
  vec — the existing `.min(len.saturating_sub(1))` guard didn't save it);
  it returns an error, demonstrated by a test that panicked before the fix
  and passes after. Keyword-only mode's own numbers are unaffected
  (`bench_full_pipeline`'s existing assertions still pass unchanged) since
  there is no model to reconstruct in that mode.

- **Task 035 — RFC-037 wired: registered folders are now re-scanned, not
  indexed once and forgotten.** RFC-037's `SourceState`/`FileState`/
  `check_source_path` vocabulary existed, fully built, since it landed —
  nothing called it. This task wires it into the running application:
  orbok now enqueues a scan of every active source at startup (a file
  edited while orbok was closed is found on next launch), and a manual
  `Ctrl/Cmd+R` / `[Check again]`/`[Prepare again]` action lets the user
  refresh a source on demand (a file added while orbok is running is
  found without waiting for the next restart). A folder that's been
  renamed or unmounted is marked missing at startup — the RFC-037 §17.3
  copy, no deletion — rather than erroring or silently vanishing from the
  Sources list. Both entry points funnel through one function
  (`check_and_refresh_source`) and one job-queue enqueue, so RFC-057's
  resource policy (background-indexing pause, on-battery embedding
  deferral) governs a startup rescan exactly as it already governed a
  manual one — no second scheduling path. Proven end to end (RFC-058 §6):
  five new tests drive the real hosted scheduler through `orbok`'s own
  entry points against files on disk, not a directly-invoked worker.
  Two real defects surfaced and were fixed along the way, not just wired
  around: (1) a file's catalog row flipping to `missing` had no effect on
  whether its content still surfaced in search — the keyword and vector
  queries only ever gated on chunk status, never joined back to the
  owning file — now cascaded (`ChunkRepository::deactivate_for_missing_files`/
  `reactivate_last_stale_generation`), with a byte-identical-content
  recovery path that needs no re-extraction; (2) the scheduler's
  rehydration pass could silently and permanently lose a job that arrived
  `queued` at the same moment the in-memory queue hit capacity (the
  change-storm case a several-thousand-file folder produces) — it now
  marks that row `blocked`, exactly like a retry that finds no room,
  recovered by the loop that already existed for that case.
- **RFC-050 — Trusted atomic model delivery:** the default embedding model
  is now installed through a generation-based, crash-safe managed store:
  staged downloads are verified against a pinned trust manifest before
  atomic promotion, an in-flight install can be recovered or rolled back
  after an abrupt process exit at any durability boundary, and Windows gets
  its own durability protocol (verbatim-path handling, junction/reparse
  cases, atomic rename). The GUI wizard's model-download step now runs
  through this pipeline with an explicit consent/provenance presentation.
  See `rfcs/done/050-trusted-atomic-model-delivery.md` and
  `rfcs/appendices/APPENDIX-B-default-model-trust-root.md`.
- **RFC-049 — Portable runtime data isolation:** one immutable runtime
  context is now resolved before any catalog, cache, settings, model, or
  recovery operation, and every later operation in the process uses only
  that context. Standard and portable profiles cannot cross-contaminate:
  the storage boundary is type-enforced (`RuntimeContext`'s path accessors
  are private to the isolation boundary; sealed handles are the only way to
  reach a catalog, cache, or managed model store), and the two-way isolation
  matrix runs under an OS-level denial harness (`chmod 000` on Unix/macOS,
  an `icacls` deny ACE on Windows) that self-checks it is actually armed
  before relying on it. `--portable` combined with a non-empty
  `ORBOK_DATA_DIR` is now rejected outright instead of one silently winning.
  A missing `settings.json` is created with default values on first load at
  the active profile's resolved path in both modes. See
  `rfcs/done/049-portable-runtime-data-isolation.md`.
- **RFC-048 — embedding batch-shape instrumentation (Task 011):** answers
  "is the 10 files/s indexing throughput gate reachable by batching
  changes alone" with a measurement, not a guess. `EmbeddingModel` gains
  an additive `embed_batch_with_stats` method (default: delegates to
  `embed_batch`, reports no stats — every existing backend and call site
  is unaffected); `TractEmbeddingModel` reports real per-call batch size,
  padded sequence length, and real-vs-padded token-position counts as a
  byproduct of tokenization it already performs, costing nothing extra on
  the plain `embed_batch` path. `orbok-bench`'s `timing_ms` gains an
  `embedding_batches` block (distributions plus the derived
  padded-token-positions-per-doc and projected-throughput-without-padding-
  skew figures) alongside two new `BenchmarkResult` methods. Measured on
  the real model, 1000 documents: padding skew is now only ~4.9% of
  padded token-positions (0.9509 real/padded ratio) — most of the
  remaining indexing cost is genuinely real token-position volume, not
  waste. Answer: **no**, 10 files/s is not reachable by batching changes
  alone — projected throughput with padding skew fully eliminated is
  ~5.0 files/s, against 4.8 files/s measured, both well short of the
  target. See the review request for the full figures and the next
  candidate (chunk text-building currently embeds the full document text
  for every chunk, not just the parent, despite the code's own comment
  claiming otherwise — unconfirmed as the cause, and explicitly out of
  this task's scope to change).
- **RFC-056 Slice 1 — the indexing scheduler is now hosted in the
  application:** `scan_and_index_source` no longer runs `run_pending`
  synchronously — it scans, enqueues, and returns (measured: 37.8ms for
  400 files, against a 2s gate). A new `scheduler_host` module spawns
  RFC-036's `Scheduler` as a long-lived `iced::Subscription` (the same
  `tokio::spawn`-backed pattern already used for model download, adapted
  for a perpetual rather than one-shot task) that pulls jobs via
  `Scheduler::tick()` and executes them through the existing
  `ExtractionWorker`/`ChunkAndIndexWorker`, reporting progress through
  `Message::HealthUpdated`. Jobs enqueued directly by the scanner/workers
  (bypassing `Scheduler::enqueue`) are picked up by a new
  `Scheduler::load_persisted` rehydration path, run only when the
  in-memory queue empties (an unconditional per-iteration rehydration was
  tried first and is O(n²) over a job backlog — fine at 10 files, did not
  finish 300 within 90s; fixed before this landed). `GenerateEmbedding`
  jobs still terminate as `model_missing` (RFC-008 §15), exactly as
  `run_pending` already did — this slice hosts extract/chunk/keyword
  dispatch only; connecting `EmbeddingWorker` is RFC-056 Slice 2. Measured
  on this host: 300 files fully indexed via the background loop in
  ~1.1s. See the review request for the `Scheduler::fail` retry-vs-
  `model_missing` gap this surfaced (an RFC-036 amendment candidate, not
  fixed here) and the HANDOFF §3.2 catalog-contention findings.
- **RFC-056 — source scanning routed through the scheduler too (Review 162
  §2):** Slice 1's `scan_and_index_source` still called `Scanner::scan`
  inline, so its cost scaled with source size — a Windows CI run measured
  2.06s for 400 files against a 37.8ms Linux measurement for the same
  scan, which Slice 1 mistook for platform I/O variance and tolerated with
  a loosened test ceiling. It was not variance: discovery is RFC-036 §6.1's
  own first work category, with its own queue and priority
  (`JobKind::ScanSource`) that nothing produced before now.
  `scan_and_index_source` enqueues a `Scan` job and returns (measured:
  ~118µs for 400 files); `scheduler_host` dispatches it, running the same
  `Scanner::scan` that used to block the caller. The RFC-056 §9 acceptance
  test is restored to its literal "under 2 seconds" assertion.
- **RFC-056 Slice 2 — the scheduler now runs a real `EmbeddingWorker`
  (RFC-036 §20.1):** `GenerateEmbedding` jobs dispatch through
  `EmbeddingWorker`, resolved once at startup (RFC-050 lease held for the
  hosting loop's whole lifetime) instead of Slice 1's fixed `model_missing`
  bypass. This required closing the design gap RFC-036 §20.1 recorded
  first: `Scheduler::fail` had no concept of a terminal failure category —
  it retried `model_missing` uselessly and never wrote `error_category` on
  a permanent failure, only `set_status(Failed)`. `fail` now takes an
  `error_message` and matches `error_kind` against RFC-008 §15's terminal
  set (`model_missing`, `model_invalid`, `backend_unavailable`,
  `input_too_long`, `canceled`); every other category (`out_of_memory`,
  `inference_error`, `write_error`, and non-embedding `worker_error`)
  retries up to the existing attempt limit, then fails through
  `IndexJobRepository::fail_with_category` rather than a bare status flip.
  `OrbokError` gains an `Embedding` variant carrying the RFC-008 §15
  category directly; `EmbeddingWorker::run`/`run_with_stats` categorize
  `embed_batch` failures as `inference_error` and persist failures as
  `write_error`. Writing the coverage Review 165 §5 set as the bar for this
  slice (a test that makes a worker genuinely fail, not just the
  pre-dispatch `model_missing` short-circuit) surfaced a second,
  independent bug: `Scheduler::enqueue` generated its own catalog-row id
  and discarded it, leaving the persisted job under a different id than the
  in-memory one it queued — every later `complete`/`fail` call on a job
  enqueued this way would have silently matched zero catalog rows.
  `IndexJobRepository::enqueue_with_priority` now takes the caller's id
  instead of generating one. RFC-036 §17.1's retry-limit test section had
  no test that ever called `Scheduler::fail`; three now exercise its
  retry/terminal split directly. RFC-056 §9's second criterion
  (`embeddings` non-zero **and equal to the chunk count**) is now asserted
  as an equality, not merely non-zero. HANDOFF §3.2's concurrent-search
  question — carried unanswered through Slice 1 (too fast to create
  contention) and this slice's first cut (a test double left `None`) —
  is finally measured against a deliberately slow embedding double
  (~144ms/document, Task 011 Phase 2's real-model figure): 300 files with
  concurrent search sampling every 10ms averaged **~48ms** per search
  (max ~56ms), against Slice 1's no-embedding baseline of ~270µs.
  Reported, not fixed — HANDOFF §3.2 treats a measurable regression as a
  finding, and a second catalog connection under WAL is a design
  conversation, not a Slice 2 change. See the review request for the full
  test list.
- **RFC-056 Slice 3 — settings, pause, cancel, and RFC-036 §20.2 closed:**
  `background_indexing = false` now pauses the scheduler before any job
  dispatches (`Scheduler::pause`, called once at startup — a standing
  preference honored the same way `EmbeddingWorker` resolution already is,
  not the interactive per-session Pause/Resume control RFC-036 §12.1/§14.3
  describe, which is Slice 4's UI half). Turning it back on now actually
  resumes work a prior session paused (Review 174 §3, required): the first
  cut only wired `pause`, leaving `background_indexing` one-way — setting
  it back to `true` and restarting did nothing, since `Scheduler::resume`
  had zero callers anywhere and, once wired, its own early-return guard
  (`resource_mode == Paused`) never held on the fresh `Scheduler` a real
  restart always constructs, silently stranding every previously-paused
  row. `resume` no longer gates its catalog fix-up on that in-memory flag.
  `pause_on_battery` is documented
  but left unwired: RFC-036 §13.2 explicitly allows P0 to skip
  battery/thermal detection, and no battery-state signal source exists
  anywhere in this codebase to read from — wiring it would mean choosing
  and integrating a cross-platform battery API, a new capability decision,
  not hosting plumbing. Removing a source now cancels its queued work
  cleanly: `bootstrap::remove_source` already cascade-deletes `index_jobs`
  rows via the FK on `sources`, but the hosting loop had no way to notice
  a job it already popped had gone stale mid-flight; a new dispatch-time
  freshness check (`job_is_still_queued`) skips any popped job whose
  catalog row is no longer `queued` before running it. RFC-036 §20.2's
  backpressure drop is fixed: `Scheduler::fail`'s retry branch now records
  `JobStatus::Blocked` (a status that existed in the schema but was never
  written) instead of falsely `Queued` when the in-memory push is skipped
  for lack of room, and `scheduler_host::rehydrate` re-discovers `blocked`
  rows separately from `queued` ones — a job dropped under backpressure is
  recovered once room exists, rather than durably lost. HANDOFF §3.2's
  carried "settle what the 48ms actually is" experiment is answered:
  sampling the same search again after indexing finishes (full catalog, no
  concurrent writes) measured **~52ms average**, at or above the
  during-indexing figure — the cost is catalog size, not concurrent-write
  contention.
- **RFC-056 Slice 4 — the UI half, RFC-036 §14 conformance:** background
  indexing progress is now surfaced with the RFC's literal copy, sourced
  entirely from the `Message::HealthUpdated` events the host already
  emits (no new plumbing). The Indexing view's status line reads
  `Preparing "X" for search` while queued work exists — the folder named
  only when it is the sole source, since `SourceCard`'s per-source counts
  are never updated after creation and cannot honestly identify which of
  several sources is still preparing — and `N files ready. You can search
  now.` once queued work reaches zero. The Search view gained a reminder,
  shown only while something is queued (uncluttered once complete, the
  same precedent `result_trust_badge`'s RFC-038 §6.1 doc comment already
  set): `Some files are still being prepared. Results will improve as
  preparation finishes.` This replaces `SearchPreparingFolder`/
  `SearchPartialReadiness`, two RFC-041 `MessageKey`s that had sat unused
  since introduction with literal, non-interpolating `{folder}`/`{ready}`
  placeholder text baked into the string — a real defect, not dead code
  worth merely leaving alone, closed by real interpolating functions
  (`preparing_folder_for_search`, `files_ready_for_search`) on the
  `model_exact_size` pattern instead. `Message::ScanCompleted` is removed:
  it was handled identically to `Message::HealthUpdated` at every call
  site, and its own payload was stale-at-zero by construction (the health
  snapshot at scan-enqueue time, not completion) — both call sites now
  send `HealthUpdated` directly.
- **RFC-057 Slice 1 — live user-activity signalling for the scheduler:**
  RFC-036 §13's resource-awareness policy was fully implemented and
  completely unreachable — `notify_user_active`/`notify_user_idle` had
  zero production callers, so `queue.rs:222`'s existing "yield embedding
  to active search" skip had never fired, and a user typing a query
  competed with embedding at ~144ms/document the whole time. A new
  channel drains into `scheduler_host`'s loop each iteration, carrying
  `ResourceObservation`s (`UserActive` is the only variant so far) rather
  than `ResourceMode` directly — producers report what they saw, the loop
  decides what it means. `Message::QueryChanged`/`Message::SubmitSearch`
  are the first producer (RFC-036 §13.1); continuous activity keeps the
  scheduler `UserActive`, and 2 seconds without a further signal restores
  `Normal`. The channel's receiver reaches the spawned task through a new
  `SchedulerSubscriptionData` (`Subscription::run_with` requires a plain
  `fn(&D) -> S`, which cannot capture a `Receiver` directly — `D`'s `Hash`
  considers only `portable`, so the dedup identity `main.rs` already
  relied on is unchanged). Verified against the actual scheduling
  consequence, not the mode field: a live signal measurably prevents an
  embedding job from dispatching, and idle lets it resume — both
  confirmed by reverting `queue.rs:222`'s skip and watching the test fail.
  `notify_user_active`'s existing `Paused` guard (nothing may silently
  resume a scheduler `background_indexing = false` paused) is proven in
  isolation with a job already sitting in the in-memory queue at the
  `Scheduler` level. The first end-to-end test covering the same
  interaction (work enqueued at startup, before the pause) could not
  isolate the guard the same way: nothing ever reaches the in-memory queue
  before a startup `pause()`, so that test would pass even with the guard
  removed for an unrelated reason (`rehydrate` never discovering `paused`
  rows either). Review 177 §3 (required) found the fix is a different
  scenario, not a different assertion: enqueuing work *after* the pause
  has already settled writes fresh `queued` rows `pause()` never touched,
  so a broken guard has something real for `rehydrate` to find and
  dispatch — confirmed by reverting the guard and watching this new test
  fail (`left: 3, right: 0`, three files indexed while the user had
  indexing turned off) before restoring it. All three tests are kept: the
  original guards the startup-pause path as a general regression check,
  the `Scheduler`-level test isolates the guard type-theoretically, and
  the new one covers the scenario a real user actually reaches — turn
  indexing off, keep using the app, add a folder. Search latency during
  background indexing is unchanged
  (~48.9ms avg during / ~52.2ms after, matching Slice 2 of RFC-056's
  48.0/51.4ms baseline within noise). Battery/thermal detection
  (RFC-036 §13.2) is RFC-057 Slice 2, not this one.
- **RFC-057 Slice 2 — battery-aware `LowImpact` policy, derived (not
  mutated) resource mode, and live detection:** RFC-057 §2.1 originally
  claimed RFC-036 §13's policy was fully implemented and only lacked
  signal sources — true of `UserActive`, false of `LowImpact`, which was a
  bare enum variant with no setter, no consumer, and no test anywhere in
  the tree. Amendment 1 (Review 177 §4) corrected this and rewrote the
  slice around it. `LowImpact` now has a policy: `queue.rs:222` skips the
  embedding queue under `LowImpact` exactly as it already does under
  `UserActive` — not a concurrency reduction (`SchedulerLimits::default()`
  is already `1` everywhere), but per RFC-048's measurement embedding is
  ~99.9% of indexing cost, so skipping it alone *is* RFC-036 §13.2's
  "reduce background work": extract, chunk and keyword keep running, so
  files stay keyword-searchable while only vectors wait. With a second
  source, the Slice 1 shape of "each source mutates the mode" loses state
  — a battery-set `LowImpact` silently overwritten by the next
  `UserActive` signal, then never restored when activity stops, because
  `notify_user_idle` returned unconditionally to `Normal`. `Scheduler`
  gained `apply_resource_observation(user_active, on_battery)`, which
  derives the whole mode fresh from held state every call rather than
  mutating it per source (`UserActive` wins the tie when both hold, since
  today they impose the identical restriction); `scheduler_host`'s loop
  now holds `on_battery` alongside `last_user_activity` and calls it once
  per iteration instead of calling `notify_user_active`/`notify_user_idle`
  directly. Those two methods keep their original guard behaviour and stay
  covered by their own tests — a real regression check for the single-source
  shape, distinct from the new derivation. Verified against the exact
  interleaving that motivated the change, both at the `Scheduler` level and
  through the real application path: on battery → user types → user stops
  → still on battery, asserted on whether embedding actually dispatches,
  not the mode field — a per-source-mutation design passes until the last
  step and fails there. Battery detection lives behind an injection seam
  (`BatterySource` trait, the same shape RFC-049's `RuntimePathProbe`/
  `AllowRuntimePathProbe` already establish in this codebase): a poller
  sends an `OnBattery` observation only when the detected state changes,
  tested with a scripted source covering both transitions, silence when
  nothing changes, and graceful `None` handling with no real battery
  required. Production detection is `starship-battery` 0.11.1 (ISC
  licence, actively maintained fork of the abandoned `battery` crate,
  checked 2026-08-13 against the lockfile — see review request for full
  maintenance/platform/licence record); it covers Linux/macOS/Windows,
  matching this workspace's three-leg CI matrix. `pause_on_battery` is
  renamed to `pause_embedding_on_battery` (RFC-057 §4.4: the old name
  promised more than it delivered even once wired — reading it, "pauses
  indexing on battery," when only embedding ever would), with
  `#[serde(alias = "pause_on_battery")]` so an existing profile's
  `settings.json` keeps honoring its saved preference with no migration
  step; tested against a literal legacy JSON file on disk, not a
  constructed struct, so the test exercises the file format an old orbok
  version actually wrote, not merely serde's understanding of its own
  alias attribute. The setting gates the *effect*, not the detector: a
  disabled setting still lets the poller run and `on_battery` track
  reality, but `scheduler_host`'s loop folds it to `false` before deriving
  the mode, proven by a dedicated test sending `OnBattery(true)` with the
  setting off and confirming embedding still completes. Search latency
  during background indexing is unchanged (48.12ms avg during / 51.20ms
  after, matching every prior measurement in this programme within noise).
  Thermal detection and low-battery-as-a-distinct-state remain out of
  scope (RFC-057 §4.3b, §5); real battery detection could not be verified
  on real hardware in this environment — the development machine has no
  system battery, only a peripheral (mouse) battery reported by `upower`
  (`power supply: no`) — so RFC-057 §7's manual-verification criterion is
  left unticked rather than inferred, and is called out explicitly in the
  review request.
- **Task 020 — the scheduler's event buffer no longer grows without
  bound:** `Scheduler::drain_events()` had zero production callers since
  RFC-056 Slice 1 first ran the scheduler in a long-lived task —
  `SchedulerEvent`s accumulated in `self.events` for the process's entire
  lifetime, measured at ~4 events/job (1,000 jobs → 4,000 events), so a
  large source grows the buffer without bound and nothing ever shrinks it
  (found by Review 179 §4 while reviewing RFC-057 Slice 2, not caused by
  it). The obvious-looking fix — forward events to the UI so they have a
  consumer — would have replaced a memory problem with a responsiveness
  one (~80,000 `Message`s into iced's update loop on a 5,000-file source)
  and was rejected: RFC-036 §14's UI needs are already served entirely
  from the catalog (`Message::HealthUpdated`/`IndexHealth`,
  `index_jobs.last_error_kind`), not the event stream. `scheduler_host`'s
  loop now drains and discards once per iteration instead, bounding the
  buffer to at most one iteration's worth. Verified against the retained
  count, not merely that a drain call exists: driving 40 files (several
  hundred events' worth if never drained) through the real host loop
  peaks at 3 retained events; removing the drain call reproduces the
  defect directly (peak 323) before restoring it. Search latency is
  unchanged (48.02ms avg during indexing / 51.03ms after, matching every
  prior measurement in this programme).
- **Task 021 — the macOS scanner-test flake now diagnoses itself:**
  `tests::scanner::new_files_discovered_and_jobs_queued` failed on the
  macOS CI leg twice in one session, on two unrelated commits, and
  cleared on rerun both times, with the failing assertion's own log
  unrecoverable afterward — GitHub serves the current attempt's log for a
  superseded job id. **Not a fix** — the cause is unknown and the
  evidence for it is gone, and closing this task means the next
  occurrence can identify its own cause, not that the flake is explained
  or gone. The test's six assertions now share one diagnostic snapshot
  captured once after the scan: the full `ScanSummary`; a recursive
  listing of the temp root with each entry's type, size and mtime; the
  `files` row the scan actually wrote per entry — `canonical_path`
  (alongside the path the test computed via `fs::canonicalize`, to catch
  a macOS `$TMPDIR`/`/private/var/folders` mismatch), `file_status`, and
  whether `content_hash` is present; and the `index_jobs` rows for the
  source (job type, status). The first cut (Review 181) covered only two
  of the six assertions — size/mtime and the `files`/`index_jobs` columns
  were added as a required item once the reviewer worked through which
  assertion each snapshot field actually explained and found four with no
  coverage at all. Verified by forcing failures locally, across both
  passes — an unexpected extra file, a `get_by_path` lookup miss, and a
  job-count mismatch — confirming each failure message carries the full
  snapshot including the newly added fields, then reverting every time.

- **RFC-055 — Settings path resolution fails closed instead of silently
  substituting:** `app-json-settings` moves `2.0.3 → 2.6.0`, with a manifest
  comment recording why the floor is pinned rather than left at a bare
  `"2"` (a routine `cargo update` had already once adopted a fallback
  behavior no one reviewed). `settings::standard_settings_file()` now uses
  `ConfigManager::for_app("orbok")`, an explicit, fixed application
  identity, in place of `ConfigManager::new()`'s two silent fallbacks: a
  relative-path substitution when the platform configuration directory
  cannot be resolved, and the shared literal `"app"` when the executable's
  own name cannot be determined — the latter meant two differently-named,
  unrelated executables that both hit it could silently read and overwrite
  each other's settings. Standard mode without an `ORBOK_DATA_DIR`
  override now reports a startup error naming both remedies (`--portable`,
  `ORBOK_DATA_DIR`) when the platform configuration directory cannot be
  resolved, instead of substituting a path no one asked for; portable mode
  and standard mode with an override never needed that directory and are
  unaffected. **Cost:** a user who renamed the `orbok` executable
  previously got a settings directory derived from the new binary name
  under `new()`; under the fixed `"orbok"` identity the directory is
  always `<config>/orbok/` regardless of executable name, so a
  renamed-executable user's settings now resolve to the same location an
  unrenamed installation would use, not the location their renamed binary
  previously read. This is an accepted cost, not a migration — no
  unrenamed user's settings location changes on any platform. See
  `rfcs/done/055-settings-path-fail-closed.md`.
- **RFC-055 follow-up (Task 008) — the checked filename setter:**
  `app-json-settings` moves `2.6.0 → 2.7.0`; `standard_settings_file()` now
  uses the validated `try_with_filename` setter (from 2.7.0, rejecting
  Windows reserved device names) rather than the unvalidated `with_filename`
  the implementation had shipped with, closing a gap between RFC-055 §3.2's
  migration reference and the code that three implementation reviews had
  not caught. No behavior change for orbok's fixed `"settings.json"`
  literal. See `rfcs/done/055-settings-path-fail-closed.md` §12.
- **RFC-055 follow-up (Task 019) — ask for the settings directory
  directly:** `settings::standard_settings_file()` is now
  `standard_settings_dir()`, returning `ConfigManager::folder_path()`
  directly instead of `try_with_filename("settings.json")?.path()`. The
  sole production caller (`bootstrap::resolve_runtime_context`) always
  discarded the filename with `.parent()` immediately — `RuntimeContext`
  re-derives the settings file path itself. Built the file-then-`.parent()`
  version originally on an incorrect belief, reported to and corrected by
  the `app-json-settings` maintainers, that `folder_path()` would require
  keeping the `ConfigManager` alive past the call, which RFC-049 forbids;
  it does not, since `.to_path_buf()` copies out within the same
  expression. Not a regression on Task 008's checked-filename fix:
  `try_with_filename` is no longer called at all, which is stronger than
  passing a checked filename. No behavior change — same resolved path,
  fewer steps to get there. See
  `rfcs/done/055-settings-path-fail-closed.md` §13.
- **RFC-054 — `ORBOK_DATA_DIR` now relocates the whole profile, settings
  included:** previously the override moved the catalog, cache, and model
  directories but left the settings file at the platform config directory
  — a half-relocated profile, and on macOS specifically a directory split
  that the platform itself does not make (`dirs`' `data_local_dir()` and
  `config_dir()` resolve to the same path there). A Standard-mode override
  now relocates settings alongside the rest of the profile, matching
  Portable mode's existing behavior. Default placement (no override set)
  is unchanged on every platform. See
  `rfcs/accepted/054-runtime-data-override-profile-scope.md` and the
  amendment note in `rfcs/done/049-portable-runtime-data-isolation.md` §10.
- **RFC-051 — Reproducible reviewed-source packaging:** the release source
  archive is now built from `git archive` over the release commit's tracked
  file set, filtered through one shared, machine-readable path policy, in
  place of a `tar --exclude=...` walk of the working directory. `Cargo.lock`
  is now included (previously forbidden). Packaging fails closed on dirty
  tracked content; untracked/ignored files are structurally absent rather
  than exclusion-listed. Archive metadata (path order, uid/gid,
  owner/group, mode, mtime, gzip name/timestamp) is normalized so two clean
  builds of the same commit on the same toolchain are byte-identical, with
  the actual `tar`/`gzip` versions used recorded in release evidence. CI now
  runs a verifier that independently re-derives the expected file set from
  `git ls-tree` plus the shared policy — never from the producer's own
  output — and performs exact set/multiplicity equality, replacing an
  earlier CI step that grep-checked the archive it had itself just
  produced. See `rfcs/done/051-reproducible-reviewed-source-packaging.md`.
- **RFC-053 — rusqlite line reversed, MSRV measured instead of declared:**
  `rusqlite` moves `0.40 → 0.39` (`libsqlite3-sys` `0.38.x → 0.37.0`),
  superseding DEC-006/RFC-002 §16's earlier pin — 0.40's `libsqlite3-sys`
  carried an undeclared Rust 1.95 floor (a `cfg_select!` in its build
  script) that no manifest inspection could surface. Workspace
  `rust-version` moves `1.85 → 1.91`, the actual floor demonstrated by
  building at each candidate toolchain rather than assumed from declared
  dependency versions; the floor turned out to be gated by
  `tract-core`/`app-json-settings`, not rusqlite. `localcache` moves to its
  current line, `0.20.0 → 0.21.1`; its 0.21.0 breaking changes
  (`LocalFileCacheError` becoming `#[non_exhaustive]`, JSON codec failures
  reclassified) don't reach orbok, since the sole call site maps every
  variant through a blanket `to_string()`. Bundled SQLite moves
  `3.53.2 → 3.51.3`; the one security-relevant fix in that range (a
  WAL-reset corruption bug) was already backported into 3.51.3 before
  3.53.0 shipped. See `rfcs/done/053-rusqlite-line-and-msrv-policy.md`.

- **Release archive naming drops the `v` prefix:** `scripts/package.sh` now
  produces `orbok-X.Y.Z.tar.gz` (was `orbok-vX.Y.Z.tar.gz`), matching the
  project's release tag convention (`0.24.0`, not `v0.24.0`), which the two
  had always disagreed with. Archives already published in `dist/` or
  attached to a release are not renamed (DEC-005: a shipped tarball is
  never remade) — both spellings coexist in history, and the old name is
  what was actually published for those releases.

### Changed

- **Task 044 (commit 2) — an audit ignore-list gate that fails when a
  waiver's reason stops being true.** `cargo audit --deny warnings` asks
  whether every advisory is fixed or waived, never whether every waiver
  still matches anything — which is how five expired waivers survived until
  a dependency's release note pointed at them.
  `scripts/check-audit-ignores.sh` re-audits `Cargo.lock` from an empty
  directory (cargo-audit 0.22.2's `--json` does not report ignored
  advisories, and `.cargo/audit.toml` is discovered only relative to the
  working directory, so no config is edited) and fails for any waiver not
  reported, quoting that waiver's own reason. It also fails if the CI audit
  step loses `--deny warnings` or `informational_warnings` is narrowed —
  an absent flag is a permissive default nobody sees. Self-tested
  (`check-audit-ignores.test.sh`): the real list passes; a made-up id, a
  real advisory for a crate not in the lockfile (RUSTSEC-2026-0206), a
  `ci.yml` without `--deny warnings`, and a narrowed
  `informational_warnings` each fail; a gutted gate turns the self-test
  red. Both run in the `security` job right after `audit dependencies`
  (gate 0.16 s, self-test 0.85 s locally).
- **Task 044 (commit 1) — snora 0.46.0 → 0.49.0, and five audit waivers
  whose reasons had expired.** Version-bump-only for snora: exactly the five
  snora crates move, zero files under `crates/` touched. snora's own
  `CHANGELOG.md` for 0.47.0 (`#![forbid(unsafe_code)]` in all five crates,
  advisory scanning adopted), 0.48.0 (readiness sweep; RFC-093 Q-1 rules that
  prefab notices carry no non-colour cue — recorded in
  `docs/src/maintainers/accessibility.md` §1.4.1) and 0.49.0 (their advisory
  gate's `unsound` blind spot) was read in full: nothing reaches orbok's code.
  Three one-command updates, each moving one package, retired waivers in
  `.cargo/audit.toml` that claimed no fix was possible: `wayland-scanner`
  0.31.10 → 0.31.11 (`quick-xml` 0.39.4 leaves the lockfile; RUSTSEC-2026-0194
  and 0195), `memmap2` 0.9.10 → 0.9.11 (0186), `anyhow` 1.0.102 → 1.0.104
  (0190). A fifth, RUSTSEC-2026-0206, waived `rustybuzz`, which is not in the
  lockfile at all. The list shrinks from ten ids to five, and
  `cargo audit --deny warnings` still exits 0. Measured, not assumed: packages
  676 → 675 (`quick-xml` 0.39.4 left, nothing arrived);
  `cargo tree --workspace --edges normal | wc -l` 1432 → 1432;
  `target/release/orbok` 29,859,120 → 29,854,640 bytes (−4,480).
  `gpu-allocator` and `wgpu-hal` still agree on `windows@0.58.0`.
- **Task 043 — snora 0.42.0 → 0.46.0, version-bump-only, no measured
  change.** Same shape as Tasks 022/023/029/030/037 — zero files under
  `crates/` touched (`git diff --stat -- crates/`: empty). The one
  breaking release in this hop, 0.45.0's removal of
  `snora_design::{Emphasis, Size}`, is the change orbok itself confirmed
  safe in a 2026-09-05 reply to snora's letter; re-checked at bump time,
  zero occurrences of either name anywhere in the tree. Read snora's own
  `CHANGELOG.md` for the full 0.43→0.46 range, not just their summary
  letter (the practice that found the `iced` `advanced`-feature removal
  in Task 037): nothing beyond what the letter already named reaches
  orbok. Checked arama's Windows lockfile-shrink finding specifically,
  since Task 037's bump crossed that exact trigger once already —
  `gpu-allocator` and `wgpu-hal` still agree on `windows@0.58.0` after
  this bump, package count unchanged at 676 (a separate, pre-existing
  `windows@0.62.2` via `mundy`→`iced_winit`, unrelated to the
  `gpu-allocator`/`wgpu-hal` pair, exists unchanged on both sides of the
  bump too). `cargo tree --workspace --edges normal | wc -l` and
  `target/release/orbok`'s size are both byte-for-byte identical before
  and after (1431 edges; 29,792,272 bytes) — measured, not assumed from
  the "no behaviour change" letter text.
- **Task 037 — snora 0.39.3 → 0.42.0, Phase 1 only, and a real ~1.4 MiB
  win:** version-bump-only, same shape as Tasks 022/023/029/030 — zero
  files under `crates/` touched, confirmed by `git diff --stat`, not
  assumed from a clean build alone. Checked snora's three releases in
  this hop against orbok's own code before scoping anything: the
  overlay pointer-events fix (0.41.0) and the toast contrast/appearance
  changes (0.42.0) don't reach orbok — zero `snora::toast`/dialog/modal/
  chip references anywhere in the workspace, confirmed by grep
  independently of the task's own assessment. The `iced` `canvas`/`svg`
  removal (0.42.0, F-26) is a real, measured win: `cargo tree
  --workspace --edges normal | wc -l` 1505 → 1431; `target/release/orbok`
  31,223,056 → 29,786,256 bytes (−1,436,800 bytes, −1.37 MiB). Different
  figures from snora's own ~1.83 MiB/43-package measurement on their
  release tag, as expected — different build config (`opt-level = "z"`,
  `lto`, `strip`) and a different starting dependency set — reported as
  measured here, not snora's number re-quoted. orbok already declares
  `iced = { features = ["tokio"] }` itself, so `tokio` never arrived
  transitively through snora and the build needed no feature changes;
  confirmed by the clean build, not merely inferred from it.
  **The real reason for this task:** snora withdrew its own "toast/notice
  tone is distinguishable by more than colour" claim in 0.41.1 (RFC-089)
  — `orbok`'s equivalent claim, in a `crates/ui/src/notice.rs` doc
  comment ("never relies on colour alone"), was never tested. Added
  `user_notice_text_never_relies_on_colour_alone`
  (`crates/ui/src/tests/notice.rs`), exhaustive over every `UserNotice`
  variant via a local macro generating both the variant list and a
  non-wildcard match from one token list (mirroring
  `crate::i18n::message_keys!`, without restructuring `notice.rs`
  itself) — a variant added to the enum without being added to the
  test's macro invocation fails to compile (E0004), confirmed by
  actually adding one and watching it fail before removing it again.
  Asserts, per variant, in both locales: `title`/`body` non-empty, and
  no two variants share the same `(title, body)` pair. Confirmed
  failing first: gave two variants the same title and body, watched the
  uniqueness assertion catch it, restored. `docs/src/maintainers/accessibility.md`
  §1.4.1 now records the notice case explicitly — what makes it Met
  (per-variant text, not tone), the test that proves it, and states the
  dependency direction plainly: this is the third snora accessibility
  claim orbok has had to absorb a withdrawal of (`text_muted` at 0.34.0,
  the dialog-boundary rationale at 0.39.0, now this), and adopting a
  snora widget whose tone is its only differentiator would change this
  answer. Noted, not fixed (out of this task's scope): three
  `UserNotice` variants (`DiagnosticsFileCreated`, `RecentSearchesCleared`,
  `RecentSearchFilterDropped`) map the same message key to both `title`
  and `body`, rendering the identical sentence twice — a UX redundancy,
  not a colour-alone violation, so it doesn't fail the new test, but
  worth a future look.
- **Task 022 — snora 0.25.1 → 0.30.0, Phase 1 of snora's upgrade plan
  only:** the version-bump hop of a four-phase migration; Phases 2–4
  (theme emission via `snora::design::theme()`, dialog card/modal dim,
  and chrome geometry — the last of which deliberately moves the sidebar
  item gap 16 → 12) are visual changes queued behind Owner Task 003 Part
  B's manual QA pass and were not touched. Additive per snora's own
  per-version guides ("no breaking changes to any public API") and
  0.30.0's README (157 public items at both 0.29.0 and 0.30.0, none
  removed or renamed) — confirmed against orbok's own code rather than
  taken on snora's word: zero `snora::Id` usage anywhere in this tree, so
  0.29.0's rendered-surface identifier rename (which only affects code
  asserting on identifier strings) is inert here for a different reason
  than snora's other consumers hit. `cargo update -p snora` moved exactly
  four crates (`snora`, `snora-core`, `snora-design`, `snora-widgets`)
  with 149 dependencies unchanged — no transitive churn. `cargo test -p
  orbok-ui --lib`: 96/96. **No visual check was performed**; Phase 1's own
  guarantee is that nothing should look different, and if it does, that's
  a snora bug per their upgrade plan §7, not an orbok regression to chase
  here. One documented gap: snora's handoff bundles are written from a
  0.25.2 baseline, and this workspace was on 0.25.1 — the 0.25.1 → 0.25.2
  hop appears in none of them. Not chased (a patch release, almost
  certainly irrelevant), but not claimed as verified either.
- **Task 023 — snora 0.30.0 → 0.33.0, Phase 1 only, again:** the same
  version-bump-only scope as Task 022; Phases 2–4 stay queued behind
  Owner Task 003 Part B. Unlike Task 022, a package was genuinely added —
  `cargo update -p snora` moved five packages (`snora`, `snora-core`,
  `snora-design`, `snora-widgets` 0.30.0 → 0.33.0, plus `snora-style`
  0.33.0 newly added, the crate 0.32.0 moved the style bridge into) with
  150 dependencies otherwise unchanged. 0.33.0 removes
  `snora_widgets::design::{style, theme}` outright rather than
  deprecating them (`#[deprecated]` on a `pub use` emits no warning in
  Rust) — orbok never imported those paths directly: zero occurrences of
  `snora_widgets::`/`snora_design::`/`snora_core::` anywhere in this
  tree, confirmed by grep before touching the manifest, not assumed from
  the removal notice. Every call site goes through the `snora::design::*`
  facade, which points at the new `snora-style` crate transparently.
  `cargo test -p orbok-ui --lib`: 96/96; no UI call site needed touching.
  **No visual check was performed**, same as Task 022. Two things noted
  for whoever picks up the later phases, not acted on here:
  `snora::responsive_render` renders through the engine path
  unconditionally and would silently drop the styled dialog card and
  token-derived modal dim for a `design`-path application like orbok —
  `snora::design::responsive_render` is the correct function if this is
  ever wanted; and Phase 4's chrome geometry reads `tokens.spacing`
  directly with no `tokens.density` branch, so a tighter `Spacing` in a
  supplied `Tokens` would flow straight through if the chrome ever reads
  too loose. The 0.25.1 → 0.25.2 gap Task 022 left open is now closed:
  a single commit correcting an example's version string, nothing else.
- **Task 028 — line-height for wrapping prose (RFC-032, snora's
  `Typography` scale).** orbok used five of snora's six text roles for
  *size* but never read `TextRole.line_height` — `grep -rn 'line_height'
  crates/` returned nothing before this task. Scope is deliberately
  narrow: only `body` (1.4×, snora's default) and `body_small` (1.35×)
  get new `theme::body_lh`/`theme::meta_lh` helpers, since every other
  role is either identical to iced's own `Relative(1.3)` default
  (`title`) or *tighter* (`heading`, `label`, `display`) — adopting the
  full scale "for consistency" would have made those tighter, the
  opposite of the request. And only sites where the text can actually
  wrap to a second line: a per-site judgement across the 125
  `body`/`body_small` call sites (scaled and unscaled) in `views.rs`,
  `views/wizard.rs`, and `components.rs`, not a mechanical sweep — 28
  sites (descriptions, hint and privacy-note text, confirm-dialog
  bodies, error explanations, a result card's title and excerpt
  snippet, free-form user-typed text echoed back in search
  history/queries, and the Indexing view's status line, which embeds an
  unbounded user-supplied folder name on one of its three branches —
  Review 189 §2's correction, the same reasoning already applied to the
  search-history/query sites) gained line-height; the remaining 97
  (status lines, button/toggle/chip captions, data rows, paths, and
  short single-value fields) did not, since looser spacing on text that
  never wraps only adds unused vertical space. `body_lh`/
  `meta_lh` read `Tokens.typography.body{,_small}.line_height` live —
  never a hardcoded 1.4/1.35 — confirmed by a test that mutates a
  `Tokens` copy and asserts the helpers follow it, not a preset default;
  reverting to a hardcoded constant was confirmed to fail that test,
  then restored. No `TextScale` interaction needed:
  `LineHeight::Relative` is a multiplier of the (already-scaled) font
  size. **Visual change with no automated visual verification** —
  `iced_test::Simulator` finds text, it does not measure line boxes —
  same disclosure Tasks 022/023 gave their unchecked snora bumps; spot-
  checked live instead by narrowing the running window to force actual
  wrapping (600px) and confirming comfortable, non-colliding spacing
  across Settings, Sources, and the wizard's Setup page, at both default
  and full width. `cargo update -p snora --dry-run` shows 0.33.0 → 0.33.1
  available (documentation-only per its release notes); not applied, per
  scope — reported here as instructed, not acted on.
- **Task 029 — snora 0.33.0 → 0.37.1, Phase 1, and this one is not
  invisible:** the same version-bump-only scope as Tasks 022/023;
  Phases 2–4 stay queued behind Owner Task 003 Part B. `cargo update -p
  snora` moved exactly five packages (`snora`, `snora-core`,
  `snora-design`, `snora-style`, `snora-widgets`) 0.33.0 → 0.37.1 — no
  package added or removed this time, 151 dependencies otherwise
  unchanged. `cargo build -p orbok-ui -p orbok` clean, no call site
  touched (matching snora's no-broken-API claim for both releases);
  `cargo test -p orbok-ui --lib`: 115/115. **Unlike Tasks 022/023, this
  one has a real visual change**: 0.34.0 repaired snora's `border` role
  (previously under WCAG 1.4.11's 3:1 threshold — 1.28:1 light, 1.19:1
  dark, by snora's own prior figures), and orbok renders it through
  `card::surface`/`card::selected`. **Borders will be visibly more
  present in the `light` and `dark` presets.** Independently
  re-measured (not taken from the task's own table) via
  `snora::design::contrast::contrast_ratio` against all three surfaces
  (`surface`, `surface_raised`, `background`) across all four presets —
  worst case per preset: light 3.12, dark 3.17, high-contrast light
  21.00, high-contrast dark 19.80 — all four clear 3:1; high-contrast
  presets unchanged. One-way repair, not ours to decline or investigate
  as a regression. orbok's own `contrast_usage_guard_all_presets` gate
  is correctly unaffected: `RENDERED_PAIRS` has never audited
  `palette.border`, since orbok's cards are fill-defined
  (`card::surface`), making the border supplementary decoration rather
  than the sole boundary signal WCAG 1.4.11 would require a pair for —
  confirmed still passing before and after. Worth recording for later:
  with 0.37.1's repaired values, a border pair *would* now pass on all
  four presets if `snora::design::render`'s border-defined dialog card
  (Phase 3) is ever adopted, which would make the border load-bearing.
  Out of scope, all verified rather than assumed: `snora::design::widget::chip`
  (RFC-061's dismiss-target resize) is never imported (orbok's chips are
  plain buttons whose label contains "✕"); `DIM_ALPHA` (RFC-063) is
  never referenced (orbok replaces the page for confirmations rather
  than overlaying a dim); `snora_core::focus`/zone navigation (0.35.0) is
  a genuine feature-adoption question for RFC-034 §2.1.1's unreachable
  sidebar, not a version-bump concern — left as a separate task, F6 not
  wired here. **No visual check was performed** beyond the independent
  contrast re-measurement above — the actual rendered appearance change
  (borders more present in light/dark) joins Owner Task 003 Part B's
  manual QA queue, same disclosure discipline as Tasks 022/023's
  unchecked bumps.
- **Task 030 — snora 0.37.1 → 0.39.3, Phase 1, and this one genuinely is
  invisible.** Same version-bump-only scope as Tasks 022/023/029.
  `cargo update -p snora` moved the same five packages as Task 029
  (`snora`, `snora-core`, `snora-design`, `snora-style`, `snora-widgets`)
  0.37.1 → **0.39.3**, not 0.39.1 as the task's own reproduction table
  expected — two newer patches (0.39.2, 0.39.3) had shipped upstream in
  the interim. Checked before proceeding, not assumed safe: both are
  confirmed test-only/documentation-only against the live upstream
  CHANGELOG (`gh api repos/nabbisen/snora/contents/CHANGELOG.md`, since
  patches aren't in the docs bundle Task 030 was written against) — each
  states outright that shipped code is byte-identical across the release
  ("git diff on shipped code across this release is empty"). `cargo
  build -p orbok-ui -p orbok`: clean, no call site touched. `cargo test
  -p orbok-ui --lib`: 115/115. Border contrast re-measured against all
  three surfaces across all four presets: identical to 0.37.1 and to
  0.39.1 in all twelve figures (light 3.12/3.38/3.38, dark 3.50/3.17/3.81,
  both high-contrast presets 21.00/21.00 ǀ 21.00/19.80) — genuinely no
  visual change this time, unlike Task 029. Took the optional follow-on
  (§4): `theme::body_lh`/`meta_lh` (Task 028) now delegate to snora's own
  `body_line_height`/`body_small_line_height` (RFC-068, available as of
  this bump) instead of reading `t.typography.{body,body_small}.line_height`
  and constructing `LineHeight::Relative` by hand — same module/shape as
  every other helper in `theme.rs`, same values, one fewer place
  duplicating what snora now maintains. `line_height_helpers_track_tokens_not_constants`
  needed no edit to keep passing, confirming the delegation is behaviorally
  equivalent rather than merely similar. **Found and fixed along the way,
  unrelated to snora:** `cargo clippy --workspace` failed on a clean,
  unmodified `main` before this bump touched anything — Rust's `stable`
  toolchain (which CI also tracks via `dtolnay/rust-toolchain@stable`)
  had advanced to 1.98.0 and introduced a new lint,
  `chunks_exact_to_as_chunks`, that `crates/search/models/src/lib.rs`'s
  `blob_to_vec` violated. Confirmed live on `main`'s own most recent CI
  run before attributing it to this bump. Fixed with the lint's own
  suggested rewrite (`as_chunks::<4>()` in place of `chunks_exact(4)`),
  not a suppression — `as_chunks` stabilized in Rust 1.88.0
  (`#[stable(feature = "slice_as_chunks", since = "1.88.0")]`, checked
  against the installed `rust-src`), comfortably inside this workspace's
  own `rust-version = "1.91"` floor. Behaviorally identical (same chunks,
  same byte order); the existing `blob_to_vec`/`vec_to_blob` roundtrip
  test and the rest of `orbok-models`' 51 tests pass unchanged. Committed
  separately from the bump itself, since it has nothing to do with snora.
  Out of scope, per the task: zone navigation (§2.B of Review 191, still
  pending the owner's four-zone-vs-two-level-chrome decision) and
  `FocusTokens` adoption (Task 031, independent of this bump). No visual
  check was performed beyond the contrast re-measurement above, though
  this time there is nothing to check — no rendered output changed.

### Fixed

- **Task 050: the product had two names for one feature, and the copy gate
  had a hole the right shape for it.** The Japanese first-launch window said
  「セマンティック検索の設定」 two lines above a body saying 「意味による検索」;
  six Japanese strings used one name and four the other. Every sibling
  technical term — embedding, vector, index, chunk, query, engine, backend —
  was already forbidden in UI copy, but "semantic" and 「セマンティック」 were
  not, so nothing caught it. Both terms are now on the forbidden lists, with
  no exemption: the English badge reads "By meaning", the Japanese 「意味」
  (parallel to 「キーワード」), and the wizard's ready and setup strings and
  the keyword-only notice all say search by meaning in both locales. The
  Japanese keyword-only notice also said the feature 「は利用できません」 —
  cannot be used, which reads as broken — where the English says it is not
  set up yet; it now matches that sense and points at basic search in the
  same words the models view already uses. `BadgeFused` 「融合」, a catalog
  key with no badge variant and no renderer, is deleted.
- **Task 049: the first screen ran its paragraphs into spaced-out columns, and
  told a fresh install that its model folder had moved.** Four catalog strings
  (both locales' "set up search by meaning" and "model folder is no longer at
  its expected location" bodies) carried runs of thirteen and fourteen literal
  spaces mid-sentence -- a line-continuation backslash lost at some point
  before 0.24.0, which turned the source indentation into content and rendered
  each string as three separated columns. The wording is unchanged; only the
  spaces are gone, and an exhaustive catalog test now fails if any message in
  any locale regains a run of three spaces. On the setup page, the sentence
  "The model folder is no longer at its expected location" was rendered
  unconditionally, so a fresh install -- which never had a model folder -- was
  told one had gone missing. It now appears only beside the previous path it
  describes, and that page is titled "Model not found" only in that case,
  which puts the previously-unrendered `WizardTitleFileMissing` to use. A
  fresh install instead reads "Already have the model files? Point orbok at
  the folder that contains them." After validating a folder that lacks
  required files, the page now says exactly that, rather than claiming the
  folder moved.
- **RFC-062: an edited released migration repaired, catalogs from a newer build
  refused, and a gate against both** (`125ba7e`, `b85faa9`, `cd0d445`).
  `0001_baseline.sql` had been edited in place after release: 0.17.0 widened
  `index_jobs`'s status CHECK there with no migration, so a catalog created by
  0.16.0 or earlier rejected `status = 'paused'` and turning background
  indexing off silently paused nothing. `0001` is restored to its released
  text, and **migration 0007 rebuilds `index_jobs` with the full status CHECK.
  It runs once, when a 0.24.0 catalog is first opened by 0.25.0**; on a
  catalog that already had the wide CHECK it changes no behaviour. A catalog
  whose recorded schema version is newer than the build opening it is now
  refused on open with `SchemaVersionUnsupported`, naming both versions, in
  the GUI and in `--check`. `scripts/check-migration-integrity.sh` fails CI
  when a migration file present at the last release tag has changed, unless
  it is named in a shrink-only allowlist (today `0003_scheduler.sql`,
  comment-only, and `0001_baseline.sql`, whose restored text differs from
  0.24.0 until 0.25.0 is tagged). Both shrink-only allowlist gates — this one
  and the RFC lifecycle gate's — now compare a commit against its parent;
  before, CI compared a commit with itself and never caught a pushed
  allowlist growth.
- **RFC-061: one catalog for the process, failures that show, and a window
  that no longer freezes** (`d1d5310`, `bb423aa`, `894e990`, `4fd24a1`).
  - *One catalog handle.* The update loop opened a new catalog connection at
    14 message sites, 13 of which silently ignored a failed open, and each
    re-ran the migration probe. It now opens once, before the event loop,
    and shares it. `busy_timeout` is set to 5 s explicitly (rusqlite already
    defaulted to 5 s; it is now this project's own setting).
  - *Errors returned, not swallowed.* The five bootstrap modules return
    `OrbokResult` instead of boxed errors.
  - *Failures show.* Scheduler catalog writes that fail are logged, and a
    failed job-completion write no longer drops the job — the work used to be
    redone instead of the write retried. A failed settings write, Reset,
    Remove folder, storage handle, or background preparation start now shows
    a notice (five new notices) instead of nothing. Five `.expect` panics
    became error paths, and a panic hook logs any remaining panic with its
    location.
  - *One embedding model per process.* Search loaded the model from disk on
    every search; it is now resolved once at startup. Consolidating onto
    that path exposed the vector lookup-key bug described in the RFC-060
    Amendment 2 entry, under which search by meaning never returned a
    result.
  - *The window stays responsive.* The add-folder picker and the three
    search paths ran on the GUI thread; they now run as background tasks,
    and "Searching…" appears before the search runs, not after.
- **RFC-052: UI copy that bypassed the translation catalog now goes through
  it, and two gates keep it there** (`ee31b33`, `034dada`, `f544661`,
  `8585fc1`, `65c53cb`, `9c629be`, `fd4e039`, `0d2b1ad`, `c916f11`,
  `6d0eed6`, `f98b15c`). Search-result match badges were rendered as raw
  English enum names, and their colour was chosen by matching that English
  text; they are now carried as a typed value to render time, labelled from
  the catalog and toned by variant. The remaining hard-coded strings are
  catalogued in English and Japanese: "Searching…", the snippet-unavailable
  fallback, the Sources path placeholder and recursive-scan hint,
  "Indexing…", both native folder-dialog titles, and the diagnostics bundle
  preview's twelve labels. The add-folder dialog's title also read "Select
  folder to search", describing the other dialog; it now reads "Select a
  folder to add". Ten ad-hoc `"label: value"` concatenations share one
  formatter. `ALL_KEYS` is generated from the same list as `MessageKey`,
  after the hand-kept copy was found covering 257 of 273 keys. The i18n
  literal gate now discovers every tracked file under its designated
  directories, so a new unclassified file fails it by name, and the design
  token gate passes with zero findings.
- **Dependency advisories: one fixed, one accepted with a removal condition.**
  `event-listener` 5.4.1 → 5.4.2 for RUSTSEC-2026-0221 (`!Send` tags could
  cross a thread boundary; reached only transitively; `643ee61`).
  RUSTSEC-2026-0253 (`lru` 0.16.4, use-after-free in `LruCache::pop()`) is
  waived in `.cargo/audit.toml` (`1b8c503`): it reaches orbok through iced's
  glyph cache, which never calls `pop()` and uses a `Copy` key that cannot
  panic on drop, and it cannot be updated locally because the glyph-cache
  crate requires `lru` 0.16. The waiver is removed when iced ships a glyph
  cache on `lru` 0.18.2 or later.
- **"Don't follow symlinks" was not enforced when a path was reached through
  a symlinked parent folder** (`62c5bcb`), which is macOS's default for
  `/var`. A symlink inside an approved folder could then be followed despite
  the setting. Paths outside approved folders were always rejected; this was
  the user's preference, not the boundary.
- **The RFC lifecycle gate checked the wrong copy of files and missed links
  from outside `rfcs/`** (`d0e7d65`, `ccea784`). It read RFC status from the
  working tree instead of the commit being made, so a commit that moved an
  RFC to `done/` still marked Proposed passed locally; it now reads the
  index. It also checked links only within `rfcs/`, so a broken link into
  `rfcs/` from CHANGELOG, README or the docs shipped unnoticed; those are now
  checked too. Both changes are self-tested.
- **Task 047: "Add folder" could register the same folder twice.** The real
  defect: nothing refused a duplicate. `bootstrap::add_source` canonicalised
  the path and inserted, and `sources.canonical_path` has no unique
  constraint, so adding a folder already in the list — on any day, with one
  dialog — created a second source, scanned and indexed separately. Only the
  search-in-folder flow checked first (RFC-045 §19.3). `add_source` now looks
  the canonical path up (`SourceRepository::find_by_canonical_path`, one
  `SELECT`, also used by that flow instead of listing every source) and
  returns `AddSourceOutcome::AlreadyRegistered` without inserting, scanning
  or warning; the Sources view shows a new "Folder already added" notice.
  The smaller half: the add-folder dialog had no in-progress flag, so a
  double click opened two. `AppState::add_source_picker_in_progress` now
  blocks a second dialog and disables the button and the path field's
  submit while one is open. Both mutation-tested: without the lookup, adding
  the same folder again (also written with a trailing `/` and as `dir/.`)
  registered a second source; without setting the flag, the picker test
  failed. No migration: a unique index would fail to apply on a catalog this
  bug already duplicated. A path differing only in letter case cannot reach
  `add_source` today, because both entry points take their path from the OS
  folder dialog; a case-variant test becomes necessary only if an entry point
  that accepts a typed path is added (Review 220 §3).
- **Review 217 follow-ups: a missing snippet cap now fails in milliseconds,
  and no CI job can hold a runner for six hours.** Task 045's byte-count test
  read from `std::io::repeat`, so removing the 64 KiB cap made it *hang* —
  and with no `timeout-minutes` anywhere in `ci.yml`, GitHub's 360-minute
  default applied. The source is now a 1 MiB newline-free reader that errors
  past its end; with the cap removed the test fails in 0.00 s at
  `snippet.is_some()`, restored byte-identical. Every CI job now has a
  timeout of roughly three times its measured duration (two runs,
  2026-09-15): Fast 15 min (4 m 28 s), Release 45 min (15 m 40 s), Security
  15 min (5 m 02 s), MSRV 6 min (1 m 56 s), Cross-platform 80 min (slowest leg
  windows-latest, 26 m 40 s). Security was first set to 10 min from 3 m 13 s,
  a censored measurement: in both baseline runs `audit dependencies` failed on
  RUSTSEC-2026-0285 and the security unit tests (~1 m 47 s) were skipped.
  Re-based on 5 m 02 s from run 34904896911, where the job succeeded
  (Review 218 addendum 2). A timeout is sized only from a run in which that
  job succeeded. RFC-059 §2b and its closure record now state
  why a paused profile never trimming is safe: only Extract writes
  `ExtractSegments`, and nothing extracts while paused.
- **RFC-059 Slice 6: the extraction cache's 20,000-entry bound now runs, at
  scheduler idle.** The value was decided but, after the write-time cap broke
  indexing above it and "Clear extracted text" became an outright erase,
  nothing enforced it. The scheduler host's idle branch now trims
  `ExtractSegments` to the cap, least recently accessed first, once per
  transition to idle (`CleanupService::trim_extraction_cache_to`, public
  `localcache` API only). It runs only when nothing is pending anywhere —
  `Scheduler::is_idle()` and no `index_jobs` row queued, running, paused,
  blocked or waiting — because the loop's `tick() == None` alone also happens
  while paused or while embedding is deferred for user activity, when a trim
  could evict text a job still needs. Measured at 20,000 entries (release):
  `list_entries()` ~10 ms, a 1,000-entry trim ~29 ms. Both halves of criterion
  10 proven by mutation: removing the pending-job guard, or moving the trim
  ahead of it, let a paused job's entries be evicted; dropping the
  once-per-transition flag trimmed on every poll. Criterion 5 is re-evidenced
  to Amendment 2's wording (a seconds-old entry is not retrievable through
  `CacheService` after Clear extracted text, and no cleanup notice claims
  space freed, in either locale). RFC-059 moves to `done/` with a closure
  record naming criteria 1–10.
- **RUSTSEC-2026-0285: `rustls` 0.23.40 → 0.23.45** (`rustls-webpki` 0.103.13 →
  0.103.15), lockfile only. The advisory (TLS 1.3 handshake messages accepted
  across encryption-level boundaries) was published 2026-09-14 and turned the
  Security gate's `cargo audit --deny warnings` red on every push; the only
  path to `rustls` is `reqwest`, used for model downloads.
- **Task 046: a cross-process guard test used a fixed sleep as its
  synchronisation primitive.** `separate_process_installer_recovery_rollback_and_cleanup_share_one_guard`
  (`crates/pipeline/workers/src/model_lifecycle.rs`) had its installer child
  hold RFC-050's exclusive model-store guard for a fixed 250 ms, while the
  parent spawned three contender processes, slept 50 ms, and asserted all
  three were still blocked. That assertion is only true if three process
  spawns plus 50 ms fit inside 250 ms; on a loaded macOS runner they did not,
  the installer legitimately released, a contender legitimately finished, and
  the test reported "a lifecycle contender escaped the installer's exclusive
  guard" about an escape that never happened. It also could not tell that
  apart from a contender that simply crashed at startup — `try_wait()`
  returning `Some` means *exited*, not *bypassed the guard*.

  Two commits, in order. The first changed no timing: contenders spawn with
  piped output, and the early-finish branch now records the role, elapsed
  time since the installer was ready, whether the installer is still running,
  and the contender's exit status and output before panicking. (30 runs under
  32× `yes` CPU load could not provoke the failure locally, so there is no
  captured field instance yet; the capture stays for the next one.) The
  second replaced the sleep with a barrier: the installer now holds the guard
  until the parent writes a release file, which the parent does only after
  observing all three contenders still running at two samples 50 ms apart.
  No duration is load-bearing except a 5 s ceiling that fails loudly.

  Both directions proven by mutation. Restoring a 1 ms installer sleep in
  place of the barrier failed 5/5 runs, every time with the same capture —
  installer *not* running, contender exited 0: the ordering race, made
  certain. Making the `cleanup` contender skip its guarded work failed 3/3
  runs naming `cleanup`, with the installer *still* running and the
  contender exited 0 — a genuine bypass, which the test still detects and
  the capture distinguishes from the race.

- **Task 045: a CI test asserted a byte cap by measuring wall-clock time —
  time as a contaminated proxy for a count.** `no_newline_file_does_not_materialize_the_whole_file`
  (`crates/search/engine/src/tests/task034_snippet_robustness.rs`) wrote a
  200 MB single-line fixture and asserted `load_snippet` returned inside a
  20ms deadline, on the theory that a correctly-bounded (64 KiB) read is
  "microseconds" and an unbounded one is "~40ms" — comfortably separated,
  until a shared Windows CI runner measured 41ms for the bounded read and
  failed a test that had nothing wrong with it. The property was always
  "reads at most 64 KiB regardless of source length"; the test measured
  something a loaded runner can perturb instead. Split `load_snippet` at
  its file-open boundary into a thin path wrapper and
  `load_snippet_from(record, impl Read)`; the test now feeds an
  **unbounded** source (`std::io::repeat`, via a counting `Read` wrapper)
  and asserts the actual byte count against the cap directly — no clock,
  no 200 MB write on every run. Confirmed by mutation: removing the
  `Read::take` cap made the call hang (an unbounded source has no end),
  which is the correct failure shape for "does not materialize the whole
  file" and needs no deadline to detect it.

- **RFC-059 Amendment 1 (Review 213/214): a fourth erasure site, a cache
  cap that broke indexing, and "Clear temporary extraction" now clears.**
  Independent review of the RFC-059 work below, verified by execution, found
  two more defects the implementation's own tests could not see, plus a
  required correctness fix and three owner decisions on top of that.

  **Critical**: `SourceRepository::delete_with_all_data` ("Remove folder" —
  the erasure action a user actually reaches for, unlike Reset) had the same
  FTS-orphaning bug the other three sites had before their own fixes — its
  `DELETE FROM sources` cascades `keyword_index_records` away before
  anything deletes the `chunk_fts`/`chunk_fts_trigram` rows that mapping
  addressed. Fixed the same shape as the other three, in one transaction;
  added as the invariant test's fifth operation.

  **High**: the extraction cache's 20,000-entry write-time cap broke
  indexing above that size. `localcache` enforces `max_entries` on every
  `set()`, evicting LRU — but Extract and Chunk jobs share one FIFO
  priority, so a scan's extractions all run before any chunk job reads them
  back; above the cap, the earliest files' text was evicted before their own
  chunk jobs could use it, hard-failing those jobs. The write-time cap is
  withdrawn (the 90-day TTL is unaffected); the bound moves to a future
  cleanup-time enforcement point, not yet wired to anything that runs it.

  **Required correctness fix**: the cleanup-time cap's first implementation
  ran raw SQL against `localcache`'s private `files` table — coupled to
  internal column/table names a patch release could change without breaking
  any public contract. Replaced with the public `list_entries()`/`remove()`
  API before it ever shipped to a cleanup action; the entry-cap mechanism
  itself was then removed entirely once the owner decision below made it
  unreachable (see next paragraph) — it will be re-derived against a
  scheduler-idle hook when that follow-up slice lands.

  **Three owner decisions (2026-09-12)**: (1) "Clear temporary extraction"
  now erases the whole extraction-cache namespace outright on press, rather
  than only expiring entries past the 90-day TTL — the label says "clear,"
  and the cache is rebuildable by RFC-059 §7's own argument. (2) Each of the
  four Storage-view Safe-cleanup actions now shows its own notice title
  (previously all four shared "Temporary previews cleared"); every notice's
  body dropped "Freed up space," since that figure is a dashboard
  convention, not a measurement, and is genuinely zero on the most common
  path for "Remove old data from updated files." (3) The button label for
  that action changed from "Remove outdated search data" to "Remove old
  data from updated files" — the prior wording was too close to "Clear old
  search results" to tell apart, especially in Japanese.

  All fixes mutation-tested: reverting each individually reproduced the
  exact failure found by execution or by the owner-decision's own doc
  comment, confirmed, restored byte-identical.

- **RFC-059: Reset didn't erase what it indexed, and the extraction cache
  had no lifetime at all.** Two permanent leaks. `chunk_fts_trigram` (the
  CJK trigram index) was never cleared by anything, so it survived Reset
  and, once its `keyword_index_records` mapping was cascaded away, became
  permanently orphaned. The extraction cache (full extracted text of every
  indexed document) was opened everywhere with no TTL and no entry cap, so
  nothing ever expired it.

  Four sites were orphaning FTS rows by deleting `keyword_index_records`
  (the only chunk_id ↔ FTS-rowid link, both tables being contentless)
  before the FTS rows it addressed: `run_reset_catalog` (fixed by adding
  the trigram table's own `'delete-all'`), `Fts5KeywordEngine::delete`,
  `remove_replaced_stale_indexes`, and — found only by Review 213's own
  execution, not by the original implementation's reading — `SourceRepository::delete_with_all_data`
  ("Remove folder"), the erasure action a user actually reaches for. All
  four now delete FTS rows before anything can orphan them. The RFC's
  originally named fix target, `Fts5KeywordEngine::index`, turned out to
  have no production caller at all — the real replace-on-reindex bug was
  in `ChunkRepository::insert_bundle`, which mints a fresh `chunk_id` on
  every call, so a delete keyed on `chunk_id` never matched the superseded
  generation.

  `ExtractSegments` gained a 90-day TTL, derived from indexing this
  repo's own `rfcs/` corpus (110 files, ~5.4 KB/entry). A first attempt
  paired the TTL with a 20,000-entry write-time cap; Review 213 found by
  execution that `localcache` enforces `max_entries` on every write while
  Extract and Chunk jobs share one FIFO priority, so a corpus above the
  cap evicted its earliest files' text before their own chunk jobs could
  read it back — the chunk job hard-failed, the embedding job silently
  succeeded with no vectors written. The write-time cap is withdrawn; the
  same bound now enforces only at cleanup time (`ClearTemporaryExtraction`),
  which cannot run mid-pipeline.

  `ClearTemporaryExtraction` and `RemoveReplacedStaleIndexes` — implemented
  since M10, reachable from no UI — are now two more buttons in the
  Storage view's Safe cleanup row.

  The two-invariant test (`count(chunk_fts) == count(keyword_index_records)`,
  same for the trigram table) is the deliverable per the handoff's own
  framing, not the fixes: asserted after every operation that can drop a
  mapping row (a re-index, a direct keyword-engine delete, each cleanup
  action, Reset, and — added by Review 213's Amendment 1 — Remove folder),
  confirmed failing before each underlying fix, restored byte-identical
  after each mutation check.

- **Review 210 §3: the RFC-022 "PDF never claims Exact" criterion was
  guarded nowhere in the workspace.** `orbok-workers::v07_features::pdf_location_quality_is_page_only`
  was its only assertion (`if let Ok(output) = PdfExtractor.extract(&vp) {
  assert_ne!(…, Exact) }`) and its own fixture (`MINIMAL_PDF`) stopped
  loading under this workspace's `lopdf` at some unknown point (Review 210
  §2's finding) — so the `Ok` arm never ran and the test asserted nothing,
  silently, while still reporting green. The property it existed to check
  is exactly the one Slice 1's Defect B violated (the chunker claiming
  `"exact"` for PDF chunks), so this guard sat inert through the whole
  window that defect was live. Moved the assertion to
  `orbok-extract::tests::pdf_extraction_finds_every_page_regardless_of_object_numbering`
  (a fixture that parses, built with `lopdf`'s writer API), asserting
  `PageOnly` specifically; mutation-tested by flipping `pdf.rs`'s
  `PageOnly` to `Exact` and confirming the assertion fails by name, then
  reverting. The vacuous `orbok-workers` test deleted, not left beside the
  new one.

- **RFC-060 Amendment 1 / HANDOFF-060 slice 1: PDF extraction found no text
  on essentially any real PDF, and the chunker's `location_quality` never
  reflected what the extractor actually observed.** Two production lines.

  `crates/pipeline/extract/src/pdf.rs:116` called
  `lopdf::Document::extract_text(&[*obj_id])` with each page's *object* ID;
  `extract_text` takes 1-based *page numbers*, resolved internally through
  `get_pages()`'s own `page_number -> object_id` map. For a page whose
  object ID doesn't equal its page number — true of essentially every real
  PDF, since fonts, the page tree, and content streams all consume object
  numbers first — every page came back unreadable and the file was
  reported `PossiblyScannedPdf`. One-line fix (`page_num`, already computed
  and already used for every other field on the segment). Observed failing
  first: a new fixture built with `lopdf`'s own writer API (font/resources/
  content allocated *before* the page objects, so they land at realistic
  numbers like 5/7/9 rather than 1/2/3 — the shape RFC-058's own row 6
  fixture avoids and therefore could not have caught) produced
  `segments: []`, `warnings: [SomePagesUnreadable, PossiblyScannedPdf]`
  against unfixed code. The existing extractor-level test tolerated this
  already (its own comment: *"may or may not extract text... depending on
  lopdf version"*) — deleted rather than left half-fixed, once tightening
  it surfaced a second, unrelated, pre-existing problem: its hand-authored
  `MINIMAL_PDF` fixture fails to even *load* under this workspace's
  `lopdf` 0.42.0 (a fragile hand-computed xref table, not something this
  task's fix touches).

  Separately, `chunker.rs` read `location_kind` from a chunk's spanned
  segments but never `location_quality` — every chunk's quality was a bare
  literal picked by which chunking function produced it (`"exact"` in three
  places, `"approximate"` and `"unknown"` in the other two), regardless of
  what the extractor actually set. PDF, DOCX and HTML all flow through the
  same literal-`"exact"` path. Consequence: Task 034's interim snippet guard
  (`load_snippet` returns `None` unless `location_quality == "exact"`) had
  never once suppressed anything for those formats, because nothing in the
  pipeline ever produced a non-`"exact"` chunk to trigger it — which is why
  RFC-058's row 6 failed with literal `"%PDF-1.5\n1 0 obj"` in a snippet
  rather than an absent one. Added one conversion function
  (`chunk_location_quality`, `types.rs`) used at all three sites that
  derive from segments (the document chunk, Markdown sections, paragraph
  buffers); the fourth site (fallback text windows) keeps its hardcoded
  `"approximate"` deliberately, since a window's own boundaries are
  approximate regardless of the segments' quality. Observed failing first
  (a PDF-shaped chunk asserted `"approximate"`, got `"exact"`); confirmed
  text/Markdown chunks are unaffected (still `"exact"`, per the stop
  condition this task named in advance). RFC-058 row 6 now fails for the
  reason this predicts — an absent snippet, not raw PDF syntax — updated to
  match, kept `#[should_panic]` since the underlying criterion (a real
  snippet) is still unmet; that remains RFC-060 §5/§6's work.

- **Task 034 §3's own regression test didn't guard the property the fix
  was for (Review 197 §2):** `docx_with_lied_size_field_is_still_bounded`
  asserted only on `char_count`/the warning — both properties of the
  *output* — which stayed byte-identical under a mutation that removed
  the read bound entirely (`take(limit + 1)` → `take(u64::MAX)`),
  because the fix's own truncation step still runs after an unbounded
  read. S-01 was unbounded memory *allocation during decompression*
  (1.4 MB in, 1.24 GB RSS) — a property of work done, not of final
  bytes, so an output-only test cannot see it. Added
  `docx_with_lied_size_field_does_not_decompress_the_whole_bomb`: a
  `Deflated` (not `Stored`) entry whose real decompressed content is
  ~50 MB (`"word ".repeat(10_000_000)`, trivially compressible so the
  on-disk archive itself stays under 200 KB) with its declared size
  lied down to 10 bytes, asserting on elapsed time — the same technique
  Task 034 §5's no-newline-file test already used. Confirmed this
  catches exactly the mutation the review demonstrated: reintroduced
  `take(u64::MAX)`, the new test failed at ~190ms against a 50ms
  deadline while the original output-only test still passed; restored.
- **Two comments asserting something false (Task 034 §10, external
  audit):** `crates/data/db/migrations/0003_scheduler.sql`'s comment
  justified accepting new `index_jobs` status values on an upgraded
  catalog by claiming "SQLite does not re-validate CHECK constraints on
  existing rows after migration" — true about existing *rows*, but it
  does not support the conclusion: a *stored* CHECK is enforced on
  every future `INSERT`/`UPDATE`, so an upgraded catalog keeps the 0001
  baseline's `CHECK` and genuinely rejects `'paused'`/
  `'waiting_for_dependency'`. Left the migration itself untouched (that
  repair is RFC-062's), replaced the comment so the wrong claim can't
  be cited again. Separately, `crates/pipeline/extract/src/registry.rs`'s
  `// SAFETY:` comment on an `AssertUnwindSafe` closure was a misuse of
  the convention — the closure is safe code, not `unsafe`; changed to
  `// NOTE:`. Checked for the same misuse elsewhere: every other
  `SAFETY:` comment in the workspace sits next to a real `unsafe` block
  (Windows FFI in `physical_identity.rs`/`model_durability.rs`) — this
  was the only instance.
- **`"excel"` was a published crates.io keyword with no spreadsheet
  support behind it (Task 034 §8, external audit F-24):** removed from
  `Cargo.toml`'s `keywords`. `SUPPORTED_EXTENSIONS` has never included
  a spreadsheet format. Checked the related, in-scope question rather
  than assuming: `KindFilter::Spreadsheets` exists in
  `crates/search/engine/src/filter.rs` with i18n labels
  (`FilterKindSpreadsheets`, both locales), but grepping `crates/ui/`
  found zero references to `KindFilter` or the i18n key outside test
  files — nothing in `views.rs`/`state.rs` renders it as a selectable
  filter, and nothing iterates `KindFilter`'s variants to build one
  generically either. Nothing user-facing offers the spreadsheet
  category today. Left the enum itself alone, per instruction — its
  fate (and the broader "filters are inert" finding it's one instance
  of, audit F-05/F-06/F-09) is RFC-060's to decide.
- **The security-disclosure email link was broken (Task 034 §7, external
  audit D-01):** `.github/SECURITY.md`'s `[email 📧](nabbisen@scqr.net])`
  had a stray trailing `]` and no `mailto:` scheme, so GitHub rendered it
  as a relative link to a file literally named `nabbisen@scqr.net]` —
  the sole disclosure channel for a project that explicitly asks
  reporters not to open public issues. Now
  `[email 📧](mailto:nabbisen@scqr.net)`. While there,
  `.github/CONTRIBUTING.md` had no build/test instructions at all; added
  the local gate command and a link to
  `docs/src/maintainers/development.md`.
- **`get_health` materialized and sorted the entire queued-job table after
  every completed job, and `report_health` sent one message per job
  regardless (Task 034 §6, external audit P-02):**
  `crates/app/src/bootstrap/startup.rs`'s `get_health` computed the queued
  count via `IndexJobRepository::list_queued(u32::MAX).unwrap_or_default().len()`
  — fetching and sorting every queued row just to call `.len()` on the
  result, on a table `report_health` (`crates/app/src/scheduler_host.rs`)
  called after *every single completed job*: ~15,000 times on a
  5,000-file source, per the audit's own count. Added
  `IndexJobRepository::count_with_status`, a `SELECT COUNT(*) ... WHERE
  status = ?1` over the existing `idx_index_jobs_status` index, and wired
  `get_health` onto it. Confirmed the win at a fixed 20,000-row scale
  (a `COUNT(*)` is still `O(matching rows)` in SQLite — there is no O(1)
  fast path for a filtered count, so "faster," not "constant," is the
  honest claim): `get_health` itself dropped from ~20ms to under 1ms: at
  least 3x faster than `list_queued(..).len()` measured directly at the
  same scale, confirmed both at the repository-method level and through
  the real `get_health` wiring, mutation-tested by reverting the wiring
  and confirming the regression test catches it (20.9ms, over the 5ms
  budget). Checked `scheduler_host.rs:416`'s own `list_queued(u32::MAX)`
  call rather than assuming it needed the same fix — it genuinely
  rebuilds the in-memory scheduler queue from each row's full record, so
  it stays as-is, documented as a checked decision rather than left
  silently unchanged. Also throttled `report_health` itself to at most
  once per 250ms while jobs complete back-to-back, extracted as
  `should_report_health` for direct, deterministic testing (no real
  scheduler loop needed) — but a throttled-away report still flushes the
  moment the queue goes idle, so a small source that finishes faster than
  the interval still reaches an accurate final health state promptly
  rather than a stale intermediate one; this addresses the review's own
  concern about a 250ms cadence looking worse than one update per job on
  a small source.
- **Three `load_snippet` robustness defects, and an interim guard against
  showing binary as document text (Task 034 §5, external audit F-03/S-18):**
  `crates/search/engine/src/snippet.rs`.
  (1) `BufRead::lines()` allocated one `String` per line with no cap of its
  own — a file with no newline byte materialized entirely in memory to
  produce this function's single, short snippet. Confirmed: a 200 MB
  no-newline file took ~40-56ms to snippet pre-fix; now reads through
  `Read::take(64 * 1024)` first, consistently under the 20ms deadline the
  regression test asserts. (2) `let take = (end - start + 1).min(max_lines)`
  underflowed in `usize` arithmetic whenever a stored `line_end <
  line_start` (a corrupted or malformed location) — a debug-build panic,
  confirmed reproducing it before landing
  `end.saturating_sub(start).saturating_add(1)`. (3) **Interim guard for
  the wrong-bytes defect (F-03):** PDF/DOCX/HTML chunks store
  `Approximate` location quality — their `line_start`/`line_end` are
  paragraph or page ordinals, not literal text-file line numbers — so
  `load_snippet` was reading "that line range" from the source file and
  returning the wrong bytes entirely, presented as if they were document
  text. Now returns `None` unless `location_quality == "exact"`; a
  missing snippet is honest, a binary excerpt is not. Checked before
  landing this: zero existing tests anywhere in the workspace assert on a
  loaded snippet's content for a PDF/DOCX/HTML chunk (grepped every
  `.snippet`/pdf/docx/html co-occurrence), so nothing was silently
  passing while showing binary, and the guard broke no test. Real
  correctness — locating actual text for these formats — is RFC-060's;
  this only stops the visible damage until that lands. All three
  mutation-tested independently: reverted each fix in turn, confirmed its
  own test (and only its own test) goes red, restored.
- **`PathGuard`'s file-size gate admitted a path when `metadata()` errored,
  the one check in `validate()` that failed open (Task 034 §4, external
  audit S-09):** `crates/data/fs/src/path_guard.rs`'s size check was
  `if let Ok(metadata) = std::fs::metadata(&canonical) { ... }` — when
  `metadata()` errors (a TOCTOU race between `canonicalize()` succeeding
  and this call, a permissions change, a special file), the condition is
  simply false and the whole check is skipped, admitting the path.
  Every other check in `validate` fails closed; this one did not. First
  reproduced the defect empirically with a genuine TOCTOU race (a
  background thread create/delete-looping a file while the foreground
  called `validate()` in a loop, externally rechecking existence after
  each `Ok`) — it fired reliably against the unfixed code. That
  black-box technique turned out to be unsound as a permanent regression
  test, though: run against the *fixed* code, it also fired, because
  `validate()` legitimately returning `Ok` a moment before the file is
  deleted by someone else is not a bug, and a post-hoc external
  `symlink_metadata` recheck cannot distinguish that from the real
  defect. Rather than ship a test that passes for the wrong reason,
  pulled the size-check logic into its own function,
  `check_size_limit(canonical, metadata_result, policy)`, taking an
  already-obtained `std::io::Result<Metadata>` directly — `Metadata`
  itself has no public constructor, but `io::Error` does, so the exact
  failure this task is about is now testable with a synthetic `Err`,
  deterministically, no race required. Mutation-tested: reintroduced
  the original `if let Ok(...)` shape, confirmed the new test fails
  with `got Ok(())`, restored the fix, reconfirmed green.
- **The DOCX decompression-bomb limit was gated on an attacker-controlled
  field, not on bytes actually read (Task 034 §3, external audit S-01):**
  `crates/pipeline/extract/src/docx.rs`'s per-entry XML cap checked
  `entry.size()` — the uncompressed size *declared in the ZIP header*,
  written by the file's author — before deciding whether to bound the
  read. A `.docx` that declares a small size takes the unconditional
  `read_to_string` branch, unbounded regardless of what decompression
  actually produces. Confirmed against a genuine malicious archive, not
  a mock: built a real ZIP via `zip::ZipWriter`, then patched the true
  "uncompressed size" field (both the local file header and the central
  directory header — a strict parser could catch a mismatch between the
  two, so both had to lie) down to 10 bytes while the entry's actual
  content stayed ~200 KB. Against the unfixed code, this read the full
  199,999-character payload with no warning. Now bounds by
  `(&mut entry).take(limit + 1).read_to_end(&mut buf)` — one byte past
  the cap so "hit the cap" is distinguishable from "the entry was
  exactly the cap" — never by the declared field. This also fixes a
  second, latent defect in the old over-limit branch: a single
  `entry.read()` call may return far fewer bytes than requested, so an
  over-limit DOCX could be silently truncated to an arbitrary prefix
  while reporting only a generic `SizeLimitReached`; `read_to_end`
  loops to the real boundary instead of trusting one `read()` call.
- **Japanese keyword search returned results worst-first, and the
  merge with the trigram index was comparing incomparable numbers
  (Task 034 §1/§2, external audit F-02/F-02b/F-10):**
  `MultilingualKeywordEngine`'s two CJK merge sites
  (`crates/search/engine/src/multilingual.rs`) sorted merged
  `chunk_fts`/`chunk_fts_trigram` candidates by `b.score.partial_cmp(&a.score)`
  — descending — while FTS5's `bm25()` is lower-is-better (documented
  in this crate's own `lib.rs`, and relied on by `fts5.rs`'s own
  ascending `ORDER BY`). Every Japanese query returned its results
  worst-first. Reversing the comparator alone would not have fixed it:
  `chunk_fts` (unicode61) and `chunk_fts_trigram` are different
  indexes with different term-length distributions, so their raw
  `bm25` values are not on a comparable scale even sorted the right
  way — the merged order was arbitrary, not just backwards. Added
  `rrf_fuse_keyword_lists` (`crates/search/engine/src/rrf.rs`), which
  fuses two ranked `KeywordCandidate` lists the same way `rrf_fuse`
  already fuses keyword+vector — by rank within each list, never by
  raw score — and put both merge sites onto it. Observed the defect
  failing first: a real two-chunk fixture through the actual FTS5
  engine (`ChunkRepository::insert_bundle`, not synthetic scores) with
  a short, dense chunk and a long, diluted one, both containing the
  same isolated query token — verified against the real `chunk_fts`
  DDL via the `sqlite3` CLI first (bm25 −1.325e-6 vs −8.029e-7) so the
  fixture's own correctness didn't depend on the code under test.
  Confirmed pure-ASCII query ordering is unaffected — `contains_cjk`
  gates the fusion branch entirely, so a non-CJK query never leaves
  the original unicode61-only, already-ascending path — with its own
  regression test rather than an assumption.
  **Separately, RRF fusion itself was non-deterministic:** `rrf_fuse`
  collected fused candidates via `scores.into_values()` on a `HashMap`
  (randomly seeded per instance) and sorted only by score; a tie in
  fused score is structural, not rare — a document at keyword rank
  1 / vector rank 5 scores identically to one at rank 5 / 1 — so ties
  kept whatever order the map happened to yield, which changes between
  calls (the audit measured 7 distinct orderings in 20 calls). Added a
  `chunk_id` tie-break to `rrf_fuse` and to the new
  `rrf_fuse_keyword_lists`, covering all three sort sites the task
  named. Mutation-tested each tie-break independently — removed one at
  a time, confirmed its own determinism test goes red, restored,
  reconfirmed green — rather than trusting that a passing suite meant
  each guard was load-bearing.
- **RFC-019 §7 — no `.gitattributes`, so Windows checkout could silently
  CRLF any text file (Task 033):** Task 032's cross-platform test
  expansion surfaced a real failure: `orbok-models`'s
  `typed_manifest_exactly_matches_appendix_b_json` `include_str!`s an
  RFC appendix and splits on the LF-terminated literal `` "```json\n"
  ``, which panics when the file is checked out with CRLF — exactly
  what Git for Windows does by default with no `.gitattributes` to
  override it. Confirmed test-only (`DEFAULT_TRUSTED_MODEL` is a
  hardcoded `pub const`, never parsed from the appendix at runtime) and
  isolated the exposed class before choosing a fix: `include_str!` of a
  *non-Rust text file*, seven sites total (six SQL migrations under
  `crates/data/db/migrations/`, plus the one appendix that happened to
  fail — SQL is whitespace-tolerant, so those six were silently exposed
  rather than broken). Added `.gitattributes` with `* text=auto
  eol=lf`, repo-wide rather than scoped to the seven — a narrower
  pattern's failure mode is silence (a CRLF file that still happens to
  parse), and correctness would depend on remembering to extend the
  pattern for every future `include_str!` of a text file. No binary
  files are tracked in this repository, so `text=auto`'s heuristic has
  nothing to misclassify; confirmed via `git add --renormalize .`
  producing zero content diff (every tracked blob was already LF) —
  the stop condition (a diff appearing anywhere unexpected) never
  triggered.
  **`trust.rs`'s test was deliberately left exactly as it was, not made
  line-ending-tolerant** — a strict, LF-assuming test is the canary
  that would notice if `.gitattributes` were ever removed or narrowed;
  making it tolerant would delete that signal. Reconfirmed the failure
  stays reproducible against a byte-for-byte CRLF copy of the appendix
  after this change, so the canary still fires if the fix regresses.
  Verified via the mechanism (`git check-attr text eol --` on both the
  appendix and a migration), not by trusting a green CI run alone — a
  green Windows leg proves the checkout is LF now, not that it stays
  that way.
- **RFC-034 §2.4.7 — the selection ring didn't get stronger on
  high-contrast presets, exactly where it mattered most (Task 031):**
  `result_card` and `source_card`'s selected-state border came from
  `snora::design::widget::card::selected`, a fixed style function that
  hardcodes `width(2.0)` and reads only `tokens.palette.accent` for
  color — it takes no caller-supplied border, so it cannot vary by
  preset. Probed at the current snora pin: light/dark ship
  `FocusTokens { ring_width: 2.0, ring_offset: 2.0 }`; high-contrast
  light/dark ship `ring_width: 3.0`, each preset with its own
  `ring_color`. Because `card::selected` reads none of that,
  high-contrast users were getting the exact same selection affordance
  as light/dark — the light/dark ring, in the one case a visibly
  stronger one was designed for them. `card::selected` cannot be
  extended (no border parameter on the upstream function), so a
  parallel, token-driven style function replaces it at both call
  sites: `components::selection_ring`/`selection_ring_style` build an
  `iced::Border` from `tokens.focus.ring_width`/`ring_color` and
  `tokens.radius.lg`, never a literal value (RFC-032). `ring_offset`
  has no `iced::Border` equivalent (a ring drawn outside a control's
  edge isn't expressible as a border alone, per `FocusTokens`'s own
  doc comment) and is `2.0` in all four built-in presets today, so
  nothing currently varies on that dimension — accepted as a
  deliberate inset ring rather than restructuring card padding to
  express an offset with no live signal behind it yet. Tested at the
  style level, the same way Task 028 worked around `iced_test`'s
  Simulator not inspecting rendered container geometry: a hardcoding
  guard (mutate a cloned `Tokens.focus`, confirm the style follows it)
  plus a check that `high_contrast_light`/`high_contrast_dark` render
  strictly wider than `light`/`dark` across the real built-in presets —
  the actual defect this closes, not just a synthetic mutation.
  Verified live too: screenshots of the seeded selection ring in light
  vs. high-contrast-light, sampled pixel-for-pixel, show the border
  going from 2px `#1D4ED8` to 3px `#0030B0` — matching the token-level
  assertions exactly. This does not move RFC-034 §2.4.7 to "Met" —
  application-owned selection (now correct per preset) and iced-owned
  text-input focus (still unreachable — iced 0.14's `button`/
  `container::Status` has no `Focused` variant) remain a deliberate
  split; only the already-working half got better.
- **RFC-049/RFC-039 — settings writes are now atomic and owner-only
  (Task 016):** `settings.json` previously went through a plain
  truncate-then-write at the process umask — a crash or power loss
  mid-write could leave it truncated (silently reverting
  `privacy_mode` and other settings to defaults on next load), and the
  file was created world-readable on a typical Unix system despite
  holding `privacy_mode` and model directory paths. `write_json` now
  writes to a sibling temp file in the same directory, sets `0600`
  (Unix; no ACL-based equivalent attempted on Windows, out of scope),
  `fsync`s, and renames over the target — permissions set before the
  rename so the file is never briefly world-readable at its final
  path. Deliberately not `model_durability::durable_rename`: that
  helper requires an absent destination and both paths under the
  managed model root, neither of which holds here. Existing files keep
  their current mode until their next write (no migration pass).
- **RFC-049 — settings temp file hardened further (Task 018):** the
  `0600` mode is now applied at the `open(2)` call itself
  (`OpenOptionsExt::mode`) rather than via a `set_permissions` call
  after creation, so the temp file is never observable at the process
  umask, not even empty. The temp filename is now unique per process
  (a PID suffix) rather than a fixed `<path>.tmp`, closing a latent
  gap nothing enforced: two `orbok` processes on the same profile
  could otherwise interleave their writes through the open call's
  truncate, since there is no single-instance lock in `crates/app`.
  Kept `create`-and-truncate semantics rather than `create_new`,
  whose failure mode is worse — a temp file orphaned by a hard crash
  would block every future write permanently instead of risking an
  already-narrow collision window.
- **RFC-006 — every chunk embedded the whole document, not its own
  section (Task 012 Part A):** `EmbeddingWorker::prepare_batch` built
  every chunk's embedding text from the full joined extraction output,
  with only a heading prefix distinguishing children from the parent and
  from each other. RFC-006 §7.2/§17.2 specify "child chunk by default" —
  each child should embed its own section. Review 159 §3 measured the
  consequence on the real model: a document's own chunks were
  cosine-similar to three or four decimal places (0.9933–0.9965), so
  vector search could not discriminate which section of a document
  matched. Chunk text is now reconstructed at embedding time from the
  extraction segments whose line range overlaps the chunk's own
  `[line_start, line_end]` — chunk text itself is never persisted
  (contentless FTS design, RFC-007 §8.1). No migration: at the time this
  landed, `EmbeddingWorker` was not yet wired into the shipped
  application (dev-team Task 012), so zero embeddings existed anywhere to
  invalidate.
- **RFC-008 §15/§19 — chunking never queued an embedding job, and the
  dispatcher lied when one ran anyway (Task 013 Phase 1):** the shipped
  application had never generated a single embedding — `EmbeddingWorker`
  was constructed nowhere in `crates/app`, and even where `run_pending`'s
  `Embedding` job-type arm existed to dispatch one, nothing anywhere
  enqueued a `JobType::Embedding` job for it to find. `ChunkAndIndexWorker`
  now enqueues one after chunking succeeds, mirroring how extraction
  already queues a `Chunk` job (RFC-008 §19, "new embedding job is queued
  after rechunking"). `run_pending`'s `Embedding` arm no longer marks a
  job `Succeeded` when no embedding model is configured — RFC-008 §15
  names `model_missing` as a distinct failure category, and a job that
  did no work is not a success. `model_missing` is terminal (not
  retried): nothing about the job changes until a model appears, and
  RFC-008 §18 already re-queues embedding work when the active model
  changes, which installing one is. This wiring is not yet reachable from
  the shipped application — `crates/app` still constructs no
  `EmbeddingWorker` — pending a blocking-time measurement (Task 013
  Phase 2) before it can be connected to the synchronous scan/index path
  without risking a frozen GUI.

- **RFC-031 — a fresh profile's `auto` locale never reached OS detection
  (Task 009):** `OrbokSettings::default().locale` was `"en"`, a value
  `Locale::parse` accepts — so the settings → catalog → OS-environment
  priority chain stopped at the first step on every new profile, and
  `Locale::from_env()` never ran. A user on a Japanese OS installing orbok
  for the first time got an English UI; RFC-031 §166 requires the opposite.
  The default is now `"auto"`, the sentinel `Locale::parse` deliberately
  does not match, which is what lets the chain fall through to OS
  detection as designed. Existing profiles are unaffected: every profile
  that has ever launched orbok already has `"en"` written to disk
  (RFC-049 C4), and this change applies to new profiles only — no
  migration, no change for a working installation.
- **RFC-048 — every embedding paid for 512 tokens of padding it didn't
  need (Task 010):** the ONNX tokenizer padded every input to a fixed
  512 tokens regardless of its real length — a benchmark corpus averaging
  ~64 tokens per document (and ~12 for a typical query) did roughly 8×
  (documents) to 40× (queries) more forward-pass work than necessary.
  Padding strategy moves from `Fixed(max_seq_len)` to `BatchLongest`
  (pads to the longest sequence in each batch); truncation at 512 tokens
  is unchanged. Verified before landing that this does not change what an
  embedding means: `mean_pool_sequence_output` already excludes padding
  positions from its sum and divisor, and a direct before/after
  measurement against the real model found cosine similarity 1.000000 on
  every vector across a mixed short/long/Japanese test set, at both a
  full and a short-only batch composition. On real-model benchmark
  re-measurement (1000 documents, same protocol as RFC-048's baseline,
  different host — see `rfcs/accepted/048-real-model-performance-recovery.md`
  §1 for the original numbers): document embedding time dropped from
  2,836,465 ms to 201,451 ms and search p99 from 913.37 ms to 154.33 ms,
  flipping the p99 gate from FAIL to PASS; recall@5 stayed 100%. Indexing
  throughput improved from 0.4 to 4.9 files/s but still falls short of
  the 10 files/s gate — document embedding remains the majority of
  indexing time even without the padding waste. Keyword retrieval
  (141.27 ms, unaffected by this change) is now 91.5% of search p99,
  confirming RFC-048 §5's prediction that it becomes the next bottleneck;
  it is out of scope here and gets its own task.
- **RFC-034 §2.1.1 — orbok is now largely keyboard-operable (Task 024):**
  the first keyboard-only walkthrough ever attempted (Owner Task 003 Part
  B) found *"nothing worked at all."* It was right: orbok's entire
  keyboard surface was six shortcuts, `button` does not implement
  `Focusable` in iced 0.14 so none of the 37 `button(` call sites in
  `crates/ui/src` could be reached without a mouse, and on a fresh
  profile the model-setup wizard — the first screen — offered no keyboard
  path off it at all. A keyboard-only user could not reach the
  application. `Tab`/`Shift+Tab` now move focus among the 4 text inputs
  (`iced_runtime::widget::operation::focus_next`/`focus_previous`, wired
  as an `iced::Task` in `crates/app/src/main.rs`; the stale comment
  claiming iced already handled `Tab` is gone). `Ctrl/Cmd+1`..`6` jump
  directly to each of the six fixed views. The Sources view gained the
  same arrow-key-selection-plus-`Enter`-activation pattern the search
  results list already had (`SelectNextSource`/`SelectPrevSource`,
  `card::selected`'s accent border as the visible indicator), with
  `Escape` clearing the selection. Most consequentially: `Escape` on the
  wizard's Setup/Checked/DownloadFailed pages now performs the same
  zero-confirmation fallback the mouse-only Skip button already does, and
  mirrors Cancel exactly on the DownloadConsent page — a keyboard-only
  user reaching first launch is no longer stuck. `Enter` (while not
  typing) confirms whichever dialog/wizard-page/list-selection is active,
  dispatching the *identical* `Message` the corresponding button already
  uses, computed once by `shell::confirm_message` from a new
  `KeyboardContext` snapshotted per subscription rebuild — never a
  separate keyboard-only code path to drift out of sync with the mouse
  one. Two wizard pages (Setup, Checked-not-ok) deliberately keep `Enter`
  unbound to their primary/retry action: both also render a `text_input`
  with its own competing `on_submit`, and orbok has no way to tell
  whether that input genuinely holds keyboard focus (`text_input_focused`
  only ever approximates the *search* input's), so a global binding there
  would risk firing the wrong action alongside the right one — found
  while implementing, not assumed safe. Tested through the real
  application, not the keyboard map alone: `crates/ui/src/tests/a11y.rs`'s
  existing `key_map_*` tests are exactly the instrument that missed the
  original defect (they proved the map was implemented, which was never
  in question), so a new `crates/ui/src/tests/keyboard_reachability.rs`
  drives `key_to_message` → `AppState::update` → re-render — the same
  chain a real key press takes — and asserts on the rendered result via
  `iced_test::Simulator`'s `find()`; every new binding was also broken
  and confirmed to fail before being restored, and confirmed live against
  the running application (wizard `Escape`, `Tab`-to-text-input,
  `Ctrl+2`, Sources arrow-select-and-remove) via real keyboard input
  under Wayland. Found and fixed along the way, unrelated to the
  keyboard work itself: `iced_test::Simulator`-using tests across
  `orbok-ui` previously serialized only *within* each test file (each had
  its own private mutex) — adding a second file's worth of Simulator
  tests made a cross-file race reproducible as an intermittent `SIGSEGV`
  under the default parallel test runner; one shared lock
  (`crate::tests::iced_test_guard`) fixes it, confirmed with five clean
  parallel runs after. **What remains genuinely unbound** (not
  upstream-blocked, just not built in this task, and enumerated rather
  than left silent): Settings' locale/theme/text-scale pickers and its
  two toggles; Storage's three entry-point buttons; the recent-searches
  panel's open/close/per-entry/clear-entry controls; the search-location
  chip's remove and scope-toggle buttons; recent-folder chips; Search's
  advanced-mode buttons; Sources' "Add folder" button; and the wizard's
  `WizardBack`/`DownloadModel` actions specifically, per the
  `text_input`-conflict reasoning above. `docs/src/maintainers/accessibility.md`
  §2.1.1 moves from NOT MET to **Partially met**, with the remainder
  enumerated in place rather than claimed closed; §2.1.2 and §2.4.3 move
  to Met now that real (if narrow) focus traversal exists; §2.4.7's own
  stale claim that traversal already existed is corrected.
- **A model download can now be cancelled once it starts** (Owner Task 003
  Part B §D). Previously there was a Cancel *before* the download started
  (`DownloadConsent`'s own button) and none *after* — the Downloading page
  rendered zero buttons at all (not "only Skip", as first assumed; checked
  the code before acting on the premise), and the download itself ran as a
  detached `tokio::spawn` with its `JoinHandle` dropped at the call site,
  so nothing could have stopped it even if a button had existed. Fixed
  with a cooperative `Arc<AtomicBool>` flag, not an abort: RFC-050's
  atomicity guarantee exists specifically to survive a mid-write
  interruption, so a cooperative check that lets the worker stop at a safe
  point is the smaller risk than tearing down the task mid-transfer.
  Checked in `crates/pipeline/workers/src/model_delivery.rs`'s
  `download_file` between chunks and in `stage_files`'s dispatch loop
  between files — cancelling a large transfer stops before the *next*
  chunk is written, not just at the next file boundary. No cooperative
  check runs past `stage_files` returning: once staging is verified and
  promotion begins, RFC-050's own atomicity covers it, and adding a check
  there would only risk discarding an already-valid, already-paid-for
  download partway through activation — this is also the line the task's
  own stop condition drew around restructuring the security-relevant
  delivery path, which this change does not touch. A cancelled transfer
  leaves no orphaned files: `execute_generation`'s existing
  `remove_dir_all(&staging)` on any error already covers the cancellation
  path too, confirmed by a new test that asserts both the staging
  directory and the generations directory are empty afterward, not just
  that the call returned an error. The UI adds one Cancel action to the
  Downloading page (there was nothing to reuse or repurpose — the page
  had no buttons), deliberately not a second Skip: Cancel stops this
  transfer and returns to `DownloadConsent`, where the reviewed offer is
  still there to retry; Skip (elsewhere in the wizard) abandons model
  setup entirely and degrades to keyword-only search — different enough
  intents that conflating them into one button would have been the wrong
  simplification. Pressing Cancel does not immediately reopen
  `DownloadConsent`: the wizard stays on a "Cancelling…" state until the
  worker's terminal message actually arrives, which is what prevents a
  second download from starting (and racing the first, abandoned one's
  still-in-flight completion message) rather than an artificial cooldown.
  Whatever the worker's terminal message turns out to be once cancelled
  (`Cancelled`, or a genuine failure that happened to land in the same
  window) is routed to `DownloadConsent`, never to the `DownloadFailed`
  page — showing "download failed" for a cancellation the user asked for
  would misreport it as an error. Tested against
  `model_delivery.rs`'s existing mock server, not just that a message was
  emitted: one test cancels mid-transfer and asserts the second of two
  timed chunks is never written to disk; a second cancels a full
  `execute_generation` run and asserts no staging directory, no
  generation, and no catalog activation survive it. Both were confirmed
  to fail with the corresponding check removed, then restored. Not done:
  no keyboard binding for the new Cancel button (Task 024's `Downloading`
  case stayed intentionally unbound pending exactly this button; wiring
  it needs routing a backend effect through `DismissOverlay`, which would
  reopen Task 024's already-reviewed keyboard dispatch mid-task rather
  than extend it — left as a known, reported gap, not a silent one).
- **Two more wizard actions are keyboard-reachable: Setup's Download and
  Downloading's Cancel (Task 027).** `Escape` on the Downloading page now
  requests cancellation, bound directly to `Message::CancelDownloadInProgress`
  rather than routed through `DismissOverlay` — that handler is pure UI
  state and cannot issue the backend effect cancellation needs, but
  `model_flow::reduce` already runs on every message before `DismissOverlay`
  is ever reached, so binding the message directly reaches it with no new
  plumbing. `Enter` on the Setup page now downloads the reviewed model
  (`Message::DownloadModel`). This corrects Review 185 §4's own reasoning
  for leaving it unbound: that review believed a global `Enter` binding
  could fire alongside the page's `text_input`'s own
  `on_submit(WizardValidate)` and double-dispatch. Verified against the
  running application that this is not so — iced's `text_input` calls
  `shell.capture_event()` on every `Enter` it receives while it genuinely
  has focus, unconditional on modifiers, and `iced::keyboard::listen()`
  (the subscription `key_to_message` runs through) only ever receives
  events the widget tree left uncaptured. A captured `Enter` never reaches
  `key_to_message` at all: with the path input focused, only its own
  `WizardValidate` fired; with nothing focused, only `DownloadModel` fired.
  No path produced both, in either direction, across repeated live trials.
  `docs/src/maintainers/accessibility.md` §2.1.1's shortcut table and
  remainder count are updated accordingly (19 controls remain unbound, down
  from 21).

### Tests

- **The declared MSRV had never actually been built against, and
  `cargo-audit` was unpinned with its own install failure masked
  (Task 036, RFC-053, external audit D-04/E-06):** `Cargo.toml` declared
  `rust-version = "1.91"`, but with no `rust-toolchain.toml` and all CI
  jobs on `dtolnay/rust-toolchain@stable`, nothing had ever compiled the
  workspace on 1.91 to confirm it. Measured it directly: `cargo +1.91
  check --workspace --locked --all-targets`, in a fully isolated target
  directory to rule out cache contamination, compiles clean — zero
  errors. RFC-053's own earlier decision (pinning `rusqlite = "0.39"`
  specifically to avoid `0.40`'s `libsqlite3-sys 0.38.x` and its
  undeclared 1.95 floor) is confirmed to still hold: `cargo tree -i
  libsqlite3-sys` resolves `0.37.0`, not the problematic line. The
  declared floor is not fiction; it just had never been checked. Added
  an `msrv` CI job pinned to `dtolnay/rust-toolchain@1.91` (not
  `@stable` — the whole point is a floor that doesn't drift with
  whatever compiler ships on a given day, the same class of problem
  Review 192 §2 found from the other direction) running `cargo check`,
  not `test` — compiling on the floor is the question, and a full test
  run would double this job's cost for no extra signal.
  Separately (§2b, added after the task went live, audit E-06):
  `cargo-audit`'s own install step was `cargo install cargo-audit
  --quiet 2>/dev/null || true` — unpinned, so the gate's behaviour
  changes with whatever version resolves that day, and `|| true` masked
  an install failure, so a broken install would silently stop the audit
  from running instead of turning anything red. This became concrete
  2026-09-01, when a yanked `chacha20 0.10.0` correctly turned an
  unrelated commit's Security gate red (Task 034) — the gate was right
  to fire, but nothing about reaching that state was reproducible. Now
  `cargo install cargo-audit --version 0.22.2 --locked --quiet`, no
  `|| true`. Whether to also pin the other four `@stable` jobs is
  recorded as an explicit open question for the owner, not decided
  here, per the task's own instruction.
- **289 tests now run cross-platform that had only ever run on Linux
  (Task 032):** narrowing the Windows manual QA pass (Owner Task 003
  Part B) required knowing what CI already covered there, and counting
  found the `cross` job tested five targets while `orbok-search` (37),
  `orbok-models` (51), `orbok-extract` (30), `orbok-cache` (6),
  `orbok-embed` (6), and all but 13 of `orbok-workers`'s 172 tests had
  never executed off Linux — the same class of gap Task 014 closed, and
  larger than both of its cases combined. Added six new `cross` job
  steps: `orbok-cache` folded into the existing "test core crates" step
  (same shape as `orbok-core`/`orbok-db`/`orbok-fs`); `orbok-extract`,
  `orbok-models`, and `orbok-search` each get their own step, all `--lib
  --locked`; `orbok-embed` runs default-features only (the `tract`
  feature stays build-checked, not test-run, ubuntu-only in the release
  gate — a deliberate scope decision, not a silent skip); the two
  narrow `orbok-workers` filters (`model_lifecycle`,
  `abrupt_process_exit_at_each_durability_boundary_recovers_coherently`)
  are replaced by one full `--lib` run covering all 172, since running
  the narrow filters afterward would just re-execute a 13-test subset
  of what the full run already exercises. None of the six crates
  carried a structural cross-platform barrier: `lopdf`/`zip`
  (`orbok-extract`) and `rusqlite`'s `bundled` feature (`orbok-search`)
  are pure Rust or self-contained, with no system-library dependency to
  check. All 289 passed on first run on both Windows and macOS —
  reported plainly as a clean result, not evidence nothing needed
  checking; nothing was tuned to make it happen. `cross` job wall-clock
  impact measured and reported separately (review request 194 §5), since
  it can only be read from the run this change itself produces. Unblocks
  Owner Task 003 Part B: `orbok-search` running on Windows in CI lets
  B2.1/B2.2 drop from the Windows manual pass permanently — moved to
  the Linux-only list in
  `.git-exclude/evidence/owner-task-003-partb/MANUAL-QA-RESULT-TEMPLATE.md`
  §B (10 of 21 rows needing a manual Windows check drops to 8).
- **RFC-049 isolation suite now runs in CI:** the app binary's own test
  suite (`cargo test -p orbok --bin orbok --locked`) — previously exercised
  by no CI job at all — now runs natively on Linux, macOS, and Windows in
  the `cross` job, including the denial harness and a capability-gated
  bind-mount alias-detection test on Linux.
- **RFC-050:** added coverage for shared-catalog crash boundaries, iced
  smoke-test serialization, and the full serialized recovery lifecycle
  across abrupt-exit points.
- **RFC-051:** added an adversarial packaging suite (`scripts/package.test.sh`,
  22 assertions) covering untracked/ignored/dirty-tracked/symlinked content,
  executable-mode preservation, canonical `./` naming, duplicate detection,
  two-build byte-reproducibility, and a hand-tampered archive caught by the
  independent verifier acting alone. CI now runs this suite plus a real
  two-build hash comparison and the independent verifier against the actual
  release commit, replacing the old producer-trusts-itself grep check.
- **RFC-054:** added a unit-level test asserting a Standard-mode override
  never authorizes a path under the platform config directory, via the
  `RuntimePathProbe` access seam rather than a path-equality comparison
  (a path assertion alone cannot detect a stray read); and an integration
  test running the real `bootstrap::run_check` path against a temporary
  override directory, confirming settings.json is created there and that
  the platform config directory is never even created, not merely unused.
- **RFC-055:** added the five required cases — `for_app("orbok")` and
  `new()` measured (not reasoned) to resolve under the same platform
  configuration directory, strengthening to full path equality whenever
  the running process's own derived name happens to be `"orbok"`; Standard
  mode without an override failing closed with the remedy-naming error
  when the platform settings directory is absent; portable mode and
  Standard-mode-with-override both starting normally in that same
  situation; and two tests proving the narrowed portable alias check
  (RFC-055 §4.4) still rejects a data-directory alias when the settings
  directory is absent, so the narrowing can't regress into deleting the
  whole check. All five are driven through the `PlatformRuntimePaths`
  injection seam — none mutate process environment variables.
- **Task 009:** extracted the locale settings/catalog/OS-environment
  priority chain into a pure, directly testable `resolve_locale` function
  and added coverage at the priority-chain level — a default-constructed
  `OrbokSettings` resolves through to an injected OS-detected locale
  rather than stopping at the settings value, an explicit `"en"` setting
  still wins over a Japanese environment, and the catalog step still takes
  priority over the environment. Confirmed the new test actually catches
  the regression, not just that it passes today: reverted the one-word
  default back to `"en"` and confirmed it fails, then restored it. The
  existing OS-detection unit tests (`Locale::from_env_values` in
  `crates/ui/src/tests/i18n.rs`) proved parsing worked but could not fail
  when the startup chain never called them, which is exactly what
  shipped. Driven entirely through injected parameters, matching
  HANDOFF-055 §5 — no process environment variable mutation.
- **Task 010:** added `rfc048_batch_longest_padding_preserves_embeddings`
  (`crates/search/embed/src/tract_backend.rs`), `#[ignore]`d since it
  needs the real `multilingual-e5-small` model on disk. Loads the same
  ONNX model twice — once with the previous `Fixed(max_seq_len)` padding
  strategy, once with the new `BatchLongest` — via a new test-only
  `TractEmbeddingModel::load_with_padding_strategy` entry point, and
  asserts cosine similarity per vector across a mixed-length, Japanese-
  inclusive batch and a short-only batch (a much shorter `BatchLongest`
  pad length than the mixed batch, maximizing the chance of catching a
  regression). Every vector measured at cosine similarity 1.000000.
- **Task 013 Phase 2:** added
  `measure_scan_and_index_blocking_time_with_a_real_model`
  (`crates/app/src/bootstrap/tests/embedding_blocking_measurement.rs`),
  `#[ignore]`d for the same reason. Reuses the real production
  resolution/construction path (`resolve_model_dir` →
  `recommended_config_from_model_dir` → `create_embedding_model` →
  `run_pending` with a real `EmbeddingWorker`) without touching
  `crates/app/src/bootstrap/sources.rs` or `main.rs` — the measurement
  this test exists to take is exactly what decides whether that
  connection is safe to make, per Task 013 §5's explicit gate. Measured
  on the real model, 400 documents: 56.9s (142.2 ms/doc), extrapolating
  to ~51s–~12 minutes across the source sizes Task 013 §4's blocking-time
  table names — the gate fails, so nothing wires this into the shipped
  application yet.
- **Task 026:** closed a spawn-ordering race in
  `user_active_signal_defers_embedding_and_idle_resumes_it`
  (`crates/app/src/scheduler_host/tests.rs`), the cause of an intermittent
  Windows CI failure on `fa6ddf0` (a docs-only commit). `tokio::spawn`
  schedules a task, it does not run it — the signaller's first `try_send`
  was never guaranteed to land before `run_with_context`'s first poll, so
  on a contended runner the loop could drain an empty channel and dispatch
  embedding before any `UserActive` observation arrived. Fixed by queuing
  one observation synchronously, on the test thread, before either task
  is spawned. Verified deterministically, not by re-running: reproduced
  the race on purpose (loop spawned first, no synchronous send — 15/15
  failures), confirmed the fix holds under that same adversarial ordering
  (15/15 passes), then restored the natural ordering (10/10 passes) —
  correct because the fix is order-independent, not because it failed
  less often. `low_impact_survives_a_user_activity_interleaving_through_the_app`
  already sent its one observation synchronously before spawning the loop
  rather than through a spawned signaller task, so it was never subject
  to this race.

### Docs

- **RFC-059 Amendment 2, and the Slice 6 handoff.** Owner decisions of
  2026-09-13 recorded in the RFC: "Clear extracted text" erases the whole
  namespace on press (criterion 5 re-worded to say so); the four Safe-cleanup
  notices are per-action and none claims space freed; and the extraction-cache
  size bound — a constant with no reader since Review 215 — gets its one safe
  home, **scheduler idle**, as criterion 10 with both halves stated (trims once
  per transition to idle; evicts nothing while any index job is queued). §7's
  note corrected accordingly: not write-time, not in the cleanup action. The
  handoff (`rfcs/handoffs/HANDOFF-059-slice6-idle-time-cache-bound.md`) places
  the hook at the hosting loop's existing second-`None` branch and names the
  test to break deliberately. RFC-059 moves to `done/` when it lands.

- **RFC-060 Amendment 2: semantic search had never returned a candidate, and
  the amendment retires an audit finding.** `bootstrap/search.rs` built the
  hybrid searcher with `&config.model_name` — the compile-time constant
  `"multilingual-e5-small"` — while the embedding worker stores vectors under
  the catalog id from `ModelId::generate()`, and `list_active_for_scan` filters
  `WHERE e.model_id = ?1`. A constant and a generated id are never equal, so the
  exact scan matched **zero rows on every search, unconditionally**: hybrid
  search silently degraded to keyword-only after paying the full cost of loading
  the model and embedding the query. The 2026-09-01 external audit's feature
  matrix records `Dense vector search | Implemented (exact scan)`; it was not.

  **This retires the audit's P-04**, which weighed "≈ 30 MB allocated and copied
  per query" as a scaling ceiling — a cost never paid, on a scan returning
  nothing. RFC-023's exact-scan deferral is unaffected on its design argument,
  but Owner Task 003 Part A's "vector scan is 0.8 % of search cost" measured a
  scan over zero rows and no longer supports it. The regression guard is a
  `Semantic` match badge on at least one result, which cannot pass vacuously;
  RFC-058 §6's eight rows checked every visible property of a result and none
  asked whether the semantic half returned anything at all.

- **RFC-061 Amendment 2: `busy_timeout` was never unset — the correction to a
  claim that reached four documents from one grep.** RFC-061 §1, §2, §5,
  Amendment 1, `HANDOFF-061` §1, and the audit finding S-04 they derive from all
  state that no `busy_timeout` is set, so a contended write returns
  `SQLITE_BUSY` immediately rather than retrying. **False.**
  `rusqlite-0.39.0/src/inner_connection.rs:118` calls
  `sqlite3_busy_timeout(db, 5000)` unconditionally on every
  `Connection::open_with_flags`, and fails the open if it cannot — so contended
  writes have always waited up to five seconds. `PRAGMA busy_timeout` on a fresh
  catalog reports `5000`.

  Amendment 1's *measurements* stand (Linux 44.79 s against ≈ 43 s intrinsic;
  Windows censored at its own 300 s ceiling); its *explanation* loses half its
  mechanism. Slice 1's fix worked by collapsing fourteen connections to one
  `Arc<Catalog>`, not by adding a timeout that was already there — consistent
  with the post-fix Windows reading (~175–185 s, off the ceiling, still ≈ 4×
  Linux). The explicit `conn.busy_timeout(5 s)` line is kept and re-documented
  as making an inherited library default explicit rather than establishing it.
  The claim's origin is the test comment at `scheduler_host/tests.rs:1726`,
  now corrected in place. **Absence in your own source is not absence:** a grep
  answering "does orbok write this?" was read as "is this set?".

- Stale comments corrected in `crates/pipeline/workers/src/tests/v07_features.rs`
  and `crates/pipeline/extract/src/tests.rs`, both of which still described
  `pdf_location_quality_is_page_only` as present after Review 210 §3 deleted it.

- **RFC-062 has an implementation handoff, and the sweep its §9 Q2 asked for is
  done — it found a second edited migration.** `0001_baseline.sql` was edited
  semantically by `c54e89d` (the audit's finding). **`0003_scheduler.sql` was
  also edited after release**, by `7a9605c` (Task 034 §10), **comment-only**:
  five `--` lines replacing three, zero SQL statements changed. `0002`, `0004`
  and `0005` are clean; `0006` is not in any tag yet.

  The `0003` edit cannot affect any catalog — `migrations.rs` contains no hashing
  of any kind and `schema_migrations` records only `version`/`name`/`applied_at`,
  no content digest, so an applied migration is never re-read and its bytes never
  verified. It violates the append-only rule as literally written and nothing
  else. **But a byte-level CI gate would fail on today's tree**, which is a
  constraint §7's gate did not previously know it had: the handoff takes a
  shrink-only allowlist with one grandfathered entry over either a semantic
  "ignore comment-only diffs" gate (a judgement a shell script makes badly) or
  reverting a comment that was corrected because it was factually wrong.

  The handoff also carries a method warning, because the sweep produced two
  different wrong answers before a right one: `git rev-parse "$tag:$path"` prints
  its input to stdout and exits 0 when the path does not exist, and this
  project's shell parses unbraced `$t:path` as a parameter modifier. Brace it,
  check exit codes, and put a self-check in front of any sweep.

- **RFC-061 has an implementation handoff.** Five slices ordered by dependency
  rather than by RFC section: one shared `Arc<Catalog>` with `busy_timeout`
  first (it alone closes the broken serialization, the per-message migration
  probe, and **twelve `if let Ok(catalog)` silent-swallow sites — with no
  fallible open there is nothing to swallow**), then `bootstrap` returning
  `OrbokResult` because that is what makes failure-surfacing possible, then the
  surfacing itself, then one model per process, and moving work off the update
  thread last because it changes concurrency.

  **Re-measured against the tree rather than trusting the RFC's own numbers, and
  one had grown:** `open_catalog` call sites in `main.rs` went **13 → 14** since
  the audit, the new one added by Task 035's source-refresh wiring. The defect
  grows while it is described, because the shape invites it. `busy_timeout` is
  still zero in production — its single grep hit is a test comment.

  The handoff also records how to take acceptance criterion 9's reading: **fix
  the censored instrument first.** The latency test reads `elapsed()` *after* a
  `tokio::time::timeout(300s)` returns, so it reports ≈300 s by construction —
  and the uncensored shape already exists twelve lines above it in the same file,
  where the no-concurrency baseline drains to completion and simply prints
  elapsed with no timeout and no assertion.

- **RFC-060 Slice 1 has a handoff**, scoped to Amendment 1 §4a alone — two
  production lines and the tests that prove them — so a Critical can close
  without waiting on RFC-060 §12's open product question, which only bites at §6.
- **Amendment 1 §4a.2 corrected: it understated the defect by four call sites.**
  It read "`chunker.rs:65` hardcodes the document chunk's location quality". True,
  and not the whole thing. Five extractors write `LocationQuality` — `markdown.rs`
  and `text.rs` `Exact`, `html.rs` and `docx.rs` `Approximate`, `pdf.rs`
  `PageOnly` — and **the chunker reads it zero times**. All five of its
  `location_quality` values are bare literals chosen from how it chunked rather
  than what the source supports, and two of them (`:164`, `:202`) derive
  `location_kind` from the segment while hardcoding the quality beside it. There
  is no `LocationQuality` → `&'static str` conversion anywhere in the tree. PDF,
  DOCX and HTML all take `append_paragraph_chunks`, so every chunk they produce
  claims `"exact"`.

  **Which means Task 034 §5's interim snippet guard has never suppressed anything
  for those formats.** It returns `None` unless `location_quality == "exact"`, and
  nothing in the pipeline gives them a non-`"exact"` quality. Its test constructs
  a `ChunkRecord` with `"approximate"` *directly* — proving `load_snippet` honours
  the field, and nothing about whether the field is ever set that way. A guard
  whose precondition never occurs passed as a working guard, which is why
  RFC-058's row 6 fails with `"%PDF-1.5\n1 0 obj"` rather than an absent snippet.

- **RFC-060 Amendment 1: PDF text extraction returns nothing, and it reorders
  that RFC.** Found by RFC-058's end-to-end test on its first run and **absent
  from the 2026-09-01 external audit**. `crates/pipeline/extract/src/pdf.rs:116`
  calls `lopdf::Document::extract_text(&[*obj_id])` with each page's *object* ID;
  that function takes 1-based *page numbers*, resolved through `get_pages()`'s
  `page_number → object_id` map. Measured on a three-page PDF whose page objects
  land at 5/7/9 because font, resources and content streams are allocated first
  — as any real writer does — **every page extracts empty**, and the file is then
  reported `PossiblyScannedPdf`. Object ID equals page number only for hand-built
  minimal fixtures. **PDF is one of seven advertised formats and is effectively
  non-functional on real files.** The fix is one line: `page_num` is computed at
  `pdf.rs:106` and never used for extraction.

  It survived because `pdf_extractor_extracts_text_from_valid_pdf`'s own comment
  says it *"May or may not extract text… doesn't panic, returns Ok"* — accepting
  either outcome, so total failure and a benign `lopdf` version difference are
  indistinguishable to it. Nothing ran a real PDF through extract → cache → chunk
  until RFC-058's row 6.

  **It reorders RFC-060.** §6 plans to render non-`Lines` snippets from the cached
  `ExtractOutput` segments; for real PDFs those segments are empty, so the plan
  rested on a cache with no content for the format it exists to fix. The
  extraction fix goes first. A new acceptance criterion 0 requires a fixture whose
  page objects are deliberately *not* numbered 1/2/3 — RFC-058's row 6 uses one
  that is, documented there as a workaround, and such a fixture cannot detect this.

  Amendment 1 also records `chunker.rs:65` hardcoding `location_quality: "exact"`
  on the whole-file document chunk while deriving its `location_kind` — so Task
  034's interim snippet guard never fires for what is typically the rank-1 result,
  and a real PDF's top hit renders `"%PDF-1.5\n1 0 obj"` rather than nothing.

  `ROADMAP.md`'s blocker list gains row 3a and marks the Japanese-ranking half of
  row 3 closed.

- **RFC-058 has an implementation handoff** (`rfcs/handoffs/HANDOFF-058-…`), the
  first for any of the six RFCs the 2026-09-01 audit opened. It records that the
  board moved under the RFC: §6 was drafted when all eight of its assertions
  described live defects, and three have since changed — row 1 was built by Task
  035, rows 7 and 8 were fixed by Task 034, and rows 2–6 are RFC-060's. So the
  assertions split three ways. Already-fixed rows are proven by **mutation**
  (revert the fix, watch the assertion go red) rather than by the RFC's
  observe-it-failing rule, which is no longer executable for them. Rows waiting
  on RFC-060 are written now under `#[should_panic]` with the expected message
  rather than `#[ignore]` — so they still run on all three platforms, and so a
  wrapper cannot outlive its defect silently, which is how `ROADMAP.md`'s debt
  register records RFC-050's durability guarantees stopped being verified.
  §8 turns out to be already satisfied and better than it asked: Task 035 placed
  the tests in `--bin orbok`, which CI runs on Linux, macOS and Windows, where
  §8 had proposed a Linux-only release-gate step.
- **RFC-058 §7 miscounted a file it names.** It read "10 queries × 3 runs = 30
  samples"; `crates/bench/src/queries.rs` holds **nine**, so the real figure is
  **27**. Taken from the audit and never checked. The conclusion is unchanged —
  a p99 over 27 samples is still the maximum observation — but corrected rather
  than left as close enough.
- **`rfcs/handoffs/README.md` was stale.** Handoffs 054–057 existed on disk and
  were missing from its index, and its closing note still described RFC-049–052
  as unresolved blockers, all four having shipped since. Both corrected, and the
  note now records that RFC-048's gate should not be re-measured until RFC-058 §7
  lands.

- **Recorded two things Review 207 surfaced, neither scheduled as work.**
  (1) `rfcs/closures/LEGACY-ALLOWLIST.txt`'s header now says *how* the list
  shrinks — not by a backfill campaign (the option RFC-063 §12 Q4 rejected) but
  by intent, when an allowlisted RFC comes up for any reason: write its closure
  record then rather than answering the question and moving on. RFC-043 is the
  worked example, and the header says so: seven of its user-facing strings were
  found to render nowhere while its criteria 11 and 12 are about exactly that
  copy, and the allowlist is why nobody had looked.
  (2) `ROADMAP.md`'s debt register records that **100 of 290 `MessageKey`s are
  referenced nowhere outside `crates/ui/src/i18n/`**, with a one-command
  reproduction. Mostly RFC-041's narrowing and browse-around copy, written in
  full in both locales with only the rendering missing. Deliberately **not** a
  gate: ~100 would fail today and most become reachable when RFC-060 §7 lands.
  It is noted because `check-i18n-literals.sh` guarantees every key has both
  translations and nothing guarantees a key is ever *used* — so complete,
  translated copy for a feature that does not exist passes green.

- **Two model-download messages shortened and de-subjected**, on the owner's
  reading that they answer a *risk* question — local storage and privacy — so
  the reassurance should be the whole message rather than its second clause.
  `ModelNeedsDownload` becomes "Only the missing files are downloaded." /
  「不足しているファイルのみダウンロードします。」 and `ModelRepairingFiles`
  becomes "Only the files needing repair are downloaded." /
  「修復が必要なファイルのみダウンロードします。」 — each roughly half its prior
  length, with the state carried by the relative clause instead of a leading
  sentence. The subject "orbok" is dropped from both. Note the rule this
  follows, since "orbok" remains the subject of twenty other English strings:
  drop it where a sentence **limits scope** and the actor is already established
  by the screen; keep it where the sentence **names an actor**, as
  `PrivacyModelDownloadNote` ("orbok downloads the model, but your documents are
  not uploaded.") does deliberately.

- **A fourth "search helper" synonym, found by the reviewer, not the sweep
  (Review 206 §3).** Task 042's own catalog sweep answered its own question
  ("anything the sweep found that §2 missed?") with two things that were not
  it: after that task shipped, `WizardTitleReady` said "Search by meaning is
  ready" while `ModelAlreadyReady` still said "Better search is ready." —
  "better search" was the fourth vocabulary for the same capability, sitting
  in a key the sweep's `search helper`/`検索ヘルパー` grep could never have
  found because it never used either forbidden phrase. Fixed: `ModelAlreadyReady`
  now reads the same as `WizardTitleReady` in both locales — a deliberate
  literal duplicate, not an oversight, since both name the identical outcome.
  `ModelDownloadingBetterSearch` had the same defect the other way — an
  **artifact** action ("downloading a model") named with a **capability**
  phrase — fixed to "Downloading model"/「モデルをダウンロード中」, reusing
  `WizardDownloadProgress`'s own established phrasing, and renamed to
  `ModelDownloadInProgress` since the old name embedded the retired term in
  code, not just copy (three references, all internal to `i18n.rs`/`en.rs`/
  `ja.rs`, so free to rename). **Neither string is currently reachable from
  any view** — confirmed by grep across the whole workspace for
  `MessageKey::ModelAlreadyReady`/`ModelDownloadInProgress` and five sibling
  RFC-043 keys (`ModelCheckingFiles`, `ModelNeedsDownload`,
  `ModelRepairingFiles`, `ModelBasicSearchAvailable`, `ModelFilesStayLocal`):
  zero hits outside the i18n files themselves. The duplicate does not
  currently render to a user, but the catalog is the thing the one-vocabulary
  rule governs, and dead code is not an exemption from it.
- **One vocabulary for search by meaning, not two (Task 042, owner decision on
  Review 205 §5).** "Search helper" was doing duty for two different things:
  a capability ("search by meaning") and a noun for the model artifact
  ("Checking search helper…", "Some search helper files…"). Split by which
  each of the nine sites actually meant: capability sites now say "Search by
  meaning"/"Search by meaning is ready"; artifact sites reuse "model" — a
  word already used freely elsewhere in the catalog (`ModelsTitle`, "the
  model folder", "the model provider") and not on the forbidden-terms list.
  Both locales; `ModelsKeywordOnlyHint`'s Japanese sentence, which bridges
  both phrasings in one line (Review 205 §5's example of the catalog's best
  copy), keeps that property with "モデル" replacing "検索ヘルパー". The
  exhaustive guard (Task 041) still passes but cannot certify this kind of
  change — it forbids jargon, not incoherence — so its own doc comment
  says so rather than being cited as evidence.
- **Plain-language copy fixed; the test meant to guard it made exhaustive
  (Task 041, RFC-041 §8.2/§25 criterion 8, RFC-045 §22 criterion 12).**
  `default_ui_copy_avoids_forbidden_terms` and
  `default_ui_copy_avoids_forbidden_technical_terms` each checked a
  hand-curated array of keys — and RFC-041's own acceptance evidence for
  "default UI avoids forbidden terms" turned out to omit exactly the keys
  that violated the rule (Review 201 §5(b), Review 202 §6). Replaced with
  one test, exhaustive over every `MessageKey` in both locales, with an
  explicit, individually-justified exemption list (one entry: model
  *provenance* metadata's "Source" label, a different sense of the word).
  Confirmed failing first — 28 violations, not the 3 previously known,
  across 15 keys in both locales — then fixed: `SearchAddSource` → "Add
  folder"/「フォルダーを追加」, `SearchNoSourcesBody` and
  `SearchSnippetUnavailable` dropped "index"/"source" entirely, and a
  dozen more (health-cell/badge/wizard/storage/settings copy) brought in
  line with vocabulary this catalog had already established elsewhere for
  the same concepts (`SourceStateReady` → "Ready", `SourceStateNeedsUpdate`
  → "Needs update", "search helper" for the embedding model) rather than
  inventing new phrasing. RFC-041's and RFC-045's own notes updated to
  record criterion 8/12 as met; RFC-045's closure record's criterion 12
  entry moved out of "criteria not met."

- **RFC-061 Amendment 1 corrected: the Windows figure is a lower bound, not a
  measurement.** The amendment reported `300.04 s` and concluded "Windows pays
  ≈ 570 %". The test sets `overall_start`, wraps the work in
  `tokio::time::timeout(300 s)`, and reads `elapsed()` *after* the timeout
  returns — so on timeout the total is `≈ 300 s` **by construction**, and the
  instrument cannot report any value above its own budget. Two independent
  Windows runs two days apart on different commits reported **300.0358954 s** and
  **300.037572 s** — two milliseconds apart, which is a ceiling rather than
  variance. What is established is that Linux pays ≈ 4 % over intrinsic cost and
  Windows pays **≥ 570 %**; how much worse is unknown. The budget's own history
  now reads differently too: ~45 s → 120 s → 300 s was not three unlucky runs but
  the same result censored at three ceilings, and the failure has been called a
  flake three times since. Acceptance criterion 9 gains the consequence: the
  instrument must be uncensored before it can measure whether §5 helped, rather
  than only whether it crossed 300 s.

- **RFC-061's acceptance criterion 9 re-drafted from a threshold into a
  measurement.** It read "drops materially toward the Linux figure", which is a
  threshold on a shared-CI-runner timing — and this project has watched that
  exact shape get widened three times on the very budget in question
  (~45 s → 120 s → 300 s, now failing at 300.04 s). It now requires only that
  the number be taken on all three platforms and recorded against §2a's
  pre-fix baseline. If the Windows figure drops toward Linux, §2a's hypothesis
  is confirmed; if it does not, the cost lies somewhere other than catalog
  contention, which matters more rather than less, because §4 defers parallel
  indexing until that is understood.
- **`ROADMAP.md`'s technical-debt register recorded a closed item as open.** Its
  MSRV entry still read *"declared and never measured"* and *"every CI job on
  `dtolnay/rust-toolchain@stable`"* — both false since Task 036 landed. Corrected,
  including the reason the declared 1.91 floor turned out to be sound rather than
  rotten (RFC-053's `rusqlite 0.39` pin keeps `libsqlite3-sys` at 0.37.0, off the
  0.38.x line that carries an unmeasured 1.95 floor). The remaining half — three
  of the four `@stable` gate jobs — is routed as dev-team Task 039.

- **Three of the four `@stable` CI gate jobs are now pinned (Task 039,
  Task 036 §3, audit D-04/E-06).** `fast`, `security`, and `cross` use
  `dtolnay/rust-toolchain@1.98.1`; `release` stays `@stable` deliberately
  — its "strict clippy" step is the only lint pass across the whole
  workspace with `--all-targets`, and surfacing a new lint the day it
  ships is the entire reason to keep one job unpinned. RFC-053 had already
  measured this workspace's actual MSRV risk as low, so pinning trades
  away little. The bump obligation is written down, not left implicit:
  `docs/src/maintainers/release_readiness.md`'s packaging checklist now
  names it as the release manager's job at each release.

- **`done/` now mechanically requires a closure record (Task 038, RFC-063
  §6).** `scripts/check-rfc-lifecycle.sh` refuses an `rfcs/done/NNN-slug.md`
  with no matching `rfcs/closures/NNN-slug.md` naming every one of its
  RFC's acceptance criteria, unless the id is on a shrink-only legacy
  allowlist (`rfcs/closures/LEGACY-ALLOWLIST.txt`, 47 entries — every
  `done/` RFC that predates the requirement) that can only lose ids, never
  gain them: the staged id set is checked against `HEAD`'s committed set on
  every commit, forever, not against an earlier ancestor. Writing RFC-041's
  record surfaced six more unmet criteria than RFC-063 §7 had named — its
  Narrow and Browse Around UI does not render at all, not merely fail to
  apply — so it returned to `accepted/` rather than getting a record;
  RFC-045 got its first real one, with three unmet criteria (folder scope
  never reaches the query at all; leaked "source"/"index" copy) instead of
  the one previously recorded. Two real bugs in the gate itself were found
  by its own self-test, not after: a check that broke every pre-existing
  fixture assertion until the fixture was pre-exempted from its very first
  commit, and a `comm`/`sort -n` lexicographic-vs-numeric sort mismatch
  that would have silently broken criterion-coverage checking for any RFC
  with 10+ criteria, caught only because the self-test exercised RFC-045's
  real 13-criterion record.

- **RFC-010 (reranking) is no longer a false claim: parked, not deleted
  (Task 040, RFC-060 §8).** `Status: Implemented (v0.4.0)` claimed a
  cross-encoder that never existed — the only implementation,
  `MockReranker`, scored candidates by passage *length*, and its one
  integration point, `HybridSearchService::with_reranker`, had no
  production caller. Decided: keep the *contract*, delete the *wiring*.
  `hybrid.rs`'s `with_reranker`/`reranker` field/`rerank_results` are
  gone, along with a known bug they carried (`enrich_many` truncated to
  `limit` *before* reranking, so a reranker could never have reached
  fusion ranks 21-50 — the exact headroom `Limits::fusion_n = 50` reserves
  for one, kept, now with a comment naming why). `CrossEncoderReranker`
  stays in `orbok-models` as the documented insertion point, its doc
  comment rewritten plainly (follows `plugin.rs`'s module doc, which the
  external audit singled out as honest where the RFC index was not).
  `MockReranker` is `#[cfg(test)]` now, not `pub` — it lost its only
  cross-crate consumer (`orbok-workers`'s two tests exercising the deleted
  integration) along with the wiring; confirmed absent from the real
  `orbok` binary (`strings`/`nm`, zero occurrences), not just assumed.
  RFC-010 → `rfcs/proposed/`, with a parked note whose reopen condition is
  concrete: the p99 search-latency gate met with one embedding model — a
  second model before the first is fast is the wrong order. Search results
  are byte-identical before and after (the full workspace test suite's
  pass count moved by exactly the two deleted reranker-integration tests,
  nothing else). Also corrected: five stale capability claims in
  `docs/src/users/` repeating the reranking claim or its neighbors
  (`features.md`, `models.md` ×2, `storage.md`), plus one unrelated
  staleness found in the same sweep — `faq.md` still described the manual-
  rescan gap Task 035 closed, in the future tense ("being wired") for
  work that had already shipped.

- **RFC-037 is the first RFC to enter `done/` under RFC-063's evidence
  requirement.** Its closure record (`rfcs/closures/037-…`) records, per
  acceptance criterion, what was run and what was observed, plus a substantive
  "criteria not met" section: §10.3 automatic refresh remains deferred (RFC-037's
  own deferral, criterion 9), and §19's data model specifies a 7-variant
  persisted `SourceState` where the implementation persists 5 and derives
  `Preparing`/`NeedsUpdate` at render time — a deliberate deviation, since
  persisting a queue-derived fact is denormalization that can go stale. RFC-037
  §19 carries a matching amendment note.
- **RFC-061 Amendment 1: the cost of the unserialized catalog is now measured.**
  A Windows CI failure in `search_latency_while_background_indexing_is_running`
  — captured verbatim before re-running — turned out to be the measurement that
  test was written to produce. On identical work (300 files, ~144 ms/document
  simulated embedding, intrinsic serial cost ≈ 43 s, concurrent search sampled
  every 10 ms): **Linux 44.79 s, Windows 300.04 s** — ≈ 4 % versus ≈ 570 % over
  intrinsic. Searches are *faster* on Windows (11.9 ms vs 49.9 ms avg); there are
  15× more of them because indexing takes 6.7× longer, so it is indexing being
  starved, not search. The test's own budget had already been raised twice
  against this signal (~45 s → 120 s → 300 s). Recorded as the pre-fix baseline
  for RFC-061 §5 (one shared `Arc<Catalog>` plus `busy_timeout`).

- **RFC-058 through RFC-063 accepted (2026-09-02), and RFC-063's dispositions
  applied to the RFC record.** RFC-063 found that **nine RFCs in `rfcs/done/`
  carried `Status: Implemented` while making a false claim about the product**,
  because RFC-000's `Implemented` transition requires no evidence and names no
  verifier — it is the only consequential claim in this project that a file move
  can complete. Of the 55 RFCs then in `done/`, the 11 that had a review of their
  own all held; all 9 false ones were among the 44 that did not. Applied:
  RFC-023/024/025/028 moved to `proposed/` with parked notes and the condition
  that would reopen each (nothing shipped for any of them); RFC-037/038 moved to
  `accepted/` (the design shipped, the wiring did not); RFC-041/045 stay in
  `done/` with an explicit deferred note naming the unmet criterion, per
  RFC-000's granularity clause. **RFC-010 is deliberately left in `done/` with a
  known-false status** pending RFC-060 §8's decision on whether a reranker is
  implemented or the claim removed — moving it would authorize building a second
  model pipeline. `done/` went 55 → 49.
- **No new RFC lifecycle folder or state was added.** An earlier draft of RFC-063
  proposed a sixth `deferred/` folder; it was withdrawn on the project owner's
  objection. RFC-000's "silent withdrawal" anti-pattern names *silence* as the
  harm, not duration, and these RFCs state their own deferral in their own text —
  so `proposed/` with an explicit parked note is both accurate and sufficient.
  RFC-000 stands as written and the 5-folder variant adopted 2026-08-04 is
  unchanged.

- **Corrected five capability claims in `README.md` that the code does not
  support**, found by an independent architecture audit on 2026-09-01 and
  verified against the tree before correcting. Two were privacy claims. The
  README previously stated that full extracted text is not stored permanently
  (the extraction cache holds it with no TTL and no size bound, and *Reset
  catalog* does not clear it), that the ephemeral cache is LRU-evicted (no LRU
  is configured for any namespace), that reranking is available (the only
  `CrossEncoderReranker` is a mock that scores by passage length, with no
  production caller), that switching embedding models marks existing vectors
  stale and queues a rebuild (neither happens), and that the backend never reads
  arbitrary filesystem paths (snippet loading opens files without the RFC-003
  guard). Each claim is now stated as it actually behaves, with the RFC that
  restores it named inline. See `rfcs/proposed/059-*` and `060-*`.
- Corrected three `docs/src/users/faq.md` entries: two described controls that
  do not exist (deleting the vector index; triggering a rescan from the Indexing
  view — orbok does not re-scan a registered folder after its first scan at all),
  and one overstated Japanese normalization. Added `benchmark_report.md` and
  `dep_audit.md` to `docs/src/SUMMARY.md`; both existed on disk and were
  unreachable from the built book.
- Corrected `normalize_query`'s doc comment in
  `crates/search/engine/src/multilingual.rs`, which claimed NFKC normalization
  and lowercasing. Neither was ever implemented: three fullwidth ranges are
  mapped, half-width katakana is untouched, and no case folding is performed.
- Opened RFC-058 through RFC-063 as the audit's design output, and rewrote
  `ROADMAP.md`'s forward plan against a corrected blocker list. RFC-063 records
  the structural finding: **nine RFCs in `rfcs/done/` carry
  `Status: Implemented` while making a false claim about the product**, because
  RFC-000's `Implemented` transition requires no evidence and names no verifier.
  Of the 55 RFCs in `done/`, the 11 that had a review of their own all hold; all
  9 false ones are among the 44 that did not. Until RFC-063 is decided,
  `rfcs/README.md` overstates the shipped feature set.

- Documented the RFC-049 `ORBOK_DATA_DIR`/`--portable` precedence rules
  (including the frozen startup anchor and the no-fallback-on-failure
  behavior) and the diagnostics/redaction wording distinction between the
  interactive portable-mode warning and `orbok --check`'s output, in
  `docs/src/users/quick_start.md`, `docs/src/intermediate/settings.md`, and
  `docs/src/maintainers/development.md`.
- Documented the RFC-049 isolation/denial test suite and corrected the CI
  gate list to include it, in `docs/src/maintainers/testing.md` and
  `docs/src/maintainers/release_readiness.md`.
- Updated the stated Rust requirement (`1.85+` → `1.91+`) in `README.md`,
  `docs/src/maintainers/development.md`, and
  `docs/src/users/quick_start.md`; recorded the RFC-053 rusqlite/localcache
  line moves and the measured-MSRV toolchain walk in
  `docs/src/maintainers/dep_audit.md`; appended a supersession note to
  RFC-002 §16 rather than rewriting its history, since the one-
  `libsqlite3-sys`-per-graph rule it states is unchanged and only the
  pinned version differs.
- Updated `docs/src/maintainers/development.md` and
  `docs/src/maintainers/release_readiness.md` for RFC-051: `Cargo.lock` is
  now listed as required-present in the release archive (previously listed
  as forbidden); `scripts/package.sh`'s producer/verifier split and
  `scripts/verify-release-archive.sh` are documented with what each checks
  and why; the packaging checklist gained the reproducibility and
  independent-verification items RFC-051 requires.
- Updated `docs/src/users/quick_start.md` and
  `docs/src/intermediate/settings.md` for RFC-054: the data-directory table
  now lists the platform config (settings) path alongside the data path,
  and both docs state that `ORBOK_DATA_DIR` relocates the whole profile,
  not just the data directory.
- Documented RFC-055's fail-closed behavior in
  `docs/src/intermediate/settings.md`: what happens when the platform
  configuration directory cannot be resolved, and that only unoverridden
  standard mode is affected — portable mode and standard mode with
  `ORBOK_DATA_DIR` both start normally.
- Updated `docs/src/intermediate/settings.md`'s `ui.locale` row for
  Task 009: values now list `auto` alongside `en`/`ja`, and the default
  reads `auto` rather than `en`.

---

## [0.24.0] — 2026-07-13 — v1.0.0 Readiness Evidence and Benchmark Diagnostics

Release-readiness checkpoint after v0.23.0. This release tightens the
repository-verifiable gate story, adds v1.0.0 evidence collection structure,
and instruments the real-model benchmark path so performance recovery can
follow measured bottlenecks. v1.0.0 is still not released; it remains gated on
passing real-model benchmark thresholds, manual QA, and explicit project-owner
confirmation.

### Added

- **v1.0.0 readiness ledger:** added maintainer evidence templates for the
  remaining real-model benchmark, manual QA, release publication, and owner
  decision evidence.
- **Real-model benchmark guard:** `orbok-bench` now supports
  `--expect-mode hybrid-real-model`, preventing keyword-only runs from
  accidentally satisfying the real-model evidence slot.
- **Benchmark model evidence:** benchmark JSON and Markdown now record
  non-secret model identity (`model_id`, name, version, and dimension) when a
  real embedding model is used.
- **Benchmark timing diagnostics:** benchmark results now include structured
  `timing_ms` evidence for corpus generation, extraction/chunking/keyword
  indexing, model load, document embedding, query embedding, vector scan,
  fusion, enrichment, rerank, and total search latency.
- **RFC-047 / RFC-048 readiness trail:** added proposed RFCs and handoffs for
  v1.0.0 RC evidence collection and real-model performance recovery.

### Changed

- **CI release gate coverage:** aligned CI release jobs with the documented
  blocking gates, including strict clippy, workspace library tests, fresh
  headless `--check`, `tract` feature matrix, RFC lifecycle integrity, strict
  audit, version/lockfile coherence, and archive checks.
- **Release documentation:** refreshed package names, command names, format
  commands, audit commands, and roadmap wording so maintainer docs match the
  current release-gate practice.
- **Audit baseline:** documented the new `rustybuzz` unmaintained-status waiver
  after confirming it is a transitive GUI rendering dependency with no newer
  crate version available.
- **RFC lifecycle automation:** extended lifecycle checks to cover proposed RFC
  index rows as well as implemented and archived RFCs.
- **Readiness wording:** clarified historical RFC and `tract` finding wording
  so current v1.0.0 status is not confused with older roadmap milestones.

### Fixed

- **Real-model benchmark model registration:** fixed a foreign-key failure by
  registering the loaded benchmark embedding model before writing embeddings.

### Tests

- 0.24.0 release-prep evidence is recorded in
  `.git-exclude/review-request/051-v0.24.0-release-prep.md`.

---

## [0.23.0] — 2026-07-11 — Release Gate and Real Embedding Hardening

Release-readiness stabilization after RFC-046. This release recovers and
promotes the real ONNX embedding feature path, makes the automated release gate
story reproducible, and refreshes benchmark evidence. v1.0.0 is still not
released; it remains gated on project-owner confirmation, manual QA, and real
local model artifact validation.

### Added

- **Real `tract` embedding inference:** `orbok-embed --features tract` now uses
  `tokenizer.json`, runs the ONNX graph with `tract`, supports the recommended
  transformer input tensors, mean-pools token output when needed, checks output
  dimensions, and L2-normalizes embeddings.
- **Feature-matrix gate:** `cargo check -p orbok-embed --features tract` is now
  documented as a blocking release gate for the workspace's only declared
  package feature.
- **Fresh headless backend gate:** `ORBOK_DATA_DIR=<fresh-temp-dir> cargo run -p
  orbok -- --check` is now documented as a blocking release gate and the
  maintainer guide removes the scratch directory before running it.
- **Strict audit baseline:** `cargo audit --deny warnings` is now the documented
  supply-chain gate, with explicit waiver rationale in `.cargo/audit.toml` and
  `docs/src/maintainers/dep_audit.md`.

### Changed

- **Release gates:** strict clippy (`cargo clippy --workspace --all-targets -- -D warnings`),
  workspace library tests, feature-matrix checks, fresh headless checks, strict
  audit, RFC lifecycle checks, version/lockfile coherence, and archive checks
  are now aligned across maintainer docs.
- **Benchmark evidence:** the executable benchmark path now produces release
  JSON/Markdown output. The latest 1,000-document release-mode keyword-only
  run reports p99 149.79 ms, recall@5 87.5%, and indexing throughput 1,027.7
  files/s, meeting the documented keyword-only readiness thresholds.
- **Model metadata:** active `multilingual-e5-small` metadata now matches the
  current model artifact shape: MIT license, approximately 490 MB, 94
  languages, and both `onnx/model.onnx` and `tokenizer.json`.
- **`cargo-deny` policy:** kept advisory/deferred. The docs now state that it
  should not become blocking until the project records license, source,
  advisory-waiver, duplicate-version, and maintenance policy rationale.

### Fixed

- **`tract` feature build:** updated the retained runnable model type to the
  current `tract-core` 0.23 API (`Arc<TypedSimplePlan>`), resolving the
  pre-existing `SimplePlan` feature-build failure.
- **Keyword search p99:** capped keyword-only Auto candidates when no embedding
  model is configured, preserved explicit reranker behavior, routed long Auto
  keyword queries through a safe anchor phrase, batched chunk metadata
  enrichment, and added rowid indexes for contentless FTS joins.
- **Release archive hygiene:** packaging now creates temporary archives inside
  `dist/`, is compatible with `set -o pipefail`, and excludes `.git-exclude/`,
  `.agents/`, `.codex/`, `target/`, `dist/`, `docs/book/`, `.git/`, and
  `Cargo.lock`.
- **i18n test determinism:** locale environment tests no longer race under
  parallel `cargo test --workspace --lib`.

### Tests

- Fresh release-prep gates for this package are recorded in
  `.git-exclude/review-request/020-v0.23.0-release-prep.md`.
- Previous 0.23.0 preparation packages observed green evidence for:
  `cargo test --workspace --lib`, strict clippy, the `tract` feature matrix,
  `cargo audit --deny warnings`, fresh `orbok --check`, and the 1,000-document
  release-mode benchmark gates.

---

## [0.22.0] — 2026-06-21 — Candle Backend Cleanup (RFC-046, Option B1)

Stabilization release. Removes the never-implemented Candle embedding
backend wiring from `orbok-embed`. The `candle_backend` module it referenced
has never existed in any release (v0.2–v0.21.0), so the `candle` feature
never compiled, and the dangling `mod` declaration broke workspace-level
`cargo fmt`. No shipped default behavior changes; the `tract` (ONNX) and
`Mock` backends are untouched.

### Changed / Removed

- **`orbok-embed`:** removed the `#[cfg(feature = "candle")] mod
  candle_backend;` declaration, the `candle` Cargo feature, and the optional
  `candle-core` / `candle-nn` dependencies. The `CandleCpu | CandleCuda`
  dispatch arm now returns an unconditional, stable error:
  `"Candle inference is not currently supported. Use the ONNX backend."`
  (no longer references rebuilding with a removed feature). Backend doc table
  and package description updated.
- **`orbok-models`:** `InferenceBackend::CandleCpu` / `CandleCuda` are
  **retained** for API stability (Option B1, not B2), with a doc tracking
  note pointing to RFC-046. Not `#[deprecated]`; a future backend-API RFC may
  revisit them.
- **Docs:** README semantic-search note, `architecture.md`, and `dep_audit.md`
  updated to drop Candle; the candle-core deferred-upgrade row removed.

### Fixed

- Workspace `cargo fmt` / `cargo fmt --check` now succeed. (Previously aborted
  on the missing `candle_backend.rs` module, since `rustfmt` walks `mod`
  declarations regardless of `#[cfg]`.)

### Tests

- `orbok-embed`: +1 (`candle_backends_return_not_supported_error` — asserts
  the stable error and that it does not reference a `--features` rebuild).
- Workspace total: **388 tests / 0 failures.**

### Documentation

- RFC-046 (`Accepted` → `Implemented (v0.22.0)`) moved `proposed/` → `done/`;
  decision §10 records Option B1.
- HANDOFF-046 added. RFC-021 annotated (not rewritten) re Candle's status as
  a feasibility criterion.
- New finding note `rfcs/appendices/FINDING-tract-feature-build.md` records a
  separate, pre-existing `--features tract` build issue (`SimplePlan`
  unresolved in `tract_backend.rs`), out of RFC-046's scope, for its own
  later investigation.

---

## [0.21.0] — 2026-06-21 — Search History and Reopen Recent Searches (RFC-042)

Local recent searches with "Search again" — no automatic result tabs.
Reopened searches restore the search words (and stored narrowing-choice
labels), then run again against current files. History is local-only,
clearable, and disabled by Strict privacy.

### Added

**Core types (`orbok-core::history`)**

- `SearchHistoryEntry` (id, search_text, filters, created_at, last_used_at,
  previous_result_count, locale) — stores *instructions*, never results
  (RFC-042 §7.1, §8.2).
- `StoredSearchFilter` — self-contained mirror of `ActiveFilter` so
  `orbok-core` stays free of an `orbok-search` dependency, plus the five
  storage-mirror enums (`StoredKindFilter`, `StoredChangedFilter`,
  `StoredReadyFilter`, `StoredSearchStyle`, `StoredLanguageFilter`).
  `folder_id()` / `label()` helpers for restore validity and display.
- `SearchHistoryId`, `SearchHistorySettings` (default `max_entries = 20`,
  `clear_when_privacy_strict = true`).
- `SearchHistoryEntry::accessible_label()` for screen-reader summaries
  (RFC-042 §15).

**Conversion (`orbok-search`)**

- `impl From<&ActiveFilter> for StoredSearchFilter` — maps each live filter
  variant + label to its stored mirror (correct dependency direction).

**Storage (`orbok-db`)**

- Migration `0004_search_history.sql` — `search_history` table (instructions
  + JSON filter labels; no snippets/embeddings/scores).
- `SearchHistoryRepository`: `upsert` (dedup on text+filters, refresh
  `last_used_at`/count, evict beyond `max_entries`, reject empty), `list`
  (newest first), `get`, `remove`, `clear`, `count`.

**UI (`orbok-ui`)**

- `SearchUiState` gains `history`, `history_panel_open`,
  `restoring_history_id` (RFC-042 §7.4).
- `AppState` gains `remember_recent_searches` and `confirm_clear_history`.
- 11 `Message` variants: open/close panel, `SearchAgain`,
  `RecentSearchRestored`, `RemoveRecentSearch`, ask/cancel/confirm clear,
  `RecentSearchesCleared`, `HistoryLoaded`, `ToggleRememberRecentSearches`.
- `recent_searches_panel` view: collapsed "Recent searches" button ↔ expanded
  list, each entry with a filter summary and "Search again"; "Clear recent
  searches" footer. No tabs (RFC-042 §5.2).
- Settings → Privacy: "Remember recent searches" toggle with local-only note,
  and a "Clear recent searches" control with inline confirmation (Cancel
  first, RFC-042 §11.6, §15).
- Two `UserNotice` variants: `RecentSearchesCleared`, `RecentSearchFilterDropped`.
- 18 i18n keys (En + Ja) covering all required RFC-042 §6.1 labels; forbidden
  vocabulary (§6.2) excluded and asserted in tests.

**App (`orbok` binary)**

- `history.rs`: record/load/get/remove/clear plus `restore_valid_filters`
  (drops folder filters whose source no longer exists — RFC-042 §9 step 3),
  all gated by `PrivacySettings::effective_recent_searches()` so Strict
  privacy disables history.
- `OrbokSettings::privacy_settings()` / `history_settings()` derivation.
- `SubmitSearch` records on success and refreshes the list; `SearchAgain`
  restores text + reruns against current files; clear/toggle wired with
  confirmation and notices; history loaded into state at startup.

### Tests

- `orbok-db`: +8 (dedup, max-entries eviction, empty rejection, clear, remove,
  get round-trip, serde round-trip, folder-filter validity).
- `orbok-search`: +4 (`From<&ActiveFilter>` variant/label mapping).
- `orbok-ui`: +9 (panel open/close, search-again restoring flow, clear
  confirmation, toggle-off clears, remove entry, forbidden-vocabulary copy,
  app-name copy).
- Workspace total: **387 tests / 0 failures**.

### Documentation

- RFC-042 moved `proposed/` → `done/`, Status `Implemented (v0.21.0)`.
  `rfcs/proposed/` is now empty — all RFCs through 045 are implemented.
- `rfcs/README.md`, `rfcs/handoffs/README.md`, `ROADMAP.md` updated.

---

## [0.20.1] — 2026-06-21 — Rename crate orbok-app → orbok

### Changed

- `crates/app/Cargo.toml`: package `name` changed from `orbok-app` to `orbok`.
  The compiled binary was already named `orbok` (via `[[bin]] name = "orbok"`);
  this aligns the crate package name with it so `cargo install orbok` works as
  expected and crates.io, docs.rs, and deps.rs badges all point to the right
  crate.
- Root `Cargo.toml`: workspace dependency key renamed `orbok-app` → `orbok`.
- `README.md`: crates.io, docs.rs, and deps.rs badge URLs updated to `orbok`.
- `docs/src/maintainers/architecture.md`: crate label updated.
- `docs/src/maintainers/release_readiness.md`: `-p orbok-app` → `-p orbok`.
- `docs/src/maintainers/testing.md`: `--exclude orbok-app` → `--exclude orbok`.
- All `// ... in orbok-app` / `` `orbok-app` `` references in `crates/**/*.rs`
  source comments updated to `orbok`.
- `crates/app/src/settings.rs`: resolved the open-question comment about binary
  naming — the crate package and binary are now both `orbok`.

No logic, API, or behaviour changes. No DB migrations. No new tests.

---

## [0.20.0] — 2026-06-21 — Search-in-Folder Flow and Friendly Folder Management (RFC-045)

### Added

**RFC-045: Search-in-Folder Flow and Friendly Folder Management.**

- `crates/ui/src/state/location.rs` — new module with:
  - `SearchFolderScope` (`FolderAndSubfolders` default / `FolderOnly`) with
    `includes_subfolders` helper; scope is a search-time restriction that never
    changes folder identity (RFC-045 §6.3).
  - `SearchLocation::Remembered { source_id, display_name, scope }` — P0
    variant; always backed by a remembered source record (RFC-045 §6.1, §13).
    `with_scope` returns a modified copy preserving folder identity.
    `source_id()` returns `Option<&SourceId>` so a future `Transient` variant
    (P1) can return `None` without a signature change.
  - `SearchLocationSummary` — compact entry for recent-folder chips (display
    name + source id).
  - `SearchLocationState { selected, recent_locations, picker_in_progress }` —
    defaults to no selection; `clear()` drops the location without touching the
    query; `set_scope()` applies the scope-change-in-place pattern.
  - All types are plain data (no iced imports), mirroring the `search` sibling.
- `AppState::search_location: SearchLocationState` — new field, default empty.
- `Message` variants (RFC-045 §17): `ChooseFolderRequested`,
  `FolderPickerCancelled`, `FolderPicked(PathBuf)`,
  `SearchLocationSelected(SearchLocation)`, `SearchLocationCleared`,
  `SearchScopeChanged(SearchFolderScope)`, `RecentFolderSelected(SourceId)`.
- `AppState::update` handles all seven variants: picker guard, neutral cancel,
  location commit + auto-search resume on `SearchLocationSelected`, chip clear,
  scope toggle, recent-chip promotion.
- `i18n::search_location_chip(locale, folder, scope)` — parameterized function
  producing "Documents and subfolders" / "Documents only" (En) and
  "Documents とサブフォルダー" / "Documents のみ" (Ja) — never the word
  "source" or "recursive" (RFC-045 §19.4).
- 5 new `MessageKey` variants (en + ja): `SearchInLabel`, `SearchChooseFolder`,
  `SearchScopeOnly`, `SearchScopeSubfolders`, `SearchRecentFoldersLabel`.
- `search_location_row` helper in `views.rs` renders the "Search in:" row:
  - No-selection state: passive `SearchInLabel / SearchChooseFolder` prompt.
  - Selected state: removable chip (`SearchLocationCleared`) + scope toggle
    (`SearchScopeChanged`) — progressive disclosure, no control shown until a
    folder is chosen.
- Recent-folder quick-select chip row below the location row: shown only when
  remembered folders exist and no location is selected (disappears on selection).
- `bootstrap::find_source_by_canonical_path` — reuse an existing source record
  rather than create a duplicate when the chosen folder path already exists in
  the catalog (RFC-045 §19.3).
- `orbok-app` `SubmitSearch` gate: if no location is selected, opens the OS
  folder picker via `rfd::AsyncFileDialog` as a non-blocking `iced::Task`
  (RFC-045 §19.0 — picker never called from view rendering). On picker return:
  reuse-or-create source → `SearchLocationSelected` → kick background scan →
  resume pending search (RFC-045 §8.1 "as soon as possible").
- 11 new tests in `tests/rfc045_location.rs` validating: default state (no
  selection, no recents), default scope (`FolderAndSubfolders`), chip labels in
  both locales, forbidden vocabulary ("source"/"recursive" absent from labels),
  scope-change preserves folder identity, clear preserves query text, recent
  summary fields.

### Changed

- Navigation and Sources view: "Sources" / "ソース" renamed to
  "Folders" / "フォルダー" (`NavSources`, `SourcesTitle`,
  `SourcesEmptyTitle`) — friendly user-facing copy throughout (RFC-045 §12,
  §19.4).
- `SubmitSearch` in `orbok-app` now gates on `search_location.has_selected()`
  before running the query; triggers the folder picker on first search when no
  location is set.

### Documentation

- `rfcs/done/045-…` — RFC-045 status updated to Implemented (v0.20.0); moved
  from `proposed/` to `done/`.
- `rfcs/README.md`, `rfcs/handoffs/README.md`, `ROADMAP.md` — RFC-045 reflected
  as shipped; RFC-042 remains the sole proposed RFC.
- Doc-sync (v0.19.0 carry-in, no code change): `ROADMAP.md` current-status
  section, `rfcs/README.md` contiguous Implemented table, `rfcs/handoffs/README.md`
  program-status labels — all updated to reflect the true v0.19.0 shipped state.

---

## [0.19.0] — 2026-06-21 — Phase 3: Model Readiness, Privacy Modes, Safe Diagnostics (RFC-043, RFC-039, RFC-040)

### Added

**RFC-043: Model Download Readiness and Bounded Concurrency.**

- `crates/search/models/src/readiness.rs` — `LocalFileStatus` (5 variants with
  `user_label`, `needs_work`), `FileReadiness`, `ModelReadiness` (4 variants),
  `ModelReadinessReport` (`files_needing_work`, `ready_count`, `total_count`),
  `check_model_readiness` — pure filesystem check, no network access, called at
  startup / before wizard / before download / after download / on retry.
- `crates/search/models/src/download_plan.rs` — `DownloadAction` (Skip /
  Download / Replace / Retry), `ModelFilePlan` with `.part` temp-file paths
  (RFC-043 §9.1 atomic write pattern), `DownloadPlan`, `build_download_plan`
  mapping readiness → action; `DEFAULT_MODEL_DOWNLOAD_CONCURRENCY = 2`
  (RFC-043 §11.1 bounded concurrency); progress types (`FileDownloadStatus`,
  `FileDownloadProgress`, `OverallDownloadProgress`);
  `FriendlyDownloadProblem` with 7 variants — all messages end with a period,
  avoid technical terms (RFC-043 §20).
- 10 RFC-043 i18n keys (en + ja): readiness states, download progress copy,
  failure messages — plain-language, no HTTP/TCP/DNS/URL terms.

**RFC-039: Privacy Modes and Local Data Visibility.**

- `crates/core/src/privacy.rs` — `PrivacyMode` (Standard / Strict / Portable /
  Diagnostics with `as_str`/`from_str` roundtrip, `allows_recent_searches`,
  `allows_snippet_persistence`, `allows_diagnostics_sensitive_optins`);
  `PrivacySettings` with `with_mode_applied` enforcing strict overrides and
  `effective_recent_searches` / `effective_snippet_persistence` helpers;
  `LocalDataCategory` (12 variants with plain-language `user_label` — no
  "cache/catalog/vector/fts"); `DiagnosticsPolicy` with `from_privacy` and
  `allows_sensitive_optins`.
- `OrbokSettings` extended with `privacy_mode`, `remember_recent_searches`,
  `persist_snippets`, `clear_temporary_previews_on_exit`.
- 19 RFC-039 i18n keys (en + ja): privacy mode descriptions, strict confirmation
  dialog, toggle labels — no technical terms, `orbok` throughout.
- `Message` variants: `SetPrivacyMode`, `PrivacySettingChanged`,
  `ClearTemporaryPreviews`.

**RFC-040: Safe Diagnostics and Redacted Support Bundle.**

- `crates/app/src/diagnostics.rs` — `DiagnosticsManifest` (records exactly what
  was included, defaults `redacted: true`), `DiagnosticsSectionKind` (11
  sections, each with a stable `filename`), `redact_text` engine (home
  directory, absolute paths → `<folder>/filename`, URL query strings → `?<redacted query>`),
  `collect_app_info`, `collect_platform_info`, `bundle_preview_text`.
  Never uploaded automatically; manual export only.
- `UserNotice` extended with `DiagnosticsFileCreated` (Info tone) and
  `DiagnosticsFileFailed` (Danger tone + retry action).
- `Message` variants: `DiagnosticsCreateBundle`, `DiagnosticsBundleCreated`,
  `DiagnosticsBundleFailed`, `DiagnosticsOptInChanged`.
- 13 RFC-040 i18n keys (en + ja): bundle preview, opt-in labels, result notices.

### Tests

- `orbok-models/src/rfc043_tests/rfc043_readiness.rs` — 8 tests: missing dir →
  NeedsDownload, complete valid files → Ready, `.part` → Partial, empty file →
  Invalid, ready count, label compliance, `needs_work` correctness.
- `orbok-models/src/rfc043_tests/rfc043_download_plan.rs` — 9 tests: skip ready,
  download missing, retry partial, replace invalid, concurrency ≤ 2, temp path
  `.part` suffix, friendly message technical-term compliance and punctuation.
- `orbok-core/src/tests.rs` extended — 10 RFC-039 tests: default mode, strict
  disables searches/snippets, strict `with_mode_applied` forces overrides,
  standard respects user choice, `PrivacyMode` roundtrip, `LocalDataCategory`
  label compliance, `DiagnosticsPolicy` strict restrictions.

**351 tests / 0 failures / 0 warnings.**

---

## [0.18.0] — 2026-06-21 — Phase 2: Search UX, Source Lifecycle, Result Trust (RFC-041, RFC-037, RFC-038)

### Added

**RFC-041: Search, Narrow Results, and Browse Around.**

- `crates/search/engine/src/filter.rs` — complete filter model: `ActiveFilter`,
  `KindFilter`, `ChangedFilter`, `ReadyFilter`, `SearchStyle`, `LanguageFilter`,
  `SuggestedFilter`, `extension_matches_kind`, `is_already_active`.
- `crates/ui/src/state/search.rs` — `SearchUiState` with `apply_suggested`,
  `remove_filter`, `clear_filters`; `ResultsStatus` (7 variants covering the
  full results lifecycle); `ResultTrustDisplay`.
- `SearchResultDisplay.trust` field added (RFC-038 integration).
- `AppState.search_ui: SearchUiState` added; `Message` extended with
  `ApplySuggestedFilter`, `RemoveFilter`, `ClearFilters`, `OpenMoreWays`,
  `CloseMoreWays`, `SearchInResultFolder`, `ShowNearbyFiles`, `ShowSimilarFiles`,
  `TrustRecoveryAction`.
- `update()` now syncs `query` ↔ `search_ui.text`, advances `results_status`
  through Searching → Ready / EmptyAfterSearch / EmptyAfterFiltering, and
  handles all new filter messages.
- `components::filter_chip` — narrowing chip with `×` active state.
- `components::result_trust_badge` — plain-text trust badge, returns `None`
  for Ready results to keep them uncluttered.
- 67 new i18n keys in `en.rs` and `ja.rs`: filter labels, trust badges,
  source lifecycle copy, recovery actions — all avoiding forbidden technical terms.

**RFC-037: Source Lifecycle, Refresh Policy, and Change Detection UX.**

- `crates/data/fs/src/source_lifecycle.rs` — `SourceState` (7 variants with
  `user_label`, `is_searchable`, `can_refresh`, `as_str`), `FileState` (8 variants
  with `user_label`, `from_catalog_status`), `FileFingerprint` (metadata change
  detection, no content-hash by default), `SourceCheckResult`, `check_source_path`.

**RFC-038: Result Freshness, Trust Badges, and Recovery Actions.**

- `crates/search/engine/src/result_trust.rs` — `ResultTrustState` (6 variants
  with `show_badge_by_default`), `ResultWarningSummary` (maps `ExtractWarning`
  from RFC-044), `ResultRecoveryAction` (6 actions), `SearchResultTrust` with
  `from_catalog` computing trust from file status + extraction warnings.
- `orbok-search` gains `orbok-extract` and `serde` as direct dependencies.

### Tests

- `orbok-search/src/tests/rfc041_filter.rs` — 12 tests: add/remove/clear,
  duplicate prevention, extension matching, label stability, copy compliance.
- `orbok-search/src/tests/rfc037_source_lifecycle.rs` — 14 tests: state labels,
  searchability, refresh eligibility, file status mapping, metadata change
  detection, missing folder, catalog string stability.
- `orbok-search/src/tests/rfc038_result_trust.rs` — 15 tests: all file status
  → trust state mappings, extraction warning → PartlyPrepared, badge display
  rules, recovery action coverage, copy compliance.
- `orbok-ui/src/tests/rfc041_search_state.rs` — 14 tests: `SearchUiState`
  operations, `AppState` message handling, results status transitions, copy
  compliance (forbidden terms, orbok/orbit naming).
- Existing `orbok-search/src/tests.rs` refactored into `tests/` subdir
  (Rust 2018+ style) with `rfc007_keyword.rs` as the first submodule.

**328 tests / 0 failures / 0 warnings.**

---

## [0.17.1] — 2026-06-21 — Crate manifest: readme attribute

### Changed

- Added `readme = "…/README.md"` to all 11 publishable crate manifests
  (`orbok-app`, `orbok-core`, `orbok-ui`, `orbok-cache`, `orbok-db`,
  `orbok-fs`, `orbok-extract`, `orbok-workers`, `orbok-embed`,
  `orbok-search`, `orbok-models`), placed immediately after `description`.
  Path is relative from each crate to the workspace root `README.md`
  (`../../README.md` for top-level crates, `../../../README.md` for
  nested crates). `orbok-bench` (`publish = false`) is unchanged.

---

## [0.17.0] — 2026-06-21 — RFC-036: Resource-Aware Indexing Scheduler and Backpressure

### Added

**RFC-036: Resource-Aware Indexing Scheduler and Backpressure.**

- **`Scheduler`** (`crates/pipeline/workers/src/scheduler/scheduler.rs`):
  production dispatch engine. `tick()` pops the next job respecting
  `ResourceMode`; `enqueue()` routes jobs to bounded queues with
  backpressure; `complete()`/`fail()` update catalog state and retry
  within `MAX_JOB_ATTEMPTS` (3); `pause()`/`resume()` persist job state
  to the catalog; `cancel_source()` removes all queued work for a removed
  folder; `drain_events()` returns `SchedulerEvent`s for the UI layer.

- **`WorkPriority`** (5 levels: `UserBlocking` → `Maintenance`): derived
  `Ord` so higher-priority jobs dispatch first; FIFO within equal priority.
  `JobKind::GenerateEmbedding` defaults to `LowBackground`;
  `JobKind::Cleanup`/`Repair` default to `Maintenance`.

- **`BoundedQueue` / `QueueSet`**: six typed bounded queues (scan, extract,
  chunk, keyword, embedding, maintenance) with capacity enforcement and
  backpressure events. `pop_next(ResourceMode::UserActive)` skips the
  embedding queue so search is never delayed (RFC-036 §9.2).

- **`ResourceMode`** (`Normal` / `UserActive` / `LowImpact` / `Paused`):
  `notify_user_active()` / `notify_user_idle()` transition modes and emit
  `SchedulerEvent`s; no duplicate events on repeated calls.

- **`SchedulerEvent`** channel: `JobQueued`, `JobStarted`, `JobCompleted`,
  `JobFailed`, `JobCancelled`, `QueueBackpressureApplied/Released`,
  `UserActivityDetected`, `ResourceModeChanged`, `PartialReadinessChanged`.

- **`SchedulerConfig`** (`SchedulerLimits` + `QueueCapacity`): conservative
  defaults (1 worker per queue; caps: scan 10k, extract 1k, embedding 2k).

- **DB migration 0003** (`0003_scheduler.sql`): adds `attempt_count`,
  `last_error_kind`, `paused_at` to `index_jobs`. Baseline updated to
  include `paused` and `waiting_for_dependency` in the `status` CHECK
  constraint.

- **`JobStatus::Paused` / `WaitingForDependency`**: new variants in
  `orbok-core::status` with stable catalog strings.

- **`OrbokError::BackpressureActive`**: typed error for full-queue rejections.

- **`IndexJobRepository::enqueue_with_priority`** / **`increment_attempt`** /
  **`count_indexed_files`**: new repo methods for RFC-036 persistence.

- **17 RFC-036 acceptance tests** in
  `crates/pipeline/workers/src/tests/rfc036_scheduler.rs`: priority
  ordering, FIFO within equal priority, capacity enforcement, embedding
  skip in `UserActive` mode, resource mode transitions, event emission,
  no-duplicate-event invariant, source cancellation across queues,
  `WorkPriority` `Ord` correctness, `JobKind` defaults, queue clear.

### Fixed

- `scripts/package.sh`: archive named `orbok-vX.Y.Z.tar.gz` (v prefix),
  writes via tmp file to avoid self-inclusion (was already fixed in v0.15.0
  but noted here for completeness).
- `chunker.rs`: removed needless `mut` on `flush` closure.
- DB baseline: `index_jobs.status` CHECK now includes all RFC-036 statuses.

**261 tests / 0 failures / 0 warnings in RFC-036 files.**

---

## [0.16.0] — 2026-06-21 — RFC-044: orbok-extract Production Hardening

### Changed

**RFC-044: `orbok-extract` Production Hardening and Boundary Cleanup.**

- **`ExtractLimits` / `ExtractContext`** (`types.rs`): new types carrying
  per-extraction resource limits (`max_file_bytes`, `max_extracted_chars`,
  `max_segments`, `max_pdf_pages`, `max_docx_xml_bytes`, `max_zip_entry_bytes`,
  `max_html_bytes`) with conservative defaults. All built-in extractors now
  implement `extract_with_context` and honor their format-specific limits.

- **`ExtractWarning`** (`types.rs`): structured warning enum added to
  `ExtractOutput.warnings` (serde `#[serde(default)]`, backward-compatible with
  cached payloads). Variants: `SomePagesUnreadable`, `PossiblyScannedPdf`,
  `SizeLimitReached`, `EncodingUnsupported`, `UnsupportedDocumentPart`,
  `ApproximateLocationOnly`, `MalformedContentRecovered`, `SomeContentSkipped`.

- **`LocationKind`** (`types.rs`): new enum on `ExtractedSegment.location_kind`
  distinguishing `Lines` / `Pages` / `Paragraphs` / `Blocks` / `Unknown`. Each
  extractor sets the correct kind: text+markdown → Lines, PDF → Pages, DOCX →
  Paragraphs, HTML → Blocks. The UI must not label pages as "line N".

- **`ErrorCategory::ParserPanic`** (`orbok-core`): new variant with stable
  catalog string `"parser_panic"` for panics caught by the isolation wrapper.

- **`ExtractorRegistry::extract_safely`** (`registry.rs`): production entry
  point. Wraps every extractor call in `std::panic::catch_unwind`; a parser
  panic returns `ErrorCategory::ParserPanic` instead of crashing the worker.
  `ExtractorRegistry::extract` now delegates to `extract_safely`. Added
  `ExtractorRegistry::new_with` constructor for test injection.

- **Crate-boundary cleanup** (RFC-044 §14 Option B): `chunker.rs` now produces
  `Vec<ExtractedChunk>` (a new DB-free type in `types.rs`) instead of
  `Vec<orbok_db::repo::ChunkSpec>`. `orbok-db` removed from `orbok-extract`
  `[dependencies]` (kept in `[dev-dependencies]` until test migration
  completes). Conversion `ExtractedChunk → ChunkSpec` lives in new
  `crates/pipeline/workers/src/chunk_adapter.rs`; `chunker.rs` propagates
  `LocationKind` through to chunks.

- **Test boundary cleanup** (RFC-044 §15): `v07_features.rs` (RFC-021/022/029
  tests covering embedding backend, PDF extraction, model integrity) moved from
  `orbok-extract` to `orbok-workers/src/tests/`; imports updated to use
  fully-qualified crate paths. `ExtractionWorker` updated to call
  `extract_safely` with `ExtractContext::default()`.

### Added

- **RFC-044 acceptance tests**: 15 new tests across two submodules:
  - `tests/rfc044_limits.rs`: file-size limits (text/HTML/DOCX), segment
    cap, char-truncation warning, clean-extraction zero-warnings invariant.
  - `tests/rfc044_isolation.rs`: panic-isolation round-trip via
    `PanickingExtractor`, missing-file → `SourceMissing`, invalid-UTF-8 →
    `EncodingError`, unsupported extension → `UnsupportedType`, `LocationKind`
    per format, chunker `LocationKind` propagation, boundary compile-proof.

**244 tests / 0 failures / 0 warnings in RFC-044 files.**

---

## [0.15.0] — 2026-06-21 — RFC pipeline: 036–045 merged; planning baseline

### Docs / Planning

- **RFC pipeline updated (RFC-036–045).** Merged ten proposed RFCs into
  `rfcs/proposed/`: the stabilization track (036–040 — scheduler, source
  lifecycle, result trust, privacy modes, diagnostics) and the foundation /
  search-UX track (041–045 — search-narrow-browse, search history,
  model-download readiness, orbok-extract hardening, search-in-folder flow).
  041–044 are the renumbered former-032–035 lineage (those numbers were already
  taken by the design-system program); 036–040 cross-references were repointed
  to 041–044 accordingly. RFC-045 arrived accepted (self-reviewed).
- **Design-system RFCs 032–035 transitioned to `rfcs/done/`** with `Implemented`
  status and release tags (v0.12.0–v0.14.0), matching what shipped; inbound
  handoff path references updated `proposed/` → `done/`.
- **`rfcs/README.md` index rebuilt** to list all 46 RFCs (35 done, 10 proposed,
  1 archived); RFC-000 integrity invariants pass. RFC-000's release tag
  corrected from the policy template's `v1.4.0` to `v0.6.0`.
- **`ROADMAP.md`** gains a current-status + forward-plan section with a
  recommended implementation order; developer handoffs added for 041–045 and
  the handoffs README updated to cover all three programs (design-system,
  stabilization, foundation/search-UX).

---

## [0.14.0] — 2026-06-21 — RFC-035: Inclusive Design

### Changed

**RFC-035: Inclusive Design.**

- **`TextScale` enum** (`Default` / `Large` / `Larger`) in `theme.rs`: uniform
  1× / 1.15× / 1.3× multiplier applied to all typography roles via `*_s`
  helper variants (`body_s`, `title_s`, `heading_s`, `meta_s`, `label_s`).
  Every view reads `state.text_scale` so the multiplier propagates with no
  per-view structural change. `theme.rs` cleaned up: duplicate `Theme` definition
  and unscaled-only helpers removed; one canonical enum and one set of helpers.
- **`reduced_motion: bool`** in `AppState`: defaults from `ORBOK_REDUCE_MOTION`
  env var (best-effort OS probe; full platform watcher is a tracked follow-up).
  Wired as a forward-compatible gate — no animations exist yet, so the flag is a
  no-op guard today that takes effect the moment motion is introduced.
- **Settings view** (RFC-035 plain-language surface):
  - Text size picker: `Default` / `Large` / `Larger` buttons.
  - Reduce motion toggle: checkbox-style button with hint text.
  - CVD note (always-on, not a toggle): "Status colors are always shown with a
    label and an icon…" in both `en` and `ja`.
- **CVD-safe status guarantee** (`components.rs`): `tone_icon(tone)` maps each
  `Tone` to a distinct lucide glyph (`CheckCircle` / `AlertTriangle` / `CircleX`
  / `Info` / `Sparkles` / `Clock`), giving every status badge three independent
  channels: text label + icon/shape + tone colour.
- **Locale-aware formatting** (`i18n.rs`): `fmt_gib`, `fmt_mib_bucket`,
  `fmt_storage_row`, `fmt_query` route all user-facing number/size/query
  display through locale-specific format strings. Views use these instead of
  ad-hoc `format!`.
- **RTL readiness audit**: no hard-coded `Alignment::Left/Right` found in view
  or component modules; `LayoutDirection` is plumbed to both navigation widgets
  in `shell.rs`. A future RTL locale requires catalog work only.
- **`OrbokSettings`**: `text_scale` and `reduced_motion` fields added; loaded
  at startup, persisted on change via `bootstrap::persist_text_scale` /
  `persist_reduced_motion`.
- **Test suite split** — `tests.rs` (681 lines) refactored into a thin router
  (118 lines) + five submodules under `tests/`:
  - `tests/i18n.rs` (87 lines): catalog, locale detection, parameterized messages.
  - `tests/state.rs` (165 lines): transitions, theme, scale, motion, notices.
  - `tests/components.rs` (109 lines): RFC-033 tone mapping, badge invariant, smokes.
  - `tests/a11y.rs` (268 lines): RFC-034 contrast guard, keyboard map, RFC-035 CVD,
    scale helpers, formatting, RTL layout proof.
  - `tests/smoke_views.rs` (74 lines): headless view renders.
- **39 tests, 0 failures, 0 warnings.** New RFC-035 tests: `cvd_icon_pairs_are_distinct`,
  `cvd_greyscale_status_distinguishable`, `text_scale_helpers_produce_correct_sizes`,
  `locale_aware_size_formatting`, `layout_direction_is_plumbed_to_navigation`,
  `set_text_scale_updates_state`, `set_reduced_motion_updates_state`,
  `text_scale_roundtrip`.

### Fixed

**Theme change now takes effect at runtime (bugfix).**

The theme picker (RFC-032) was persisting the selection and updating
`AppState::tokens` correctly, but the iced renderer always displayed the
built-in Light theme because no `.theme()` hook was wired into the iced
application builder. Without it iced ignores the snora token palette and
falls back to its own default.

Fix: `OrbokApp::iced_theme()` maps the active snora token palette to an
`iced::Theme::Custom`, bridging the six snora semantic roles (`background`,
`text_primary`, `accent`, `success`, `warning`, `danger`) to iced's
six-field `Palette`. The application builder now calls `.theme(|app|
app.iced_theme())` so every theme selection (Light / Dark / High Contrast
Light / High Contrast Dark / System) restyles the whole app immediately.

Font size change was already working via `state.text_scale` and the `*_s`
typography helpers; theme change now works correctly too.

---

## [0.13.0] — 2026-06-21 — RFC-034: Accessibility Conformance (WCAG 2.1 AA)

### Changed

**RFC-034: Accessibility Conformance.**

orbok now targets WCAG 2.1 Level AA. The following are implemented and tested:

- **`crates/ui/src/a11y.rs`** (new): contrast usage-guard module. Defines
  `RENDERED_PAIRS` — every foreground/background role pair orbok renders — and
  an `audit(tokens)` function that checks each pair against AA thresholds
  (4.5:1 normal text, 3.0:1 large/UI components) using
  `snora::design::contrast::contrast_ratio` (available since snora 0.25.1).
- **`crates/ui/src/shell.rs`**: `key_to_message(key, modifiers, text_input_focused)`
  — pure, testable keyboard-map function implementing the GUI §17.1 shortcut
  table (`Ctrl+K` → FocusSearch, `Ctrl+,` → Settings, `Escape` → DismissOverlay,
  `Enter` when focused → SubmitSearch, arrow keys → result navigation). Text
  input is never hijacked: printable keys and bare `Enter` pass through while
  typing.
- **`crates/app/src/main.rs`**: keyboard subscription via
  `iced::keyboard::listen()` wired to `key_to_message`; `FocusSearch` switches
  to the Search view (programmatic `text_input::focus` Task not available in
  iced 0.14 — documented as tracked limitation).
- **`crates/ui/src/state.rs`**: four new messages — `FocusSearch`,
  `DismissOverlay`, `SelectNextResult`, `SelectPrevResult` — with `DismissOverlay`
  closing `confirm_reset`/notices in priority order; arrow keys clamping at
  bounds.
- **`docs/src/maintainers/accessibility.md`** (new): WCAG 2.1 AA conformance
  record — full success-criteria checklist with orbok's status per criterion,
  the iced-0.14 focus-ring limitation documented as an owned tracked decision,
  and the manual a11y QA steps (keyboard walkthrough, screen reader spot check,
  high-contrast visual pass, grayscale badge distinguishability).
- **`docs/src/SUMMARY.md`**: accessibility.md added to the maintainers section.
- **`docs/src/maintainers/release_readiness.md`**: accessibility QA added as an
  M13 gate, linked to the new accessibility doc.
- **31 tests, 0 failures.** New RFC-034 tests:
  `contrast_usage_guard_all_presets`, `key_map_shortcuts`,
  `key_map_no_text_swallow`, `dismiss_overlay_closes_reset`,
  `result_navigation_bounds`, `primary_action_target_size`.

---

## [0.12.0] — 2026-06-20 — RFC-032 + RFC-033: Design Token Foundation and Component Primitive Migration; snora 0.25.1

### Changed

**RFC-032: Design Token Foundation and Theming — snora updated to 0.25.1.**

snora 0.25.1 re-exports `snora::design::contrast` on the facade (previously
only in `snora_design`). orbok bumps its snora dependency to 0.25.1.

The Snora Design token system is now the single source of truth for all visual
values in `orbok-ui`. Previously, the token bundle (`AppState::tokens`) only
drove the notice primitive; all other view code used hardcoded `.size()`,
`.padding()`, and `.spacing()` literals.

- **New `crates/ui/src/theme.rs`:** the `Theme` enum
  (`System`/`Light`/`Dark`/`HighContrastLight`/`HighContrastDark`) with preset
  mapping, setting-string round-trip, and `ORBOK_THEME` env-var resolver.
  Typography helpers (`theme::body`, `theme::meta`, `theme::label`,
  `theme::title`, `theme::heading`) wrap the snora style bridge.
- **`views.rs` and `views/wizard.rs` fully rewritten** token-driven: every
  literal font size, padding, and spacing replaced by `theme::*` and
  `tokens.spacing.*`.
- **Settings view gains a theme picker** (replaces the high-contrast toggle):
  users can choose Follow System / Light / Dark / High Contrast Light / High
  Contrast Dark; the selection persists across restarts in `OrbokSettings`.
- **`AppState`:** `high_contrast: bool` replaced by `theme: Theme`; message
  `ToggleHighContrast` replaced by `SetTheme(Theme)`.
- **`OrbokSettings`:** new `theme` field (default `"system"`).
- **`orbok-app`** resolves `System` to a concrete theme at startup via
  `Theme::from_env()` (best-effort `ORBOK_THEME` override; full platform probe
  is a tracked follow-up). Persists on `SetTheme`.
- **i18n:** `SettingsAccessibilityHeading`/`SettingsHighContrast{On,Off,Hint}`
  keys replaced by `SettingsThemeHeading`/`Theme{System,Light,Dark,...}` in
  both `en` and `ja` locales; `tests::ALL_KEYS` updated accordingly.
- **`scripts/check-design-tokens.sh`:** CI grep gate that fails if view modules
  contain literal sizes, paddings, spacings, or `iced::Color` references.

`views.rs` is 521 lines (over the 500 ELOC strong-split threshold). RFC-033's
`components.rs` will move cards/badges/buttons there, bringing it back under
the threshold.

**RFC-033: Component Primitive Migration.**

snora is now the sole gateway for UI component primitives, mirroring the
existing lucide-icons and token gateway rules.

- **New `crates/ui/src/components.rs`:** the orbok adapter layer between view
  models and snora primitives. View modules call these; they never call
  `snora::design::{button, card, chip, progress}` directly.
- **`result_card`** — search results use `card::selected` (accent border) when
  active, `card::surface` otherwise, wrapped in a ghost button for click/keyboard.
- **`source_card`**, **`health_cell`** — `card::surface` based; uniform padding
  and radius across all views.
- **`status_badge(tokens, label, tone)`** — every status badge now renders text
  + a tone-specific lucide icon + tone colour (three redundant channels; RFC-035
  CVD-safe guarantee). Badges are never colour-only.
- **`badge_tone(label)`** — stable string → `Tone` mapping (table-driven, shared
  by both the UI and the upcoming RFC-035 CVD test fixture).
- **`tone_icon(tone)`** — stable `Tone` → lucide glyph mapping: `CheckCircle`
  (success), `AlertTriangle` (warning), `CircleX` (danger), `Info` (info),
  `Sparkles` (accent/semantic), `Clock` (neutral).
- **`primary`/`secondary`/`ghost`/`danger`** — all actions route through these
  wrappers, which use `snora::design::button::*_maybe`. Every destructive action
  (Reset Catalog, Remove Source) now uses `danger`, never a neutral button.
  Every disabled action passes `None` for a true disabled state.
- **`icon_primary`/`icon_secondary`** — icon+label buttons styled via the snora
  style bridge (raw `iced::button` + `btn_style::primary/secondary`).
- **`job_progress`** — indexing view uses `progress::row` with `Tone::Accent`;
  indeterminate state passes `None`.
- **`views.rs` shrinks from 521 → 442 lines** (under the 500 ELOC threshold);
  `components.rs` is 315 lines. Both within the project's split thresholds.
- **25 tests:** 7 new RFC-033 tests (tone mapping, badge invariant, component
  smoke tests for all adapters); all 25 tests pass.

---

## [0.10.0] — 2026-06-20 — Remove lucide-icons iced feature from orbok-ui; snora 0.25 + Snora Design system

### Changed

**`lucide-icons` in `orbok-ui` no longer uses the `iced` feature.**

snora 0.18.1 fixed a latent bug: `lucide_icons::iced::icon_*()` functions
call `Icon::widget()` which returns `iced::widget::Text` typed against
lucide-icons' own `iced_core` version. When `iced_core` appears in the graph
from multiple crates, this causes type-parameter mismatches. The fix is to
call `char::from(icon)` and construct the Text widget from the glyph character
directly — which is exactly what snora's `icon_element_sized` now does.

**What changed in orbok-ui:**

`lucide-icons = { version = "1", features = ["iced"] }` → `lucide-icons = "1"`

The `iced` feature is dropped from orbok-ui's explicit request. Cargo still
compiles it (snora's `lucide-icons` feature requests it), but orbok-ui no
longer uses the `iced` module's `icon_*()` functions.

A new private `icon_text(variant, size)` helper in `views.rs` and
`views/wizard.rs` replicates snora's technique:

```rust
fn icon_text<'a>(variant: lucide_icons::Icon, size: f32) -> iced::widget::Text<'a> {
    iced::widget::text(char::from(variant).to_string())
        .font(iced::Font::with_name("lucide"))
        .size(size)
}
```

All twelve `icons::icon_*()` call sites have been replaced with
`icon_text(lucide_icons::Icon::VariantName, size)`.

`LUCIDE_FONT_BYTES` and `lucide_icons::Icon` (used in `shell.rs` for the
sidebar) are still available from the base crate without the `iced` feature.

The icon_text helper signature was also tightened. Instead of taking
`lucide_icons::Icon` by value:

```rust
// Before
fn icon_text<'a>(variant: lucide_icons::Icon, size: f32) -> iced::widget::Text<'a>
// Called as: icon_text(lucide_icons::Icon::Search, 13.0)

// After
fn icon_text<'a>(glyph: char, size: f32) -> iced::widget::Text<'a>
// Called as: icon_text(char::from(snora::lucide::Search), 13.0)
```

`snora::lucide::*` re-exports `lucide_icons::Icon::*` (all 1716 variants)
so `snora::lucide::Search` names the variant without requiring the caller
to mention `lucide_icons::Icon` at all. The `From<Icon> for char` impl is
in the base crate (no iced feature needed).

`shell.rs` similarly replaced `use lucide_icons::Icon as LucideIcon` with
`use snora::lucide` and `Icon::Lucide(lucide::Search)` etc.

After these changes, the **only** remaining direct use of `lucide_icons::` in
orbok-ui is:

```rust
// crates/ui/src/lib.rs
pub use lucide_icons::LUCIDE_FONT_BYTES;
```

This is the single reason orbok-ui still needs a direct `lucide-icons` dep.
If snora re-exported `LUCIDE_FONT_BYTES`, the dep could be dropped entirely
and snora would become the sole gateway to lucide-icons for all consumers.

**`snora` upgraded: 0.18.1 → 0.18.3** (includes 0.18.2 doc fixes)

snora 0.18.2 fixed doc examples (no API changes). snora 0.18.3 adds
`LUCIDE_FONT_BYTES` to its `lucide` re-export module. The constant is
now at `snora::lucide::LUCIDE_FONT_BYTES` alongside the icon variants.

With this, **`lucide-icons` has been removed from `orbok-ui`'s
`[dependencies]` entirely.** `snora` is now the sole gateway to the
lucide icon set for all orbok-ui consumers:

```toml
# crates/ui/Cargo.toml — after
snora = { workspace = true, features = ["lucide-icons"] }
# lucide-icons: no direct dep needed
```

`orbok-ui/src/lib.rs` re-export updated:
```rust
// before: pub use lucide_icons::LUCIDE_FONT_BYTES;
pub use snora::lucide::LUCIDE_FONT_BYTES;  // after
```

The full migration from the start of v0.9.16:

| Symbol | Before | After |
|---|---|---|
| Font bytes | `lucide_icons::LUCIDE_FONT_BYTES` | `snora::lucide::LUCIDE_FONT_BYTES` |
| Icon variants | `lucide_icons::Icon::Search` | `snora::lucide::Search` |
| Icon rendering | `lucide_icons::iced::icon_search()` | `icon_text(char::from(lucide::Search), sz)` |
| Type name | `lucide_icons::Icon` | not needed (char-based helper) |


**`crates/data/catalog/` renamed to `crates/data/db/`** so the directory name
matches the crate it contains (`orbok-db`). The other two crates in
`crates/data/` are already consistent (`cache/` → `orbok-cache`,
`fs/` → `orbok-fs`). Two references updated in root `Cargo.toml`; one line
in `architecture.md`. No source files or crate names changed.

### Added — snora 0.25 + Snora Design system

**snora upgraded: 0.18.3 → 0.25.0** (seven minor versions). All breaking
changes in 0.19–0.25 assessed against orbok's usage; the only one
(v0.24 `Palette::roles()` → `#[cfg(test)] pub(crate)`) does not affect orbok.
The version bump alone required zero source changes. iced remains `"0.14"`.

**`design` feature enabled** on orbok-ui's snora dependency, adopting the
Snora Design token system:

- **High-contrast accessibility mode.** `AppState` carries a
  `snora::design::Tokens` preset and `high_contrast: bool`. A new
  Settings → Accessibility toggle (`ToggleHighContrast`) swaps between
  `Tokens::light()` and `Tokens::high_contrast_light()`, whose contrast
  ratios are WCAG-AA-verified by snora-design's automated tests. New EN/JA
  i18n keys.
- **Notices render via `snora::design::notice::Notice`.** `friendly_notice`
  was rewritten to use the design primitive's tone-driven, contrast-verified
  colors and keyboard-reachable action/dismiss controls. The `UserNotice`
  domain enum is unchanged (still owns semantics + i18n) and gained a
  `tone()` method: Danger for hard failures, Warning for cautions, Success
  for positive confirmations, Info for neutral. This replaces orbok's
  hand-rolled notice card, cleanly separating domain meaning from accessible
  presentation.

Future incremental adoption (deferred): `chip::filter` for result badges,
`card::surface`/`selected` for result cards, `progress::row`/`card` for
download/indexing UI, `button::*` helpers. This release establishes the token
foundation and migrates the highest-value accessibility surface first.


### Tests
**205 tests / 0 failures** (189 non-GUI + 16 orbok-ui, incl. 2 new design
migration tests: tone mapping and high-contrast preset swap).

---

## [0.9.14] — 2026-06-10 — Remove lucide-icons iced feature from orbok-ui

### Changed

**`lucide-icons` in `orbok-ui` no longer uses the `iced` feature.**

snora 0.18.1 fixed a latent bug: `lucide_icons::iced::icon_*()` functions
call `Icon::widget()` which returns `iced::widget::Text` typed against
lucide-icons' own `iced_core` version. When `iced_core` appears in the graph
from multiple crates, this causes type-parameter mismatches. The fix is to
call `char::from(icon)` and construct the Text widget from the glyph character
directly — which is exactly what snora's `icon_element_sized` now does.

**What changed in orbok-ui:**

`lucide-icons = { version = "1", features = ["iced"] }` → `lucide-icons = "1"`

The `iced` feature is dropped from orbok-ui's explicit request. Cargo still
compiles it (snora's `lucide-icons` feature requests it), but orbok-ui no
longer uses the `iced` module's `icon_*()` functions.

A new private `icon_text(variant, size)` helper in `views.rs` and
`views/wizard.rs` replicates snora's technique:

```rust
fn icon_text<'a>(variant: lucide_icons::Icon, size: f32) -> iced::widget::Text<'a> {
    iced::widget::text(char::from(variant).to_string())
        .font(iced::Font::with_name("lucide"))
        .size(size)
}
```

All twelve `icons::icon_*()` call sites have been replaced with
`icon_text(lucide_icons::Icon::VariantName, size)`.

`LUCIDE_FONT_BYTES` and `lucide_icons::Icon` (used in `shell.rs` for the
sidebar) are still available from the base crate without the `iced` feature.

The icon_text helper signature was also tightened. Instead of taking
`lucide_icons::Icon` by value:

```rust
// Before
fn icon_text<'a>(variant: lucide_icons::Icon, size: f32) -> iced::widget::Text<'a>
// Called as: icon_text(lucide_icons::Icon::Search, 13.0)

// After
fn icon_text<'a>(glyph: char, size: f32) -> iced::widget::Text<'a>
// Called as: icon_text(char::from(snora::lucide::Search), 13.0)
```

`snora::lucide::*` re-exports `lucide_icons::Icon::*` (all 1716 variants)
so `snora::lucide::Search` names the variant without requiring the caller
to mention `lucide_icons::Icon` at all. The `From<Icon> for char` impl is
in the base crate (no iced feature needed).

`shell.rs` similarly replaced `use lucide_icons::Icon as LucideIcon` with
`use snora::lucide` and `Icon::Lucide(lucide::Search)` etc.

After these changes, the **only** remaining direct use of `lucide_icons::` in
orbok-ui is:

```rust
// crates/ui/src/lib.rs
pub use lucide_icons::LUCIDE_FONT_BYTES;
```

This is the single reason orbok-ui still needs a direct `lucide-icons` dep.
If snora re-exported `LUCIDE_FONT_BYTES`, the dep could be dropped entirely
and snora would become the sole gateway to lucide-icons for all consumers.

**`snora` upgraded: 0.18.1 → 0.18.3** (includes 0.18.2 doc fixes)

snora 0.18.2 fixed doc examples (no API changes). snora 0.18.3 adds
`LUCIDE_FONT_BYTES` to its `lucide` re-export module. The constant is
now at `snora::lucide::LUCIDE_FONT_BYTES` alongside the icon variants.

With this, **`lucide-icons` has been removed from `orbok-ui`'s
`[dependencies]` entirely.** `snora` is now the sole gateway to the
lucide icon set for all orbok-ui consumers:

```toml
# crates/ui/Cargo.toml — after
snora = { workspace = true, features = ["lucide-icons"] }
# lucide-icons: no direct dep needed
```

`orbok-ui/src/lib.rs` re-export updated:
```rust
// before: pub use lucide_icons::LUCIDE_FONT_BYTES;
pub use snora::lucide::LUCIDE_FONT_BYTES;  // after
```

The full migration from the start of v0.9.16:

| Symbol | Before | After |
|---|---|---|
| Font bytes | `lucide_icons::LUCIDE_FONT_BYTES` | `snora::lucide::LUCIDE_FONT_BYTES` |
| Icon variants | `lucide_icons::Icon::Search` | `snora::lucide::Search` |
| Icon rendering | `lucide_icons::iced::icon_search()` | `icon_text(char::from(lucide::Search), sz)` |
| Type name | `lucide_icons::Icon` | not needed (char-based helper) |


**`crates/data/catalog/` renamed to `crates/data/db/`** so the directory name
matches the crate it contains (`orbok-db`). The other two crates in
`crates/data/` are already consistent (`cache/` → `orbok-cache`,
`fs/` → `orbok-fs`). Two references updated in root `Cargo.toml`; one line
in `architecture.md`. No source files or crate names changed.

### Tests
**203 tests / 0 failures.**

---

## [0.9.13] — 2026-06-10 — Comprehensive audit: RFC compliance, tests, docs

Full five-point audit against RFCs, dead code, test coverage, code/test
consistency, and documentation. Three RFC compliance gaps found and closed;
documentation updated throughout.

### RFC compliance gaps closed

**RFC-003 — Sensitive directory warning wired (was untested path)**
`sensitive_warning()` existed in `orbok-fs` and was tested in isolation, but
`bootstrap::add_source` never called it. Fixed: `add_source` now checks and
returns an `Option<&'static str>` alongside the `SourceCard`. When a sensitive
path is detected, `main.rs` emits a `ShowNotice(SensitiveSourceAdded)` so
the user sees a friendly warning card in the Sources view. New `UserNotice`
variant and i18n keys in both EN and JA.

**RFC-029 — SHA-256 integrity check implemented**
The acceptance criterion "Checksum or stronger integrity check defined" was
not met: the model verifier only checked `size > 0`. Fixed with two additions:
- `ModelManifest` struct — written to `orbok-manifest.json` alongside the
  model files after every successful download. Stores SHA-256 of each file.
- `verify_embedding_model_deep()` — reads the manifest and verifies hashes.
  Returns `Valid`, `NoManifest` (manual placement), `ChecksumMismatch`, or
  `FileMissing`. Called only from the explicit Validate button, not at startup.
4 new tests cover manifest round-trip, `NoManifest`, valid checksums, and
corruption detection.

**RFC-031 — `auto` locale detects Japanese OS environment**
The acceptance criterion "`auto` locale resolves Japanese OS environments
to `ja`" was not implemented. The fallback was always `Locale::En`. Fixed:
`Locale::from_env()` checks `LANG` and `LANGUAGE` environment variables. If
either starts with `ja`, returns `Locale::Ja`. Wired into the bootstrap
locale priority chain: settings file → catalog → OS env → `En` default.
2 new tests (use `unsafe` env var mutation per Rust 2024 edition rules).

### Tests added (audit items 3 & 4)

- `safe_cleanup_preserves_sources` — RFC-001 testing requirement #1:
  all four safe `CleanupAction` variants are run in sequence; source
  registration must survive every one.
- `locale_from_env_detects_japanese` — RFC-031 §3 verified.
- `locale_from_env_english_fallback` — RFC-031 §3 negative case.
- 4 deep-verify tests in `model_verifier.rs` — RFC-029.

### Documentation fixed (audit item 5)

- `docs/src/maintainers/architecture.md` — was "nine crates"; now shows all
  twelve in the grouped `crates/` layout with correct paths.
- `docs/src/maintainers/development.md` — stale `-p orbok-app` commands
  replaced with current `cargo run` (default-members) pattern; packaging
  command added.
- `docs/src/maintainers/dep_audit.md` — date updated to 2026-06-10; snora
  corrected to 0.18.1; new deps (rfd, reqwest, futures, iced_test) added.
- `docs/src/users/quick_start.md` — install path `crates/orbok-app` →
  `crates/app`; wizard description updated to reflect HF download step.
- `README.md` — same install path fix; removed stale `(v0.1)` version tag.

### Dead code (audit item 2)
Zero dead code found across all twelve crates. No `#[allow(dead_code)]`
suppression in production code. All `TODO`/`FIXME` comments resolved in
previous releases.

### Tests
**203 tests / 0 failures** (189 non-GUI + 14 orbok-ui).

---

## [0.9.12] — 2026-06-10 — Storage wired, wizard back, result highlight, scroll

### Fixed

**Storage cleanup buttons are now actually wired** (they had no `.on_press`
and were entirely non-functional). Every action now calls the real backend:

- "Clear temporary previews" → `CleanupService::run_safe(ClearSnippetCache)` →
  shows "Temporary previews cleared" notice
- "Clear old search results" → `CleanupService::run_safe(ClearExpiredSearchCache)` →
  same notice
- "Reset saved app data…" → `AskResetCatalog` → shows a confirmation panel
  with Cancel (default focus) and a second click required on "Reset saved app
  data" → `CleanupService::run_reset(ResetCatalog, keep_settings=true)`

**Bootstrap functions added:** `clean_snippets`, `clean_search_cache`,
`reset_catalog` in `crates/app/src/bootstrap.rs`.

### Added

**Wizard Back button** — Checked and Ready pages now carry a "← Back" button
that returns to `WizardState::NotConfigured` (the initial setup screen).
Previously the only escape from a wrong-directory validation was Skip.

**Selected result highlight** — The active search result card shows
"▶  Title" prefix, replacing the `// TODO: visual highlight` stub.
Selection state was already tracked; it just was not rendered.

**Scrollable page wrapper** — Every page body is now wrapped in
`iced::widget::scrollable`. Narrow desktop windows can now scroll
instead of clipping content.

### Messages added
`CleanSnippets`, `CleanSearchCache`, `AskResetCatalog`, `ConfirmResetCatalog`,
`CancelResetCatalog`, `CleanupDone`, `WizardBack`

### State added
`AppState.confirm_reset: bool`

### Tests
**196 tests / 0 failures.**

---

## [0.9.11] — 2026-06-10 — Non-technical user UX hardening

Implements the substance of the UX architect's review for non-technical users.
The crate structure and message architecture are unchanged; the review's
proposed parallel `screens/`+`copy.rs` layout was not adopted (it would have
duplicated working code), but every user-facing recommendation was applied.

### Added — visible notices (replaces silent failures, P0)

New `orbok-ui::notice::UserNotice` — a centralized, friendly, actionable
message type covering both problems and confirmations:

- Problems: download failed, folder could not be added, search failed,
  files moved/missing — each with a plain title, explanation, and a recovery
  action ("Try again" / "Choose another folder").
- Confirmations: folder added, search ready, previews cleared.

`AppState.notice: Option<UserNotice>` with `ShowNotice` / `ClearNotice`
messages. A `friendly_notice` card renders at the top of the Search and
Sources views. Status is conveyed in words, never colour alone.

Wired so that:
- Download failure → returns to setup **and** shows "Download did not finish"
  (was silent).
- Folder-add / scan failure → shows "Folder was not added" (was logged only).
- Search failure → shows "Search did not finish" (was a no-op).
- Successful search clears any active notice.
- Folder added → shows "Folder added" confirmation.

### Changed — plain language (P0)

User-visible labels reworded for a general audience (keys unchanged):
- "Indexing" → "Preparing" / "Preparing search"
- "Index is up to date" → "Search is ready"
- "Semantic search" → "search by meaning"; "keyword search" → "basic search"
- Storage buckets: "Caches" → "Temporary previews", "Search index" →
  "Search data", "AI models" → "Search helper"
- "Reset catalog" → "Reset saved app data"

Applied to both English and Japanese catalogs.

### Changed — readability and click targets (P0)

- Core body text 13 px → 15 px; secondary metadata 11 px → 12 px (11 px no
  longer used for any readable content).
- Buttons via `icon_btn` now carry `[12, 16]` padding for a ~44 px target.
- Page padding 24/32 → 28/40 for calmer layout.

### Tests
**196 tests / 0 failures** (184 non-GUI + 12 orbok-ui, incl. 2 new notice
tests). All 17 new i18n keys are covered by the catalog-completeness test.

---

## [0.9.10] — 2026-06-10 — snora 0.8 → 0.18

### Changed

**snora upgraded: 0.8.0 → 0.18.0**

Ten minor versions. All changes between 0.8 and 0.18 were assessed against
orbok's usage. No source changes were required.

**Detailed change log (0.9 – 0.18):**

| Version | Change | Orbok impact |
|---|---|---|
| 0.9 | Doctests, migration index | None |
| 0.10 | Binary-size budget infra | None |
| 0.11 | `AppLayout` marked `#[non_exhaustive]`; toast ordering fix | None — orbok uses the builder (`AppLayout::new(body).side_bar(...)`) and does not use toasts |
| 0.12 | Render-semantics tests, workbench example, doc-test policy | None |
| 0.13 | Anchored-popover design doc, API-freeze review | None |
| 0.14 | `snora::keyboard::dismiss_on_escape` added (new public API) | None — additive only |
| 0.15 | Starter example, versioning policy, migration template | None |
| 0.16 | Alternate-engine boundary doc, performance envelope | None |
| 0.17 | `Icon` gains `PartialEq`; two RTL integration tests | None — additive only |
| 0.18 | Contributing overview, version-snippet updates, ROADMAP | None |

iced remains `"0.14"` and lucide-icons remains `"1"` in snora's workspace
dependencies — no transitive dep conflicts.

### Tests
**194 tests / 0 failures.**

---

## [0.9.9] — 2026-06-08 — Minimal view smoke tests (iced_test)

### Added

A small set of view smoke tests using `iced_test 0.14` (matches our iced
version). Deliberately minimal, per project philosophy — iced_test is young,
and orbok's real logic lives in `AppState::update`, which is already tested as
a pure function. These four tests only confirm the view builders produce a
usable interface and that key content survives refactors:

- `search_empty_state_offers_add_source` — empty search view shows its CTA
- `search_empty_cta_switches_to_sources` — clicking the CTA emits `Switch(Sources)`
- `settings_view_has_advanced_toggle` — settings exposes the advanced toggle
- `sources_view_renders_both_states` — empty and populated sources render

The tests target individual view functions (plain iced widget trees), not the
full snora shell, which keeps them stable and fast.

`iced_test` is a dev-dependency of `orbok-ui` only; it does not affect the
shipped binary.

### Tests
**194 tests / 0 failures** (184 non-GUI + 10 orbok-ui, incl. 4 new smoke tests).

---

## [0.9.8] — 2026-06-08 — Less is more: progressive disclosure

### Changed

Applied the project's core UI principle — *less is more* — by removing
technical noise from the default views and deferring it behind a single
**Advanced view** toggle (Settings → Advanced view). New users see a clean,
task-focused interface; mature users opt into detail.

**Search view**
- The Auto/Exact/Conceptual mode selector is hidden by default. Auto handles
  the common case; the switch appears only in Advanced view. New users just
  type and search.
- Result cards show only trust-relevant status badges (Stale/Missing) by
  default. Match-type badges (Keyword/Semantic/file-type) are Advanced-only.

**Indexing view (AI → Indexing)**
- "Indexed" count is always shown. Queued / Stale / Failed cells appear only
  when non-zero (or in Advanced view). A healthy idle index is now a single
  clean number instead of three zeros.

**Storage view (AI → Storage)**
- Default view groups usage into three plain-language buckets: Search index,
  AI models, Caches. The raw per-engine category breakdown
  (`keyword_index`, `vector_index`, `snippet_cache`, …) is Advanced-only.

**Settings view**
- New "Advanced view" toggle with explanatory hint. Off by default.

### State
`AppState.show_advanced: bool` (default `false`); `Message::ToggleAdvanced`.

### Tests
**184 tests / 0 failures.**

---

## [0.9.7] — 2026-06-08 — HuggingFace model download

### Added

**Model download from HuggingFace** (`crates/app/src/download.rs`, `reqwest 0.12`)

The startup wizard no longer requires users to prepare model files manually.
"Download from HuggingFace" is now the primary action on the setup screen.

**Wizard setup screen redesign**

The initial screen now has three clearly ranked actions:

1. **Download from HuggingFace** (primary) — shows model name, license, and
   size before the user commits: "multilingual-e5-small · Apache 2.0 · ~93 MB · 100+ languages"
2. **Locate existing files** (secondary) — the previous manual path flow,
   preserved for users who already have files
3. **Skip — keyword search only** (tertiary)

**Download progress screen** (`WizardState::Downloading`)

While downloading, the wizard shows:
- Current file name
- `progress_bar` widget tracking bytes received vs total
- Human-readable size counter: "84.2 MB / 95.0 MB  (88%)"
- File N-of-M indicator

When the download completes, the wizard automatically advances to `WizardState::Ready`
and the user clicks "Use model" to dismiss. If the download fails, the wizard
returns to `NotConfigured` so the user can retry.

**`iced::Task<Message>` return from update closure**

The iced update closure now returns `Task<Message>` instead of `()`. All
existing branches return `Task::none()`; `DownloadModel` returns
`Task::stream(receiver)` where the receiver carries live progress messages
from the background download task. This is the idiomatic iced 0.14 pattern
for streaming background work into the UI.

### New messages
`DownloadModel`, `DownloadStarted`, `DownloadFileProgress`, `DownloadAllComplete`, `DownloadFailed`

### New dependencies
`reqwest 0.12` (`rustls-tls` + `stream`, no OpenSSL), `tokio` in `orbok-app`

### Tests
**184 tests / 0 failures.**

---

## [0.9.6] — 2026-06-08 — Crate directory restructure

### Changed

The twelve crates that were flat in `crates/` are now grouped into
logical subdirectories. Package names and all Rust `use` paths are
unchanged — only filesystem paths and the workspace `Cargo.toml` member
entries differ.

```
crates/
├── app/                 # orbok-app   — binary, bootstrap, settings
├── bench/               # orbok-bench — benchmark harness
├── core/                # orbok-core  — IDs, errors, lifecycle types
├── data/
│   ├── cache/           # orbok-cache — localcache wrapper
│   ├── catalog/         # orbok-db    — SQLite schema, repos, migrations
│   └── fs/              # orbok-fs    — scanner, path guard, hashing
├── pipeline/
│   ├── extract/         # orbok-extract — extractors, chunker
│   └── workers/         # orbok-workers — indexing pipeline, recovery
├── search/
│   ├── embed/           # orbok-embed  — inference backends
│   ├── engine/          # orbok-search — FTS5, vector, hybrid RRF
│   └── models/          # orbok-models — model traits, mocks
└── ui/                  # orbok-ui   — snora/iced shell, views, i18n
```

184 tests / 0 failures.

---

## [0.9.5] — 2026-06-08 — Navigation restructure + UX fixes

### Changed

**Navigation: two-level layout (sidebar groups + tab bar)**

The six flat sidebar items are replaced with three top-level groups and
per-group sub-tabs, following the approved hierarchy:

| Group | Sidebar icon | Tabs |
|---|---|---|
| Search | `LucideIcon::Search` | Search · Sources |
| AI | `LucideIcon::BrainCircuit` | Indexing · Storage · Models |
| Settings | `LucideIcon::Settings` | (single page) |

`NavGroup` enum added to `orbok-ui::state`. `ViewId::group()` maps any
view to its parent group. `ViewId::group_default()` gives the default
tab when entering a group. snora's `TabBar` / `app_tab_bar` render the
horizontal tab strip. The `SwitchGroup(NavGroup)` message activates the
default tab for a group.

**Add Folder — native OS folder picker (`rfd 0.15`)**
Clicking "Add Folder" now opens the operating system's native folder
picker dialog. No path typing required. The selected path is scanned and
indexed immediately. The manual path text-input field remains as a
fallback for power users who prefer to type or paste a path.

**Sources view — recursive scanning note**
A subtitle line "All sub-folders are scanned recursively." appears below
the add-folder controls, answering the immediate question new users have
about search scope.

### Tests
**184 tests / 0 failures.**

---

## [0.9.4] — 2026-06-08 — Candle upgrade + lucide-icons integration

### Changed

**`candle-core` / `candle-nn` upgraded: 0.9.2 → 0.10.2** (`orbok-embed`,
`--features candle`)
Drop-in upgrade per migration report: no API symbols removed, one addition
each (`TokenizerFromGguf` in candle-core, `remove_mean` in candle-nn),
neither relevant to orbok's CPU inference path. Source unchanged.

**lucide-icons added: 1.17.0** (`orbok-ui`)
snora 0.8.0 ships a native `lucide-icons` feature (`Icon::Lucide` variant).
Enabling it via `snora = { features = ["lucide-icons"] }` activates full
Lucide icon support in the sidebar navigation rail and anywhere else an
iced widget tree is built.

Icon font registration — `orbok-ui` re-exports `LUCIDE_FONT_BYTES`; the
iced application builder in `orbok-app` registers it via `.font()` at
startup so all icon glyphs render correctly.

**Sidebar navigation** now uses proper Lucide icons instead of emoji:

| View | Icon |
|---|---|
| Search | `Search` |
| Sources | `FolderOpen` |
| Indexing | `ListOrdered` |
| Storage | `Database` |
| Models | `Cpu` |
| Settings | `Settings` |

**In-page icon buttons** (views.rs, wizard.rs):
- Search submit button — `icon_search` + label
- Add Source button — `icon_folder_plus` + label
- Remove source — `icon_trash_2` (icon-only, compact)
- Wizard Validate — `icon_scan_eye` + label
- Wizard Accept — `icon_circle_check` + label

### Tests
**184 tests / 0 failures.** No new tests (icon rendering is a visual
concern; the logic under the buttons is unchanged and already covered).

---

## [0.9.3] — 2026-06-07 — Dependency hardening

### Changed

**`lopdf` upgraded: 0.34.0 → 0.41.0** (`orbok-extract`)
Seven minor versions. All existing `Document::load` / `page_iter` /
`extract_text` / `get_pages` APIs are unchanged (upstream explicitly
guarantees backward compatibility). New capabilities available to orbok:
PDF 1.5+ object streams (enables reading compressed modern PDFs that
previously surfaced zero-length text), improved XRef stream handling,
and Rust 2024 edition alignment. Requires Rust ≥ 1.85, which orbok already
targets.

**`sha2` upgraded: 0.10.9 → 0.11.0** (workspace)
The sha2 0.11.x series adopts the `digest 0.11` crate, which switches
internal output types from `GenericArray<u8, N>` (generic-array 0.14) to
`Array<u8, N>` (hybrid-array). Two call sites that formatted digests with
`format!("{:x}", …)` were migrated to an explicit byte-iterator collect —
semantically identical, one fewer implicit trait dependency. sha2 0.10.9
is still present as a transitive dep (locked by the cryptography dep
chain); both versions coexist cleanly.

**`orbok-workers` test isolation**
The `orbok-ui` dev-dependency was removed from `orbok-workers`. Tests that
previously imported `orbok_ui::state::{AppState, Message}` to verify UI
invariants were either stubbed with equivalent non-GUI assertions (the
logical property is preserved) or noted as covered by `orbok-ui`'s own
suite. This eliminates the iced → winit → wayland/x11 compile chain from
the non-GUI test run, cutting `cargo test` peak disk use by ~9 GB.

**Dependency audit** (full results in `docs/src/maintainers/dep_audit.md`)
- All other workspace deps verified current as of 2026-06-07
- `zip = "2"` spec intentional; zip 8.x is a breaking API rewrite
- `candle-core`: 0.9.2 → 0.10.2 available; deferred to `--features candle`
  activation milestone
- `localcache`, `app-json-settings`: ask the author (nabbisen) directly

### Tests
**184 tests / 0 failures** (unchanged count; test logic improved).

---

## [0.9.2] — 2026-06-07 — Source management + hybrid search wiring

### Added

**EmbeddingWorker model selection**
- `EmbeddingWorker::with_model(catalog, cache, model, model_id)` —
  constructor accepting any `Box<dyn EmbeddingModel>`. Tests can pass
  `MockEmbeddingModel`; production builds pass the factory result from
  `orbok_embed::create_embedding_model`.

**HybridSearchService in bootstrap** (`run_search`)
- `bootstrap::run_search` now uses `HybridSearchService` throughout.
- When `OrbokSettings.embedding_model_dir` is set: calls
  `orbok_embed::create_embedding_model` with a `recommended_config`.
  If the `tract` feature is compiled and the model file exists, real
  semantic search is used. Otherwise falls back to keyword-only with
  no error — the capability degradation is logged at `warn` level.

**Source management backend**
- `bootstrap::add_source(catalog, path)` — resolves tilde, canonicalizes,
  inserts source record, returns `SourceCard`.
- `bootstrap::scan_and_index_source(catalog, cache, source_id)` — runs
  `Scanner` → `ExtractionWorker` → `ChunkAndIndexWorker` synchronously,
  returns updated `IndexHealth`.
- `bootstrap::remove_source(catalog, source_id)` — calls
  `delete_with_all_data`.
- `bootstrap::get_health(catalog)` — queries `count_with_status` across
  all file statuses; populates `IndexHealth`.
- `bootstrap::get_sources(catalog)` — loads all sources with per-source
  indexed/stale/failed counts.

**FileRepository count methods** (`orbok-db`)
- `count_with_status(status)` — global file count by status.
- `count_for_source_with_status(source_id, status)` — source-scoped count.

**Sources view** (`orbok-ui`)
- Path text-input always visible: user types/pastes a folder path and
  presses Enter or clicks the button to add a source.
- Per-source Remove button dispatches `Message::SourceRemoved(source_id)`.
- `Message::SourcePathChanged`, `RequestAddSource`, `SourceAdded`,
  `SourceRemoved`, `ScanCompleted`, `HealthUpdated`, `SourcesLoaded`
  added to the message vocabulary.
- `SourceCard.source_id: String` — backend ID field for remove operations.

**Startup population**
- `load_initial_state` now populates `AppState.health` and
  `AppState.sources` from the catalog at startup, so the Indexing
  sidebar and Sources view show real data immediately.

### Tests
- `orbok-workers`: 84 tests (+9 covering source management, health
  queries, EmbeddingWorker model selection, hybrid search routing).
- Workspace total: **184 tests / 0 failures**.

---

## [0.9.1] — 2026-06-07 — Startup wizard + settings integration

### Added

**OrbokSettings** (`orbok-app/src/settings.rs`)
- `OrbokSettings` struct: `embedding_model_dir`, `reranker_model_dir`,
  `index_mode`, `locale`, `rerank_enabled`, `background_indexing`,
  `pause_on_battery`.
- `load_settings()` / `save_settings()` via `app-json-settings` v2
  (`ConfigManager<OrbokSettings>::new().with_filename("settings.json")`).
- Note in code: a `.with_app_name("orbok")` builder would guarantee
  consistent config paths when binary name differs — flagged for the
  crate author to consider.

**Model verifier** (`orbok-workers/src/model_verifier.rs`)
- `verify_embedding_model(model_dir: Option<&str>) -> VerifyOutcome`
  checks `onnx/model.onnx` and `tokenizer.json` for existence and
  size > 0. Runs in < 2 ms at startup (no SHA-256 hashing).
- `VerifyOutcome`: `Ready`, `NotConfigured`, `FilesInvalid { model_dir, issues }`.
- `FileIssue` with `FileIssueKind`: `NotFound`, `Empty`, `PermissionDenied`.
- `verify_outcome_summary()`: log-safe string that never includes paths.
- 7 unit tests covering all outcomes.

**Startup wizard UI** (`orbok-ui`)
- `WizardState` enum in `state.rs`: `NotConfigured`, `FileMissing`,
  `Checked`, `Ready`.
- `WizardFileCheck` struct: relative path, found, size_mb.
- New messages: `WizardPathChanged`, `WizardValidate`, `WizardChecked`,
  `WizardAccept`, `WizardSkip`.
- `views/wizard.rs`: four page functions (`page_input`, `page_checked`,
  `page_ready`) covering all wizard states.
- 18 new `MessageKey` variants with English + Japanese translations.
- `shell.rs`: wizard takes priority over normal navigation — when
  `state.wizard.is_some()`, the wizard is shown instead of the shell.

**Bootstrap update** (`orbok-app/src/bootstrap.rs`)
- `load_initial_state()` now:
  1. runs RFC-018 startup recovery
  2. loads `OrbokSettings`
  3. calls `verify_embedding_model`
  4. sets `wizard = Some(WizardState::NotConfigured)` on first launch
  5. sets `wizard = Some(WizardState::FileMissing { previous_dir })` when
     files are gone
  6. sets `capability = Hybrid` only when `VerifyOutcome::Ready`
- `persist_model_dir(dir)`: writes accepted model directory back to
  `OrbokSettings` via `save_settings`.
- `--check` output now includes model verification status.

**main.rs backend effects**
- `WizardValidate`: runs `verify_embedding_model` on the input path,
  builds file check results, dispatches `WizardChecked`.
- `WizardAccept`: calls `persist_model_dir` to write the accepted path
  to `settings.json` before the UI transitions to full mode.

### Tests
- `orbok-workers`: 75 tests (+7 model_verifier).
- Workspace total: **175 tests / 0 failures**.

---

## [0.9.0] — 2026-06-07 — Release Candidate

> **v1.0.0 not yet released.** This is the release candidate.
> v1.0.0 requires explicit project owner confirmation.

### Added

**DOCX extractor** (`orbok-extract/src/docx.rs`)
- Microsoft Word 2007+ (`.docx`) files extracted via ZIP+XML parsing.
- Reads `word/document.xml`, recovers paragraph text from `<w:t>` runs.
- `LocationQuality::Approximate` (paragraph order preserved; no byte offsets).
- Registered in `ExtractorRegistry` and `PluginRegistry`.
- Failure-isolated: parse errors return typed `ParserError`, no panic.

**HTML extractor** (`orbok-extract/src/html.rs`)
- HTML/HTM files extracted via pure state-machine tag stripper.
- Block-level elements (`<p>`, `<div>`, `<h1>`–`<h6>`, `<li>`, etc.) produce paragraph breaks.
- `<h1>`–`<h6>` headings tracked in `heading_path` (e.g. "Guide > Install").
- `<script>`, `<style>`, `<head>` content suppressed.
- Common entities decoded (`&amp;`, `&lt;`, `&gt;`, `&nbsp;`, `&quot;`).
- `LocationQuality::Approximate`.
- Registered for `.html` and `.htm`.

**End-to-end pipeline integration test**
- `e2e_full_pipeline_write_scan_index_search` in v09_rc:
  writes Markdown + HTML files, runs scan → extract → index → search,
  then verifies:
  - `ERR-4042` found and ranked first in `auth.md`
  - `snippet cache cleanup` returns results
  - HTML `client_secret` content is indexed and searchable

**Pre-release gate tests**
- `all_documented_file_types_have_extractor`: every extension claimed in
  `docs/src/users/file_types.md` has a registered extractor.
- `plugin_registry_all_extractors_have_privacy_notes`: all 5 plugins
  (markdown, docx, html, plain-text, pdf) have license + privacy note.
- `startup_recovery_clean_on_fresh_catalog`: RFC-018 recovery path.
- `pipeline_leaves_no_running_jobs_after_completion`: clean shutdown
  contract (no jobs stuck in `running`).

### Fixed
- **HTML skip-depth bug**: nested `<style>` inside `<head>` incremented
  `skip_depth` without a matching decrement, causing the entire document
  body to be silently skipped. Fixed: nested skip-depth only counts
  same-tag nesting (e.g. `<head>…<head>…</head>…</head>`).
- **Heading detection order**: closing `</h1>` was matched by the
  generic BLOCK_TAGS branch before reaching the heading branch, emitting
  headings as plain paragraphs. Fixed by checking heading close tags
  first in the dispatch chain.
- All 6 compiler warnings across orbok-search, orbok-extract,
  orbok-workers resolved. Build is warning-free.

### Tests
- `orbok-extract`: 29 tests (DOCX and HTML covered by v09_rc in
  orbok-workers, which is the integration host).
- `orbok-workers`: 68 tests (+12 covering DOCX, HTML, E2E pipeline,
  and pre-release gates).
- Workspace total: **169 tests / 0 failures / 0 warnings**.

---

## [0.8.0] — 2026-06-07 — All RFCs resolved

> **v1.0.0 is not yet released.** This release completes every RFC
> in the design set. v1.0.0 requires explicit project owner confirmation
> after the three release gate conditions are verified.

### Benchmark Results (RFC-016)

Measured on 100 synthetic documents (debug profile, keyword-only):

| Metric | Result | v1.0 Gate |
|---|---|---|
| Indexing throughput | 59.2 files/s | — |
| Search p99 | 31.18 ms | ≤ 200 ms ✓ |
| Recall@5 (keyword-only) | 75.0% | ≥ 75% ✓ |

Both v1.0.0 search performance gates pass even in the conservative
debug-profile, keyword-only configuration. With a real embedding model
in release mode, both metrics will improve further.

### Added

**RFC-023 — ANN decision documented**
- Measured exact cosine scan baseline: p99 < 35 ms at 100 documents
  (debug mode). ANN complexity is not justified at current scale.
- Decision: keep exact scan for v1.0.0; implement HNSW only when
  user corpora show > 200 ms p99 (tracked as future work).
- `bench_full_pipeline` test runs 100-document benchmark as a
  regression gate for search performance.

**RFC-024 — INT8 vector quantization**
- `quantize_to_i8`, `dequantize_from_i8`, `i8_vec_to_blob`,
  `i8_blob_to_vec`, `cosine_similarity_i8` in orbok-models.
- Storage impact: 4× smaller than FP32 (384 bytes vs 1,536 bytes/chunk).
  At 100k chunks: ~37 MB (INT8) vs ~147 MB (FP32).
- Quality loss measured: cosine similarity error < 0.02 for
  L2-normalized 384-dim vectors.
- `EmbeddingRepository::upsert_i8` stores INT8 vectors with
  `vector_format = 'int8'`; `list_active_i8_for_scan` dequantizes
  on read for exact cosine search.
- INT8 is the Space Saving mode default; Balanced/High Accuracy
  keep FP32.

**RFC-025 — Scanned document detection**
- `is_scanned_pdf(output, page_count)` in orbok-extract::pdf:
  returns `true` when a PDF has pages but zero extracted text.
- `pdf_page_count(path)` helper for the detection check.
- Clear `char_count = 0` signal enables the UI to show an
  "OCR required" notice. Full OCR engine integration deferred.

**RFC-028 — Plugin extractor architecture**
- `PluginManifest` struct: `plugin_id`, `display_name`, `extensions`,
  `author`, `license`, `builtin`, `privacy_note`.
- `PluginExtractor` wrapping a `DocumentExtractor` with its manifest.
- `PluginRegistry::default()` registers all built-in extractors
  (markdown, plain-text, pdf-lopdf) with proper manifests.
- Security contract documented: plugins receive only `ValidatedPath`;
  dynamic loading deferred until RFC-028 is fully activated.

**RFC-030 — Portable mode**
- `--portable` flag: stores catalog and cache in `./orbok-data/`
  instead of the platform app-data directory.
- `data_dir_for_args(portable)` in bootstrap resolves the correct
  path.
- Standard mode remains the default; portable mode is explicit.

**RFC-026 — Archived**
- Encrypted local indexes require a dedicated key-management security
  audit and are not suitable for pre-v1.0.0 implementation.
- RFC-026 moved to `rfcs/archive/` with rationale.

### Tests
- `orbok-models`: 11 tests (+4 quantization tests).
- `orbok-workers`: 56 tests (+10 covering v0.8 RFCs).
- `orbok-bench`: 1 integration test (full 100-doc pipeline benchmark).
- Workspace total: **157 tests / 0 failures**.

### RFC Status
- `rfcs/done/`: 31 RFCs
- `rfcs/archive/`: 1 RFC (RFC-026)
- `rfcs/draft/`: 0 (empty)
- `rfcs/proposed/`: 0 (empty)

---

## [0.7.0] — 2026-06-07

> **Note:** v1.0.0 is not yet confirmed. This release advances the
> pre-1.0 roadmap. See `ROADMAP.md` for v1.0.0 criteria.

### Added

**RFC-021 — Default Embedding Model Selection**
- New `orbok-embed` crate with the embedding backend factory:
  `create_embedding_model(config)` dispatches by `InferenceBackend`.
- `Mock` backend (always compiled): deterministic 8-dim vectors,
  no model files required — used in all tests.
- `OnnxRuntime` backend (`--features tract`): loads `.onnx` model via
  the pure-Rust `tract-onnx` runtime; `tract_backend.rs` is only
  compiled with the feature flag.
- `Candle` backend (`--features candle`): HuggingFace candle runtime;
  `candle_backend.rs` is only compiled with the feature flag.
- Without the feature flag, non-mock backends return an informative
  `OrbokError::Cache` with the feature flag name.
- **Recommended default model: `multilingual-e5-small`** (384-dim,
  Apache 2.0, 100-language support, ~118 MB). Selected because orbok's
  target use case includes mixed Japanese-English documents (RFC-014).
  `RECOMMENDED_HF_MODEL_ID`, `RECOMMENDED_MODEL_DIMENSION`, and
  `recommended_config(weights_path)` documented in the crate.
- Storage impact: 384-dim = 1.5 KiB/chunk (FP32). At 100k chunks: ~147 MB.

**RFC-022 — PDF Extraction Backend**
- `PdfExtractor` in `orbok-extract` using **lopdf** (pure Rust, MIT,
  no C FFI). Selected over pdfium (requires native library) for v0.7.
- Page-level text extraction: each page becomes one `ExtractedSegment`
  with `LocationQuality::PageOnly` (honest; line numbers unavailable).
  UI must not show false line numbers for PDF results.
- Failure isolation: per-page errors are swallowed; one bad page never
  stops extraction of the rest of the document (RFC-005 §13).
- Encrypted PDF → `EncryptedDocument` error category.
- Scanned/image-only PDF → zero segments, no error.
- `PdfExtractor` registered in `ExtractorRegistry` for `.pdf` extension.
- Japanese UTF-8 PDFs extract correctly; legacy SJIS/EUC not attempted.

**RFC-029 — Model Download Integrity and Trust**
- `verify_model_sha256(path, expected_hash)` in orbok-db: streams the
  model file and compares against a user-provided SHA-256 hex string.
- Returns `Ok(true)` on match, `Ok(false)` on mismatch, `Err` on I/O
  error. Path is not logged (NFR-014).
- `ModelRepository::locate()` registers an existing on-disk model file
  (manual placement, no automatic download — RFC-029 §9).
- `models.license_summary` stores the license string shown to the user
  before a model is used.
- `InferenceBackend` enum and `EmbeddingModelConfig`/`RerankerConfig`
  types added to `orbok-models` for full config-driven backend selection.

### Tests
- `orbok-embed`: 4 tests (mock backend, feature-flag error, defaults).
- `orbok-extract`: 29 tests (+14 covering RFC-021/022/029).
- Workspace total: **142 tests / 0 failures**.

### RFCs
- RFC-021, RFC-022, RFC-029 moved from `rfcs/draft/` to `rfcs/done/`.
- 26 of 31 RFCs now in `done/`.

---

## [0.6.0] — 2026-06-07 🎉 All Part 1–4 RFCs complete

This release completes the planned feature set defined in the initial
requirements document. All 23 implementation RFCs (RFC-000 through
RFC-020, RFC-027, RFC-031) are now in `rfcs/done/`.

### Added

**M10 complete — CleanupService end-to-end**
- `CleanupService` in orbok-workers: combines catalog-side cleanup
  (via `CleanupExecutor`) with cache-side cleanup (via `CacheService`)
  in one validated operation driven by `CleanupPlan`.
- `run_safe(plan)` — ordinary cleanup (snippet cache, search cache,
  stale indexes); guaranteed to never touch persistent source settings.
- `run_reset(plan, keep_settings)` — full catalog reset that also
  purges all localcache namespaces.
- `FullCleanupOutcome` reports `catalog_rows_deleted` and
  `cache_bytes_freed`.

**M12 backend infrastructure**
- `InferenceBackend` enum: `CandleCpu`, `CandleCuda`, `OnnxRuntime`, `Mock`.
- `EmbeddingModelConfig`: weights path, tokenizer path, dimension,
  max sequence length, backend, name/version.
- `RerankerConfig`: equivalent config for cross-encoder rerankers.
- `weights_exist()` validator on `EmbeddingModelConfig`.
- These types are consumed by the future candle/ONNX integration crates
  (RFC-021 implementation); the `MockEmbeddingModel` remains the
  fallback until a real backend is compiled in.

**RFC-019 — Test Matrix and Release Readiness**
- `.github/workflows/ci.yml`: four CI jobs:
  - **fast** (every PR): fmt, clippy, unit tests on non-GUI crates
  - **release** (main branch): release build, `--version`, `--check`, bench smoke
  - **security** (every PR): `cargo audit`, security test execution
  - **cross** (3 platforms): Linux, Windows, macOS smoke build
- `docs/src/maintainers/release_readiness.md`: release readiness levels
  RL-0 through RL-4, CI gate definitions, manual QA checklist,
  retrieval benchmark requirements, packaging checklist.

**RFC-020 — Documentation and User Guidance Structure**
Complete mdbook documentation covering all three user personas:
- **New users**: Features, Quick Start, Sources and Indexing, Searching,
  Storage and Cleanup, Local AI Models, FAQ
- **Intermediate users**: Settings Reference, Supported File Types
- **Maintainers**: Architecture Overview, Local Development, Testing
  Guide, RFC Index, Release Readiness

### Changed
- `rfcs/README.md`: all Part 1–4 RFCs now in `done/`; 0 in `proposed/`.
  RFC-021–030 remain in `draft/` as deferred future work.

### Tests
- `orbok-workers`: 46 tests (+9 covering M10/M12/RFC-019).
- Workspace total: **124 tests / 0 failures**.

---

## [0.5.0] — 2026-06-07

### Added

**RFC-012 — Model Registry and Installation Workflow (M12)**
- `ModelRepository` in orbok-db: full CRUD over the `models` catalog table
  with `insert`, `get`, `list_by_role`, `list_all`, `set_status`,
  `validate` (file-existence + dimension check), `locate` (register
  existing on-disk model), and `mark_embedding_dependents_stale`.
- `ModelRole` and `ModelStatus` enums with catalog-string round-trips.
- `ModelId` typed ID added to orbok-core.
- App works in keyword-only mode with empty model registry (RFC-012 §17).
- No model download occurs without explicit user action.

**RFC-015 — Security Hardening**
- `html_escape(raw)` in `orbok-search::snippet`: escapes `<>&"'` in
  snippet text before passing to the UI (RFC-015 §18 defense-in-depth).
- Security test module documents and exercises existing protections:
  PathGuard outside-source rejection, path-traversal via `..`, symlink
  escape blocking (all implemented in RFC-003/004, now explicitly
  labelled as security tests per RFC-015 §19).

**RFC-016 — Benchmark and Retrieval Evaluation Harness**
- New `orbok-bench` crate:
  - `corpus::generate(dir, n)` — synthetic Markdown documents (8
    templates: auth, storage, search, API, security, Japanese, code,
    models).
  - `queries::LABELED_QUERIES` — 8 labeled queries with expected
    document patterns.
  - `metrics::measure_search_latency` — p50/p95/p99 ms measurement
    with 3 warm-up rounds.
  - `metrics::compute_recall` — recall@5 against labeled queries.
  - `report::BenchmarkResult::write_json/write_markdown` — machine-
    readable and human-readable output (RFC-016 §12).
- Benchmark smoke test verifies the harness runs on a 10-document
  corpus without errors.

**RFC-017 — Packaging and Distribution**
- `--version` / `-V` flag in the orbok binary.
- `build.rs` in orbok-app embeds `CARGO_PKG_VERSION`.
- `scripts/checksum.sh` generates SHA-256 checksums for release archives.

**RFC-018 — Crash Recovery and Diagnostics**
- `run_startup_recovery(catalog, cache_path)` in orbok-workers:
  - Resets `running` → `queued` for jobs left by a crashed session.
  - Returns `RecoveryReport` with counts of reset and pending jobs.
  - Detects missing or corrupt cache DB (backup + recreate path).
- `check_catalog_integrity(catalog)` → `IntegrityReport`: detects
  orphaned child chunks, orphaned keyword/embedding records, and files
  without a parent source. Read-only; does not repair.
- `RecoveryReport` and `IntegrityReport` are printed at startup if
  anomalies are found.

**orbok-ui**
- `StorageDataReady` message and `storage_rows` field already wired
  in v0.4; `update_storage_accounting` now called after each pipeline
  run to keep storage view current.

### Tests
- `orbok-db`: 15 tests (model repo tested via v05 integration suite).
- `orbok-workers`: 37 tests (+11 covering RFC-012/015/016/018).
- Workspace total: **115 tests / 0 failures**.

---

## [0.4.0] — 2026-06-07

### Added

**RFC-010 — Optional Local Reranking**
- `CrossEncoderReranker` trait and `RerankCandidate`/`RerankScore` types
  in `orbok-models`.
- `MockReranker`: deterministic mock ordering by passage length (test-safe,
  no ML runtime required).
- `HybridSearchService::with_reranker()` builder: attaches optional
  reranker that reorders the top-N fused results using passage text.
- `Fast` search mode bypasses reranking (`Limits.rerank = false`).
- Search remains fully functional with no reranker attached (RFC-010 §20).

**RFC-011 — Storage Dashboard**
- `update_storage_accounting(catalog, cache_db_path)` in orbok-workers:
  measures actual storage by category (keyword index rows, embedding BLOB
  sum, snippet cache bytes, localcache DB file size, event log rows).
- `StorageDataReady` message and `storage_rows` field in orbok-ui `AppState`.
- Storage view renders per-category breakdown with MiB values.
- `orbok-app` exposes `persist_locale()` helper — locale changes are now
  persisted to the catalog `app_settings` table.

**RFC-013 — Search View and Result Explanation UX**
- `SelectResult(usize)` message and `selected_result: Option<usize>` in
  `AppState`; result cards are now buttons that trigger selection.
- `OpenSourceFile(String)` message (canonical path) dispatched to orbok-app.
- `StorageDataReady` message wires real storage data into Storage view.
- Search mode selector row in the Search view (Auto / Exact / Conceptual).
- `search_result_count(locale, n)` parameterized i18n message.

**RFC-014 — Japanese and Mixed-Language Search**
- Migration 0002 (`0002_trigram_index.sql`): adds `chunk_fts_trigram`
  virtual table (FTS5 trigram tokenizer, SQLite 3.53.2) and
  `keyword_index_records.trigram_fts_rowid` column.
- `ChunkRepository::insert_bundle` now indexes every chunk in both
  the unicode61 and trigram FTS tables atomically.
- `MultilingualKeywordEngine`: detects CJK characters in the query
  (hiragana, katakana, CJK unified ideographs); routes CJK queries
  through both unicode61 and trigram tables, merging and deduplicating
  results. English/identifier queries use only unicode61.
- `normalize_query()`: converts fullwidth ASCII/digits (ＡＢＣ→ABC)
  and trims whitespace — satisfies RFC-014 §10 test 1.
- `contains_cjk()`: character-class-based CJK detector.
- `HybridSearchService` now uses `MultilingualKeywordEngine` internally
  for all keyword retrieval.

**Other improvements**
- Locale persistence: `PersistLocale` message variant; orbok-app
  `persist_locale()` writes to catalog settings on locale change.
- `orbok-ui` i18n: added keys `SearchModeLabel`, `SearchModeAuto`,
  `SearchModeExact`, `SearchModeConceptual`, `SearchModeFast`,
  `BadgeKeyword`, `BadgeSemantic`, `BadgeFused`, plus parameterized
  `search_result_count` in English and Japanese.

### Tests
- `orbok-models`: 7 tests (+2 reranker tests).
- `orbok-workers`: 26 tests (+14 covering RFC-010/011/013/014).
- Workspace total: **110 tests / 0 failures**.

---

## [0.3.0] — 2026-06-07

### Added

**M7 — Embedding and Vector Search (RFC-008)**
- `EmbeddingModel` trait in `orbok-models` (RFC-008 §6): `embed_batch`,
  `name`, `version`, `dimension`. Implementations must run locally and
  never transmit text externally.
- `MockEmbeddingModel`: 8-dimensional deterministic mock using SHA-256
  as a pseudo-random source; L2-normalized output. Used for pipeline
  testing without a real ML runtime.
- Vector serialization helpers: `vec_to_blob`/`blob_to_vec` (FP32
  little-endian, RFC-008 §12.1).
- `VectorCandidate` type; cosine-similarity and L2-normalize utilities.
- `EmbeddingId` added to orbok-core.
- `EmbeddingRepository` in orbok-db: `upsert`, `list_active_for_scan`
  (joins with chunks to exclude stale chunks), `mark_stale_for_model`,
  `count_active`.
- `EmbeddingWorker` in orbok-workers: reads extraction cache → embeds
  chunk texts in batch → stores vectors. `with_mock` constructor for
  tests and no-model operation.
- `ExactVectorSearch`: cosine-similarity scan over all active embeddings
  for a model (RFC-008 §13 "exact search first").

**M8 — Hybrid Search and RRF (RFC-009)**
- `rrf_fuse`: Reciprocal Rank Fusion (k=60), deduplicating by chunk_id,
  producing `FusedCandidate` with per-source rank metadata (RFC-009 §7).
- `HybridSearchService`: `keyword_only` and `with_model` constructors;
  `search(query, mode, limit)` running keyword + vector retrieval,
  RRF fusion, and snippet loading in one call (RFC-009 §12).
- `SearchMode` enum (RFC-009 §8): `Auto`, `Exact`, `Conceptual`, `Fast`
  with per-mode candidate limits.
- Badge system: `MatchBadge::Keyword`, `Semantic`; fused results carry
  both badges when both retrievers contributed.
- `SearchMode` in `orbok-ui` `AppState`; `SetSearchMode` message.

**i18n additions (RFC-031)**
- New keys: `SearchModeLabel`, `SearchModeAuto`, `SearchModeExact`,
  `SearchModeConceptual`, `SearchModeFast`, `BadgeKeyword`,
  `BadgeSemantic`, `BadgeFused` — translated to English and Japanese.
- `search_result_count(locale, n)` parameterized message.

### Tests
- `orbok-models`: 5 tests (adds embedding/vector ops tests).
- `orbok-workers`: 12 tests (adds 7 RFC-008/009 integration tests:
  embedding generation, vector search, RRF fusion, model-change
  staling, stale-chunk exclusion, catalog isolation).
- Workspace total: **99 tests / 0 failures**.

---

## [0.2.0] — 2026-06-07

### Added

**M5 — Adaptive Chunking (RFC-006)**
- `orbok-extract` chunker module: structure-aware chunking for Markdown
  (one child chunk per heading section) and paragraph-based fallback for
  plain text, with overlapping windows for long sections.
- Parent-child chunk model: document-level parent chunk (ordinal 0) plus
  leaf chunks used for retrieval.
- Explicit location quality per chunk: `exact` for text/Markdown line
  ranges, `approximate` for fallback windows.
- Chunk content hash (SHA-256 of normalized text) for stale detection.

**M6 complete — Keyword Search Pipeline (RFC-007)**
- `orbok-workers` crate: synchronous `ExtractionWorker`, `ChunkAndIndexWorker`,
  and `run_pending` coordinator.
- **Replace-on-success** transaction in `ChunkRepository::insert_bundle`:
  new chunks and FTS rows committed atomically; previous active index
  survives any failure.
- `SearchService`: keyword search returning `Vec<SearchResult>` with
  dynamic snippet loading from source files (FR-091).
- `SnippetLoader`: reads stored line ranges from source files; returns
  `None` when source is unavailable without crashing.
- `SearchService::search` available for use by `orbok-app`.

**M9 partial — Search Result Display**
- `SearchResultDisplay` view-model struct in `orbok-ui`.
- Search view renders result cards: title, display path, heading context,
  dynamic snippet, and badge list.
- Running/no-results/results-ready states in the search view.

**RFC housekeeping**
- RFCs 001–007, 027, 031 moved to `rfcs/done/`.
- `rfcs/README.md` index rebuilt to reflect current state.

### Changed
- `AppState` gains `search_results: Vec<SearchResultDisplay>` and
  `search_running: bool`; `Message` gains `SearchResultsReady` and
  `SearchError` variants.
- `FileRepository` gains `get_by_id(file_id)`.
- `orbok-fs` now exports `GuardedSource`.
- `orbok-db/repo` now re-exports `ExtractionId`, `JobStatus`, `JobType`
  from `orbok-core` as convenience aliases.
- Baseline migration updated pre-release: `chunk_fts` drops `chunk_id`
  and `file_id` UNINDEXED columns (contentless tables store no values);
  `keyword_index_records` gains `fts_rowid INTEGER` for the chunk ↔ FTS
  row mapping.

### Tests
- `orbok-extract`: 15 tests (adds 6 RFC-006 chunker tests).
- `orbok-workers`: 5 integration tests covering the full
  extract → chunk → index → search pipeline, including snippet loading
  and rechunk-failure preservation.
- Workspace total: **88 tests / 0 failures**.

---

## [0.1.0] — 2026-06-07

### Added

**Foundation (M0–M1)**
- Rust 2024 edition Cargo workspace with nine crates.
- RFC-001: three-layer data lifecycle (persistent / rebuildable / ephemeral).
- RFC-002: SQLite catalog schema with append-only migrations, FTS5
  contentless keyword index, foreign-key enforcement.

**Source boundary (M2)**
- RFC-003: source registration, canonical path enforcement, symlink
  policy, hidden-file policy, sensitive-directory warnings.

**File scanner (M3)**
- RFC-004: recursive directory walker, nanosecond-precision mtime
  comparison, SHA-256 content hashing, stale/missing/discovered state
  machine, cancellation support, index-job queueing.

**Extraction (M4)**
- RFC-005: extractor trait, plain-text and Markdown extractors with
  line-aware offsets, normalization pipeline, extractor version tracking.

**Cache engine (Appendix A)**
- localcache 0.20.0 integration: `MetadataThenFullHash` change detection,
  namespace policy, plan-validated cleanup.

**Keyword search (M6 prototype)**
- RFC-007: FTS5 contentless engine behind `KeywordSearchEngine` trait;
  safe query building (RFC-015 injection neutralization).

**GUI and i18n (RFC-027, RFC-031)**
- snora 0.8 / iced 0.14 application shell with six-page sidebar.
- Typed i18n catalog: English and Japanese, exhaustive at compile time.
- Headless `--check` mode for CI / display-less environments.

### Dependencies (pinned)
- localcache 0.20.0 (mtime nanosecond precision, schema v5).
- rusqlite 0.40 (single libsqlite3-sys instance shared with localcache).
- iced 0.14 via snora 0.8.
