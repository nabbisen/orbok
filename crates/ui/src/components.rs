//! orbok view-model → Snora Design primitive adapters (RFC-033).
//!
//! Views call these functions; they never call `snora::design::{button, card,
//! chip, progress}` directly. One layer of indirection means a future primitive
//! swap touches only this file. snora is the sole gateway for UI primitives —
//! the same rule that already holds for lucide icons (RFC-027) and design
//! tokens (RFC-032).
//!
//! ## Primitive inventory (RFC-033 §5.2)
//!
//! | orbok element               | snora 0.25 primitive                  |
//! |-----------------------------|---------------------------------------|
//! | result card                 | `card::surface` / bespoke `selection_ring` (Task 031, `tokens.focus`) |
//! | source card                 | `card::surface` / bespoke `selection_ring` (Task 031, `tokens.focus`) |
//! | indexing health cell        | `card::surface`                       |
//! | status badge                | tone-styled chip (text + icon + tone) |
//! | primary action              | `button::primary_maybe`               |
//! | secondary action            | `button::secondary_maybe`             |
//! | ghost / tertiary action     | `button::ghost_maybe`                 |
//! | destructive action          | `button::danger_maybe`                |
//! | indexing job progress       | `progress::row`                       |
//! | notice / banner             | `notice::Notice` (unchanged)          |
//! | two-pane split              | **bespoke** — no snora primitive yet  |
//! | confirmation dialog         | **bespoke** — no snora primitive yet  |
//! | wizard stepper              | **bespoke** — no snora primitive yet  |

use crate::i18n::{Locale, MessageKey, tr};
use crate::state::Message;
use crate::theme;
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Background, Border, Element, Padding, Shadow};
use orbok_search::MatchBadge;
use snora::design::style::button as btn_style;
use snora::design::style::color::to_iced_color;
use snora::design::{Tokens, Tone, card, progress};
use snora::lucide;

// ── Writing direction (HANDOFF-066 follow-up §1) ──────────────────────────

/// orbok's writing direction, for every call that now takes one. The one
/// place that answer lives: orbok has no right-to-left locale today, so it
/// is always [`snora::LayoutDirection::Ltr`]. Adding a right-to-left locale
/// later changes this one line, not every call site.
pub fn direction() -> snora::LayoutDirection {
    snora::LayoutDirection::Ltr
}

// ── Rows (Task 072) ───────────────────────────────────────────────────────

/// A horizontal row whose children share a centre line. iced aligns a row's
/// children to the top by default, which puts an icon above its label and
/// hangs a button below the input beside it, so views use this instead of
/// `row!`. A deliberate top-aligned row writes
/// `row![..].align_y(Alignment::Start)` with a comment saying why;
/// `scripts/check-design-tokens.sh` fails on a `row!` with neither.
///
/// **A row that holds a control wraps** (Task 106). The main window has no
/// minimum size and narrow windows are routine, so a row wider than the window
/// would push its last button or input past the edge, out of reach. Every
/// `hrow![..]` whose children include a button, an input or a chip therefore
/// ends in `.wrap()`, after its `.spacing(..)` (`Row::wrap` returns a
/// `Wrapping`, which has no `.push`): `hrow![a, b].spacing(s).wrap()`. A
/// builder (`let mut x = hrow![..]; x = x.push(..)`) is wrapped where it is
/// used (`x.wrap()`). A row of text only is out of the rule; a row that must
/// not wrap says why in a `// no-wrap: <reason>` comment on the line above.
/// `check-design-tokens.sh` enforces this, and `tests/task106_narrow_window.rs`
/// asserts that the listed controls lie inside a 450 px window.
macro_rules! hrow {
    () => {
        iced::widget::row![].align_y(iced::Alignment::Center)
    };
    ($($child:expr),+ $(,)?) => {
        iced::widget::row![$($child),+].align_y(iced::Alignment::Center)
    };
}
pub(crate) use hrow;

// ── How a setting is shown (Task 118) ────────────────────────────────────
//
// **Two standards, and only two.** A user is never left to work out what is
// set:
//
// 1. **A choice** (one of several: language, theme, text size, search mode,
//    folder coverage, search scope) is [`choice`]: a `snora::design::radio_group`,
//    one Tab stop, arrow keys moving between options. The **chosen** one is
//    marked selected, so the state never rests on colour alone (RFC-035);
//    pressing it again publishes nothing, snora's own rule. The disabled
//    look is used for one thing only: an option that is not available
//    (search by meaning without a model), and the reason stays beside it
//    (HANDOFF-066 follow-up §3). A choice wraps as whole options (Task 106).
// 2. **An on/off setting** is [`switch`]: iced's `toggler` with its label part of
//    the same widget, so a wrap never separates the label from the switch. The
//    position of the switch is the state; there is no "On"/"Off" button.
//
// No other way of showing a setting is used: not a button that is disabled when
// it is current, not a button labelled with the *other* value, not a
// check-marked button standing in for a switch. `check-design-tokens.sh` catches
// the first shape (a button whose press is decided by comparing against the
// current value) in `views.rs`; it cannot see a hand-built shape it has not been
// taught, so the standard is also this paragraph.

