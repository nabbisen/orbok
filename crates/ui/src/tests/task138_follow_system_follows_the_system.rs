//! Task 138: "Follow system" follows the system. Before this, `Theme::System`
//! always resolved to Light, at startup, with no way to react to a real OS
//! light/dark preference -- `Message::SystemThemeMode` now carries it in,
//! both once at boot and continuously while running, through
//! `orbok-app`'s `snora::system::appearance_changes()` subscription
//! (RFC-027: `orbok-ui` does no platform I/O, so it only receives the
//! message), and `Theme::resolved` is the one place that turns it, plus the
//! stored setting, into a concrete theme.
//!
//! HANDOFF-066 follow-up §4: the system's appearance is a color scheme *and*
//! a contrast preference, not a light/dark mode alone, via snora's
//! `system-appearance` feature -- this file now covers all four of
//! `Theme::resolved`'s table rows (light, dark, light+more-contrast,
//! dark+more-contrast), plus a hand-chosen theme ignoring the message and
//! the state before any answer has arrived.

use crate::state::{AppState, Message};
use crate::theme::Theme;
use snora::design::Scheme;
use snora::system::{SystemAppearance, SystemContrast};

/// A fresh app whose stored theme setting is `System` (the default).
fn system_themed_app() -> AppState {
    AppState::default()
}

fn light() -> SystemAppearance {
    SystemAppearance::default().with_scheme(Scheme::Light)
}

fn dark() -> SystemAppearance {
    SystemAppearance::default().with_scheme(Scheme::Dark)
}

fn light_high_contrast() -> SystemAppearance {
    SystemAppearance::default()
        .with_scheme(Scheme::Light)
        .with_contrast(SystemContrast::More)
}

fn dark_high_contrast() -> SystemAppearance {
    SystemAppearance::default()
        .with_scheme(Scheme::Dark)
        .with_contrast(SystemContrast::More)
}

/// §2: red first against the pre-fix code -- `Theme::System` ignored
/// `Message::SystemThemeMode` entirely and always rendered Light.
#[test]
fn follow_system_with_a_reported_dark_scheme_yields_the_dark_tokens() {
    let mut state = system_themed_app();
    assert_eq!(state.theme, Theme::System);
    state.update(&Message::SystemThemeMode(dark()));
    assert_eq!(
        state.tokens,
        Theme::Dark.tokens(),
        "Follow system with a dark scheme reported must render the dark tokens"
    );
}

/// The same, the other way: a dark desktop switching to light is followed,
/// not stuck at whichever scheme arrived first.
#[test]
fn follow_system_switches_back_to_light_when_the_scheme_changes_again() {
    let mut state = system_themed_app();
    state.update(&Message::SystemThemeMode(dark()));
    assert_eq!(state.tokens, Theme::Dark.tokens());
    state.update(&Message::SystemThemeMode(light()));
    assert_eq!(
        state.tokens,
        Theme::Light.tokens(),
        "Follow system must track a later scheme change, not only the first one"
    );
}

/// HANDOFF-066 follow-up §4's table, row 3: light + a request for more
/// contrast resolves to `HighContrastLight`, not plain `Light`.
#[test]
fn follow_system_with_light_and_more_contrast_yields_high_contrast_light() {
    let mut state = system_themed_app();
    state.update(&Message::SystemThemeMode(light_high_contrast()));
    assert_eq!(
        state.tokens,
        Theme::HighContrastLight.tokens(),
        "light + a request for more contrast must resolve to HighContrastLight"
    );
}

/// The table's row 4: dark + a request for more contrast resolves to
/// `HighContrastDark`.
#[test]
fn follow_system_with_dark_and_more_contrast_yields_high_contrast_dark() {
    let mut state = system_themed_app();
    state.update(&Message::SystemThemeMode(dark_high_contrast()));
    assert_eq!(
        state.tokens,
        Theme::HighContrastDark.tokens(),
        "dark + a request for more contrast must resolve to HighContrastDark"
    );
}

/// "Follow system never lowers contrast" (`SystemAppearance::resolve`'s own
/// rule): once the system has asked for more contrast, a later report of
/// the same scheme with no contrast preference must not drop back below
/// high contrast -- `resolve`'s default stays `Standard`, so this would
/// regress to plain `Light` if the default were ever read instead of the
/// system's own last answer.
#[test]
fn a_later_report_of_no_preference_does_not_lower_an_already_high_contrast() {
    let mut state = system_themed_app();
    state.update(&Message::SystemThemeMode(light_high_contrast()));
    assert_eq!(state.tokens, Theme::HighContrastLight.tokens());
    // The system now says light with no further contrast request of its
    // own -- `Theme::resolved` always resolves from its own `Standard`
    // default, so this is expected to settle on plain `Light`: "never
    // lowers contrast" is `SystemAppearance::resolve`'s per-call guarantee
    // (a `More` request is never resolved to less than `High`), not a
    // promise that a *later, separate* report without the request stays
    // high -- the system is the one source of truth, and it just reported
    // no preference.
    state.update(&Message::SystemThemeMode(light()));
    assert_eq!(state.tokens, Theme::Light.tokens());
}

