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
//!
//! **HANDOFF-066 follow-up §3.** A `components::choice` option sits in a
//! `snora::design::radio_group` now: the *group* is the one real
//! `Candidate::Focusable` (every option's own text lives inside its
//! bounds), not one Focusable per option as before. [`assert_controls_are_focusable`]'s
//! containment check still holds exactly as written -- a label inside
//! *some* Focusable remains true, group or not. [`focusable_labels_in_order`]
//! does not: its old "the contained text with the most characters" label
//! picked one option's text to stand for a single-option Focusable, which
//! is now the *group's* several options' texts, all in the one
//! Focusable's bounds -- picking the longest among them would be an
//! unstable tie-break (confirmed real: both Japanese high-contrast theme
//! labels are the same length), not a label for the group. A
//! `radio_group` built by `choice` always carries the `id` `choice`'s own
//! caller gave it (confirmed at the source --
//! `snora-interaction::control::Control::operate` reports
//! `Some(&self.id)` on every `Candidate::Focusable`), so
//! [`focusable_labels_in_order`] reads that `id` instead, when the
//! Focusable has one, falling back to the old text-content heuristic for
//! every other control (a button has no id of its own -- this file's own
//! `UNLABELED` case and the "most characters" rule are both unchanged for
//! those). [`group_id`] builds the same label from a known id, for an
//! `expected` list to compare against.
//!
//! **The arrow keys, tried and found still out of reach (Review 339
//! §2.2).** The plan was: click an option (believed to leave focus on
//! its group, snora 0.70 §1), tap an arrow, read the message
//! `skin.control(group).answer_keys(..)` publishes
//! (`snora-widgets::form.rs` ~1098-1130; RFC-146 R-2: the arrows skip a
//! disabled option, both directions, and wrap). Built as `arrow_from`
//! and run against the search-mode group (one disabled option) and the
//! theme group (none disabled): every run published only the click's
//! own message, never a second one from the arrow. Reading
//! `snora-interaction::control::Control`'s own doc settled why: **"a
//! click presses it and does not focus it" (RFC-121)** -- superseding
//! the 0.70 rule this plan relied on. "Focus moves only by the keyboard
//! (Tab, through `snora::keyboard::traverse`) or by the application," so
//! there is no click that gives a group focus for a key to then answer
//! -- the same "no way to run Tab's own `Operation`/`Task`" limitation
//! above, covering the arrows too, not a second, separate gap.
//! `arrow_from` and both tests were removed rather than kept failing or
//! disabled.
//!
//! Review 339's own fallback applies: test what orbok controls (a
//! group's options and its `disabled_options`), not snora's own arrow
//! rule. For the one group with a disabled option, this already exists
//! and passes --
//! `task053_search_mode::conceptual_button_is_disabled_on_a_keyword_only_install`
//! confirms Conceptual is clickable under `SearchCapability::Hybrid`
//! and has no `on_press` at all under `KeywordOnly`, i.e. that orbok's
//! own `disabled_options` is `[Conceptual]` exactly when the install has
//! no model and empty otherwise -- the one fact an arrow test would
//! have needed besides snora's own (already snora-tested) wrap/skip
//! behaviour. No further "what orbok controls" gap: every other choice
//! on every page has no disabled option at all, so there is nothing
//! group-specific left for a new test to add.