// ── What a fill means (Task 118 follow-up, Review 296 §2) ────────────────
//
// **Filled** is for the chosen option of a choice and for the page's single
// main action (Search; the empty state's Add folder). **Destructive** actions
// keep the danger style (Remove from orbok). **Every other action is outlined.**
//
// A filled control beside a choice is read as "this one is chosen", so a fill
// is never spent on an ordinary action. Every button a view builds picks one of
// [`filled`], [`outlined`] or [`destructive`] with `.style(..)`; a button with
// no style takes iced's default, which is filled, and so is a mistake.
// `check-design-tokens.sh` fails on a raw button with no `.style` call; it cannot
// say whether the look picked is the right one, so the rule above is the standard.

/// The filled look: a chosen option, or the page's single main action.
pub fn filled(tokens: &Tokens) -> impl Fn(&iced::Theme, button::Status) -> button::Style + 'static {
    let t = tokens.clone();
    move |_theme, status| btn_style::primary(&t, status)
}

/// The outlined look: every action that is not the page's main action.
pub fn outlined(
    tokens: &Tokens,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style + 'static {
    let t = tokens.clone();
    move |_theme, status| btn_style::secondary(&t, status)
}

/// The danger look: an action that removes or erases something.
pub fn destructive(
    tokens: &Tokens,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style + 'static {
    let t = tokens.clone();
    move |_theme, status| btn_style::danger(&t, status)
}

/// One option of a [`choice`]: its value, and its label translated for the
/// current locale.
///
/// `Display` is the label snora draws (`radio_group`'s own rule: "the label
/// of each is `to_string()`"). `PartialEq` compares the value alone, never
/// the translated text -- two options that happen to translate to the same
/// text in some locale never become the same option.
#[derive(Clone)]
pub struct ChoiceOption<T> {
    value: T,
    label: String,
}

impl<T> ChoiceOption<T> {
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}

impl<T: PartialEq> PartialEq for ChoiceOption<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> std::fmt::Display for ChoiceOption<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

/// The one way to show a choice of several (see the block above): a
/// `snora::design::radio_group` -- one Tab stop, the arrow keys reaching
/// every option that can be chosen and skipping the rest, both directions,
/// wrapping at the ends.
///
/// `id` names the group, so `focus(id)` reaches it and a test can find it
/// by name (Task 151's keyboard matrix does). `unavailable` lists the
/// values, not yet options, that cannot be chosen (Settings/Search's
/// search-mode row: Conceptual alone, without a model) -- `radio_group`'s
/// own `disabled_options`; say why in text after the group (its own
/// recipe, *An option that cannot be chosen yet*). Pressing the already
/// chosen option publishes nothing, snora's own rule -- there is no more
/// `Message::AlreadyChosen` to send.
///
/// Task 151 §2.1/§2.2 first tried `radio_group` here; Review 328 §3.1
/// rejected it, for two reasons confirmed at the source and fixed since:
/// its 44 px minimum covered the whole group, not each option (snora
/// 0.68); and `disabled()` was group-wide, with no way to disable one
/// option while the rest stayed live (snora 0.71's `disabled_options`,
/// requested in
/// `.git-exclude/upstream/snora/send/draft/orbok-snora-request-0.67.0-radio-group-options-2026-11-30.md`).
/// Both are gone; see HANDOFF-066 follow-up §3.
pub fn choice<'a, T, Message>(
    tokens: &Tokens,
    id: impl Into<iced::widget::Id>,
    options: Vec<ChoiceOption<T>>,
    selected: Option<T>,
    unavailable: Vec<T>,
    on_select: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message>
where
    T: Clone + PartialEq + 'a,
    Message: Clone + 'a,
{
    let selected = selected.map(|value| ChoiceOption::new(value, String::new()));
    let unavailable: Vec<ChoiceOption<T>> = unavailable
        .into_iter()
        .map(|value| ChoiceOption::new(value, String::new()))
        .collect();
    snora::design::radio_group(
        tokens,
        options,
        selected.as_ref(),
        move |option: ChoiceOption<T>| on_select(option.value),
        direction(),
    )
    .horizontal(true)
    .disabled_options(unavailable)
    .id(id.into())
    .into()
}

/// The widget id of the switch named `name`, so a test (or an operation) can
/// find the whole switch: `toggler`'s label is drawn by the widget itself and is
/// not a text element a selector can see.
pub fn switch_id(name: &'static str) -> iced::widget::Id {
    iced::widget::Id::new(name)
}

