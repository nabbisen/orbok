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
//! So "Tab reaches the control" is checked as two measurable halves:
//!
//! 1. [`assert_controls_are_focusable`] -- the control registers a real
//!    `Candidate::Focusable` whose bounds contain its own visible
//!    label, not only a `Candidate::Text`/`Container` a plain,
//!    unreachable shape would also produce.
//! 2. [`assert_focus_order`] (Review 328 §3.3) -- **a proxy for Tab
//!    order, not a measurement of it.** `Candidate::Focusable`s arrive
//!    from `Simulator::find`'s own depth-first tree walk in the same
//!    order `snora::keyboard::traverse`'s operation
//!    (`snora_interaction::sequential_focus`) walks the same tree, so
//!    the *order the simulator reports* is a faithful stand-in for the
//!    *order Tab would visit*. What it still cannot show: that running
//!    `traverse`'s `Task` actually *moves* focus there one key press at
//!    a time, in a real event loop -- the same composition gap snora's
//!    own upstream test suite records rather than papers over.
//!
//! Both are one helper each, reused across every one of Task 148's own
//! page fixtures, not one test per control.

use crate::i18n::{Locale, MessageKey, tr};
use crate::state::Message;
use crate::tests::iced_test_guard;
use crate::theme::TextScale;
use iced::{Rectangle, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;
use std::sync::{Arc, Mutex};

use super::task148_layout_matrix::{folders_app, search_app, settings_app, wizard_app};

const NARROW: Size = Size::new(450.0, 1400.0);
const REFERENCE: Size = Size::new(1280.0, 720.0);

fn window_sizes() -> [Size; 2] {
    [NARROW, REFERENCE]
}

fn contains_rect(outer: &Rectangle, inner: &Rectangle) -> bool {
    outer.x <= inner.x + 0.5
        && outer.y <= inner.y + 0.5
        && outer.x + outer.width >= inner.x + inner.width - 0.5
        && outer.y + outer.height >= inner.y + inner.height - 0.5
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
        let reachable = focusables.iter().any(|f| contains_rect(f, &text_bounds));
        assert!(
            reachable,
            "{what}: {label:?} has no Focusable control containing it -- \
             Tab cannot reach it"
        );
    }
}

/// A marker for a `Candidate::Focusable` with no contained text at all
/// (a text input: its placeholder is not a `Candidate::Text`, the same
/// limitation `task072_align_icons_and_labels.rs` and others already
/// document for tooltips).
const UNLABELED: &str = "<unlabeled: a text input>";

/// The label of every `Candidate::Focusable` on the page, in the order
/// `Simulator::find`'s own depth-first walk reports them -- see this
/// file's own module comment for what that order does and does not
/// prove. A control's "label" is the contained `Candidate::Text` with
/// the most characters (an icon glyph inside the same control is also
/// contained, but is always one character, so the real word wins over
/// it); a control with no contained text at all (a text input) is
/// [`UNLABELED`].
fn focusable_labels_in_order(view: iced::Element<'_, Message>, window: Size) -> Vec<String> {
    let mut ui = Simulator::with_size(iced::Settings::default(), window, view);

    let texts: Arc<Mutex<Vec<(String, Rectangle)>>> = Arc::default();
    let sink = texts.clone();
    let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            bounds, content, ..
        } = c
            && !content.is_empty()
        {
            sink.lock().unwrap().push((content.to_string(), bounds));
        }
        None
    });
    let texts = texts.lock().unwrap().clone();

    let order: Arc<Mutex<Vec<Rectangle>>> = Arc::default();
    let sink2 = order.clone();
    let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
        if let Candidate::Focusable { bounds, .. } = c {
            sink2.lock().unwrap().push(bounds);
        }
        None
    });
    let order = order.lock().unwrap().clone();

    order
        .iter()
        .map(|f| {
            texts
                .iter()
                .filter(|(_, t)| contains_rect(f, t))
                .max_by_key(|(s, _)| s.chars().count())
                .map(|(s, _)| s.clone())
                .unwrap_or_else(|| UNLABELED.to_string())
        })
        .collect()
}

/// Asserts the page's real Focusable order equals `expected`, labelled
/// by `what` in the failure message. See [`focusable_labels_in_order`]
/// and this file's own module comment for what this proves and does
/// not.
fn assert_focus_order(
    view: iced::Element<'_, Message>,
    window: Size,
    what: &str,
    expected: &[&str],
) {
    let labels = focusable_labels_in_order(view, window);
    assert_eq!(
        labels, expected,
        "{what}: the page's own Focusable order (a proxy for Tab order; \
         see this file's own module comment) does not match the \
         expected reading order"
    );
}