use crate::i18n::{Locale, MessageKey, tr};
use crate::state::{AppState, Message, SearchResultDisplay, SourceCard, ViewId};
use crate::tests::{NARROW, iced_test_guard};
use crate::theme::TextScale;
use iced::{Rectangle, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;
use std::sync::{Arc, Mutex};

use super::task148_layout_matrix::{folders_app, search_app, settings_app, wizard_app};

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

/// The label an `expected` list uses for a `components::choice` group's
/// own `Candidate::Focusable` -- built the same way
/// [`focusable_labels_in_order`] reads one off the real page, from the
/// same `id` `choice`'s own caller gave it, so the two can never drift
/// apart by hand-formatting the same `Id` two different ways.
fn group_id(id: impl Into<iced::widget::Id>) -> String {
    format!("{:?}", id.into())
}

/// Whether `id`'s own `Debug` output names it `Custom` -- the shape
/// `iced::widget::Id::from(a string)` always takes. **Every** `Control`
/// carries an `Id`, confirmed real against the rendered page: an
/// ordinary button with no `.id(..)` call of its own still reports one,
/// `Id::Unique(..)` (an auto-assigned one, different on every render --
/// confirmed real: its own number changes between runs). Only a
/// `Custom` id is a stable name a test can compare against twice, so
/// [`focusable_labels_in_order`] reads one only when it is `Custom`,
/// falling back to the contained-text heuristic for a `Unique` one the
/// same as it would for no id at all.
fn is_named(id: &iced::widget::Id) -> bool {
    format!("{id:?}").starts_with("Id(Custom(")
}

/// The label of every `Candidate::Focusable` on the page, in the order
/// `Simulator::find`'s own depth-first walk reports them -- see this
/// file's own module comment for what that order does and does not
/// prove, and for why a `components::choice` group (which carries its
/// own *named* `id`, [`is_named`]) is labelled by that `id`
/// ([`group_id`]), not by its contained text. A control with a named id
/// is labelled by it; one with no id, or only an auto-assigned one, is
/// labelled by the contained `Candidate::Text` with the most characters
/// (an icon glyph inside the same control is also contained, but is
/// always one character, so the real word wins over it); a control with
/// neither a named id nor any contained text at all (a text input) is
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

    type FocusableIds = Arc<Mutex<Vec<(Option<iced::widget::Id>, Rectangle)>>>;
    let order: FocusableIds = Arc::default();
    let sink2 = order.clone();
    let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
        if let Candidate::Focusable { id, bounds, .. } = c {
            sink2.lock().unwrap().push((id.cloned(), bounds));
        }
        None
    });
    let order = order.lock().unwrap().clone();

    order
        .iter()
        .map(|(id, f)| {
            if let Some(id) = id
                && is_named(id)
            {
                return format!("{id:?}");
            }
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
    expected: &[String],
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
        // The existing-folder choice ("Documents", this fixture's only
        // source) and search mode (Auto/Exact/Conceptual) are each one
        // `components::choice` group now -- one Focusable per group,
        // labelled by its own id, even with a single option
        // (`search-existing-folder` here); "Documents" and "Auto"/
        // "Keyword" were each a separate entry before HANDOFF-066
        // follow-up §3.
        let expected: Vec<String> = match locale {
            Locale::En => vec![
                "Search".into(),
                "AI".into(),
                "Settings".into(),
                "Search".into(),
                UNLABELED.into(),
                "Search".into(),
                group_id("search-existing-folder"),
                "Choose another folder".into(),
                group_id("search-mode"),
                group_id(format!("result-{:?}", "/docs/report.md")),
            ],
            Locale::Ja => vec![
                "検索".into(),
                "AI".into(),
                "設定".into(),
                "検索".into(),
                UNLABELED.into(),
                "検索".into(),
                group_id("search-existing-folder"),
                "別のフォルダーを選ぶ".into(),
                group_id("search-mode"),
                group_id(format!("result-{:?}", "/docs/report.md")),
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
        // The folder card's own coverage choice ("This folder and
        // subfolders" / "This folder only") is one `components::choice`
        // group now, carrying this fixture's source id
        // (`folders_app`'s own "s1") in its own `choice` id --
        // HANDOFF-066 follow-up §3.
        let expected: Vec<String> = match locale {
            Locale::En => vec![
                "Search".into(),
                "AI".into(),
                "Settings".into(),
                "Folders".into(),
                "Preparing".into(),
                "Models".into(),
                "Add folder".into(),
                UNLABELED.into(),
                group_id("source-scope-s1"),
                group_id("source-refresh-s1"),
                group_id("source-remove-s1"),
            ],
            Locale::Ja => vec![
                "検索".into(),
                "AI".into(),
                "設定".into(),
                "フォルダー".into(),
                "準備".into(),
                "モデル".into(),
                "フォルダーを追加".into(),
                UNLABELED.into(),
                group_id("source-scope-s1"),
                group_id("source-refresh-s1"),
                group_id("source-remove-s1"),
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
        // Language, theme and text size are each one `components::choice`
        // group now (HANDOFF-066 follow-up §3): one Focusable per group,
        // labelled by its own id, where every option was a separate
        // entry before. The three switches already carried their own
        // stable id (`components::switch_id`, pre-dating this handoff),
        // confirmed real against the rendered page: every `Control`
        // reports one (`is_named`'s own doc comment) -- labelled by it
        // too, the same locale-independent way, since a switch's id
        // never changes with the label text. "Clear recent searches" is
        // a plain button with no id of its own, so it stays text.
        let expected: Vec<String> = match locale {
            Locale::En => vec![
                "Search".into(),
                "AI".into(),
                "Settings".into(),
                "Settings".into(),
                "Storage".into(),
                group_id("language"),
                group_id("theme"),
                group_id("text-scale"),
                group_id("reduce-motion"),
                group_id("remember-recent-searches"),
                "Clear recent searches".into(),
                group_id("advanced-view"),
            ],
            Locale::Ja => vec![
                "検索".into(),
                "AI".into(),
                "設定".into(),
                "設定".into(),
                "ストレージ".into(),
                group_id("language"),
                group_id("theme"),
                group_id("text-scale"),
                group_id("reduce-motion"),
                group_id("remember-recent-searches"),
                "最近の検索を消去".into(),
                group_id("advanced-view"),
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
        // Language and text size are the same `components::choice`
        // groups the Settings page builds, same ids -- HANDOFF-066
        // follow-up §3.
        let expected: Vec<String> = match locale {
            Locale::En => vec![
                group_id("language"),
                group_id("text-scale"),
                "Download from HuggingFace".into(),
                UNLABELED.into(),
                "Choose a folder".into(),
                "Skip — use keyword search only".into(),
            ],
            Locale::Ja => vec![
                group_id("language"),
                group_id("text-scale"),
                "HuggingFaceからダウンロード".into(),
                UNLABELED.into(),
                "フォルダーを選択".into(),
                "スキップ — キーワード検索のみ使用".into(),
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

// ── Stable ids on every control that repeats per row (Review 339 §2.3) ───
//
// HANDOFF-066 follow-up §1's own instruction was to run a debug build and
// read snora's stderr warning while navigating a real window. Review 339
// §2.3 reads the warning's own rule mechanically instead (RFC-149: a
// control in a list that changes needs an id made from its row's own key,
// unique on the page) and proves it headless: every `Candidate::Focusable`
// inside a row -- Folders' per-card buttons/choice, a history entry's
// "Search again", a result's own card/recovery/file actions -- has a
// `Custom` id ([`is_named`]), and no two `Focusable`s on the page share
// one (a shared id would leave nothing focused, snora 0.70 §1). Built
// with two rows each, so a collision between two different rows' ids
// would actually be caught, not hidden by there being only one row to
// collide with itself.

/// Every `Candidate::Focusable`'s id on the page, named or not.
fn all_focusable_ids(view: iced::Element<'_, Message>) -> Vec<Option<iced::widget::Id>> {
    use iced_test::selector::Candidate;
    use std::sync::{Arc, Mutex};

    let mut ui = Simulator::with_size(iced::Settings::default(), REFERENCE, view);
    let ids: Arc<Mutex<Vec<Option<iced::widget::Id>>>> = Arc::default();
    let sink = ids.clone();
    let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
        if let Candidate::Focusable { id, .. } = c {
            sink.lock().unwrap().push(id.cloned());
        }
        None
    });
    ids.lock().unwrap().clone()
}

/// Asserts every id in `expected_named` (a row control this task gave a
/// stable id to) is present, `Custom`, and that no two `Custom` ids on
/// the whole page collide -- across every id, not only the ones this
/// test names, so a collision between a row id and some other control's
/// id would be caught too.
fn assert_row_ids_named_and_unique(
    view: iced::Element<'_, Message>,
    what: &str,
    expected_named: &[String],
) {
    let ids = all_focusable_ids(view);
    let named: Vec<String> = ids
        .iter()
        .flatten()
        .filter(|id| is_named(id))
        .map(|id| format!("{id:?}"))
        .collect();
    for expected in expected_named {
        assert!(
            named.contains(expected),
            "{what}: expected a Custom-id Focusable {expected:?}, found {named:?}"
        );
    }
    let mut seen = std::collections::HashSet::new();
    for id in &named {
        assert!(
            seen.insert(id.clone()),
            "{what}: id {id:?} is shared by more than one Focusable -- a shared id \
             leaves nothing focused (snora 0.70 §1)"
        );
    }
}

#[test]
fn every_folder_card_s_controls_have_a_stable_id_unique_across_cards() {
    let _guard = iced_test_guard();
    let state = AppState {
        active_view: ViewId::Sources,
        sources: vec!["s1", "s2"]
            .into_iter()
            .map(|id| SourceCard {
                display_name: format!("Folder {id}"),
                display_path: format!("/home/user/{id}"),
                indexed: 3,
                stale: 0,
                failed: 0,
                no_text_found: 0,
                unfinished_jobs: 0,
                status: orbok_core::SourceStatus::Active,
                source_id: id.into(),
                covers_subfolders: true,
            })
            .collect(),
        ..AppState::default()
    };
    let expected: Vec<String> = ["s1", "s2"]
        .iter()
        .flat_map(|id| {
            [
                group_id(format!("source-scope-{id}")),
                group_id(format!("source-refresh-{id}")),
                group_id(format!("source-remove-{id}")),
            ]
        })
        .collect();
    assert_row_ids_named_and_unique(
        crate::views::sources_view(&state),
        "folders, two cards",
        &expected,
    );
}

#[test]
fn every_history_entry_s_control_has_a_stable_id_unique_across_entries() {
    use orbok_core::{SearchHistoryEntry, SearchHistoryId};

    let _guard = iced_test_guard();
    let mut state = AppState {
        active_view: ViewId::Search,
        ..AppState::default()
    };
    state.search_ui.history_panel_open = true;
    state.search_ui.history = ["h1", "h2"]
        .into_iter()
        .map(|id| SearchHistoryEntry {
            id: SearchHistoryId::new(id.to_string()),
            search_text: format!("query {id}"),
            filters: Vec::new(),
            created_at: "2026-06-21T10:00:00Z".to_string(),
            last_used_at: "2026-06-21T10:00:00Z".to_string(),
            previous_result_count: Some(3),
            locale: "en".to_string(),
        })
        .collect();
    let expected: Vec<String> = ["h1", "h2"]
        .iter()
        .map(|id| group_id(format!("history-again-{id}")))
        .collect();
    assert_row_ids_named_and_unique(
        crate::views::search_view(&state),
        "search, two history entries",
        &expected,
    );
}

#[test]
fn every_result_s_controls_have_a_stable_id_unique_across_results() {
    let _guard = iced_test_guard();
    let mut state = AppState {
        active_view: ViewId::Search,
        last_query: Some("report".into()),
        selected_result: Some(0),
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
        status: orbok_core::SourceStatus::Active,
        source_id: "s1".into(),
        covers_subfolders: true,
    });
    state.search_results = ["/docs/one.md", "/docs/two.md"]
        .iter()
        .map(|path| SearchResultDisplay {
            display_path: (*path).into(),
            canonical_path: (*path).into(),
            title: Some("A result".into()),
            heading_path: None,
            snippet: Some("a snippet".into()),
            keyword_rank: 1,
            badges: vec![],
            trust: Default::default(),
        })
        .collect();
    let expected: Vec<String> = ["/docs/one.md", "/docs/two.md"]
        .iter()
        .map(|path| group_id(format!("result-{path:?}")))
        .chain(["/docs/one.md"].iter().flat_map(|path| {
            [
                group_id(format!("result-{path:?}-open")),
                group_id(format!("result-{path:?}-reveal")),
            ]
        }))
        .collect();
    assert_row_ids_named_and_unique(
        crate::views::search_view(&state),
        "search, two results, one selected",
        &expected,
    );
}
