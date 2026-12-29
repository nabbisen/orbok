# Closure Record — RFC-066: Easy to Read, Easy to Use

**RFC:** [066](../done/066-easy-to-read-easy-to-use.md)
**Format:** RFC-063 §6.1/§6.2 option B.
**Implemented by:** Task 140 (orbok's own part, released in 0.31.0), Task
151 (keyboard reach and snora 0.67, HANDOFF-066), Task 158 (snora 0.69 and
the 550 px minimum window, released in 0.32.0). None of these tasks is
git-tracked (RFC-063 §5); their files are under `.git-exclude/tasks/dev-team/`
and `.git-exclude/review-request/` (320, 328, 336), and the reviews under
`.git-exclude/reviewed/`.
**Transcribed, not re-derived,** from what was run and reviewed between
2026-11-14 and 2026-12-15. **Released in 0.32.0** (tag `0.32.0`, commit
`62d6dd5`).

---

## §6 acceptance criteria

### 1. The sidebar shows every name in words at every text size and in both languages, and has no hover-only names.

→ what was run: Task 148's layout matrix (`crates/ui/src/tests/task148_layout_matrix.rs`),
every page drawn through the real shell, at every `TextScale`, in both
locales, at 550 × 1400 and 1280 × 720, with `sidebar_group_labels` held
"strict" (each name at least its natural width).
→ what was observed: all three names (Search, AI, Settings / 検索, AI, 設定)
are present and fully visible in every combination. Removing the AI item's
name made the matrix fail on every shell page (mutation P4, Review 336's
predecessor Review 328 §1). The names come from snora's labelled sidebar
(`SideBarLabels::Beneath`, snora ≥ 0.57), not tooltips.
→ where verified: `cargo test -p orbok-ui --lib task148_layout_matrix`, in CI
on every push; 0.32.0's CI run `49410667586`.

### 2. Text size has four steps up to ×2.0. Every page at ×2.0, at the narrowest window and in both languages, has no clipping or overlap (`iced_test` checks plus a manual pass under the GUI rule file).

→ what was run: `TextScale::ALL` (Default, Large ×1.25, Larger ×1.5, Largest
×2.0; `crates/ui/src/theme.rs`); the layout matrix's every-text check (every
non-empty text inside the window, not squeezed, not clipped sideways) and its
strict check for labels with no room to wrap, at the minimum window orbok
allows (`window_settings()`'s `min_size`, 550 × 360, asserted by
`the_window_settings_carry_the_minimum_size`).
→ what was observed: every page passes at ×2.0 in both languages at 550 px.
The minimum was measured by the matrix itself: 450–540 px fail ("Models"
squeezed in English), 550 px passes everything (Task 158). The wizard's Skip
button, once squeezed to 0 × 0 at ×2.0, scrolls into reach (Task 140).
→ where verified: CI on every push; headless pictures in
`.git-exclude/evidence/task140/` (worst case ×2.0, Japanese, the narrow
window, for each page), looked at in Reviews 320 and 336.

### 3. The first screen offers Language and Text size.

→ what was run: `views/wizard.rs` (lines 217–219 at `62d6dd5`) builds the
first screen from `language_choice_row` and `text_scale_choice_row`, the same
components and copy as Settings.
→ what was observed: the wizard's first screen opens with Language and Text
size above everything else, in both languages and at ×2.0, in the headless
pictures `wizard-worst-case-ja-largest-narrow` and
`wizard-baseline-en-default-1280x720` (Review 320 §1).
→ where verified: by the pictures, and since 2026-12-15 by
`the_wizard_s_first_screen_matrix` (`crates/ui/src/tests/task148_layout_matrix.rs`,
Task 160, `fb76569`), which expects both language choices and every text
size's label on the first screen, present and fully visible, in every
combination. Removing `language_choice_row` from the first screen made it
fail ("\"English\" is not on the page").

### 4. `a11y.rs` audits every rendered text pair at 7 : 1, the accent and the placeholder included. The only exceptions are listed with their snora reason, and removed when snora delivers.

→ what was run: `contrast_usage_guard_all_presets` (`crates/ui/src/tests/a11y.rs`)
over `RENDERED_PAIRS` (12 pairs: body and secondary text, the accent as link
text on background and on surface, the placeholder, and every badge and
button pair) × 4 presets (`light_aaa`, `dark_aaa`, both high-contrast);
`text_input_style_wires_the_right_palette_roles_in_every_preset`
(`crates/ui/src/tests/components.rs`).
→ what was observed: every pair ≥ 7.0 (lowest 7.05). 0.31.0 listed the two
exceptions with their snora reason (inactive tab names at 6.1 : 1, some
hovered or pressed button labels at ≥ 4.5 : 1; snora ≤ 0.62); 0.32.0
removed them when snora 0.63+ held every drawn word to the palette's level,
and its CHANGELOG names them as closed.
→ where verified: CI on every push; the 0.31.0 and 0.32.0 CHANGELOG entries.