#[test]
fn the_search_page_s_controls_are_focusable() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = search_app(locale, scale);
            // `search_app`'s own default capability (`KeywordOnly`) is
            // every first run: no model configured yet, so "By
            // meaning" is unavailable and correctly not a Tab stop
            // (`components::choice` draws it disabled, not reachable
            // -- a real control shown but not pressable, not the
            // half-reachable-page gap Task 151 §2.2 originally found).
            // Auto and Keyword are available and checked here.
            let controls = [
                tr(locale, MessageKey::SearchModeAuto),
                tr(locale, MessageKey::SearchModeExact),
                tr(locale, MessageKey::SearchButton),
                "Quarterly report",
            ];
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

// ── Focus order (Review 328 §3.3) ─────────────────────────────────────
//
// One combination per page (Default scale, both locales, the reference
// window): the page's own *structure* -- which controls exist and in
// what order -- does not change with text scale or window size, only
// the label text does, so re-checking it at every matrix point would
// repeat the same assertion under a different label, not find a new
// kind of bug. Each list is the real order read off the rendered page
// (`Simulator::find`'s own tree walk), not derived from the view code
// by eye, so it is a faithful baseline, not a guess at one.

#[test]
fn the_search_page_s_focus_order() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        let app = search_app(locale, TextScale::Default);
        let expected: Vec<&str> = match locale {
            Locale::En => vec![
                "Search",
                "AI",
                "Settings",
                "Search",
                UNLABELED,
                "Search",
                "Documents",
                "Choose another folder",
                "Auto",
                "Keyword",
                "Quarterly report",
            ],
            Locale::Ja => vec![
                "検索",
                "AI",
                "設定",
                "検索",
                UNLABELED,
                "検索",
                "Documents",
                "別のフォルダーを選ぶ",
                "自動",
                "キーワード",
                "Quarterly report",
            ],
        };
        assert_focus_order(
            app.view(),
            REFERENCE,
            &format!("search+result, {locale:?}, Default, {REFERENCE:?}"),
            &expected,
        );
    }
}

#[test]
fn the_folders_page_s_focus_order() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        let app = folders_app(locale, TextScale::Default);
        let expected: Vec<&str> = match locale {
            Locale::En => vec![
                "Search",
                "AI",
                "Settings",
                "Folders",
                "Preparing",
                "Models",
                "Add folder",
                UNLABELED,
                "This folder and subfolders",
                "This folder only",
                "Prepare again",
                "Remove from orbok",
            ],
            Locale::Ja => vec![
                "検索",
                "AI",
                "設定",
                "フォルダー",
                "準備",
                "モデル",
                "フォルダーを追加",
                UNLABELED,
                "このフォルダーとサブフォルダー",
                "このフォルダーのみ",
                "再準備",
                "orbokから削除",
            ],
        };
        assert_focus_order(
            app.view(),
            REFERENCE,
            &format!("folders, {locale:?}, Default, {REFERENCE:?}"),
            &expected,
        );
    }
}

#[test]
fn the_settings_page_s_focus_order() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        let app = settings_app(locale, TextScale::Default);
        let expected: Vec<&str> = match locale {
            Locale::En => vec![
                "Search",
                "AI",
                "Settings",
                "Settings",
                "Storage",
                "English",
                "日本語",
                "Follow system",
                "Light",
                "Dark",
                "High contrast (light)",
                "High contrast (dark)",
                "Default",
                "Large",
                "Larger",
                "Largest",
                "Reduce motion",
                "Remember recent searches",
                "Clear recent searches",
                "Advanced view",
            ],
            Locale::Ja => vec![
                "検索",
                "AI",
                "設定",
                "設定",
                "ストレージ",
                "English",
                "日本語",
                "システムに合わせる",
                "ライト",
                "ダーク",
                "ハイコントラスト（ライト）",
                "ハイコントラスト（ダーク）",
                "標準",
                "大",
                "特大",
                "最大",
                "モーションを減らす",
                "最近の検索を記憶する",
                "最近の検索を消去",
                "詳細表示",
            ],
        };
        assert_focus_order(
            app.view(),
            REFERENCE,
            &format!("settings, {locale:?}, Default, {REFERENCE:?}"),
            &expected,
        );
    }
}

#[test]
fn the_wizard_s_first_screen_focus_order() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        let app = wizard_app(locale, TextScale::Default);
        let expected: Vec<&str> = match locale {
            Locale::En => vec![
                "English",
                "日本語",
                "Default",
                "Large",
                "Larger",
                "Largest",
                "Download from HuggingFace",
                UNLABELED,
                "Choose a folder",
                "Skip — use keyword search only",
            ],
            Locale::Ja => vec![
                "English",
                "日本語",
                "標準",
                "大",
                "特大",
                "最大",
                "HuggingFaceからダウンロード",
                UNLABELED,
                "フォルダーを選択",
                "スキップ — キーワード検索のみ使用",
            ],
        };
        assert_focus_order(
            app.view(),
            REFERENCE,
            &format!("wizard first screen, {locale:?}, Default, {REFERENCE:?}"),
            &expected,
        );
    }
}