/// The one way to show an on/off setting (see the block above): the label and
/// the switch are one widget.
///
/// Task 151 §2.1: `iced::widget::toggler` (no Tab stop, no keyboard input)
/// becomes `snora::design::toggler` -- one Tab stop, Enter/Space flips it,
/// a focus ring, and a target no smaller than `tokens.targets.min` built
/// in (the design path's own doc comment: "the ring and the minimum
/// target are the tokens'"), so the manual `.size(tokens.targets.min)`
/// Task 140 §3 once needed here is gone with it. No `.style(..)`
/// override exists on this control (unlike `snora::control`), so the
/// on/off colours are now snora's own design-path defaults, drawn from
/// the same tokens: on is `accent`/`accent_text` -- unchanged from
/// `switch_style`'s own choice -- off is an outlined `text_secondary`
/// track with a `text_primary` thumb, which was `switch_style`'s one
/// real difference (a filled `text_secondary` track before). That
/// outlined-when-off shape is the same one `components::choice`'s own
/// unchosen option already draws (`btn_style::secondary`), so this is
/// not a new look in the app, just this control adopting the existing
/// one. `switch_style` is gone; nothing else called it.
pub fn switch<'a>(
    tokens: &theme::SnoraTokens,
    name: &'static str,
    label: &str,
    is_on: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    snora::design::toggler(tokens.for_snora_widget(), is_on, direction())
        .label(label.to_string())
        .on_toggle(on_toggle)
        .id(switch_id(name))
        .into()
}

// ── Control heights (Task 072) ────────────────────────────────────────────

/// Padding for a button that sits beside a text input. Its vertical padding
/// is [`input_padding`]'s, so with the same text size both controls are the
/// same height.
/// Task 140 §3 (RFC-066 §3.4): vertical padding grown from `sm` to `lg` so
/// every button built from this (icon_primary/icon_secondary,
/// `choose_folder_button`) reaches the house 44 px minimum at Default --
/// measured (`body_s`'s own line height at Default, ~18.2 px, plus
/// `2 x lg` (32 px) = ~50.2 px tall; width was already well past 44 via
/// the unchanged horizontal `lg` padding).
pub fn control_padding(tokens: &Tokens) -> Padding {
    Padding::from([tokens.spacing.lg, tokens.spacing.lg])
}

/// Padding for a text input that sits beside a button; see
/// [`control_padding`].
pub fn input_padding(tokens: &Tokens) -> Padding {
    Padding::from([tokens.spacing.sm, tokens.spacing.sm])
}

/// The one style every `text_input` in this crate must use (Task 140
/// §2.2, RFC-066 §3.3). Before this, every call site took iced's own
/// default style, whose placeholder colour (`extended_palette().secondary`)
/// is derived from the base `iced::theme::Palette` (itself only
/// background/text/primary/success/warning/danger -- `iced_theme_for`'s
/// own mapping, `shell.rs`), not any token this crate's own contrast
/// audit (`a11y.rs`) ever reads -- so the placeholder's real contrast
/// was unaudited and, in practice, unrelated to this theme's own
/// secondary text colour. This gives every input the same background,
/// border, text and placeholder roles the rest of the page already
/// uses, with the placeholder explicitly `text_secondary` so it is
/// exactly the pair `a11y.rs` audits.
pub fn text_input_style(
    tokens: &Tokens,
) -> impl Fn(&iced::Theme, iced::widget::text_input::Status) -> iced::widget::text_input::Style + 'static
{
    let t = tokens.clone();
    move |_theme, status| {
        let border_color = match status {
            iced::widget::text_input::Status::Focused { .. } => t.palette.focus,
            _ => t.palette.border,
        };
        iced::widget::text_input::Style {
            background: Background::Color(to_iced_color(t.palette.background)),
            border: Border {
                radius: t.radius.sm.into(),
                width: 1.0,
                color: to_iced_color(border_color),
            },
            icon: to_iced_color(t.palette.text_secondary),
            placeholder: to_iced_color(t.palette.text_secondary),
            value: to_iced_color(t.palette.text_primary),
            selection: to_iced_color(t.palette.accent),
        }
    }
}

// ── Icon helper (same technique as views.rs; glyph size stays explicit) ──

pub(crate) fn icon_text<'a>(glyph: char, size: f32) -> iced::widget::Text<'a> {
    iced::widget::text(glyph.to_string())
        .font(iced::Font::with_name("lucide"))
        .size(size)
}

// ── Status badges ─────────────────────────────────────────────────────────

/// Map a [`MatchBadge`] to a semantic [`Tone`].
///
/// Matches the typed variant directly rather than the rendered (and
/// localized) label, so translating badge text can never silently change
/// or collapse the colour-coding (RFC-052 §3).
pub fn badge_tone(badge: MatchBadge) -> Tone {
    match badge {
        MatchBadge::SourceStale => Tone::Warning,
        MatchBadge::Semantic | MatchBadge::Reranked => Tone::Accent,
        MatchBadge::Keyword => Tone::Info,
    }
}

