# HANDOFF-066 follow-up: snora 0.74, choices with arrow keys, and "Follow system" with more contrast

**RFC:** [RFC-066](../done/066-easy-to-read-easy-to-use.md), closed in 0.32.0 ([closure record](../closures/066-easy-to-read-easy-to-use.md)). This is the follow-up that Task 158's "Later" section promised for after 0.32.0.
**Written:** 2026-12-22, by the architect.
**Lands in:** the next release (0.33.0). No version number is created by this work.

## Why

RFC-066 shipped with three things it gave up, each for a reason outside orbok:

1. **Choices lost their arrow keys.** `components::choice` is one `snora::control` per option, because snora's `radio_group` could not disable a single option (HANDOFF-066 §3.1, Review 328 §3.1). snora 0.71 added `disabled_options`, at orbok's request.
2. **Disabled controls were faded.** Up to 0.73, a disabled button or chip was drawn at about 45 %, which can fall under 4.5:1. snora 0.73 (form controls) and 0.74 (buttons, chips, `snora::control`) draw them legibly, with a slash, no fade.
3. **"Follow system" could only follow light or dark.** It could not follow a person who asked their system for more contrast. snora 0.72's opt-in `system-appearance` feature reports that.

The sources are snora's letter (`.git-exclude/upstream/snora/receive/0.74.0/snora-0.74.0-to-app-teams-release-news.md`) and its five migration guides, `https://nabbisen.github.io/snora/guides/migration-0.69-to-0.70.html` through `migration-0.73-to-0.74.html`. **Read the five guides before starting.**

## What the architect already checked (2026-12-22)

These need no work. Re-check only if the code changed since `fb76569`.

| snora change | orbok |
|---|---|
| 0.70/0.73: toast relay removed (`Holds`, `on_toast_attention`, `toast::subscription`, `with_created_at`, `is_expired`) | Not used |
| 0.71: `header_menu` rustdoc correction | Not used |
| 0.71 §9: yanked `owned_ttf_parser` 0.25.1 | Lockfile has 0.25.3 with `ab_glyph` 0.2.33 |
| 0.72/0.74: `snora_interaction` removals (`Keyed`, `Control::on_key`) | Not used directly |
| 0.74 §4: "caller text is never clipped" and "no IPC" | Not quoted anywhere in `docs/`, `rfcs/` or `README.md`. orbok's `.cargo/audit.toml` already names the D-Bus reading (Task 138) |
| 0.74 §3: iced's `text_input` is unchanged | orbok's four inputs (`crates/ui/src/views.rs` ×2, `crates/ui/src/views/wizard.rs` ×2) are never disabled and are styled by `components::text_input_style`. **Decision: they stay iced's in this handoff** (see §5) |
| 0.74 §4: the side bar and tab bar are quadratic in item count | orbok's are under 10 items; not seen |
| snora 0.74.0 on crates.io | Yes, not yanked |

## §1 The upgrade: 0.69 → 0.74

`Cargo.toml` (workspace): `snora = { version = "0.74", features = ["design", "system-appearance"] }`, with the `system-appearance` feature added in §4. Keep the comment above the pin true.

The compiler names every site. What it will ask for:

- **0.70: `.into()`** where `design::button::*` or a chip is returned, stored or collected as an `Element`. The 3 wrappers in `crates/ui/src/components.rs` (`primary`, `secondary`, `ghost`, about lines 645–705, and the `danger` one near 819) are the expected sites.
- **0.74: the writing direction as the last argument** of `button::*_maybe`, `chip::filter`, `snora::control` and `snora::design::control`. There are about 44 `snora::control(` sites in `crates/ui/src`.
  - **Do not write `LayoutDirection::Ltr` 44 times.** orbok already writes it literally at `views.rs:434`, `shell.rs:369`, `shell.rs:499` and `components.rs:250/783/874`. Add **one** function, `components::direction()` (or a field the view functions already receive), that returns orbok's direction. Make every one of those sites and every new one read it. orbok has no right-to-left locale today, so it returns `Ltr`; the point is that adding one later changes one line.
