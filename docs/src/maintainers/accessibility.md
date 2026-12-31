# Accessibility

`orbok` targets **WCAG 2.1 Level AA** for its desktop GUI.

This document records the conformance target, the success-criteria checklist
with orbok's current status per criterion, known renderer limitations, and the
manual QA steps that gate each release at M13.

---

## Conformance target

| Scope | Standard | Level |
|---|---|---|
| orbok desktop GUI | WCAG 2.1 | AA |
| CLI output, log files | Not in scope | — |
| Docs site | Not in scope (future) | — |

---

## Success criteria checklist

### 1.1.1 Non-text Content

**Status: Not met for icon-only controls. Met for everything else.**
Corrected 2026-09-26 (Task 121, Review 299 §2); this entry read "Met".

Every status badge pairs a lucide icon glyph with a text label, so those are met.

**Icon-only controls have no accessible name.** They are the sidebar's three
navigation items, the dismiss `X` on a notice, and the recent-searches close `X`.
Each has a **visual tooltip** sourced from the i18n catalog. snora says plainly that
its tooltips are visual tooltips, not accessible names: they are not exposed to
assistive technology, because **iced 0.14 has no accessible-name API for buttons and
no accessibility tree**, and snora has none either. So the catalog string is what a
sighted pointer user sees on hover and is not what a screen reader receives. This
entry previously called those strings "the accessible text for those controls",
which they are not, and recorded the criterion as met on that basis.

**Cause:** a platform limitation of iced 0.14, not an orbok defect that a change of
ours could fix. **What would change the status:** iced exposing accessible names
(AccessKit), at which point the same catalog strings are the source. Until then the
dismiss tooltips added at snora 0.51 (`Notice::dismiss_tooltip`) are the same kind
and are not cited as meeting any naming criterion.

### 1.4.1 Use of Color

**Status: Met.**

Status is conveyed by three redundant channels: text label + lucide icon/shape +
tone colour. No status depends on colour alone. Verified by the
`status_badge_label_and_icon_invariant` test and documented in
`crates/ui/src/components.rs`.

**Notices, added 2026-09-02 (Task 037).** orbok also renders
`snora::design::notice::Notice` for `UserNotice` (`crates/ui/src/notice.rs`) —
download/search/folder failures, confirmations, diagnostics results. This is
Met, and for a different reason than the status badges above: `Notice`'s tone
(`UserNotice::tone`) only ever varies background/accent colour, but every
`UserNotice` variant supplies its own `title(locale)`/`body(locale)` text, so
"Folder could not be added" and "Recent searches cleared" are distinguishable
by their words regardless of tone. Proven, not asserted in a comment nobody
checks: `user_notice_text_never_relies_on_colour_alone`
(`crates/ui/src/tests/notice.rs`) iterates every `UserNotice` variant — kept
exhaustive by a local macro that generates both the variant list and a
non-wildcard match from one token list, so a variant added to the enum
without being added to the test fails to compile (E0004), not silently
undercovers — and asserts, in both locales, that `title`/`body` are
non-empty and that no two variants share the same `(title, body)` pair.

**State the dependency direction plainly, as the two entries below already
do:** this is the *third* time orbok has had to absorb the withdrawal of a
snora accessibility claim — `text_muted` at 0.34.0 (below), the
dialog-boundary rationale at 0.39.0 (§1.4.11 below), and now this one. snora
withdrew the equivalent claim about its own prefab `notice`/`toast` widgets
in 0.41.1 (RFC-089): both vary only background/accent colour by tone,
identical text otherwise — a real WCAG 1.4.1 gap in snora's own prefabs.
snora then **ruled at 0.48.0** (RFC-093 Q-1, in its 0.48.0 CHANGELOG) that no
non-colour cue is coming to those prefabs: the consumer supplies the non-colour
channel, and that division of labour is final, not deferred. Nobody here should
wait for one.
**orbok's own claim never rested on snora's** — this entry does not cite the
withdrawn claim, and the test above is what makes that true rather than
assumed. But the dependency direction still matters for whoever touches this
next: **adopting a snora widget whose tone is its only differentiator (a
toast, or `Notice` used with no caller-supplied text) would change this
answer**, and this entry's "Met" would need re-checking against whatever was
actually rendered, not just against `UserNotice`'s own text.

### 1.4.3 Contrast (Minimum)

**Status: Met (token layer).**

All body and label text renders on token-paired foreground/background roles
whose contrast is verified at the snora palette level and additionally guarded
by `crates/ui/src/a11y.rs`. The `contrast_usage_guard_all_presets` test runs
`a11y::audit` across all four theme presets and asserts AA ratios for every pair
orbok renders. All nine pairs are asserted at 4.5:1; no pair currently uses the
3.0:1 large-text/UI threshold.

**`text_muted`, corrected 2026-08-18.** This entry claimed the role was
"intentionally exempt". Two things were wrong with that:

- The exemption was justified by snora documenting `text_muted` as below-body
  contrast for decorative text. **snora withdrew that in 0.34.0**, stating the
  exemption "was ours, invented" — WCAG's exemptions are incidental, decorative,
  invisible text, logotypes and large text, and a role-level exemption is not
  among them. `text_muted` is now asserted against all three surfaces upstream.
- More simply: **orbok never renders `text_muted`.** Its only occurrence in the
  tree is the comment in `a11y.rs` that claimed the exemption.

So there is nothing to exempt. The correct statement is that the role is unused,
which is stronger than an exemption and needs no WCAG argument. **If it is ever
rendered, it must be added to `RENDERED_PAIRS` like any other text role** — do
not reinstate the exemption.

**snora 0.51 (2026-09-26, Task 121; source: snora's letter of that date and its
0.50 → 0.51 guide, §4).** Two figures that orbok's records could have relied on
were corrected upstream. (a) The **active-tab label** (1.4.3) drew on a filled
`primary.base` block on the **software renderer (tiny-skia)** from 0.41 to 0.50,
under 4.5:1 in five of six themes including all four design presets (2.66 / 2.49 /
2.05 / 1.79); on the default renderer (wgpu) it was on the page and fine. orbok's
users could reach tiny-skia (iced falls back to it when the GPU renderer cannot
start, or when `ICED_BACKEND` selects it), so orbok's tab bar was affected in that
case until this upgrade. From 0.51 the label is on the page on both renderers.
(b) The **active-tab indicator** (1.4.11) was 2.99:1 on stock `Theme::Dark`; all
four orbok presets were clear. It is now `primary.strong`, 3.70:1 or better
everywhere. This document stated neither figure before; both are recorded here so
that nobody cites the earlier behaviour.