/// Map a [`MatchBadge`] to its catalog key (RFC-052 §3).
pub(crate) fn badge_message_key(badge: MatchBadge) -> MessageKey {
    match badge {
        MatchBadge::Keyword => MessageKey::BadgeKeyword,
        MatchBadge::Semantic => MessageKey::BadgeSemantic,
        MatchBadge::Reranked => MessageKey::BadgeReranked,
        MatchBadge::SourceStale => MessageKey::BadgeSourceStale,
    }
}

/// The lucide icon bound to each tone (RFC-035 CVD-safe guarantee).
///
/// Each status is conveyed by three independent signals: text label, tone
/// colour, and this icon/shape, so the meaning survives any colour vision.
pub fn tone_icon(tone: Tone) -> char {
    char::from(match tone {
        Tone::Success => lucide::CheckCircle,
        Tone::Warning => lucide::AlertTriangle,
        Tone::Danger => lucide::CircleX,
        Tone::Info => lucide::Info,
        Tone::Accent => lucide::Sparkles,
        Tone::Neutral => lucide::Clock,
    })
}

/// A status badge: icon + text label + tone — three redundant channels so
/// meaning survives any colour vision (RFC-034 §5.2, RFC-035 §5.4).
///
/// The label is mandatory; tone is supplementary. Passing an empty label is
/// a logic error and is caught by the `status_badge_label_invariant` test.
pub fn status_badge<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    label: &str,
    tone: Tone,
) -> Element<'a, Message> {
    debug_assert!(!label.is_empty(), "status_badge: label must not be empty");
    let size = theme::meta_s(tokens, sc);
    hrow![
        // Task 136 §1.2: a glyph beside a label scales with the label.
        icon_text(tone_icon(tone), size.0),
        text(label.to_string()).size(size),
    ]
    .spacing(tokens.spacing.xs)
    .into()
}

// ── Cards ─────────────────────────────────────────────────────────────────

/// A card with the selected-state ring driven by `tokens.focus`/
/// `tokens.palette.focus` (RFC-034 §2.4.7, Task 031; HANDOFF-066
/// follow-up §3, snora 0.75 -- the ring's colour moved from
/// `focus.ring_color`, deprecated and no longer drawn, to
/// `palette.focus`) rather than snora's own fixed `card::selected`
/// accent border. `card::selected` takes only `&Tokens` — no parameter
/// for a caller-supplied border — so this mirrors its exact non-border
/// styling
/// (`snora-style::container::card_selected`: `surface` background,
/// `radius.lg`, default shadow, primary text colour, `md` padding) and
/// substitutes only the border, reading `palette.focus`/`focus.ring_width`
/// instead of a hardcoded `accent`/`2.0`. This is why the
/// high-contrast presets now render correctly: they widen the ring
/// `2.0 -> 3.0` and change its colour, a distinction `card::selected`'s
/// fixed border cannot express.
///
/// **Inset ring; `ring_offset` is not expressed.** `iced::Border` has no
/// offset field, so a ring drawn *outside* the card's edge isn't
/// expressible as a container border alone
/// (`FocusTokens::ring_offset`'s own doc comment names padding or a
/// nested container as the way to honour it). `ring_offset` is `2.0` in
/// all four built-in presets today — no accessibility signal varies by
/// preset on that field — so the ring stays inset, matching orbok's
/// prior visual behaviour exactly apart from colour/width. Accepting the
/// inset deliberately rather than restructuring card layout for a
/// dimension that doesn't yet vary.
fn selection_ring<'a, Message: 'a>(
    tokens: &Tokens,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let style = selection_ring_style(tokens);
    container(content)
        .padding(tokens.spacing.md)
        .style(move |_theme| style)
        .into()
}

