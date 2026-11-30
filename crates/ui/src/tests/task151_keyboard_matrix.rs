//! Task 151 §2.3/§3: every real control (one with its own `on_press`,
//! not a plain text label or heading) is a genuine keyboard focus
//! target -- the "no half-reachable page" requirement (§2.4), checked
//! the only way `iced_test::Simulator` can check it.
//!
//! **What this can and cannot prove.** `iced_test::Simulator` has no
//! runtime: it can deliver events and run a read-only `Selector`, but
//! there is no public way to run an arbitrary `Operation`/`Task`
//! against it (confirmed at the source, snora's own upstream test --
//! `snora-0.67.0/tests/sidebar_keyboard.rs`'s own module comment hits
//! exactly this and documents the same split this file uses, rather
//! than writing a test that *looks* like it proves more than it does).
//! So "Tab reaches the control" is checked as its measurable half: the
//! control registers a real `Candidate::Focusable` whose bounds contain
//! its own visible label, not only a `Candidate::Text`/`Container` a
//! plain, unreachable shape would also produce. Whether running
//! `snora::keyboard::traverse`'s resulting `Task` actually *moves*
//! focus there, in order, is not asserted here -- that needs a real
//! event loop, the same gap snora's own upstream review records rather
//! than papering over.
//!
//! One helper ([`assert_controls_are_focusable`]), reused across every
//! one of Task 148's own page fixtures, not one test per control.

use crate::i18n::{Locale, MessageKey, tr};
use crate::state::{AppState, Message, ViewId};
use crate::tests::iced_test_guard;
use crate::theme::TextScale;
use iced::{Rectangle, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;
use orbok_models::SearchCapability;
use std::sync::{Arc, Mutex};

use super::task148_layout_matrix::{folders_app, search_app, settings_app, wizard_app};

const NARROW: Size = Size::new(450.0, 1400.0);
const REFERENCE: Size = Size::new(1280.0, 720.0);

fn window_sizes() -> [Size; 2] {
    [NARROW, REFERENCE]
}

/// Every label in `controls` has a `Candidate::Focusable` whose bounds
/// contain its own text bounds -- the same "smallest/any wrapping
/// control" technique `task140_controls_are_at_least_44_square.rs`
/// already uses to measure a real button's own padded bounds, applied
/// here to existence rather than size.
fn assert_controls_are_focusable(
    view: iced::Element<'_, Message>,
    window: Size,
    what: &str,
    controls: &[&str],
) {
    let mut ui = Simulator::with_size(iced::Settings::default(), window, view);

    let focusables: Vec<Rectangle> = {
        let seen: Arc<Mutex<Vec<Rectangle>>> = Arc::default();
        let sink = seen.clone();
        let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
            if let Candidate::Focusable { bounds, .. } = c {
                sink.lock().unwrap().push(bounds);
            }
            None
        });
        seen.lock().unwrap().clone()
    };

    for label in controls {
        let text_bounds = ui
            .find(*label)
            .unwrap_or_else(|_| panic!("{what}: {label:?} is not on the page"))
            .bounds();
        let reachable = focusables.iter().any(|f| {
            f.x <= text_bounds.x + 0.5
                && f.y <= text_bounds.y + 0.5
                && f.x + f.width >= text_bounds.x + text_bounds.width - 0.5
                && f.y + f.height >= text_bounds.y + text_bounds.height - 0.5
        });
        assert!(
            reachable,
            "{what}: {label:?} has no Focusable control containing it -- \
             Tab cannot reach it"
        );
    }
}

#[test]
fn the_search_page_s_controls_are_focusable() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = search_app(locale, scale);
            // Default capability is `KeywordOnly` (Conceptual
            // unavailable), so the search-mode row is on the reported
            // gap's own plain-button path here, not checked by this
            // list -- see `the_search_mode_choice_is_focusable_only_when_every_option_is_available`
            // below for that one directly.
            let controls = [tr(locale, MessageKey::SearchButton), "Quarterly report"];
            for window in window_sizes() {
                assert_controls_are_focusable(
                    app.view(),
                    window,
                    &format!("search+result, {locale:?}, {scale:?}, {window:?}"),
                    &controls,
                );
            }
        }
    }
}