### 1.4.4 Resize Text

**Status: NOT ASSESSED.** Added 2026-08-17 — this criterion was absent from the
checklist entirely, and adding it should not be read as adding a pass.

WCAG 2.1 AA requires text to be resizable **to 200%** without loss of content or
functionality. orbok's in-app control (`TextScale`, `crates/ui/src/theme.rs`)
offers **1.0× / 1.15× / 1.3× — a 130% maximum.** On the in-app control alone the
criterion is not met.

That is not the end of the question. 1.4.4 says *"without assistive technology"*,
and for a desktop application OS-level display scaling is a legitimate mechanism;
an iced application does respond to it. So whether orbok meets 1.4.4 depends on
whether it **reflows correctly at 200% OS scaling without losing content or
functionality** — text clipped, controls pushed off-screen, or dialogs unable to
show their buttons would all fail it.

**That is a manual check and has never been run.** It is a rendering outcome, not
a code property, so it cannot be settled from the source. Added as a row to Owner
Task 003 Part B's manual QA form.

Recorded as unassessed rather than guessed in either direction: the in-app
control's 130% ceiling makes a bare "Met" wrong, and the OS-scaling path makes a
bare "Not met" premature.

### 1.4.11 Non-text Contrast

**Status: Met — but this entry described a mechanism that does not exist.**
Corrected 2026-08-18, prompted by snora 0.34.0's own border-contrast repair.

It previously read: *"UI component boundaries (borders on surface) are included
in `a11y::RENDERED_PAIRS` at the ≥ 3.0:1 threshold."* **They are not.**
`RENDERED_PAIRS` holds nine pairs, every one of them text-on-background at
`min_ratio: 4.5`. No pair reads `palette.border`, and no pair uses a 3.0
threshold at all.

`crates/ui/src/a11y.rs` excludes `palette.border` **deliberately and with a
stated reason**, which is why the status is still Met: 1.4.11 applies to a
boundary only when the border is the sole means of conveying the component's
extent, and orbok's cards are defined by their `card::surface` fill.

That argument holds only while two things remain true, and both were re-checked
on 2026-08-18:

1. **orbok's cards are fill-defined.** `card::surface` and, since Task 031,
   the bespoke `components::selection_ring` (which sets `background` exactly
   as `card::selected` did, only the border source changed) — both fill
   styles. `card::selected` itself is no longer called anywhere in this tree.
2. **orbok does not render snora's dialog card.** orbok's confirmation dialog is
   bespoke (`components.rs`: *"no snora primitive yet"*), orbok calls
   `snora::render` rather than `snora::design::render`, and orbok renders no
   modal dim at all — its confirmations replace the page rather than overlay it.

   > **Rationale corrected 2026-08-20.** This read: *"RFC-039 made snora's dialog
   > card border-defined rather than shadow-defined — for that surface the border
   > *is* the boundary."* snora withdrew that in 0.39.0 after **arama** measured
   > it: `border ǀ dim` reaches **1.00:1 in every preset**, so the border is not
   > what separates the card from the dim; the dim-to-fill step carries it at
   > 3.16:1 or better. The border works at the card's *inner* edge.
   >
   > **The conclusion is unchanged and the reason is now different.** Adopting
   > `snora::design::render` would introduce a dimmed modal surface whose
   > separation we do not currently render or audit — so it still forces a
   > re-assessment, just not the one this text described.

**If either changes — adopting `snora::design::render` (upgrade-plan Phase 3), or
a border-defined surface of our own — this criterion must be re-assessed and a
border pair added to `RENDERED_PAIRS`.**

For the record: the border value orbok was rendering measured **1.28:1 (light)**
and **1.19:1 (dark)** until snora repaired it to ~3.1:1 in 0.34.0. Under the
exclusion above that was not an orbok conformance failure — but it is a
demonstration of why an untested role is worth naming as untested rather than
describing as covered.

### 2.1.1 Keyboard

**Status: Met.** Updated 2026-11-30 (Task 151, Review 328) after Tasks
024/027/035 first closed the walkthrough-blocking defect and a defined
remainder (history preserved below, not deleted: it explains *why* the
fix was a binding map first and a focus-target problem second).

**The fact that drove the remainder is now only half true:**

1. **iced 0.14 performs no Tab traversal of its own.** Still true:
   `Named::Tab` appears nowhere in `iced-0.14.0` or
   `iced_runtime-0.14.0`; focus movement requires the application to
   call an operation through a `Task`.
2. **orbok now calls `snora::keyboard::traverse`, not iced's own
   `focus_next()`/`focus_previous()` directly (Task 151 §2.3).**
   `Tab`/`Shift+Tab` map to `Message::FocusNext`/`FocusPrevious`
   (`crates/ui/src/shell.rs`), turned into that `Task` by
   `orbok_ui::focus_traverse` (`crates/app/src/router.rs`). `traverse`'s
   own operation also carries focus on from the control last clicked
   (snora RFC-121), not iced's behaviour.
3. **Only `text_input`/`text_editor` implement iced's own `Focusable`
   trait** in `iced_widget-0.14.2` — unchanged. But Task 151 §2.1/§2.2
   rebuilt every plain `iced::widget::button` with an `on_press` as
   `snora::control` or `snora::design::toggler`, each of which
   registers a focus target through **snora's own** focus system
   (`snora_interaction`), which `traverse`'s operation walks. Tab now
   reaches those controls too, not only the 4 text inputs.
   **`components::choice` is a `snora::design::radio_group` again**,
   superseding Review 328 §3.1's rejection of it (HANDOFF-066 follow-up
   §3, snora 0.74 with 0.71's `disabled_options`): the group, not each
   option, is the Tab stop, and the arrow keys move the selection
   between options inside it, skipping one that cannot be chosen (RFC-146
   R-2), in both directions and when wrapping past several in a row.
   This is what "reachable by keyboard" means for a choice now: Tab
   reaches the group, the arrows reach every *available* option inside
   it, and Enter/Space (or a click) choose one -- the same contract
   snora's own radio group ships for every one of its callers, not an
   orbok-specific per-option Tab scheme.