/// The style computation [`selection_ring`] applies, pulled out as a pure
/// function of `Tokens` so it is directly testable (Task 031 §4) --
/// `iced_test::Simulator` finds text, it does not inspect a rendered
/// container's border, the same limit `line_height_helpers_track_tokens_not_constants`
/// (Task 028) worked around the same way.
pub(crate) fn selection_ring_style(tokens: &Tokens) -> iced::widget::container::Style {
    iced::widget::container::Style {
        text_color: Some(to_iced_color(tokens.palette.text_primary)),
        background: Some(to_iced_color(tokens.palette.surface).into()),
        border: Border::default()
            .rounded(tokens.radius.lg)
            .color(to_iced_color(tokens.palette.focus))
            .width(tokens.focus.ring_width),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// A search result card.
///
/// Uses [`selection_ring`] (focus-token-driven border) when this result is
/// the active selection, `card::surface` otherwise. Wrapped in an
/// invisible button so the whole card surface is clickable and
/// keyboard-reachable.
#[allow(clippy::too_many_arguments)]
pub fn result_card<'a>(
    tokens: &'a Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    title: String,
    display_path: String,
    heading_str: String,
    snippet: String,
    badges: &'a [MatchBadge],
    trust: orbok_search::ResultTrustState,
    show_advanced: bool,
    is_selected: bool,
    on_select: Message,
    // HANDOFF-066 follow-up §1, Review 339 §2.3: the row's own key (the
    // result's own `canonical_path`, stable across a re-render -- not
    // its place in the list, which changes if results reorder).
    canonical_path: &'a str,
) -> Element<'a, Message> {
    let shown_badges: Vec<MatchBadge> = if show_advanced {
        badges.to_vec()
    } else {
        badges
            .iter()
            .filter(|b| matches!(b, MatchBadge::SourceStale))
            .cloned()
            .collect()
    };

    // HANDOFF-038: the trust badge sits beside the match badges, first
    // because it is the one that says whether to rely on the result.
    let trust_badge = result_trust_badge(tokens, sc, trust, locale);
    let badge_row: Element<'a, Message> = if shown_badges.is_empty() && trust_badge.is_none() {
        text("").size(theme::meta_s(tokens, sc)).into()
    } else {
        // no-wrap: badges, not controls
        let mut r = hrow![].spacing(tokens.spacing.sm);
        if let Some(badge) = trust_badge {
            r = r.push(badge);
        }
        for b in shown_badges {
            let label = tr(locale, badge_message_key(b));
            r = r.push(status_badge(tokens, sc, label, badge_tone(b)));
        }
        r.into()
    };

    // A result's title -- often a document heading, not guaranteed to fit
    // one line at the card's bounded width (Task 028 §2).
    // Task 140 §4: a result's own title is a card title -- semibold.
    let title_text = text(title)
        .size(theme::body_s(tokens, sc))
        .line_height(theme::body_lh(tokens))
        .font(theme::semibold());
    // Task 072: the selected result's non-colour marker (RFC-034 §5.2) is a
    // lucide chevron, not a text "▶".
    let title_line: Element<'a, Message> = if is_selected {
        // Top-aligned: the title can wrap, and the marker belongs beside its
        // first line.
        row![
            // Task 136 §1.2: the chevron beside the title scales with it.
            icon_text(
                char::from(lucide::ChevronRight),
                theme::body_s(tokens, sc).0
            ),
            title_text,
        ]
        .spacing(tokens.spacing.xs)
        .align_y(Alignment::Start)
        .into()
    } else {
        title_text.into()
    };

    // Review 306 §3.2: an empty heading renders no row at all, not an empty
    // `text("")` -- that still reserved a line's height, leaving a blank
    // gap between the path and the snippet.
    let mut body = column![
        title_line,
        text(display_path).size(theme::meta_s(tokens, sc))
    ]
    .spacing(tokens.spacing.xs);
    if !heading_str.is_empty() {
        body = body.push(text(heading_str).size(theme::meta_s(tokens, sc)));
    }
    body = body.push(
        // A genuine excerpt, meant to give context across more than one
        // line -- the wrapping-prose case this task exists for. Shown as
        // the engine built it: cutting again here would be a second rule
        // on top of the engine's one (Task 128, `orbok_search::snippet`).
        text(snippet)
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
    );
    body = body.push(badge_row);

    let inner = if is_selected {
        selection_ring(tokens, body)
    } else {
        card::surface(tokens, body)
    };

    snora::control(inner, direction())
        .on_press(on_select)
        .style(|_t, _s| iced::widget::button::Style::default())
        .id(format!("result-{canonical_path:?}"))
        .into()
}