#[test]
fn the_folders_page_s_controls_are_focusable() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = folders_app(locale, scale);
            let controls = [
                tr(locale, MessageKey::SourcesAddFolder),
                tr(locale, MessageKey::SearchScopeSubfolders),
            ];
            for window in window_sizes() {
                assert_controls_are_focusable(
                    app.view(),
                    window,
                    &format!("folders, {locale:?}, {scale:?}, {window:?}"),
                    &controls,
                );
            }
        }
    }
}

#[test]
fn the_settings_page_s_controls_are_focusable() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = settings_app(locale, scale);
            let mut controls: Vec<&str> = crate::theme::Theme::ALL
                .iter()
                .map(|t| tr(locale, t.label_key()))
                .collect();
            controls.extend(TextScale::ALL.iter().map(|t| tr(locale, t.label_key())));
            controls.push(tr(locale, MessageKey::ClearRecentSearches));
            for window in window_sizes() {
                assert_controls_are_focusable(
                    app.view(),
                    window,
                    &format!("settings, {locale:?}, {scale:?}, {window:?}"),
                    &controls,
                );
            }
            // Switches are already confirmed focusable by every other
            // test that finds them via `switch_id` (an id-based
            // selector only ever matches an operate-registered target),
            // so they are not repeated here.
        }
    }
}

#[test]
fn the_wizard_s_first_screen_controls_are_focusable() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = wizard_app(locale, scale);
            let controls = [tr(locale, MessageKey::WizardDownloadAction)];
            for window in window_sizes() {
                assert_controls_are_focusable(
                    app.view(),
                    window,
                    &format!("wizard first screen, {locale:?}, {scale:?}, {window:?}"),
                    &controls,
                );
            }
        }
    }
}

/// §2.2's own reported gap, confirmed both ways rather than only
/// described in prose: with every option available (a model
/// configured), the search-mode row is a `radio_group` and every
/// option is a real focus target; with one option unavailable (no
/// model yet), `components::choice` keeps its original plain-button
/// implementation, and the row is not reachable by Tab at all. Both
/// are the current, intended behaviour -- this is a "stop and report",
/// not a bug this task is expected to fix.
#[test]
fn the_search_mode_choice_is_focusable_only_when_every_option_is_available() {
    let _guard = iced_test_guard();
    let state_with = |capability: SearchCapability| {
        let mut state = AppState {
            locale: Locale::En,
            active_view: ViewId::Search,
            show_advanced: true,
            capability,
            ..AppState::default()
        };
        state.update(&Message::SetTextScale(TextScale::Default));
        crate::shell::OrbokApp::with_state(state)
    };

    let auto = tr(Locale::En, MessageKey::SearchModeAuto);

    // Every option available: a real `radio_group`, Tab reaches it.
    assert_controls_are_focusable(
        state_with(SearchCapability::Hybrid).view(),
        REFERENCE,
        "search mode, every option available",
        &[auto],
    );

    // Conceptual unavailable: the original plain-button path, not
    // reachable -- asserted as a `should_panic` so a future change
    // that silently makes this reachable (or silently keeps it
    // unreachable with a different cause) is noticed either way, not
    // just assumed to still hold.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_controls_are_focusable(
            state_with(SearchCapability::KeywordOnly).view(),
            REFERENCE,
            "search mode, Conceptual unavailable",
            &[auto],
        );
    }));
    assert!(
        result.is_err(),
        "the search-mode row became keyboard-reachable while one option is \
         unavailable -- if `components::choice` or snora's own `radio_group` \
         changed to support this, update this test (it should now assert \
         reachable, not catch a panic) and the review request's own \
         reported-gap section, which this test exists to keep honest"
    );
}
