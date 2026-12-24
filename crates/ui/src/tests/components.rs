//! RFC-033 component adapter tests: tone mapping, badge invariant, smoke builds.

use crate::components::{badge_tone, status_badge, tone_icon};
use crate::i18n::Locale;
use crate::state::Message;
use iced::Background;
use orbok_search::MatchBadge;
use snora::design::{Tokens, Tone};

// RFC-033 §5.2 + RFC-052 §3: the badge_tone mapping is stable and keyed off
// the typed MatchBadge variant, not its (localized) rendered label.
#[test]
fn badge_tone_mapping() {
    let cases: &[(MatchBadge, Tone)] = &[
        (MatchBadge::SourceStale, Tone::Warning),
        (MatchBadge::Semantic, Tone::Accent),
        (MatchBadge::Reranked, Tone::Accent),
        (MatchBadge::Keyword, Tone::Info),
    ];
    for (badge, expected) in cases {
        assert_eq!(badge_tone(*badge), *expected, "badge_tone({badge:?})");
    }
}

// RFC-033 + RFC-034 §5.2: each tone maps to a non-null icon glyph; badges build
// without panicking for representative labels (text + icon invariant).
#[test]
fn status_badge_label_and_icon_invariant() {
    for tone in [
        Tone::Success,
        Tone::Warning,
        Tone::Danger,
        Tone::Info,
        Tone::Accent,
        Tone::Neutral,
    ] {
        assert_ne!(
            tone_icon(tone) as u32,
            0,
            "tone_icon for {tone:?} must be non-null"
        );
    }
    let tokens = Tokens::light();
    let sc = crate::theme::TextScale::default();
    for badge in [
        MatchBadge::SourceStale,
        MatchBadge::Keyword,
        MatchBadge::Semantic,
        MatchBadge::Reranked,
    ] {
        let label = crate::i18n::tr(Locale::En, crate::components::badge_message_key(badge));
        let _ = status_badge(&tokens, sc, label, badge_tone(badge));
    }
}

// RFC-033 §8: adapters build Elements for normal and edge cases.
#[test]
fn component_smoke_result_card() {
    let tokens = Tokens::light();
    let sc = crate::theme::TextScale::default();
    // Normal unselected card.
    let _ = crate::components::result_card(
        &tokens,
        sc,
        Locale::En,
        "My document.md".to_string(),
        "/home/user/My document.md".to_string(),
        "Section heading".to_string(),
        "A short snippet of content…".to_string(),
        &[MatchBadge::SourceStale, MatchBadge::Keyword],
        orbok_search::ResultTrustState::Ready,
        false,
        false,
        Message::SelectResult(0),
        "/home/user/My document.md",
    );
    // Selected card with no heading and empty badges.
    let _ = crate::components::result_card(
        &tokens,
        sc,
        Locale::Ja,
        "selected.pdf".to_string(),
        "/docs/selected.pdf".to_string(),
        String::new(),
        "(source unavailable)".to_string(),
        &[],
        orbok_search::ResultTrustState::PartlyPrepared,
        false,
        true,
        Message::SelectResult(1),
        "/docs/selected.pdf",
    );
}

fn cover() -> iced::Element<'static, Message> {
    // Smoke test: never clicked, so `on_select` is never actually called --
    // any existing `Message` works as its return value.
    crate::components::choice(
        &Tokens::light(),
        "test-cover",
        vec![crate::components::ChoiceOption::new(
            true,
            "This folder and subfolders",
        )],
        Some(true),
        Vec::new(),
        |_: bool| Message::ToggleAdvanced,
    )
}

#[test]
fn component_smoke_source_card() {
    let tokens = Tokens::light();
    let sc = crate::theme::TextScale::default();
    let snora_tokens = crate::theme::snora_tokens(&tokens, sc);
    let _ = crate::components::source_card(
        &tokens,
        sc,
        &snora_tokens,
        "Documents".to_string(),
        "/home/user/Documents".to_string(),
        "812 indexed · 0 stale".to_string(),
        "Active",
        None,
        cover(),
        Some((
            "Prepare again",
            Message::SourceRefreshRequested("src-1".to_string()),
        )),
        false,
        "Remove from orbok",
        Message::AskRemoveSource("src-1".to_string()),
        "src-1",
    );
    // Selected, exercising the same selection_ring path as result_card's
    // selected case above -- "both cards, not one" (Task 031 §2).
    let _ = crate::components::source_card(
        &tokens,
        sc,
        &snora_tokens,
        "Documents".to_string(),
        "/home/user/Documents".to_string(),
        "812 indexed · 0 stale".to_string(),
        "Active",
        None,
        cover(),
        None,
        true,
        "Remove from orbok",
        Message::AskRemoveSource("src-1".to_string()),
        "src-1",
    );
    // RFC-037 §17.3 (Task 035): the Missing state's detail line.
    let _ = crate::components::source_card(
        &tokens,
        sc,
        &snora_tokens,
        "Reports".to_string(),
        "/home/user/Reports".to_string(),
        "0 indexed".to_string(),
        "Folder not found",
        Some("This can happen if a drive is disconnected or the folder was moved."),
        cover(),
        Some((
            "Check again",
            Message::SourceRefreshRequested("src-2".to_string()),
        )),
        false,
        "Remove from orbok",
        Message::AskRemoveSource("src-2".to_string()),
        "src-2",
    );
}

