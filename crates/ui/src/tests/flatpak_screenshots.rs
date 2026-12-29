//! HANDOFF-066 follow-up, "Pictures" section: the Flathub/metainfo Store
//! screenshots, renewed on the current app (0.29.0's four scenes were the
//! last to show it). Headless (the owner's GUI rule file: machine
//! comparison and recorded state over a real window where a headless
//! check can answer the same question; these pictures are themselves the
//! deliverable, the one case the rule file names for looking at a
//! picture) -- the same `iced_test::Simulator::snapshot` +
//! `Snapshot::matches_image` mechanism `task148_layout_matrix::snapshot`/
//! `task140_evidence.rs` already use for review evidence, writing to
//! `packaging/flatpak/screenshots/` (tracked) instead of
//! `.git-exclude/evidence/` (not tracked).
//!
//! Not run by `cargo test` on its own, the same convention as every other
//! picture-generating test in this crate: `cargo test -p orbok-ui --lib
//! flatpak_screenshots -- --ignored`. Re-run after deleting the old file
//! first -- `matches_image` treats an existing file as the baseline to
//! compare against, not to overwrite.
//!
//! 1600x900, matching the Windows Store screenshots these replace
//! (`packaging/windows/store-listing/en-us/screenshots/*.png`, all
//! 1600x900) -- a 16:9 ratio Flathub's own guidelines accept, and large
//! enough that nothing in any of the four scenes is cropped.

use super::task148_layout_matrix::{settings_app, wizard_app};
use crate::i18n::Locale;
use crate::shell::OrbokApp;
use crate::state::{
    AppState, Message, ResultTrustDisplay, SearchResultDisplay, SourceCard, ViewId,
};
use crate::tests::iced_test_guard;
use crate::theme::{TextScale, Theme};
use iced::Size;
use orbok_models::SearchCapability;
use orbok_search::SearchMode;

const SIZE: Size = Size::new(1600.0, 900.0);

fn render(app: &OrbokApp, name: &str) {
    let settings = iced::Settings {
        fonts: vec![crate::LUCIDE_FONT_BYTES.into()],
        ..iced::Settings::default()
    };
    let mut ui = iced_test::Simulator::with_size(settings, SIZE, app.view());
    let snap = ui
        .snapshot(&app.iced_theme())
        .unwrap_or_else(|e| panic!("{name}: could not render a snapshot: {e}"));
    let path = format!(
        "{}/../../packaging/flatpak/screenshots/{name}.png",
        env!("CARGO_MANIFEST_DIR")
    );
    let matches = snap
        .matches_image(&path)
        .unwrap_or_else(|e| panic!("{name}: could not read/write {path}: {e}"));
    assert!(
        matches,
        "{name}: the rendered frame no longer matches the stored baseline \
         at {path} -- delete the file and re-run to record a new one"
    );
}

/// Search with a model configured (`SearchCapability::Hybrid`), "By
/// meaning" chosen, two results -- the richer scene 0.29.0's own
/// `en-1-search-by-meaning.png` showed, rebuilt on the current view
/// (which has no chip-based folder picker or "Recent searches" button
/// any more; both are gone from the real app, not trimmed for the
/// picture).
fn search_by_meaning_app() -> OrbokApp {
    let mut state = AppState {
        locale: Locale::En,
        active_view: ViewId::Search,
        show_advanced: true,
        capability: SearchCapability::Hybrid,
        ..AppState::default()
    };
    state.sources.push(SourceCard {
        display_name: "Documents".into(),
        display_path: "/home/user/Documents".into(),
        indexed: 42,
        stale: 0,
        failed: 0,
        no_text_found: 0,
        unfinished_jobs: 0,
        status: orbok_core::SourceStatus::Active,
        source_id: "s1".into(),
        covers_subfolders: true,
    });
    state.update(&Message::QueryChanged(
        "how much will the autumn trip cost".into(),
    ));
    state.update(&Message::SetSearchMode(SearchMode::Conceptual));
    state.update(&Message::SubmitSearch);
    state.update(&Message::SearchResultsReady(vec![
        SearchResultDisplay {
            display_path: "Trips/kyoto-autumn-trip.md".into(),
            canonical_path: "/home/user/Documents/Trips/kyoto-autumn-trip.md".into(),
            title: Some("Kyoto autumn trip > Budget".into()),
            heading_path: None,
            snippet: Some(
                "Train tickets, two nights at a small inn near Gion, and meals come to \
                 about the amount we set aside in the spring."
                    .into(),
            ),
            keyword_rank: 1,
            badges: vec![],
            trust: ResultTrustDisplay::default(),
        },
        SearchResultDisplay {
            display_path: "Work/expense-policy.md".into(),
            canonical_path: "/home/user/Documents/Work/expense-policy.md".into(),
            title: Some("Travel expense policy".into()),
            heading_path: None,
            snippet: Some(
                "Keep receipts for transport and lodging. Claims are submitted within \
                 thirty days of the trip."
                    .into(),
            ),
            keyword_rank: 2,
            badges: vec![],
            trust: ResultTrustDisplay::default(),
        },
        // The metainfo's own caption for this scene ("...and a Japanese
        // document too") names this result specifically -- keep it true.
        SearchResultDisplay {
            display_path: "Trips/京都の秋旅行.md".into(),
            canonical_path: "/home/user/Documents/Trips/京都の秋旅行.md".into(),
            title: Some("京都の秋旅行".into()),
            heading_path: None,
            snippet: Some("紅葉の見頃の十一月下旬に、京都で三日間過ごす計画です。".into()),
            keyword_rank: 3,
            badges: vec![],
            trust: ResultTrustDisplay::default(),
        },
    ]));
    OrbokApp::with_state(state)
}