**Superseded 2026-12-27 (HANDOFF-066 follow-up, snora 0.77, RFC-161).**
Item 2 above is now only the record of how Tab worked from Task 151 until
this date, not current behaviour. `render` (`crates/ui/src/shell.rs`,
the whole main window) answers Tab and Shift+Tab itself now, walking the
same focus targets in the same order `traverse`'s operation used to:
snora's own `render` took over the move this task wired by hand. orbok
deleted its own wiring rather than keep it alongside snora's (it would
have moved focus twice, once inside `render`, once from the now-dead
`Message::FocusNext`/`FocusPrevious` arms) -- `key_to_message` returns
`None` for Tab/Shift+Tab (`crates/ui/src/tests/a11y.rs::
key_map_tab_does_nothing`), proving the deleted arms stay deleted. The
startup-failure window (`crates/ui/src/views/startup_failure.rs`) is not
`render` -- it has no `AppLayout` -- so it gets nothing for free; it is
wrapped in `snora::keyboard::answer_tab` instead, the function snora RFC-161
provides for exactly a window that holds more than (or none of) `render`.
Both are proven the same way: `iced_test::Simulator::tap_key` on the
real view (not the pure key map) must return `event::Status::Captured`
for Tab and for Shift+Tab (built by hand, since `tap_key` sends no
modifiers) --
`crates/ui/src/tests/keyboard_reachability.rs::tab_is_captured_by_the_view_itself`
for the main window, `crates/ui/src/tests/
task071_startup_failure.rs::tab_is_captured_by_answer_tab` for the
startup-failure one. Removing the `answer_tab` wrapper makes the second
test fail (`Ignored`, not `Captured`) -- the mutation proof in review
request 341.