- **0.70: focus follows a control's id.** In a debug build snora prints one line on standard error per control that has focus, no stable id, and controls before it that changed. Run the app once in a debug build, go through Search (results arriving), Sources (a scan adding rows) and History, and give each named control a stable id made from the row's own key (not its place, not `Id::unique()` in `view`). List what was named in the review request.

## §2 Wider controls: 44 px, in every state

From 0.74, **every button, chip and `snora::control` with words is 44 px wider at 100 % text, and 84 px wider at 200 %, enabled too.** The room keeps the slash from moving anything when the control is disabled.

1. **Controls that are only an icon or a mark** get `.mark_alone()`, so they keep their size. Find them by their content (`icon_text(..)` alone, a ×). `views.rs:120` is one.
2. **The Task 148 layout matrix decides the rest.** It runs every page × locale × text scale × window size, NARROW (550 × 1400) included, with the strict natural-width check. Run it on CI, not locally.
3. **If a page no longer fits at 550 px,** fix the page first: let a row of buttons wrap, or move a secondary action. Raising the minimum window width (`crates/app/src/main.rs:348`) is the last resort. If it is needed, find the new width in 10 px steps as Task 148 did, write the number and the failing page in the review request, and update every place that states 550 (`grep -rn 550 crates/app/src docs/src rfcs/handoffs/HANDOFF-065-flatpak-on-flathub.md`).
4. **The Task 140 hit-area tests** (click each corner of every target) must still pass. A wider control only makes that easier, but a `.mark_alone()` one must still reach 44 × 44.

## §3 Choices go back to `radio_group`

`components::choice` (`crates/ui/src/components.rs:160`, 7 callers) becomes a `snora::radio_group` (or `snora::design::radio_group`, whichever is the design path orbok uses elsewhere):

- `.horizontal(true)` where today's choice is a row.
- **The search mode's "By meaning", without a model, is `.disabled_options([..])`,** not a separate control. Keep the sentence after the group that says why it cannot be chosen (snora's recipe, *An option that cannot be chosen yet*).
- An option's label is its `to_string()`. Wrap each value in a small type whose `Display` is the translated label and whose `PartialEq` compares the value. Do not compare translated strings.
- `.id(..)` with a fixed id per group.
- **Rewrite the doc block above `choice`** (lines 135–159). It explains why `radio_group` was not used. That is now history: keep one line pointing at Review 328 §3.1 and this handoff.

**Tests change shape, not strength:**

- **Task 151 keyboard matrix.** A group is now **one** Tab stop, not one per option. Change the expectation to match, and add what replaces per-option reachability: **from the group's stop, the arrow keys reach every option that can be chosen, and skip the disabled one** (both directions, and when wrapping). Do it for every choice on every page, as the matrix does for Tab.
- **Task 140 hit areas.** Each option, not only the group, must still be at least 44 × 44. snora 0.68 gave each option its own minimum; the corner clicks prove it.
- **Task 160's wizard first-screen test** names the options of Language and Text size. Keep it failing when either choice is removed.
- Any test that read a choice as N `snora::control`s is rewritten to read the group. **Do not delete a test that went red. Make it check the same thing on the new shape.**

## §4 "Follow system" can choose high contrast

