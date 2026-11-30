# Implementation Handoff — RFC-066: Easy to Read, Easy to Use

**Project:** orbok\
**RFC:** 066\
**Lifecycle stage:** orbok's own part landed in 0.31.0 (Task 140). Keyboard reach and snora 0.67 landed on `main` and were accepted on 2026-12-01: §3 below is done (`bde976e`, `e314dd0`, `a541586`). Next: the closure record, once 0.32.0 ships.\
**Primary owner:** `crates/ui/src/components.rs`, `crates/ui/src/views.rs`, `crates/ui/src/views/`, `crates/ui/src/shell.rs`, `crates/ui/src/tests/`\
**RFC:** [`../accepted/066-easy-to-read-easy-to-use.md`](../accepted/066-easy-to-read-easy-to-use.md)

> **Scope rule:** every control reachable by keyboard, every word at 7 : 1,
> every control at least 44 × 44 px, at every text size, in both languages,
> at every window size orbok allows. A widget that can't hold one of these
> is reported to snora, never patched around locally.

---

## 1. What has landed

| Slice | Release | What |
|---|---|---|
| Task 140 | 0.31.0 | ×2.0 text ("Largest"), Large/Larger at ×1.25/×1.5, Language and Text size on the wizard's first screen, `light_aaa`/`dark_aaa` (7 : 1 for orbok's own text), `targets.min = 44`, semibold headings through `views::title`/`heading` (with a design-token gate), links, the placeholder colour, a 450 × 360 minimum window |
| Task 151 (`aef138b`) | — | snora 0.57 → 0.67, every migration guide in order; behaviour unchanged |
| Task 151 (`bbc7231`, `414bc65`) | — | every on-press control moved to a keyboard-reachable snora control (`snora::control`, `snora::design::toggler`); `snora::keyboard::traverse` behind Tab/Shift+Tab |
| Task 151 (`72a0406`) | — | the accessibility conformance notes; the CHANGELOG closes 0.31.0's two contrast limits (snora ≥ 0.63 holds every word it draws to the palette's level, in every state) |

**snora decisions recorded (0.66, 0.67):**
- **0.66:** snora's own marks (a notice's dismiss, a removable chip, a toast) are the text glyph "×" again. Accepted, with no workaround. The dismiss control still measures 44 × 44, and a chip's × 24.8 × 26.2.
- **0.67:** toasts and status notices carry an intent mark. **Kept on.** orbok's words say *what* happened, and the mark says *what kind*, by shape. That is this RFC's purpose for older and visually impaired readers.

## 2. Why §3 is open

Task 151 moved `components::choice` to `snora::radio_group`. In snora 0.67 a radio group:
1. **can only be disabled as a whole.** orbok's search-mode choice needs "By meaning" alone disabled until a model is set up, which is every first run. That row fell back to plain buttons, which are not Tab stops, and `traverse` was wired anyway. **The Search page is half-reachable on every first run.**
2. **sizes each option at its label plus a fixed 6 px,** not `targets.min`. **A choice option measures 60.4 × 30.2 px,** under the 44 px floor 0.31.0 promises. The test was changed to record this instead of failing.

Both are asked of snora, with arrow keys as the reason to return to `radio_group` later. Until then, §3.

## 3. The work

### 3.1 A choice is one `snora::control` per option

Build `components::choice` the way `icon_primary` already is:
- **one `snora::control` per option:** each is a Tab stop, Enter and Space choose it, and the house padding makes it at least 44 × 44;
- **the chosen state is drawn inside the option** (a mark and the chosen style), never by colour alone;
- **`available` per option:** an unavailable option is shown, is not a Tab stop, and sends nothing;
- **pressing the chosen option sends `AlreadyChosen`,** as before Task 151. Restore the tests that `sends_nothing` replaced;
- **one implementation for every choice,** search mode included. Remove the render-time switch between `radio_group` and plain buttons;
- **the row still wraps** at narrow widths, and the folder offer's options are still told apart by path (Task 132).

Arrow keys between options are given up until snora's `radio_group` can do (1) and (2) of §2.

### 3.2 The 44 px floor is asserted again

- **`a_choice_option_is_at_least_44_square`:** restore the 44 assertion (width and height), and remove the "must be under 44" assertion.
- **Task 148's matrix:** every choice option gets a `min` of 44, at every text size, language and window size.
- **Show it red first** against the `radio_group` build, then green.

### 3.3 Every page reachable, including the first run

- **`task151_keyboard_matrix`** gains the Search page **with search by meaning unavailable** (no model). Every option, the Search button and the folder controls are Focusable.
- **Reading order:** `iced_test` can't run `traverse`'s `Task` (no runtime). The Focusable candidates do arrive in the depth-first order that `traverse` walks. For each page, assert that the list of Focusable labels, in that order, equals the page's expected reading order. Write it as one helper over the matrix's pages, and say in its comment that it is a proxy for Tab order, and why.
- **Remove the `catch_unwind` test** that pinned the gap.

### 3.4 The CHANGELOG `[Unreleased]`

- "Every control can now be reached and used by keyboard alone" stays, **without** the search-mode exception.
- Remove the `radio_group` paragraph.
- The contrast-closing lines stay.

### 3.5 Evidence

- **Real-window passes don't size a window on the host desktop** (`scripts/gui-session.sh --host-resize`) until the owner allows it under the GUI rule. A capture that needs the real window waits.
- **The focus ring:** snora draws it (RFC-116/134 in snora). Accepted on that specification; no picture needed.

## 4. Definition of done

- Commits, CI green on each:
  1. §3.1–§3.2, red then green;
  2. §3.3;
  3. §3.4.
- **The reply** goes to the architect: the commits, the CI runs, and §3.2's red-then-green measurement.
- **Then RFC-066's closure record** (`rfcs/closures/066-…`), once 0.32.0 ships, one entry per acceptance criterion.

## 5. Stop conditions

- **A control can't be a Tab stop at 44 × 44:** report it, with what snora would need.
- **A needed sentence doesn't exist.**
