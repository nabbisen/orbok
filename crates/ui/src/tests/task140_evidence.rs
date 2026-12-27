//! Task 140 §5 (RFC-066): the pictures headless rendering cannot replace
//! with a bounds check -- "does it read well", and specifically whether
//! the system actually has a usable semibold (or bolder) face for
//! Japanese (§4's own stop condition). Not run by `cargo test` on its
//! own: `cargo test -p orbok-ui --lib task140_evidence -- --ignored`.
//!
//! Per Review 325 §3's decision, these are headless snapshots
//! (`crate::tests::task148_layout_matrix::snapshot`), not real-window
//! captures -- and, checked during this task's own development, the
//! semibold/regular distinction this file exists to show **is already
//! visible in a headless snapshot** on this machine (Noto Sans and Noto
//! Sans CJK both render a visibly heavier "検索"/"Quarterly report" than
//! the surrounding regular text, confirmed by eye against the saved
//! PNGs). Review 325 §3's own framing ("font rendering is the one thing
//! headless can't show") does not hold for *this* distinction on *this*
//! system -- recorded here rather than silently assumed, in case a
//! different font stack (a CI runner, another desktop) renders it
//! differently. If it ever does, that is exactly the "capture shows
//! something the automated checks missed" case the GUI rule file asks
//! for a new check for.

use super::task148_layout_matrix::{
    folders_app, notice_app, search_app, settings_app, snapshot, wizard_app,
};
use crate::i18n::Locale;
use crate::shell::OrbokApp;
use crate::state::Message;
use crate::tests::iced_test_guard;
use crate::theme::{TextScale, Theme};
use iced::Size;

const NARROW: Size = Size::new(450.0, 2400.0);
const REFERENCE: Size = Size::new(1280.0, 720.0);

/// Worst case (×2.0, Japanese, narrow) and baseline (Default, English,
/// 1280x720) for each of the five pages Task 148's own matrix covers.
#[test]
#[ignore]
fn task140_pictures() {
    let _guard = iced_test_guard();
    type PageBuilder = fn(Locale, TextScale) -> crate::shell::OrbokApp;
    let pages: &[(&str, PageBuilder)] = &[
        ("search", search_app),
        ("folders", folders_app),
        ("settings", settings_app),
        ("wizard", wizard_app),
        ("notice", notice_app),
    ];
    for (name, build) in pages {
        snapshot(
            *build,
            Locale::Ja,
            TextScale::Largest,
            NARROW,
            "task140",
            &format!("{name}-worst-case-ja-largest-narrow"),
        );
        snapshot(
            *build,
            Locale::En,
            TextScale::Default,
            REFERENCE,
            "task140",
            &format!("{name}-baseline-en-default-1280x720"),
        );
    }
}

/// §4's own stop condition, specifically: the semibold heading, in both
/// languages, at Default (where it is easiest to compare against
/// regular-weight body text beside it).
#[test]
#[ignore]
fn task140_semibold_headings() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        let name = match locale {
            Locale::En => "en",
            Locale::Ja => "ja",
        };
        snapshot(
            search_app,
            locale,
            TextScale::Default,
            REFERENCE,
            "task140",
            &format!("semibold-heading-{name}"),
        );
    }
}

/// Task 151: the unsent sidebar request's two questions (`.git-exclude/
/// upstream/snora/send/draft/orbok-snora-request-0.58.0-labelled-rail-
/// 2026-11-11.md`), answered against snora 0.67. ×1.0 and ×2.0, both
/// languages, headless.
#[test]
#[ignore]
fn task151_sidebar_request_pictures() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        let name = match locale {
            Locale::En => "en",
            Locale::Ja => "ja",
        };
        snapshot(
            search_app,
            locale,
            TextScale::Default,
            REFERENCE,
            "task151",
            &format!("sidebar-request-default-{name}"),
        );
        snapshot(
            search_app,
            locale,
            TextScale::Largest,
            REFERENCE,
            "task151",
            &format!("sidebar-request-largest-{name}"),
        );
    }
}