#[test]
#[ignore]
fn search_by_meaning() {
    let _guard = iced_test_guard();
    render(&search_by_meaning_app(), "en-1-search-by-meaning");
}

/// Search by meaning, dark theme, "How do I look after my bike" finding
/// an English bicycle-maintenance checklist -- the scene 0.29.0's own
/// `en-2-search-dark-theme.png` showed, rebuilt on the current view. The
/// metainfo's own ja caption describes the English query from a
/// Japanese-reading Store visitor's perspective ("a Japanese question
/// finds an English document"), exactly as 0.29.0's caption did; the
/// picture itself keeps the same English query box 0.29.0 showed
/// (Review 341 §2 -- the caption is Store-listing copy the owner
/// approved, not a literal transcript of the screenshot's own text).
fn search_dark_theme_app() -> OrbokApp {
    let mut state = AppState {
        locale: Locale::En,
        active_view: ViewId::Search,
        show_advanced: true,
        capability: SearchCapability::Hybrid,
        ..AppState::default()
    };
    state.sources.push(SourceCard {
        display_name: "Documents".into(),
        display_path: "/home/user/Documents".into(),
        indexed: 12,
        stale: 0,
        failed: 0,
        no_text_found: 0,
        unfinished_jobs: 0,
        status: orbok_core::SourceStatus::Active,
        source_id: "s1".into(),
        covers_subfolders: true,
    });
    state.update(&Message::QueryChanged("How do I look after my bike".into()));
    state.update(&Message::SetSearchMode(SearchMode::Conceptual));
    state.update(&Message::SubmitSearch);
    state.update(&Message::SearchResultsReady(vec![SearchResultDisplay {
        display_path: "Bikes/maintenance-checklist.md".into(),
        canonical_path: "/home/user/Documents/Bikes/maintenance-checklist.md".into(),
        title: Some("Bicycle maintenance checklist".into()),
        heading_path: None,
        snippet: Some(
            "Check tire pressure monthly, lubricate the chain after a wet ride, and \
             inspect the brake pads every season."
                .into(),
        ),
        keyword_rank: 1,
        badges: vec![],
        trust: ResultTrustDisplay::default(),
    }]));
    let mut app = OrbokApp::with_state(state);
    app.state.update(&Message::SetTheme(Theme::Dark));
    app
}

#[test]
#[ignore]
fn search_dark_theme() {
    let _guard = iced_test_guard();
    render(&search_dark_theme_app(), "en-2-search-dark-theme");
}

#[test]
#[ignore]
fn settings_privacy() {
    let _guard = iced_test_guard();
    render(
        &settings_app(Locale::En, TextScale::Default),
        "en-3-settings-privacy",
    );
}

#[test]
#[ignore]
fn first_run() {
    let _guard = iced_test_guard();
    render(
        &wizard_app(Locale::En, TextScale::Default),
        "en-4-first-run",
    );
}