#[test]
fn component_smoke_health_cell() {
    let tokens = Tokens::light();
    let sc = crate::theme::TextScale::default();
    let _ = crate::components::health_cell(&tokens, sc, "Indexed", 812);
    let _ = crate::components::health_cell(&tokens, sc, "Failed", 0);
}

#[test]
fn component_smoke_action_buttons() {
    let tokens = Tokens::light();
    let sc = crate::theme::TextScale::default();
    let snora_tokens = crate::theme::snora_tokens(&tokens, sc);
    let _ = crate::components::primary(&snora_tokens, "Save", Some(Message::ToggleAdvanced));
    let _ = crate::components::primary(&snora_tokens, "Save", None);
    let _ = crate::components::secondary(&snora_tokens, "Cancel", Some(Message::ClearNotice));
    let _ = crate::components::ghost(&snora_tokens, "Details", None);
    let _ = crate::components::danger(&snora_tokens, "Delete", Some(Message::AskResetCatalog));
    let _ = crate::components::danger(&snora_tokens, "Delete", None);
}

#[test]
fn component_smoke_progress() {
    let tokens = Tokens::light();
    let sc = crate::theme::TextScale::default();
    let snora_tokens = crate::theme::snora_tokens(&tokens, sc);
    let _ = crate::components::job_progress(&snora_tokens, "Indexing...", Some(0.42));
    let _ = crate::components::job_progress(&snora_tokens, "Queued", None);
}

// Task 031 §4: the guard against hardcoding, the same shape as Task 028's
// line_height_helpers_track_tokens_not_constants -- mutate a Tokens copy's
// `focus` and confirm the rendered style follows it, not a preset default.
#[test]
fn selection_ring_style_tracks_focus_tokens_not_constants() {
    use crate::components::selection_ring_style;
    use snora::design::Color;
    use snora::design::style::color::to_iced_color;

    let tokens = Tokens::light();
    let style = selection_ring_style(&tokens);
    assert_eq!(
        style.border.width, tokens.focus.ring_width,
        "border width must read tokens.focus.ring_width"
    );
    assert_eq!(
        style.border.color,
        to_iced_color(tokens.palette.focus),
        "border color must read tokens.palette.focus (snora 0.75 -- the ring's \
         colour moved off `focus.ring_color`, no longer drawn)"
    );

    // `Tokens`/`Palette` are `#[non_exhaustive]`: struct-literal update
    // syntax does not compile outside their own crate. Mutate a clone's
    // fields instead -- `FocusTokens::new` is deprecated since 0.75 for
    // exactly this reason (its own note: "copy a preset's `focus` and
    // set its fields").
    let mut mutated = tokens.clone();
    mutated.focus.ring_width = 9.0;
    mutated.palette.focus = Color::rgb(1.0, 0.0, 0.0);
    let mutated_style = selection_ring_style(&mutated);
    assert_eq!(
        mutated_style.border.width, 9.0,
        "border width must follow a mutated Tokens.focus, not a hardcoded 2.0"
    );
    assert_eq!(
        mutated_style.border.color,
        to_iced_color(Color::rgb(1.0, 0.0, 0.0)),
        "border color must follow a mutated Tokens.palette.focus, not a hardcoded colour"
    );
}

// Task 031 §4: the check worth adding beyond the hardcoding guard -- the
// actual defect this task exists to fix. high_contrast_light/dark must
// render a *wider* ring than light/dark, across the real built-in
// presets, not a synthetic mutation.
#[test]
fn selection_ring_is_wider_on_high_contrast_presets() {
    use crate::components::selection_ring_style;

    let light_width = selection_ring_style(&Tokens::light()).border.width;
    let dark_width = selection_ring_style(&Tokens::dark()).border.width;
    let hc_light_width = selection_ring_style(&Tokens::high_contrast_light())
        .border
        .width;
    let hc_dark_width = selection_ring_style(&Tokens::high_contrast_dark())
        .border
        .width;

    assert!(
        hc_light_width > light_width,
        "high_contrast_light's ring ({hc_light_width}) must be wider than light's ({light_width})"
    );
    assert!(
        hc_dark_width > dark_width,
        "high_contrast_dark's ring ({hc_dark_width}) must be wider than dark's ({dark_width})"
    );
}

// Review 320 §4.3: `text_input_style` wires its placeholder/value/background
// to `tokens.palette.text_secondary`/`text_primary`/`background` across
// every theme preset, not a hardcoded or swapped role -- the exact pair
// (placeholder vs. background) `crates/ui/src/a11y.rs`'s own contrast audit
// measures, so a swap here would quietly audit the wrong colors.
#[test]
fn text_input_style_wires_the_right_palette_roles_in_every_preset() {
    use crate::components::text_input_style;
    use iced::widget::text_input::Status;
    use snora::design::style::color::to_iced_color;

    for tokens in [
        Tokens::light(),
        Tokens::dark(),
        Tokens::high_contrast_light(),
        Tokens::high_contrast_dark(),
    ] {
        let style = text_input_style(&tokens)(&iced::Theme::Light, Status::Active);
        assert_eq!(
            style.placeholder,
            to_iced_color(tokens.palette.text_secondary),
            "placeholder must read tokens.palette.text_secondary"
        );
        assert_eq!(
            style.value,
            to_iced_color(tokens.palette.text_primary),
            "value must read tokens.palette.text_primary"
        );
        assert_eq!(
            style.background,
            Background::Color(to_iced_color(tokens.palette.background)),
            "background must read tokens.palette.background"
        );
    }
}