/// A source card: name, path, summary stats, status, and a remove action.
///
/// `is_selected` uses [`selection_ring`] exactly like `result_card` --
/// RFC-034 (Task 024)'s keyboard selection for the Sources view reuses
/// the same visible-selection mitigation for 2.4.7's absence, not a
/// second convention.
#[allow(clippy::too_many_arguments)]
pub fn source_card<'a>(
    tokens: &'a Tokens,
    sc: crate::theme::TextScale,
    // Task 136: `secondary`/`danger` below render their own label text from
    // the tokens they are given, so this card needs the scaled bundle too,
    // beside the base `tokens` its own hand-drawn text scales from.
    snora_tokens: &'a theme::SnoraTokens,
    display_name: String,
    display_path: String,
    summary: String,
    status_label: &'a str,
    // RFC-037 §17.3 (Task 035): the explanatory line under "Folder not
    // found" ("This can happen if a drive is disconnected or the folder
    // was moved.") -- `None` for every other state, which §17's other
    // wireframes (17.1/17.2/17.4) draw with no such line.
    detail: Option<&'a str>,
    // Task 118: what the folder covers, drawn as a `choice` -- both labels, the
    // current one chosen (built by the caller, which knows the messages).
    coverage: Element<'a, Message>,
    // RFC-037 §10.2/§17 (Task 035): `[Check again]` for a missing/
    // permission-denied source, `[Prepare again]` for an active one --
    // `None` for a source with nothing to refresh (Paused; RFC-037 §7.4
    // treats a pause as covering exactly this kind of preparation work).
    refresh_action: Option<(&'a str, Message)>,
    is_selected: bool,
    remove_label: &'a str,
    on_remove: Message,
    // HANDOFF-066 follow-up §1, Review 339 §2.3: the row's own key, for
    // the refresh/remove buttons' stable ids below -- this card's own
    // `coverage` choice already carries one built from it
    // (`format!("source-scope-{source_id}")`, the caller's own job,
    // since it also knows the choice's messages).
    source_id: &'a str,
) -> Element<'a, Message> {
    let mut actions = hrow![text(status_label.to_string()).size(theme::meta_s(tokens, sc))]
        .spacing(tokens.spacing.sm);
    if let Some((label, on_refresh)) = refresh_action {
        actions = actions.push(secondary_with_id(
            snora_tokens,
            label,
            Some(on_refresh),
            format!("source-refresh-{source_id}"),
        ));
    }
    actions = actions.push(danger_with_id(
        snora_tokens,
        remove_label,
        Some(on_remove),
        format!("source-remove-{source_id}"),
    ));

    let mut body = column![
        // Task 140 §4: a folder card's own name is a card title -- semibold.
        text(display_name)
            .size(theme::body_s(tokens, sc))
            .font(theme::semibold()),
        text(display_path).size(theme::meta_s(tokens, sc)),
        text(summary).size(theme::meta_s(tokens, sc)),
    ]
    .spacing(tokens.spacing.xs);
    if let Some(detail) = detail {
        body = body.push(
            text(detail.to_string())
                .size(theme::meta_s(tokens, sc))
                .line_height(theme::meta_lh(tokens)),
        );
    }
    body = body.push(coverage);
    body = body.push(actions.wrap());
    if is_selected {
        selection_ring(tokens, body)
    } else {
        card::surface(tokens, body)
    }
}

/// An indexing health stat cell: label above a large number.
pub fn health_cell<'a>(
    tokens: &'a Tokens,
    sc: crate::theme::TextScale,
    label: &str,
    value: u64,
) -> Element<'a, Message> {
    card::surface(
        tokens,
        column![
            text(label.to_string()).size(theme::meta_s(tokens, sc)),
            text(value.to_string()).size(theme::title_s(tokens, sc)), // not a title: a numeric stat value, not a heading or card title (Review 320 §4.2)
        ]
        .spacing(tokens.spacing.xs),
    )
}

// ── Action buttons ────────────────────────────────────────────────────────
//
// Thin pass-throughs that normalise label sizing and expose the four semantic
// roles (primary/secondary/ghost/danger). Each accepts Option<Message> so
// the caller uses the same call site whether the action is enabled or not —
// snora renders a visually disabled button when `on_press` is `None`.
//
// Task 136: `snora::design::button::*_maybe` reads its own label's text size
// from the tokens it is given (`style::text::label_size`), so these take
// `&SnoraTokens` -- a base `&Tokens` no longer compiles here.

pub fn primary<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    snora::design::button::primary_maybe(tokens.for_snora_widget(), label, on, direction()).into()
}

pub fn secondary<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    snora::design::button::secondary_maybe(tokens.for_snora_widget(), label, on, direction()).into()
}

/// [`secondary`], with a stable id (HANDOFF-066 follow-up §1, Review 339
/// §2.3): for a button that repeats once per row on a page whose rows
/// arrive, leave or move (a folder card's "Prepare again"/"Check
/// again") -- made from the row's own key, not its place, so focus
/// stays on it across a re-render (snora 0.70 §1, `Button::id`'s own
/// doc comment).
pub fn secondary_with_id<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
    id: impl Into<iced::widget::Id>,
) -> Element<'a, Message> {
    snora::design::button::secondary_maybe(tokens.for_snora_widget(), label, on, direction())
        .id(id.into())
        .into()
}

pub fn ghost<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    snora::design::button::ghost_maybe(tokens.for_snora_widget(), label, on, direction()).into()
}

/// A text-styled navigation action (Task 140 §1a.3): every
/// `components::ghost` used as a *link* ("Choose a folder", "Choose
/// another folder") becomes this instead. Real ghost buttons (Cancel,
/// for example) stay `ghost` -- this is only for the link look.
///
/// `snora::design::button::link` takes no `Option` -- deliberately, its
/// own doc comment says, since a dimmed, underlined link still reads
/// "you can go here" and then does nothing. When the action is
/// unavailable (the picker is already open, say), this renders plain
/// text at the same size instead, never a disabled-looking link.
pub fn link<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    match on {
        Some(message) => {
            snora::design::button::link(tokens.for_snora_widget(), label, message).into()
        }
        None => text(label.to_string())
            .size(snora::design::style::text::label_size(
                tokens.for_snora_widget(),
            ))
            .into(),
    }
}