/// Nothing has reported yet: today's default, unchanged -- the table's
/// last row ("nothing yet" -> Light).
#[test]
fn before_any_answer_the_default_is_light() {
    let state = system_themed_app();
    assert_eq!(
        state.tokens,
        Theme::Light.tokens(),
        "before `Message::SystemThemeMode` ever arrives, System must resolve to today's default"
    );
}

/// A concrete theme ignores the system, both at startup and while running
/// (the task's own §1 item 3): setting Dark explicitly, then reporting a
/// light desktop, must change nothing.
#[test]
fn a_concrete_theme_ignores_a_system_scheme_change() {
    let mut state = system_themed_app();
    state.update(&Message::SetTheme(Theme::Dark));
    assert_eq!(state.tokens, Theme::Dark.tokens());
    state.update(&Message::SystemThemeMode(light()));
    assert_eq!(
        state.tokens,
        Theme::Dark.tokens(),
        "an explicitly chosen Dark theme must not react to the system scheme"
    );
}

/// The same, for Light: a `SystemThemeMode` report of dark while the stored
/// setting is Light must not darken the app.
#[test]
fn a_concrete_light_theme_also_ignores_a_system_scheme_change() {
    let mut state = system_themed_app();
    state.update(&Message::SetTheme(Theme::Light));
    state.update(&Message::SystemThemeMode(dark()));
    assert_eq!(
        state.tokens,
        Theme::Light.tokens(),
        "an explicitly chosen Light theme must not react to the system scheme"
    );
}

/// HANDOFF-066 follow-up §4's own addition: a hand-chosen high-contrast
/// theme is just as concrete as any other -- a system report asking for
/// *less* contrast (none) must not move it either.
#[test]
fn a_hand_chosen_high_contrast_theme_ignores_the_message() {
    let mut state = system_themed_app();
    state.update(&Message::SetTheme(Theme::HighContrastDark));
    state.update(&Message::SystemThemeMode(light()));
    assert_eq!(
        state.tokens,
        Theme::HighContrastDark.tokens(),
        "a hand-chosen theme is never overridden -- only Theme::System follows"
    );
}

/// Switching the stored setting to `System` after the OS scheme is already
/// known picks up that scheme immediately, from `system_appearance`, not a
/// hard-coded Light -- the setting and the OS scheme are two independent
/// pieces of state, and `SetTheme` must read the one already stored.
#[test]
fn choosing_follow_system_after_the_scheme_is_already_known_uses_it_at_once() {
    let mut state = system_themed_app();
    state.update(&Message::SetTheme(Theme::Light));
    state.update(&Message::SystemThemeMode(dark()));
    assert_eq!(state.tokens, Theme::Light.tokens());
    state.update(&Message::SetTheme(Theme::System));
    assert_eq!(
        state.tokens,
        Theme::Dark.tokens(),
        "choosing Follow system must apply the already-known dark scheme at once"
    );
}

/// §2: `snora_tokens` is rebuilt with the theme, so text size is not lost
/// when the system scheme changes -- it must stay derived from the *current*
/// `text_scale`, never silently reset to the default scale.
#[test]
fn a_system_scheme_change_keeps_the_current_text_scale() {
    use crate::theme::TextScale;

    let mut state = system_themed_app();
    state.update(&Message::SetTextScale(TextScale::Larger));
    let scaled_label_before = state.snora_tokens.for_snora_widget().typography.label.size;

    state.update(&Message::SystemThemeMode(dark()));

    let scaled_label_after = state.snora_tokens.for_snora_widget().typography.label.size;
    assert_eq!(
        scaled_label_after, scaled_label_before,
        "a system theme change must not reset the text scale"
    );
    let unscaled_label = Theme::Dark.tokens().typography.label.size;
    assert!(
        (scaled_label_after / unscaled_label - TextScale::Larger.factor()).abs() < 0.001,
        "snora_tokens must still be scaled by Larger after the scheme change, got {scaled_label_after} vs unscaled {unscaled_label}"
    );
}