/// Task 158 (snora 0.69): the two pictures its own guides' "Re-check"
/// tables point at that `task140_pictures` does not already cover --
/// neither of its builders puts a chip on screen, and it deliberately
/// holds theme fixed (`task148_layout_matrix`'s own doc comment, "Theme:
/// deliberately not varied here"). A removable chip's `×`/chevron (now
/// drawn from snora's own font, §6 of the 0.68→0.69 guide) and the
/// `high_contrast_*` presets' now-shadowless raised surfaces (§5) both
/// need a theme/state combination neither existing builder reaches.
#[test]
#[ignore]
fn task158_snora_069_pictures() {
    let _guard = iced_test_guard();

    fn chosen_folder_chip_app(locale: Locale, scale: TextScale) -> crate::shell::OrbokApp {
        use crate::state::{AppState, Message, SearchLocation, SourceCard, ViewId};
        use orbok_core::{SourceId, SourceStatus};

        let mut state = AppState {
            locale,
            active_view: ViewId::Search,
            show_advanced: true,
            ..AppState::default()
        };
        state.sources.push(SourceCard {
            display_name: "Documents".into(),
            display_path: "/home/user/Documents".into(),
            indexed: 3,
            stale: 0,
            failed: 0,
            no_text_found: 0,
            unfinished_jobs: 0,
            status: SourceStatus::Active,
            source_id: "s1".into(),
            covers_subfolders: true,
        });
        state.search_location.selected = Some(SearchLocation::remembered(
            SourceId::from_string("s1".to_string()),
            "Documents",
        ));
        state.update(&Message::SetTextScale(scale));
        crate::shell::OrbokApp::with_state(state)
    }

    fn settings_high_contrast_app(locale: Locale, scale: TextScale) -> crate::shell::OrbokApp {
        use crate::state::{AppState, Message, ViewId};
        use crate::theme::Theme;

        let mut state = AppState {
            locale,
            active_view: ViewId::Settings,
            ..AppState::default()
        };
        state.update(&Message::SetTheme(Theme::HighContrastLight));
        state.update(&Message::SetTextScale(scale));
        crate::shell::OrbokApp::with_state(state)
    }

    for &locale in Locale::ALL {
        let name = match locale {
            Locale::En => "en",
            Locale::Ja => "ja",
        };
        snapshot(
            chosen_folder_chip_app,
            locale,
            TextScale::Default,
            REFERENCE,
            "task158",
            &format!("search-chosen-folder-chip-{name}"),
        );
        snapshot(
            settings_high_contrast_app,
            locale,
            TextScale::Default,
            REFERENCE,
            "task158",
            &format!("settings-high-contrast-{name}"),
        );
    }
}

/// HANDOFF-066 follow-up "Pictures" section (Review 339 §4.6/Review 340
/// §3): the disabled-control look changed twice (0.73, 0.74) and every
/// option/button is wider (0.74 §2) -- headless, English, at the GUI
/// rule file's own 1280x720 default unless a scene specifically needs
/// another size. Not `snapshot()` (which always renders `Theme::Light`
/// as the *iced* theme and takes a plain `fn`, not a closure, so it
/// cannot also vary orbok's own `Theme`) -- orbok's own colours come from
/// `AppState.tokens`/`SetTheme`, not the `iced::Theme` `Simulator::
/// snapshot` takes, so this writes its own loop, one `Message::SetTheme`
/// per combination, reusing `snapshot()`'s own path/font/assert shape.
#[test]
#[ignore]
fn handoff066_followup_pictures() {
    let _guard = iced_test_guard();

    fn render(app: &OrbokApp, window: Size, name: &str) {
        let settings = iced::Settings {
            fonts: vec![crate::LUCIDE_FONT_BYTES.into()],
            ..iced::Settings::default()
        };
        let mut ui = iced_test::Simulator::with_size(settings, window, app.view());
        let snap = ui
            .snapshot(&app.iced_theme())
            .unwrap_or_else(|e| panic!("{name}: could not render a snapshot: {e}"));
        let path = format!(
            "{}/../../.git-exclude/evidence/handoff066-followup/{name}.png",
            env!("CARGO_MANIFEST_DIR")
        );
        let matches = snap
            .matches_image(&path)
            .unwrap_or_else(|e| panic!("{name}: could not read/write {path}: {e}"));
        assert!(
            matches,
            "{name}: the rendered frame no longer matches the stored baseline \
             at {path} -- if this change is correct, delete the file and \
             re-run to record the new baseline"
        );
    }

    let themes = [
        ("light", Theme::Light),
        ("dark", Theme::Dark),
        ("high-contrast-light", Theme::HighContrastLight),
        ("high-contrast-dark", Theme::HighContrastDark),
    ];

    // Settings/Search with "By meaning" unavailable (the default fixture's
    // `capability` is `SearchCapability::KeywordOnly`, Review 339 §5's own
    // fallback test's premise), in each theme -- the new no-fade, slashed
    // disabled look (0.74) and the restored `radio_group` (0.74 §3) on
    // both pages that show one.
    for (name, theme) in themes {
        let mut app = search_app(Locale::En, TextScale::Default);
        app.state.update(&Message::SetTheme(theme));
        render(
            &app,
            REFERENCE,
            &format!("search-by-meaning-unavailable-{name}"),
        );

        let mut app = settings_app(Locale::En, TextScale::Default);
        app.state.update(&Message::SetTheme(theme));
        render(&app, REFERENCE, &format!("settings-{name}"));
    }

    // One page with a disabled button: Search's submit, mid-search
    // (`search_running`) -- the same 0.74 legible-disabled look, on a
    // plain `snora::control` rather than a `radio_group` option.
    let mut app = search_app(Locale::En, TextScale::Default);
    app.state.search_running = true;
    render(&app, REFERENCE, "search-submit-disabled");

    // The narrowest page at 550 px (Review 339 §2.4's own NARROW width;
    // Settings, the page with the most rows per Task 148's own matrix).
    render(
        &settings_app(Locale::En, TextScale::Default),
        Size::new(550.0, 1400.0),
        "settings-narrow-550",
    );
}