/// Danger button for irreversible actions (Reset, Delete, Remove).
///
/// Uses the `danger_text on danger` contrast-verified pair. Every destructive
/// action in orbok-ui must go through this function — never a neutral button
/// (RFC-033 §6, rule 2).
pub fn danger<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    snora::design::button::danger_maybe(tokens.for_snora_widget(), label, on, direction()).into()
}

/// [`danger`], with a stable id -- see [`secondary_with_id`]'s own doc
/// comment.
pub fn danger_with_id<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
    id: impl Into<iced::widget::Id>,
) -> Element<'a, Message> {
    snora::design::button::danger_maybe(tokens.for_snora_widget(), label, on, direction())
        .id(id.into())
        .into()
}

/// An icon + label button using the primary style.
///
/// Task 136 §1.2: the glyph is not a typography role, but it sits beside a
/// label and scales with it -- no separate `icon_size` parameter for a
/// caller to forget to scale. Uses the snora primary style function
/// directly since `button::primary_maybe` takes `impl Into<String>`; icon
/// content is an `Element`, not a string.
///
/// Task 151 §2.1: `iced::widget::button` (no Tab stop, no keyboard
/// input) becomes `snora::control` -- the same `.padding(..)`/`.style(..)`/
/// `.on_press(..)` chain unchanged, since `control` keeps the exact same
/// builder shape, only adding a Tab stop, Enter/Space, a focus ring and
/// `tokens.targets.min` as its own floor underneath whatever padding is
/// given (the module comment above: "snora's own controls ... get the
/// same floor from tokens.targets.min").
pub fn icon_primary<'a>(
    tokens: &'a Tokens,
    sc: crate::theme::TextScale,
    glyph: char,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    let t = tokens.clone();
    let size = theme::body_s(tokens, sc);
    let content = hrow![icon_text(glyph, size.0), text(label.to_string()).size(size),]
        .spacing(tokens.spacing.sm);
    let mut b = snora::control(content, direction())
        .padding(control_padding(tokens))
        .style(move |_theme, status| btn_style::primary(&t, status));
    if let Some(msg) = on {
        b = b.on_press(msg);
    }
    b.into()
}

/// An icon + label button using the secondary style.
///
/// Task 136 §1.2: see [`icon_primary`]'s own comment -- the glyph scales
/// with the label beside it. Task 151 §2.1: see [`icon_primary`]'s own
/// comment on `snora::control` too.
pub fn icon_secondary<'a>(
    tokens: &'a Tokens,
    sc: crate::theme::TextScale,
    glyph: char,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    let t = tokens.clone();
    let size = theme::body_s(tokens, sc);
    let content = hrow![icon_text(glyph, size.0), text(label.to_string()).size(size),]
        .spacing(tokens.spacing.sm);
    let mut b = snora::control(content, direction())
        .padding(control_padding(tokens))
        .style(move |_theme, status| btn_style::secondary(&t, status));
    if let Some(msg) = on {
        b = b.on_press(msg);
    }
    b.into()
}

// ── Progress ──────────────────────────────────────────────────────────────

/// An indexing-job progress row. Pass `None` for indeterminate state.
///
/// Task 136: `progress::row` renders its own label from the tokens it is
/// given (`style::text::body_size`), so this takes `&SnoraTokens`.
pub fn job_progress<'a>(
    tokens: &'a theme::SnoraTokens,
    label: &'a str,
    value: Option<f32>,
) -> Element<'a, Message> {
    progress::row(
        tokens.for_snora_widget(),
        label,
        value,
        Tone::Accent,
        direction(),
    )
}

// ── Cleanup action button row ─────────────────────────────────────────────

/// A row of token-padded buttons for safe cleanup actions (secondary style).
pub fn cleanup_row<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    actions: impl IntoIterator<Item = (&'a str, Message)>,
) -> Element<'a, Message> {
    let mut r = hrow![].spacing(tokens.spacing.sm);
    for (label, msg) in actions {
        r = r.push(
            snora::control(
                text(label.to_string()).size(theme::body_s(tokens, sc)),
                direction(),
            )
            .padding(Padding::from([tokens.spacing.md, tokens.spacing.lg]))
            .style(outlined(tokens))
            .on_press(msg),
        );
    }
    r.wrap().into()
}

/// A danger action button with standard token padding (for danger-zone rows).
///
/// Task 136: `button::danger_maybe` renders its own label text from the
/// tokens it is given, so this takes `&SnoraTokens`.
pub fn danger_action<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on: Option<Message>,
) -> Element<'a, Message> {
    // button::danger_maybe already handles padding via snora; no extra
    // container padding is needed (RFC-052 §5 -- the prior zero padding
    // here was redundant and has been removed, not replaced with a helper).
    let btn =
        snora::design::button::danger_maybe(tokens.for_snora_widget(), label, on, direction());
    iced::widget::container(btn).into()
}

// ── Filter chips (RFC-041 §18.2) ──────────────────────────────────────