**Decision (architect, 2026-12-22, against RFC-066's aim for older readers):** adopt snora's `system-appearance`.

- In `crates/app/src/main.rs`, replace `iced::system::theme()` (boot, lines ~262 and ~430) and `iced::system::theme_changes()` (~291) with `snora::system::appearance_changes()`. snora says not to read both.
- `Message::SystemThemeMode(iced::theme::Mode)` (`crates/ui/src/state.rs:836`) carries the system's appearance instead: scheme **and** whether more contrast was asked for.
- **`Theme::System` resolves as follows:**

  | System says | Resolved theme |
  |---|---|
  | light | `Light` |
  | dark | `Dark` |
  | light + more contrast | `HighContrastLight` |
  | dark + more contrast | `HighContrastDark` |
  | nothing yet | today's default, unchanged |

  "Follow system" never lowers contrast (snora's `SystemAppearance::resolve` rule). A person who chose a theme by hand keeps it: only `Theme::System` follows.
- **`orbok-ui` does no platform I/O** (RFC-027): the subscription lives in `orbok-app`. `orbok-ui` only receives the message and resolves it, as it does today.
- **Tests:** extend `crates/ui/src/tests/task138_follow_system_follows_the_system.rs` to all four rows of the table. Add that a hand-chosen theme ignores the message, and that the message before any answer leaves the default.
- **Gates:**
  - On Linux the feature adds the same D-Bus crates as iced's `linux-theme-detection`, whose three advisories (RUSTSEC-2026-0370 to -0372) orbok already accepts in `.cargo/audit.toml`. Update that comment so it names `system-appearance` as a second reader.
  - `cargo deny check licenses sources` (RFC-067) and `scripts/check-publishable-deps.sh` must stay green. If a new crate's licence is outside `deny.toml`'s list, **stop and write it in the review request.** Do not widen the list.
- **Docs:**
  - `docs/src/intermediate/settings.md` names no theme today. Add a short Appearance part saying what "Follow system" follows, the four rows in plain words.
  - `docs/src/maintainers/accessibility.md` names `system-appearance` next to its four theme presets.
  - Settings' own description line for the theme choice says it too, in every locale.

## §5 Not in this handoff

- **snora's own text input.** orbok's four inputs are never disabled, and `components::text_input_style` already draws their edge, hint and value. Moving them is a change with no reader-visible gain today. **Revisit when an orbok input can be disabled.**
- **`snora::list`** (0.72), for rows that keep their state. §1's ids cover the focus problem. `snora::list` is a larger change to Search and Sources; it gets its own task if §1's warning list turns out long.

## Pictures

The disabled look changed twice (0.73 and 0.74) and every button is wider. **Make the pictures once, after §1–§4 are done.** Use the owner's rule file (`.git-exclude/rules/project-instructions-gui-common.md`): headless where it allows, isolated XDG directories. They cover:

- Settings/Search with "By meaning" unavailable, in light, dark and both high-contrast themes;
- one page with a disabled button;
- the narrowest page at 550 px.

Put them under `.git-exclude/` and list their paths in the review request.

**The metainfo's screenshots are renewed too** (RFC-065 Amendment 3; the Flathub submission should show the current app). Today's four are 0.29.0's Store pictures. Make the same four scenes again, in English, after §1–§4:
- search by meaning;
- search in the dark theme;
- Settings, privacy;
- the first run.

Rules for them:
- Put them in `packaging/flatpak/screenshots/`.
- Make them headless, at a window size Flathub's guidelines accept.
- Commit them on their own.
- Then point the metainfo's `<image>` URLs at **that commit's full hash** (not a branch, and not a tag that does not exist yet), with each caption still true.

The Windows Store listing keeps its own pictures; changing them is not part of this.

## Local machine

**CI first.** Build and test locally only the crate a step touches (`orbok-ui` for §2–§3), through `.git-exclude/tools/cool-run.sh`, and not while the load average says someone else is building. The layout and keyboard matrices run on CI.

## Done when

- [ ] snora 0.74 with `design` and `system-appearance`. Build warning-free, `--tests` included.
- [ ] One source of the layout direction; no literal `LayoutDirection::Ltr` left at a call site.
- [ ] Every control snora's debug warning named has a stable id; the list is in the review request.
- [ ] Icon-only controls use `.mark_alone()`. The Task 148 matrix (NARROW included) and the Task 140 hit areas pass on CI. Any change to the 550 px minimum is measured and propagated.
- [ ] `components::choice` is a `radio_group`. "By meaning" is a disabled option. The keyboard matrix proves arrow reach and the skip, and the 44 px per option is proven.
- [ ] "Follow system" follows all four rows of §4's table. Tests, `audit.toml` comment, user guide and Settings text are updated.
- [ ] cargo-audit, `check-audit-ignores.sh`, cargo-deny and `check-publishable-deps.sh` are green on CI.
- [ ] Pictures as listed.
- [ ] Review request in `.git-exclude/review-request/`, with the CI run id and its result first.

After it is accepted, the architect adds a follow-up section to RFC-066's closure record.

## Update 2026-12-24 (Review 339)

- **Target snora 0.76, not 0.74.** 0.76 fixes controls that did not fit being invisible yet pressable (`.git-exclude/upstream/snora/receive/0.76.0/`). 0.75 deprecates `FocusTokens::ring_color`: orbok reads `palette.focus` instead. Review 339 §3 lists what else 0.75/0.76 ask.
- **§1's stable ids are proven headless,** not by a GUI run. Every control repeated per row has an id from its row's key, unique on the page; a test with two rows checks it (Review 339 §2.3).
- **§3's 44 px per option stays in the layout matrix,** by click probe, at every locale and window size, as before (Review 339 §2.1).
- **§4's words** are given in Review 339 §5.
- **Pictures are headless,** independent of Owner Task 007.

## Update 2026-12-27: snora 0.77, before the pictures

snora 0.77.0: the letter is `.git-exclude/upstream/snora/receive/0.77.0/snora-0.77.0-to-app-teams-tab-works-by-itself.md`, and the guide is `https://nabbisen.github.io/snora/guides/migration-0.76-to-0.77.html`. **Do this before step 6,** so the pictures are made once, on the final version.

**What the architect checked (2026-12-27, by reading the code):**
- **The main window is `render` and nothing else** (`crates/ui/src/shell.rs`, `render(AppLayout::new(body).side_bar(side_bar))`). There is no layer of orbok's own stacked over it, so Tab keeps reaching every control with no `answer_tab`.
- **orbok wires Tab itself, through `iced::keyboard::listen()`:**
  - `shell.rs` `key_to_message` maps Tab to `Message::FocusNext` / `FocusPrevious`;
  - `crates/app/src/router.rs` (~882–891) turns them into `orbok_ui::focus_traverse`, which calls `snora::keyboard::traverse`.

  That listener hears only events no widget captured. Once `render` captures Tab, it no longer hears Tab, so nothing moves twice. The wiring is dead, and `traverse` is deprecated (removed in 0.80).
- **The startup-failure window** (`crates/ui/src/views/startup_failure.rs`, opened from `crates/app/src/main.rs`) does not use `render`. Today Tab reaches nothing there; only Escape closes it.

**Do:**
1. `snora = { version = "0.77", … }`. The build stays warning-free: no `#[allow(deprecated)]`.
2. **Delete orbok's Tab wiring:**
   - the two Tab arms in `key_to_message`;
   - `Message::FocusNext` and `FocusPrevious`, with their router arms;
   - `focus_traverse` and its `lib.rs` export.

   Keep the listener: it carries orbok's other shortcuts.
3. **Wrap the startup-failure view** in `snora::keyboard::answer_tab(..)`, so Tab reaches its Close button.
4. **Tests, reshaped, not weakened:**
   - `tests/a11y.rs` asserts "Tab → FocusNext" and "Shift+Tab → FocusPrevious". Replace them with the proof that the key is now taken by the view itself: with `iced_test::Simulator` on `OrbokApp::view()`, `tap_key(Named::Tab)` returns `event::Status::Captured`; so does Shift+Tab.
   - The same test on the startup-failure view, which proves item 3.
   - Keep a test that `key_to_message` returns `None` for Tab, so the listener can never move focus a second time.
   - **Mutation:** remove the `answer_tab` wrapper from the startup-failure view; that view's test must fail. Restore and `cmp`.
5. **Docs:** `docs/src/maintainers/accessibility.md` §"Tab" (~215–225) says orbok calls `traverse`. Say now that `render` answers Tab, that the startup-failure window is wrapped in `answer_tab`, and how the tests above prove it. Mark the old account as superseded, as you did for `radio_group`.
6. **Toasts** grow with larger text and stand aside from the focused control. No code change. If a layout or picture test shows a toast at larger text, expect it to move.

A real-window Tab check stays with the other GUI items behind Owner Task 007. The `Captured` test is the evidence until then.