### 5. No instruction lives only in a placeholder.

→ what was run: every `text_input` reviewed (Review 320 §1, Task 140 §2's table).
→ what was observed: the add-folder field's "Or type a path manually…" is a
visible label above the field (`views.rs`). The search box's placeholder
repeats what the page's heading and Search button already say. The wizard's
path field sits under body text that explains it. Every placeholder uses the
theme's secondary text colour, audited at 7 : 1 (criterion 4).
→ where verified: Review 320.

### 6. Every control kind measures at least 44 × 44 px at Default.

→ what was run: `crates/ui/src/tests/task140_controls_are_at_least_44_square.rs`:
`icon_primary_is_at_least_44_square`, `icon_secondary_is_at_least_44_square`,
`a_choice_option_is_at_least_44_square`, `a_switch_is_at_least_44_square`,
`a_result_card_is_at_least_44_square` and the folder card's action. The
button and choice cases click the four corners of a 44 × 44 square centred on
the label and require the control's own message from each. The layout matrix
also holds every choice option to 44 at every text size and window.
→ what was observed: every kind clears 44 × 44. Mutations that shrank a
choice option's or a button's padding failed these tests (T5, T6; Review 327).
→ where verified: CI on every push.

### 7. Links are underlined.

→ what was run: `components::link` (`crates/ui/src/components.rs`) calls
`snora::design::button::link` for every available link ("Choose a folder",
"Choose another folder").
→ what was observed: snora 0.69's `design::button::link` draws its label with
its own `Underlined` widget (`snora-widgets` 0.69.0, `design/button.rs`,
line 251). An unavailable link is plain text, not a link.
→ where verified: by reading orbok's and snora's sources; the Search page's
headless pictures.

### 8. Headings are semibold in both languages, or the fallback is recorded.

→ what was run: `views::title` and `views::heading` apply `theme::semibold()`;
`scripts/check-design-tokens.sh` fails any `title_s`/`title_m` text without
it (one numeric stat value is excluded, with its reason in the source);
`task140_semibold_headings` (`crates/ui/src/tests/task140_evidence.rs`).
→ what was observed: removing the semibold font from `views::title` made the
design-token gate fail (T8; Review 327). In the pictures
`semibold-heading-en` and `semibold-heading-ja`, both languages render visibly
heavier than body text (Noto Sans and Noto Sans CJK), so no fallback was
needed.
→ where verified: the design-token gate in CI; the headless pictures.

## Criteria not met, and why this closes anyway

- **Criterion 2's "manual pass under the GUI rule file"** was made with
  headless pictures rendered by `iced_test` (real fonts, real layout), not in
  a real window. The owner's Test Optimization Rules (2026-11-11) put such
  checks at the cheapest level that proves them, and sizing a real window
  on the shared desktop awaits the owner's decision on the GUI rule. What a
  real window adds here is font rendering, and the semibold pictures already
  showed that.
- ~~Criterion 3 has no automated assertion yet~~ — added after closing,
  2026-12-15 (Task 160, `fb76569`); see criterion 3.

## Follow-up after closing (HANDOFF-066 follow-up, accepted 2026-12-29)

`rfcs/handoffs/HANDOFF-066-follow-up-snora-0.74.md` brought back what RFC-066 had to give up in 0.32.0, through snora 0.69 → 0.77. It ships in 0.33.0.

- **Choices have arrow keys again.** `components::choice` is a `radio_group`; the search mode's "By meaning", without a model, is a disabled option the arrows skip.
  - Every option's 44 px floor is checked in the layout matrix, by click probe, in both locales and at every window size. The mutation was made on orbok's real floor (`theme.rs` `targets.min` 44 → 36: 10 failures; Review 341).
  - Arrow movement itself is snora's: in snora 0.76 a click does not focus a control, so `iced_test` cannot reach it. orbok's own part, the disabled set, is tested (Review 340).
- **Disabled controls are legible, with a slash, not faded** (snora 0.73/0.74). Controls that did not fit were invisible yet pressable; they no longer are (snora 0.76).
- **"Follow system" chooses high contrast** when the system asks for more contrast (`system-appearance`; four-row table tested). The Settings hint and `docs/src/intermediate/settings.md` say so in plain words.
- **Tab is answered by `render` itself** (snora 0.77). The startup-failure window is wrapped in `answer_tab`. Both are proven headless by `event::Status::Captured`, with a mutation.
- **Per-row controls carry ids from their row's key,** unique on the page, tested with two rows per page.
- Reviews 339–341 and 345.

**Still not met:** criterion 2's real-window pass, as above. A real-window Tab check joins it, behind Owner Task 007.