/// A narrowing chip — either a quick suggestion or an active filter.
///
/// When `selected` is true the chip shows a trailing lucide `X`, the
/// remove affordance, beside its label. Color must not be the only
/// signal of the active state (RFC-034 §5.2), so the icon carries it too.
pub fn filter_chip<'a>(
    tokens: &Tokens,
    label: &str,
    selected: bool,
    on_press: Message,
) -> Element<'a, Message> {
    chip(
        tokens,
        crate::theme::TextScale::default(),
        None,
        label,
        selected.then_some(char::from(lucide::X)),
        on_press,
    )
}

/// The search row's folder chip (RFC-045 §7.3, Review 299 §3.1): two controls,
/// as snora draws a removable chip. The **label** (the folder's name) changes the
/// folder (`on_change`, RFC-045's [Change]); the **`×`** clears it (`on_clear`,
/// §11.3) and has a visual tooltip. Always outlined -- a chip is not a choice, so
/// it never takes the chosen look (Task 118). snora sizes the `×` target to at
/// least 24 × 24 (WCAG 2.5.8), which the tests measure.
///
/// The tooltip is a visual tooltip, not an accessible name (snora, Task 121).
///
/// Task 136: `chip::removable_with_tooltip` renders its own label text from
/// the tokens it is given, so this takes `&SnoraTokens` -- tightened from a
/// base `&Tokens` that every call site already happened to pass correctly
/// (Task 127), so a future call cannot regress it silently.
pub fn removable_chip<'a>(
    tokens: &theme::SnoraTokens,
    label: &str,
    on_change: Option<Message>,
    on_clear: Message,
    tooltip: &str,
) -> Element<'a, Message> {
    // `selected` is false: the outlined look, whatever the state.
    snora::design::chip::removable_with_tooltip(
        tokens.for_snora_widget(),
        label.to_string(),
        false,
        on_change,
        Some(on_clear),
        tooltip.to_string(),
        direction(),
    )
    .into()
}

/// Task 072: one chip primitive -- token-styled (outlined: a chip is an action,
/// never a chosen option), with an optional
/// leading and trailing lucide icon sharing the label's centre line. The
/// label is the chip's accessible text: the whole chip is the control, so
/// finding and pressing the label presses the chip. Icons are sized to the
/// label's text size, so no glyph dimension is chosen here.
pub fn chip<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    leading: Option<char>,
    label: &str,
    trailing: Option<char>,
    on_press: Message,
) -> Element<'a, Message> {
    let size = theme::meta_s(tokens, sc);
    // no-wrap: the inside of one chip's button, not a row of controls
    let mut content = hrow![].spacing(tokens.spacing.xs);
    if let Some(glyph) = leading {
        content = content.push(icon_text(glyph, size.0));
    }
    content = content.push(text(label.to_string()).size(size));
    if let Some(glyph) = trailing {
        content = content.push(icon_text(glyph, size.0));
    }
    let t = tokens.clone();
    snora::control(content, direction())
        .padding(Padding::from([tokens.spacing.xs, tokens.spacing.sm]))
        .style(move |_theme, status| btn_style::secondary(&t, status))
        .on_press(on_press)
        .into()
}

// ── Result trust badge (RFC-038 §6) ───────────────────────────────────

/// The tone (and so the icon and colour) each trust state reinforces its
/// text label with (RFC-038 §6.3: text, never colour alone).
pub fn trust_tone(state: orbok_search::ResultTrustState) -> Tone {
    use orbok_search::ResultTrustState;
    match state {
        ResultTrustState::Ready => Tone::Success,
        ResultTrustState::NeedsUpdate | ResultTrustState::PartlyPrepared => Tone::Warning,
        ResultTrustState::FileNotFound | ResultTrustState::CannotOpen => Tone::Danger,
        ResultTrustState::StillBeingPrepared => Tone::Neutral,
    }
}

/// The trust badge for a result: icon, text label and tone, three redundant
/// channels (RFC-038 §6.3, criterion 8), shown only when the result is not
/// fully ready.
///
/// Returns `None` for `ResultTrustState::Ready` so callers can skip
/// rendering entirely — keeping clean results uncluttered (RFC-038 §6.1).
pub fn result_trust_badge<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    state: orbok_search::ResultTrustState,
    locale: crate::i18n::Locale,
) -> Option<Element<'a, Message>> {
    use crate::i18n::{MessageKey, tr};
    use orbok_search::ResultTrustState;
    let key = match state {
        ResultTrustState::Ready => return None,
        ResultTrustState::NeedsUpdate => MessageKey::TrustNeedsUpdate,
        ResultTrustState::FileNotFound => MessageKey::TrustFileNotFound,
        ResultTrustState::StillBeingPrepared => MessageKey::TrustStillBeingPrepared,
        ResultTrustState::PartlyPrepared => MessageKey::TrustPartlyPrepared,
        ResultTrustState::CannotOpen => MessageKey::TrustCannotOpen,
    };
    Some(status_badge(tokens, sc, tr(locale, key), trust_tone(state)))
}