**Why the original tests did not catch the pre-Task-151 gap, and what
replaced them:** `crates/ui/src/tests/a11y.rs` asserted that
`key_to_message` maps each shortcut to the right `Message` — true, and
irrelevant to whether the resulting action is *reachable*.
`crates/ui/src/tests/keyboard_reachability.rs` drives the real chain
(`key_to_message` → `AppState::update` → re-render) for the shortcut
map below. For "does Tab actually reach this control", Task 151 added
`crates/ui/src/tests/task151_keyboard_matrix.rs`: every real control
across Task 148's own page fixtures is confirmed as a genuine
`Candidate::Focusable`, not only a visible label — **but whether the
focus operation snora runs for Tab actually *moves* focus there, in order, is not
asserted by any automated test**. `iced_test::Simulator` has no runtime
and no public way to run an arbitrary `Operation`; this is the same gap
snora's own upstream test suite documents rather than papers over
(`snora-0.67.0/tests/sidebar_keyboard.rs`'s own module comment). The
manual walkthrough below is what actually exercises traversal order.

**What is bound**, covering the walkthrough-blocking case and the fixed
navigation/list/dialog surface:

| Shortcut | Action |
|---|---|
| `Ctrl/Cmd + K` | Focus Search view |
| `Ctrl/Cmd + ,` | Open Settings |
| `Ctrl/Cmd + 1`..`6` | Jump directly to a view, in the sidebar/tab-bar order (Task 124): 1 Search, 2 Folders, 3 Preparing, 4 Models, 5 Settings, 6 Storage |
| `Tab` / `Shift+Tab` | Move focus among **every real control on the page** (Task 151): the 4 text inputs, and every `snora::control`/`toggler`/`radio_group` -- not only the text inputs, as before Task 151. A choice is one stop for its whole group (HANDOFF-066 follow-up §3) -- see the Arrow row below for movement inside it |
| `Arrow Down`/`Up`/`Left`/`Right` (a choice group focused) | Move the selection to the next/previous *available* option, skipping one that cannot be chosen, in both directions, wrapping at the ends (snora RFC-146 R-2) |
| `Escape` | Close overlay / dismiss notice / **skip or back out of the wizard** / **cancel an in-progress model download** / cancel a confirm dialog / clear a list selection (priority order, first match wins) |
| `Enter` (search input focused) | Submit search |
| `Enter` (not typing) | Confirm whichever dialog/wizard page/list selection is active, if any (§ below) — on the Setup page this downloads the reviewed model |
| `Enter` / `Space` on a focused control (Task 151) | Press it -- the same message its own click sends; on a choice group, chooses the currently-selected option, which publishes nothing (snora's own rule, HANDOFF-066 follow-up §3 -- there is no more `Message::AlreadyChosen`) |
| `Arrow Down`/`Up` (Search view, not typing) | Select next/previous result |
| `Arrow Down`/`Up` (Folders view, not typing) | Select next/previous source |
| `Ctrl/Cmd + R` (Folders view, source selected) | Manual refresh for the selected source — "Check again" (missing/permission-denied) or "Prepare again" (active), mirroring the mouse-only button `sources_view` renders per source state (Task 035) |

**The wizard — the walkthrough's actual blocker — is fixed.** `Escape` on
the Setup/Checked/DownloadFailed pages performs the same zero-confirmation
fallback the mouse-only Skip button does; on DownloadConsent it mirrors
Cancel; on Downloading it requests cancellation (Task 027), mirroring
Task 025's Cancel button. A keyboard-only user reaching first launch is no
longer stuck.

**Setup's primary action, `DownloadModel`, is bound to `Enter` (Task 027).**
Task 024 left it unbound, reasoning that a global `Enter` binding could
fire alongside the page's own `text_input`'s `on_submit(WizardValidate)`
and double-dispatch. That reasoning does not hold: iced's `text_input`
captures every `Enter` it receives while it genuinely has focus
(`shell.capture_event()`, unconditional on modifiers), and
`iced::keyboard::listen()` — the subscription `key_to_message` runs
through — only ever receives events the widget tree left uncaptured. A
captured `Enter` never reaches `key_to_message` at all, so there is no
double-fire to guard against: with the path input focused, only its own
`WizardValidate` fires; with nothing focused, only `DownloadModel` fires.
Verified against the running application, not just reasoned from source
(see Review 185 §4's original claim and its correction in the Task 027
review request).

**What was genuinely unbound before Task 151 — now reachable by Tab
instead of needing its own shortcut:** Settings' locale/theme/text-scale
pickers and its two toggles; Storage's three entry-point buttons; the
recent-searches panel's open/close/per-entry/clear-entry controls; the
search-location chip's remove and scope-toggle buttons; recent-folder
chips; Search's advanced-mode buttons; Sources' "Add folder" button; and
the wizard's own `WizardBack`. The per-button-shortcut scheme this entry
previously said was "not scheduled" was never built, and Task 151 closed
the actual need it existed for (every action reachable somehow) a
different way — one general mechanism (Tab), not ~19 individual
bindings.

**Nothing remains genuinely unreachable in the sense 2.1.1 used to mean
it.** Task 151 §2.1/§2.2 first tried `snora::radio_group` for
`components::choice`, which could not disable a single option (Settings/
Search's search-mode row: "By meaning" alone, without a model) while
the rest of its own group stayed reachable -- Review 328 §3.1 rejected
that design at snora 0.69 and rebuilt `choice` from one `snora::control`
per option instead. **HANDOFF-066 follow-up §3 (snora 0.74) moved it
back to `radio_group`**, now that 0.71 added `disabled_options` (one
option disabled, not the whole group) and 0.74 grows every option to the
44 px floor on its own (§2.5.8 below) -- the two gaps Review 328 found
are both closed upstream, not worked around in orbok. An unavailable
option (still just "By meaning", before a model is configured) is shown,
drawn with a slash across it (snora RFC-150), and is correctly skipped by the
arrow keys and by a click -- the normal behaviour of a disabled option,
not a half-reachable page. Every *available* option, including on that
same row, is reachable by the arrow keys once the group has focus,
regardless of the others' state, asserted at
`task151_keyboard_matrix::the_search_page_s_controls_are_focusable` for
the fixture where it matters (no model configured, orbok's own default)
-- that assertion still holds exactly as written, since it checks that
the option's own text sits inside *some* `Candidate::Focusable`, group
or not (see that file's own module comment).

### 2.1.2 No Keyboard Trap

**Status: Met — re-assessed 2026-12-31 (Task 165, the setup screens).**

Tab traversal reaches real controls, not only the 4 text inputs (2.1.1).
`render`'s own Tab handling runs `snora_interaction::TabKeys`. Through
snora 0.77 this entry recorded a no-wrap contract: Tab at the end of the
window left focus at nothing, until the next Tab restarted from the
first target. **Superseded by snora 0.78 (Task 164):** Tab from the last
control now goes to the first, and Shift+Tab from the first goes to the
last -- the window itself is a closed loop, never a dead end, which is
an even plainer way to meet this criterion than the old run-out-and-
restart behaviour. Proved against the real main window (`keyboard_reachability.rs::tab_wraps_without_ever_leaving_nothing_focused`/`shift_tab_wraps_without_ever_leaving_nothing_focused`), not inferred from the guide alone.

snora's own guide additionally says the loop stays inside an open
`snora::dialog`/`snora::sheet`, never escaping to the window behind it --
orbok has no instance of either widget (confirmed by grep across
`crates/ui/src`/`crates/app/src`), so that half of the guide's claim
describes nothing orbok actually renders. orbok's own "dialog" and
"question" screens are two different shapes, neither a snora
dialog/sheet: a confirmation banner (`confirm_reset` and friends) is
rendered inside the same `render`-wrapped tree as the rest of its page
-- confirmed Tab reaches it (`Status::Captured`), but whether it
*confines* Tab to just its own controls, the way a real dialog would,
is not verified here and is not claimed. The wizard screens are a
third shape again: `OrbokApp::view` returns them directly when
`state.wizard.is_some()` (`shell.rs`), bypassing `render`/`AppLayout`
entirely -- **through Task 164, Tab was not captured there at all**
(`Status::Ignored`, confirmed directly), a regression from Task 024's
own universal Tab binding that HANDOFF-066 (`9996d75`, 2026-12-27)
removed without noticing the wizard needed the same `answer_tab`
wrapper it gave `startup_failure.rs`'s window for exactly this shape.
**Fixed by Task 165:** the wizard branch is now wrapped in
`snora::keyboard::answer_tab` too, so Tab reaches every control on
every setup screen and wraps there, the same closed loop the main
window has -- proved per `WizardKind`, not just the default screen
(`keyboard_reachability.rs::tab_is_captured_on_every_wizard_screen`/
`tab_wraps_on_every_wizard_screen_without_ever_leaving_nothing_focused`/
its Shift+Tab twin). Unlike the main window's cycle, the wizard's is
trivially confined: nothing else is in the tree while a setup screen is
showing, so Tab cannot reach anything beyond that screen's own
controls -- not the same guarantee a real dialog/sheet would make
*inside* a bigger window, but the same end result here. `Escape`
remains the keyboard-only way *out* of every question and the wizard,
independent of whatever the Tab key does on each. No trap, for any of
these shapes.

### 2.4.3 Focus Order

**Status: Met, for what Tab now reaches — re-assessed 2026-11-30 (Task
151); previously corrected 2026-08-16, confirmed 2026-08-17 (Task 024).**

Task 024 wired real traversal among the 4 text inputs and recorded
buttons as outside any order because they were outside Tab's reach
entirely. Task 151 §2.1/§2.2 put every real control inside Tab's reach,
so this criterion now covers the whole interface, not a quarter of it.
orbok's column-based layouts match visual reading order throughout, and
each choice (`components::choice`) is one Tab stop for its whole group,
with the arrow keys moving the selection between options inside it in
the same order they are drawn (HANDOFF-066 follow-up §3, superseding
Review 328 §3.1's rejection of this shape at snora 0.69 -- see §2.1.1,
§2.5.8).

**What this status does not claim:** that the resulting Tab *order* has
been exhaustively verified end to end by an automated test alone.
`task151_keyboard_matrix.rs` confirms two things headlessly: every real
control is a genuine focus target, and (since Review 328 §3.3) the order
`Simulator::find`'s own tree walk reports Focusable candidates in --
which is the same order `render`'s own Tab handling walks the same tree
(2.1.1's "Superseded 2026-12-27" note: the same operation `traverse` used
to run) -- matches each page's expected reading order.
`keyboard_reachability.rs::tab_is_captured_by_the_view_itself` (2.1.1)
now proves the key really is taken by the view, one press at a time, not
only that the map or the tree order would be correct if it were -- but
proving every step of a multi-press traversal actually lands where the
tree order says, across a real event loop, is still the manual
walkthrough's job below.

### 2.4.7 Focus Visible

**Status: Met for everything Tab now reaches — re-assessed 2026-11-30
(Task 151); previously Partially met (known renderer limitation).**

**The blocking claim here was over-scoped. Re-assessed 2026-08-18** after snora
0.34.0 corrected the same over-statement in its own documentation at five sites.

It read: *"A token-driven focus ring on standard widgets cannot be delivered
through the snora style bridge in this iced version."* The accurate constraint is
narrower:

> iced cannot tell a style closure that a widget **iced** owns is focused.

A `container` style closure is an arbitrary `Fn(&Theme) -> Style`, so anything
**the application** already knows is available inside it — including a focused or
selected boolean driving border colour *and* width. **orbok already does this**:
`result_card` and `source_card` choose a selection ring over `card::surface` from
orbok's own `is_selected`, which is precisely the mechanism the old text said
could not be delivered.

So the criterion split into three, and as of Task 151 only one third is
blocked:

| Focus owned by | Ring renderable? | Status |
|---|---|---|
| **snora** — every `snora::control`/`toggler` reached by `Tab` (Task 151) | **Yes** | snora's own focus ring, drawn from the same `Tokens` orbok already passes it; not orbok's to re-derive or audit (RFC-033 §5.2's own line, same reasoning `a11y.rs`'s module comment applies to contrast) |
| **orbok** — list selection (`selected_result_idx`, `selected_source`) | **Yes, today** | rendered via `components::selection_ring`, token-driven (Task 031) |
| **iced** — the 4 text inputs reached by `Tab` | No — `Status` has no `Focused` variant | genuinely blocked |

For iced-owned focus the text inputs render their own cursor/caret, which is
visible feedback for those. **Before Task 151 this third was most of what Tab
could reach at all; after it, the 4 text inputs are the only remaining gap**,
not a representative sample of the whole interface.

**Not independently re-verified here that snora's ring actually renders
pixel-for-pixel on every one of orbok's converted controls** — that is
exactly the "running the Task actually moves focus, with a visible
result" half `iced_test::Simulator` cannot check (2.1.1's own note); it
is confirmed from snora's own source and RFC-116/134's own specification
(a focus ring draws, built in to `control`/`toggler`'s own rendering,
token-driven, not a caller-supplied override), not from a screenshot of
orbok's own running window. A real-window capture was attempted during
Task 151 and, per Review 328 §2, broke the owner's own rule against
floating or resizing a window on the shared desktop
(`scripts/gui-session.sh start` refuses to run without `--host-resize`
for exactly that reason, and it was passed anyway) -- not retried here.
A real capture, when the owner's own Owner Task 007 is answered and the
niri finding from it is addressed, is the way to close this line.

**Adopted 2026-08-24 (Task 031).** `snora::design::FocusTokens` (`ring_width`,
`ring_offset`, `ring_color`) drives `result_card`/`source_card`'s selected-state
border, replacing snora's fixed `card::selected` (a hardcoded `accent`/`2.0`
border with no way to pass a caller-supplied one). This was not a tidiness
change: probed across all four presets, `ring_width` is `2.0` in `light`/`dark`
but `3.0` in both high-contrast presets, with a different `ring_color` too —
`card::selected`'s fixed border expressed neither, so a high-contrast user was
getting the light/dark selection affordance in exactly the case a stronger one
was designed for them. `ring_offset` (`2.0` in all four presets, so no
per-preset signal exists on it today) is deliberately **not** expressed — an
inset ring, since `iced::Border` has no offset field and honouring it would need
padding or a nested container `selection_ring`'s doc comment names but does not
build, for a dimension nothing currently varies. Tested at the style level
(`selection_ring_style`, since `iced_test::Simulator` inspects rendered text,
not a container's border): a hardcoding guard mirroring Task 028's, and an
assertion that both high-contrast presets render strictly wider than their
light/dark counterparts — the actual defect this closes.

What we provide:
- Corrected 2026-08-17 (Task 024): the line here previously claimed "iced's
  own built-in keyboard focus traversal (operability — 2.1.1 — is met)" —
  false on both halves even before this task (iced 0.14 has no built-in
  traversal; orbok never called `focus_next`/`focus_previous` before Task
  024 wired it) and irrelevant to *this* criterion regardless, since 2.4.7
  is about focus being *visible*, not present.
- `render` (and `answer_tab` around the startup-failure window; snora
  0.77, RFC-161, superseding Task 151's own `focus_traverse` -- see
  2.1.1) moves focus among every real control plus the 4 text inputs.
  iced's text inputs
  render their own cursor/caret; every `snora::control`/`toggler`/
  `radio_group` (`components::choice` included, HANDOFF-066 follow-up
  §3) renders snora's own focus ring (Task 151) — the gap, before Task 151
  the whole non-text-input interface, is now only the controls iced
  itself owns outright (the 4 text inputs' own focus ring, as opposed
  to their caret, still has no `Focused` status to render from).
- Both selection-model list views use `components::selection_ring`
  (`tokens.focus`-driven, Task 031) as a visible selection indicator: the
  search results list, and, since Task 024, the Folders view.
- High-contrast themes maximise the visibility of affordances we can render,
  and since Task 031 that includes a wider, differently-coloured selection
  ring specifically, not just the presets' general contrast.

Tracked upstream: iced exposing focus state for widgets it owns directly
(the 4 text inputs' own ring, distinct from their caret). That remains a
real, if now narrow, dependency — Task 151 closed it for every snora
control, so it bounds a sliver of this criterion, not most of it. Do not
restate it as a blanket "cannot render a focus ring".

### 2.5.8 Target Size (Minimum)

**Status: Met — evidence corrected 2026-08-18.**

Prompted by snora RFC-061, which found its own `chip` dismiss control at
**15.0 px** against the 24 × 24 minimum. Asking the same question here exposed
two problems with this entry, though not with the targets themselves.

**1. The cited test does not verify the claim.** `primary_action_target_size`
asserts three inequalities on *token values* — `spacing.md >= 10`,
`spacing.lg >= 14`, `2 × spacing.md >= 24`. It never measures a widget. It
verifies the tokens *permit* an adequate target, not that any control is one.

**2. The claim was scoped to primary actions; the criterion is not.** WCAG 2.5.8
applies to every target. orbok's smallest controls are not primary actions — they
are the chips (`components::chip`) and the toggles still built with bare
`button(...)`, not the `[spacing.md, spacing.lg]` = `[12, 16]` this entry
described.

**The smallest target (updated 2026-09-17, Task 072 and Review 252 §3):** since
Task 072 the chips (the search location chip, the scope toggle and the
recent-folder chips) are `components::chip`, with `[spacing.xs, spacing.sm]` =
`[4, 8]` padding and a lucide icon sized to the label. Each chip renders
`meta_s` text — `body_small`, 14.0 px at the default scale — at iced's default
`LineHeight::Relative(1.3)`:

- **computed:** 14 × 1.3 + 2 × 4 ≈ **26.2 px**;
- **measured:** Task 072 measured the location chip at 31 px tall at display
  scale 1.2 (`.git-exclude/evidence/task072/`), **≈ 25.8 logical px**.

Both are above 24, with less margin than before. `TextScale` only increases
from there (1.0 / 1.15 / 1.3), so the default scale is the floor. Width is
label-driven and far larger.

The toggles still built with bare `button(...)` take iced's `DEFAULT_PADDING`
(5 px vertical, 10 px horizontal): 14 × 1.3 + 10 ≈ 28 px. This entry
previously named that 28 px as the smallest target, which the chips no longer
are.

So the status holds. **What was wrong was the evidence, not the outcome** — and
had a control been undersized, nothing in the suite would have caught it.

orbok's house rule of 44 px for primary actions (WCAG 2.5.5 AAA guideline) is
separate and unaffected.

**snora 0.51 (2026-09-26, Task 121):** the toast close target was 25.00 × 23.40
before 0.51, under 24 × 24, and is exactly 24 × 24 from 0.51 (snora's letter,
guide §4). orbok renders no snora toast; its notices use `Notice`, whose dismiss
control is a lucide `X` from 0.51. This entry does not cite a measured size for
the notice's dismiss target.

**Updated 2026-09-26 (Task 121 follow-up, Review 299 §3.1).** snora's RFC-061 chip
repair **now does reach orbok**: the search row's folder chip is snora's two-part
removable chip (`components::removable_chip`), so its `×` is a separate control.
It is a glyph-sized control that snora pads to a target, and it is **measured**:
24.8 × 26.2 px at every text scale (`crates/ui/src/tests/task121_folder_chip.rs`,
`the_x_target_is_at_least_24_by_24`, reading the button's bounds in the simulator),
above the 24 × 24 floor by 0.8 px in width. The recent-folder chips are still
single `button`s (`components::chip`) whose whole face is the target.

**Task 151 §2.1/§2.2 first tried `snora::radio_group` for
`components::choice`, and found it below orbok's own 44 px house floor
(WCAG 2.5.5 AAA guideline), though still above this criterion's own
24 px AA floor.** `radio_group` wraps its whole group in one
`skin.control`, whose own minimum governs the group's *outer* bounds,
not each option's own row (confirmed at the source: every option is a
bare `mouse_area` with no minimum of its own). With exactly one option
the group's minimum is that option, so it still reached 44; with two or
more sharing the group, each option's own row was only its label's
height plus a fixed 6 px padding, measured at 60.4 × 30.2 px for the
"Large" text-size option. **Review 328 §3.1 rejected `radio_group` over
this (and the §2.1.1 per-option-disable gap) and rebuilt `choice` from
one `snora::control` per option**, each with its own 44 px padding —
the same mechanism `icon_primary` already used. Re-checking that
restored floor across Task 148's own full matrix (§3.2) found one more
real gap, in two steps: a single-character Japanese label ("大", Large)
measured 40 px wide with the padding `choice` had used since Task 140 §3
(`[spacing.lg, spacing.md]`, asymmetric by design) — `spacing.md`'s
horizontal padding did not add enough width for a one-glyph label.
Moving it to `spacing.lg` on both axes (matching `control_padding`
itself) closed that gap **on this machine's own font rendering**, but
CI's own `ubuntu-latest` run of the same matrix (run `46432375110`)
measured the same control at 42.656 px, still under 44: the same glyph
renders narrower on that runner's own font stack, by enough to matter.
Padding moved again, to `spacing.xl` on the horizontal axis (48 px of
padding alone, added regardless of the glyph's own rendered width,
rather than a number tuned against one measurement) — robust to the
font-rendering variance between this machine and CI's three platforms,
not just a fix for the one number CI happened to report. The matrix is
green at every text size, language and window size, on every platform
the gate runs on (`task148_layout_matrix.rs`'s own `Target::Control`,
which measures the control's own bounds, not the bare label's —
`task140_controls_are_at_least_44_square::
a_choice_option_is_at_least_44_square` checks the same floor directly).

**Superseded 2026-12-23 (HANDOFF-066 follow-up §3, snora 0.74).** The
gap this entry spent its own history closing -- a `radio_group` option's
own row reaching only ~30 px tall, below the house floor -- is now fixed
*in snora itself*, not worked around in `choice`'s own padding: a new
`MinTarget` widget grows each option's pointer target to
`max(24 px, 1.5 × its text, tokens.targets.min)` at layout, the same
floor `Control` reaches for a real Tab stop, confirmed against the
vendored source (`snora-interaction::min_target`, whose own module doc
names the exact history this entry already recorded: "Each option was
that content plus 6 px above and below, 30.2 px tall at the default
text, and the group reached the token as a whole while no option did").
`choice` moved back to `radio_group` on this basis, so the padding
tuning this entry describes (`spacing.lg`, then `spacing.xl`) no longer
applies -- it was `choice`'s own workaround for a gap that is now
snora's job. `task140_controls_are_at_least_44_square::
a_choice_option_is_at_least_44_square` still checks the same floor
directly, reshaped for where the grown box now sits (that file's own
`option_anchor` doc comment explains why: an option's grown bounds are
not on any `Candidate` a bounds-only check can find, so the new version
anchors on the option's own dot and row centre and clicks, rather than
measuring a wrapping container that no longer exists).

**Historical account above, preserved as the record of why `choice` left
`radio_group` the first time and the padding path it used while away.**

### 4.1.2 Name, Role, Value

**Status: Partially met.**

Every interactive control that shows text has a text label and uses a native iced
widget (role). **Icon-only controls have no accessible name**: iced 0.14 exposes no
accessibility tree and no accessible-name API, and a tooltip is a visual aid, not a
name (see 1.1.1). Value exposure to the platform accessibility tree likewise depends
on iced's AccessKit integration, which is limited in v0.14. Labels sourced from the
i18n catalog are the source for the names when iced exposes the tree; until then
that is a limitation, not a mitigation.

---

## Known renderer limitations (iced 0.14)

These are owned, tracked decisions — not silent gaps.

| Limitation | Criterion | Mitigation | Upstream |
|---|---|---|---|
| No `Focused` widget status → iced cannot tell a style closure that a widget **iced owns** is focused | 2.4.7 | Application-owned selection *does* render a ring today, `tokens.focus`-driven and correct per preset since Task 031 (`components::selection_ring`); every `snora::control`/`toggler` renders **snora's own** focus ring since Task 151, which does not depend on iced exposing anything (snora owns the focus state itself, through its own widget tree); high-contrast themes | iced exposing focus state for widgets **it** owns directly — now only the 4 text inputs (their caret already shows focus; their *ring* does not). **Narrowed 2026-11-30 (Task 151)** — this row covered most of the interface before; see §2.4.7 |
| **Resolved upstream, snora 0.71/0.74** (was: `snora::radio_group` sizes a multi-option group's own outer bounds, not each option's, and disables a whole group, not one option) | 2.1.1, 2.5.8 | `components::choice` uses `radio_group` again (HANDOFF-066 follow-up §3): 0.71 added `disabled_options` (one option, not the whole group) and 0.74's `MinTarget` grows every option to the floor on its own. The letter reporting both gaps (`.git-exclude/upstream/snora/send/draft/orbok-snora-request-0.67.0-radio-group-options-2026-11-30.md`) is answered, not open | Closed by snora's own 0.71/0.74 releases, not an orbok workaround |
| AccessKit integration limited: iced 0.14 has no accessible-name API and no accessibility tree | 4.1.2, 1.1.1 | **None for icon-only controls** (their tooltip is visual only, see 1.1.1). Controls with a visible text label: the label is the name, and the i18n catalog is the source for when iced exposes it | iced roadmap item |
| `FocusSearch` targets a view switch, not the input directly | 2.4.3 (operability) | Switches to Search view; user's next keypress reaches input | Task 024 found `iced_runtime::widget::operation::focus::<T>(id)` genuinely exists in iced 0.14 (used for `focus_next`/`focus_previous` there) — this row's original claim that no such Task exists at all was wrong. Retargeting `FocusSearch` at it directly is a small, separate follow-up (needs an `Id` assigned to the search input), not done here. |

---

## Manual a11y QA (M13 gate)

Before each release, run through the following steps on at least one platform:

### Keyboard-only walkthrough

**Rewritten 2026-11-30 (Task 151)** after 2.1.1's own remainder list was
mostly closed by Tab now reaching every real control, not only the 4 text
inputs. History: the version before Task 024 described capabilities that
did not exist at all; Task 024's own rewrite then correctly scoped the
walkthrough to what was bound at the time, with a standing note not to
extend it until the remainder closed. It has now mostly closed, so this
version does extend it — the note's own condition.

1. **First launch, with no model configured:** confirm the setup wizard
   appears and blocks the rest of the app. Press `Escape`. Confirm the
   wizard closes and the Search view renders behind it — this is the
   walkthrough that originally found *"nothing worked at all."*
2. From the Search view, press `Ctrl/Cmd+1` through `Ctrl/Cmd+6` in turn:
   confirm each lands on Search, Folders, Preparing, Models, Settings,
   Storage respectively (Task 124's order).
3. On the Search view, `Tab` into the query input, type a query, press
   `Enter`: confirm it submits. With results showing, use `Arrow Down`/
   `Arrow Up` (not while typing) to move the selection; confirm the
   selected card shows an accent border.
4. On the Folders view with at least one folder added, use `Arrow Down`/
   `Arrow Up` to select a source (confirm the accent border), then press
   `Enter`: confirm it is removed. Press `Escape` after selecting one:
   confirm the selection clears without removing it.
5. **(Task 151; shape updated HANDOFF-066 follow-up §3) On the Folders
   view, `Tab` to "Add folder", to the folder card's own "Prepare
   again"/"Remove from orbok" actions, and to its coverage choice:**
   confirm the choice is reached as *one* Tab stop (not one per option),
   draws a focus ring around the whole group, and the arrow keys move
   the selection between its two options. Enter/Space on the
   already-selected option sends nothing visible -- the same no-op as a
   mouse click there.
6. **(Task 151; shape updated HANDOFF-066 follow-up §3) On the Settings
   view, `Tab` through the language, theme and text-size choices (each
   one stop for its whole group now), the two switches and "Clear
   recent searches":** confirm each choice group draws a focus ring, the
   arrow keys move its selection, and Enter/Space or a click chooses the
   selected option (no-op) or toggles a switch.
7. **(Task 151; shape updated HANDOFF-066 follow-up §3) On the Search
   view's Mode row (Auto / Keyword / By meaning), with and without a
   model configured:** confirm `Tab` reaches the row as one stop, and
   the arrow keys move the selection between Auto and Keyword, skipping
   By meaning when no model is configured (drawn with a slash, RFC-150)
   and reaching it too once one is. There is no separate Tab stop per
   option to check.
8. Trigger the Storage reset confirmation (mouse is fine to reach it —
   its own trigger button is not yet keyboard-bound, tracked in 2.1.1):
   confirm `Escape` cancels and `Enter` confirms.
9. Press `Ctrl/Cmd+K` from any page: confirm the Search view comes to
   focus. Press `Ctrl/Cmd+,` from any page: confirm Settings opens.

**Still mouse-only, not a walkthrough failure to report again:** Storage's
three entry-point buttons (step 8's own confirm dialog aside), and the
sidebar/tab-bar's own navigation (snora's own controls, not orbok's to
re-test here — RFC-033 §5.2).

### Screen reader spot check — BLOCKED, do not attempt

**Verified 2026-08-15:** `accesskit` appears nowhere in iced 0.14's source, and
iced 0.14 declares no accessibility feature to enable. It is absent from orbok's
dependency graph as a result. **orbok exposes no platform accessibility tree on
any platform**, so no screen reader can announce its cards, buttons or badges.

The steps this section previously listed — confirming that source cards announce
their content, that the danger button announces "Reset Catalog", that status
badges announce their labels — could never have passed. They are preserved here
as the specification of what to run *once the block clears*, not as work to do
now:

1. Navigate to the Folders view; confirm source cards announce their content.
2. Navigate to the Storage view; confirm the danger button announces "Reset
   Catalog" (or locale equivalent).
3. Confirm status badges announce their label text.

**This does not widen the conformance gap already recorded.** §4.1.2 above is
marked *Partially met* and the "Known renderer limitations" table names limited
AccessKit integration, with no mitigation for icon-only controls (§1.1.1). What changes here is
only that the QA procedure now matches that position instead of asking for an
outcome the architecture cannot produce.

**Reinstatement trigger:** iced exposing an accessibility tree. The labels are
already in place and would be the source of the names (§4.1.2), so
reinstating this is a QA change rather than a development one (for icon-only
controls, once iced also exposes accessible names: §1.1.1). Run it on Linux
with Orca; on Windows use NVDA in preference to Narrator, as it is what blind
Windows users predominantly run.

### High-contrast visual pass

Switch to each of the four non-System themes and verify:
- Body text is legible on all surfaces.
- Status badges are distinguishable: the trust badges (Needs update, File not found, Still being prepared, Partly prepared, Cannot open) and the match badges (Keyword, By meaning, Reranked; Needs update).
- Danger buttons are visually distinct from primary buttons.

### Grayscale status-distinguishability pass

Take a screenshot of the Search view with at least one result showing multiple
badge types, and desaturate it. Confirm each badge type is distinguishable by
its icon and label alone.

---

## Automated coverage

| Test | File | What it checks |
|---|---|---|
| `contrast_usage_guard_all_presets` | `tests.rs` | All `a11y::RENDERED_PAIRS` meet AA across 4 presets |
| `status_badge_label_and_icon_invariant` | `tests.rs` | Every tone maps to a non-null icon; badges build without panic |
| `badge_tone_mapping` | `tests.rs` | Stable label → Tone mapping |
| `key_map_shortcuts` | `tests/a11y.rs` | Shortcut keys → correct Messages |
| `key_map_view_shortcuts` | `tests/a11y.rs` | `Ctrl/Cmd+1..6` → correct view (Task 024) |
| `key_map_tab_does_nothing` | `tests/a11y.rs` | `Tab`/`Shift+Tab` → `None` (snora 0.77, RFC-161: `render` takes the key, not this map) |
| `tab_is_captured_by_the_view_itself` | `tests/keyboard_reachability.rs` | `Simulator::tap_key`/a hand-built Shift+Tab on `OrbokApp::view()` → `event::Status::Captured` |
| `tab_is_captured_by_answer_tab` | `tests/task071_startup_failure.rs` | Same, on the startup-failure window, proving its `answer_tab` wrapper |
| `tab_wraps_without_ever_leaving_nothing_focused`, `shift_tab_wraps_without_ever_leaving_nothing_focused` | `tests/keyboard_reachability.rs` | 60 presses against the real main window; focus checked live via `Focusable::is_focused` after every press, never nothing focused (Task 164, snora 0.78) |
| `tab_is_captured_on_every_wizard_screen` | `tests/keyboard_reachability.rs` | Tab and Shift+Tab are `Status::Captured` on every `WizardKind`, not just the default screen (Task 165) |
| `tab_wraps_on_every_wizard_screen_without_ever_leaving_nothing_focused`, `shift_tab_wraps_on_every_wizard_screen_without_ever_leaving_nothing_focused` | `tests/keyboard_reachability.rs` | The main window's wrap property (Task 164), proved separately for every `WizardKind` with a focusable control -- `ReadyInFlight` has none by design and is excluded, not silently passed (Task 165) |
| `key_map_source_arrows_scoped_to_sources_view` | `tests/a11y.rs` | Arrow keys route to Sources' own selection, not Search's (Task 024) |
| `key_map_enter_confirms_by_context` | `tests/a11y.rs` | `Enter` (not typing) dispatches the right concrete Message per dialog/wizard/list context (Task 024) |
| `key_map_no_text_swallow` | `tests/a11y.rs` | Printable keys not intercepted while typing |
| `dismiss_overlay_closes_reset` | `tests/a11y.rs` | Escape closes confirm_reset dialog |
| `dismiss_overlay_closes_clear_history_confirm` | `tests/a11y.rs` | Escape closes confirm_clear_history dialog (Task 024) |
| `dismiss_overlay_skips_wizard_on_setup` | `tests/a11y.rs` | Escape performs the wizard's zero-confirmation Skip fallback (Task 024) |
| `dismiss_overlay_cancels_download_consent` | `tests/a11y.rs` | Escape on DownloadConsent mirrors its own Cancel button (Task 024) |
| `dismiss_overlay_clears_list_selection` | `tests/a11y.rs` | Escape clears the active view's list selection (Task 024) |
| `key_map_escape_cancels_download_in_progress` | `tests/a11y.rs` | Escape on Downloading → `CancelDownloadInProgress`, not `DismissOverlay`; every other wizard kind still falls through (Task 027) |
| `result_navigation_bounds` | `tests/a11y.rs` | Arrow keys move result selection, clamp at bounds |
| `source_navigation_bounds` | `tests/a11y.rs` | Arrow keys move source selection, clamp at bounds (Task 024) |
| `primary_action_target_size` | `tests/a11y.rs` | Primary buttons ≥ 44 px at default tokens |
| `ctrl_digit_reaches_each_view_by_keyboard` | `tests/keyboard_reachability.rs` | `Ctrl/Cmd+1..6` reaches each view *through the rendered app*, not just the Message map (Task 024) |
| `escape_dismisses_wizard_and_reveals_the_view_behind_it` | `tests/keyboard_reachability.rs` | The walkthrough-blocking fix, end to end (Task 024) |
| `select_and_activate_a_source_by_keyboard` | `tests/keyboard_reachability.rs` | Arrow-select + Enter-remove a source, through the rendered app (Task 024) |
| `enter_on_setup_reaches_the_download_consent_page` | `tests/keyboard_reachability.rs` | `Enter` on Setup reaches and renders `DownloadConsent`, through the rendered app (Task 027) |
| `escape_on_downloading_requests_cancellation_through_the_real_chain` | `crates/app/src/model_flow.rs` | `Escape`'s Message reaches `model_flow::reduce` and actually sets `cancelling` — the chain `keyboard_reachability.rs` cannot cover, since `CancelDownloadInProgress` is model_flow-owned, not `AppState`-owned (Task 027) |
| `refresh_selected_source_by_keyboard` | `tests/keyboard_reachability.rs` | `Ctrl/Cmd+R` with a source selected fires `SourceRefreshRequested` for it (Task 035) |
| `refresh_selected_source_by_keyboard_fails_without_the_binding` | `tests/keyboard_reachability.rs` | No selected source, or the wrong view, and `Ctrl/Cmd+R` does not fire (Task 035) |
| `the_search_page_s_controls_are_focusable`, `the_folders_page_s_controls_are_focusable`, `the_settings_page_s_controls_are_focusable`, `the_wizard_s_first_screen_controls_are_focusable` | `tests/task151_keyboard_matrix.rs` | Every real on-press control across Task 148's own page fixtures is a genuine `Candidate::Focusable`, across the full text-size/locale/window matrix, search mode included even while one option is unavailable (Task 151, Review 328 §3.3) |
| `the_search_page_s_focus_order`, `the_folders_page_s_focus_order`, `the_settings_page_s_focus_order`, `the_wizard_s_first_screen_focus_order` | `tests/task151_keyboard_matrix.rs` | The page's own Focusable order (a proxy for Tab order) matches its expected reading order, both locales (Review 328 §3.3) |
| `a_choice_option_is_at_least_44_square` | `tests/task140_controls_are_at_least_44_square.rs` | A `components::choice` option (a `snora::design::radio_group` option since HANDOFF-066 follow-up §3) reaches the house 44 px floor (2.5.8), anchored on the option's own dot and row centre -- its grown bounds are not on any `Candidate` a wrapping-container search can find |
