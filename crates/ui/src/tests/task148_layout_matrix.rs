//! Task 148 §1: a layout-check helper that renders a page across the
//! text-size x language x window-size matrix orbok's manual screenshot
//! passes used to cover by hand (Task 143/146), and asserts, for each
//! combination, what a screenshot only showed a human: nothing overflows
//! the window, every named element (a sidebar/tab-bar label, a choice
//! option, a primary button, ...) is present and not clipped, and --
//! where checked -- a control's hit area meets the house minimum (Task
//! 140's 44 px rule; the generic check this helper exposes is what Task
//! 140 will reuse per control once it lands).
//!
//! **The matrix:**
//! - **Text size:** [`TextScale::ALL`] -- today's three; Task 140 adding
//!   a fourth (`Largest`, x2.0) grows every page's matrix with it, no
//!   change needed here.
//! - **Language:** [`Locale::ALL`] (en, ja).
//! - **Window size:** [`NARROW`] (the narrowest width this crate's own
//!   tests already exercise -- `task106_narrow_window.rs`,
//!   `task127_text_size_reaches_chrome.rs`) and [`REFERENCE`] (the GUI
//!   rule file's own manual-capture default, so the matrix also covers
//!   the size real screenshots were taken at).
//! - **Theme: deliberately not varied here.** `Theme::tokens` differs
//!   only in `Tokens::light()`/`dark()`/`high_contrast_*`'s *color*
//!   fields (read from `theme.rs`); typography, spacing and padding --
//!   the only things layout reads -- are identical across every theme.
//!   "Follow system" resolving to the right concrete theme is a state
//!   question, not a layout one, and is already covered, green, by
//!   `task138_follow_system_follows_the_system.rs` (confirmed, not
//!   duplicated here, per this task's own §1 instruction to "confirm"
//!   it).
//!
//! **Every combination renders through the real shell** ([`OrbokApp::view`]),
//! not a bare page-view function: that is what puts the sidebar/tab-bar
//! labels Task 143/146 screenshotted by hand into the same assertion as
//! the page body, and is required for the notice (rendered only by the
//! shell, above the page -- Task 064) and correctly excludes the sidebar
//! for the wizard (which replaces the shell entirely while active --
//! `shell.rs`'s own `view`, "Startup wizard takes priority").
//!
//! **Two passes per combination (Review 325 §4.1).** The named list
//! above (`Expect`) checks presence and full visibility -- it is how a
//! specific control (a switch's hit area, say) gets checked by more than
//! its text. But in iced, a row given less space than it needs is not
//! pushed past the window (confirmed by mutation-testing real production
//! rows during this task's own development: a child is squeezed to
//! width 0, or clipped, never rendered outside the bounds it was given).
//! So the bounds check that catches real regressions is the *clipping*
//! one, and named-only coverage means it only runs on whatever the list
//! happens to name -- a squeezed "Exact" or "Conceptual" option, a
//! folder path, a result's snippet, would all go unseen if nothing
//! named them. The second pass in `assert_matrix` below walks *every*
//! rendered text (a selector that always returns `None` still visits
//! the whole tree -- `iced_selector::Selector`'s blanket impl for
//! `FnMut(Candidate) -> Option<T>`) and checks the same two properties
//! on each one, named or not.

use crate::i18n::{Locale, MessageKey, tr};
use crate::shell::OrbokApp;
use crate::state::{
    AppState, Message, ResultTrustDisplay, SearchResultDisplay, SourceCard, ViewId, WizardState,
};
use crate::tests::{NARROW, iced_test_guard};
use crate::theme::TextScale;
use iced::{Rectangle, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;
use std::sync::{Arc, Mutex};

/// The GUI rule file's own manual-capture default
/// (`.git-exclude/rules/project-instructions-gui-common.md`).
const REFERENCE: Size = Size::new(1280.0, 720.0);

fn window_sizes() -> [Size; 2] {
    [NARROW, REFERENCE]
}

/// One named element a combination must show: present, inside the
/// window, and not clipped. `min` additionally requires the element's
/// own bounds to be at least that large (Task 140's house 44 px hit-area
/// rule) -- `None` for most elements, since only a control's hit area
/// needs it.
///
/// `may_wrap` (Review 336 §2) exempts a [`Target::Text`] from the
/// natural-width floor `assert_matrix` otherwise holds every *strict*
/// label to. **Defaults to `true`** -- most named labels here are
/// button/notice/result text sitting in a column that can always grow
/// taller (every page here already scrolls), so wrapping onto a second
/// line at a narrow window is the normal, working behaviour, not a
/// defect (confirmed real: at `En, Largest, 450px`, a notice title
/// alone would need a ~1065 px window to stay on one line -- no
/// reasonable minimum avoids that). `.strict()` opts a label *out* of
/// that leniency, for the one shape that actually breaks: a label
/// living in a fixed-height row with no room to grow into when it
/// doesn't fit -- the sidebar's names and the tab bar's names in
/// English (not Japanese, which wraps there by design -- confirmed
/// real: "モデル" at the same window). That fixed-height-row case is
/// exactly what let "Models" get squeezed to 0 px instead of wrapping.
struct Expect {
    target: Target,
    min: Option<(f32, f32)>,
    may_wrap: bool,
}

impl Expect {
    /// Opts this label out of the default leniency, holding it to
    /// `assert_matrix`'s natural-width floor (Review 336 §2) -- for a
    /// label with no room to grow taller if squeezed.
    fn strict(mut self) -> Self {
        self.may_wrap = false;
        self
    }
}

/// `iced_test`'s `Selector` is implemented separately for `&str`/`String`
/// (text search, used for every ordinary label) and for `widget::Id`
/// (used for a switch, whose own label is inside the widget and so is
/// not a text a selector finds -- the same reason Task 118's own tests
/// address it by id). The two have different `Selector::Output` types,
/// so this enum, not a generic selector, is what lets one `Expect` list
/// mix both.
enum Target {
    Text(String),
    Switch(&'static str),
}

impl Target {
    fn describe(&self) -> String {
        match self {
            Target::Text(t) => format!("{t:?}"),
            Target::Switch(name) => format!("the {name} switch"),
        }
    }
}

fn label(text: impl Into<String>) -> Expect {
    Expect {
        target: Target::Text(text.into()),
        min: None,
        may_wrap: true,
    }
}

fn label_min(text: impl Into<String>, w: f32, h: f32) -> Expect {
    Expect {
        target: Target::Text(text.into()),
        min: Some((w, h)),
        may_wrap: true,
    }
}

fn switch(name: &'static str) -> Expect {
    Expect {
        target: Target::Switch(name),
        min: None,
        may_wrap: true,
    }
}

fn switch_min(name: &'static str, w: f32, h: f32) -> Expect {
    Expect {
        target: Target::Switch(name),
        min: Some((w, h)),
        may_wrap: true,
    }
}

/// The tab bar's own labels for `view`'s group (Task 124's one list the
/// real tab bar is built from) -- the generalization, across the whole
/// matrix, of what Task 127's `the_grown_tab_bar_stays_inside_a_narrow_window`
/// checked only at one scale/width, and of what Task 143/146 screenshotted
/// by hand.
fn tab_bar_labels(locale: Locale, view: ViewId) -> Vec<Expect> {
    ViewId::pages(view.group())
        .iter()
        .map(|p| {
            let e = label(tr(locale, p.label_key()));
            // Review 336 §2: a tab sits in the bar's own fixed-height
            // row, with no room to grow into if its label doesn't fit --
            // unlike a button or a notice, it cannot wrap to a second
            // line and grow the page's scroll range instead, so a
            // squeeze here is total, not cosmetic (confirmed real:
            // "Models" at 0 px). Strict in English. Japanese wraps onto
            // a second line in exactly this spot by design (confirmed
            // real: "モデル" at Largest/narrow, still legible) and stays
            // lenient.
            if locale == Locale::Ja { e } else { e.strict() }
        })
        .collect()
}

/// The sidebar's three top-level group names (Task 143/snora 0.57: the
/// labelled rail, the engine's default, draws each item's own name on
/// the rail itself, not only in a hover tooltip -- `shell.rs`'s own
/// `SideBarItem::tooltip` field, read by a labelled rail, so this is a
/// real, visible text, not the inaccessible kind Task 127's own
/// `the_sidebar_and_its_tooltip_take_the_scaled_tokens` names). Add to
/// every page that renders through the shell -- not the wizard, which
/// replaces the shell entirely while active (Review 325 §4.1: the
/// matrix never checked these; a planted missing name survived until
/// now).
fn sidebar_group_labels(locale: Locale) -> [Expect; 3] {
    // Review 336 §2: strict in both languages -- the labelled rail's
    // own item box is tall enough that neither language has ever
    // needed to wrap one of these three short names (confirmed: this
    // check passes both, unmodified).
    [
        label(tr(locale, MessageKey::NavSearch)).strict(),
        label(tr(locale, MessageKey::NavAi)).strict(),
        label(tr(locale, MessageKey::NavSettings)).strict(),
    ]
}

/// The natural (unconstrained, single-line) width of every
/// [`Target::Text`] entry in `expect`, measured at [`REFERENCE`] -- the
/// floor `assert_matrix`'s own check (Review 336 §2) holds the same
/// label's width at a narrower window to. A label `ui.find` cannot
/// locate at `REFERENCE` (there should be none; every named label here
/// is meant to show at every window size) is simply left out of the
/// map, which exempts it from the new check rather than panicking --
/// the existing "is not on the page" check at the window under test
/// still catches a genuinely missing label.
fn natural_widths(
    view: iced::Element<'_, Message>,
    expect: &[Expect],
) -> std::collections::HashMap<String, f32> {
    let mut ui = Simulator::with_size(iced::Settings::default(), REFERENCE, view);
    let mut widths = std::collections::HashMap::new();
    for e in expect {
        if let Target::Text(t) = &e.target
            && let Ok(found) = ui.find(t.as_str())
        {
            widths.insert(t.clone(), found.bounds().width);
        }
    }
    widths
}

/// Renders `view` at `window` and asserts every one of `expect` is
/// present, lies inside `window`, is not clipped, and (where `min` is
/// set) is at least that large. `what` names the failing combination in
/// the panic. Takes a plain `Element`, not `&OrbokApp`, so this file's
/// own red-first proof tests can hand it a synthetic, deliberately
/// broken one without touching production code. `natural` is this same
/// view's own [`natural_widths`] (an empty map exempts every label from
/// the Review 336 §2 check below, which the red-first proofs rely on
/// since they are testing the *other* checks).
fn assert_matrix(
    view: iced::Element<'_, Message>,
    window: Size,
    what: &str,
    expect: &[Expect],
    natural: &std::collections::HashMap<String, f32>,
) {
    let mut ui = Simulator::with_size(iced::Settings::default(), window, view);
    for e in expect {
        let describe = e.target.describe();
        let (bounds, visible) = match &e.target {
            Target::Text(t) => {
                let found = ui
                    .find(t.as_str())
                    .unwrap_or_else(|_| panic!("{what}: {describe} is not on the page"));
                (found.bounds(), found.visible_bounds())
            }
            Target::Switch(name) => {
                let found = ui
                    .find(crate::components::switch_id(name))
                    .unwrap_or_else(|_| panic!("{what}: {describe} is not on the page"));
                (found.bounds(), found.visible_bounds())
            }
        };
        assert!(
            bounds.x >= -0.5 && bounds.x + bounds.width <= window.width + 0.5,
            "{what}: {describe} is pushed outside the {}x{} window: x {} .. {}",
            window.width,
            window.height,
            bounds.x,
            bounds.x + bounds.width
        );
        // Matches the every-text check below: visible, it must not be
        // narrower (squeezed or clipped sideways) than its own bounds;
        // not visible at all, that is only acceptable because it
        // scrolled below the window's bottom (every page here scrolls).
        // Confirmed real during this task's own development: Task 140's
        // larger steps (Larger now 1.5x, Largest 2.0x) grow a page's
        // content enough that even a *named* item like "Clear recent
        // searches" needs scrolling at some combinations -- a normal
        // scroll boundary, not a bug, and this check must not flag it.
        match visible {
            Some(v) => assert!(
                (v.width - bounds.width).abs() < 0.5,
                "{what}: {describe} is clipped: bounds {bounds:?}, visible {visible:?}"
            ),
            None => assert!(
                bounds.y >= window.height - 0.5,
                "{what}: {describe} is fully hidden, but not because it scrolled \
                 below the window's bottom: bounds {bounds:?}"
            ),
        }
        // Review 336 §2: a label that is visible and not (by the checks
        // above) clipped sideways can still have been squeezed narrower
        // than it needs -- exactly how "Models" read at 9.26 px on snora
        // 0.67 before going fully invisible at 0.69, passing every check
        // above both times. Every `Target::Text` that isn't allowed to
        // wrap must be at least as wide here as it is at `REFERENCE`.
        if let Target::Text(t) = &e.target
            && !e.may_wrap
            && let Some(&nat) = natural.get(t.as_str())
        {
            assert!(
                bounds.width >= nat - 0.5,
                "{what}: {describe}'s width ({:.2}) is squeezed narrower \
                 than its natural (unconstrained, {REFERENCE:?}) width \
                 ({nat:.2})",
                bounds.width
            );
        }
        if let Some((min_w, min_h)) = e.min {
            assert!(
                bounds.width >= min_w - 0.5 && bounds.height >= min_h - 0.5,
                "{what}: {describe}'s hit area is {}x{}, smaller than the {min_w}x{min_h} house minimum",
                bounds.width,
                bounds.height
            );
        }
    }

    // Review 325 §4.1: every rendered text, not only the named ones --
    // see this file's own module comment for why the clipping check,
    // not the window-bounds one, is what a real regression trips. A
    // selector that always returns `None` never matches, so `find`
    // walks the whole tree without stopping; the closure records every
    // `Candidate::Text` it passes on the way.
    type SeenTexts = Arc<Mutex<Vec<(String, Rectangle, Option<Rectangle>)>>>;
    let seen: SeenTexts = Arc::default();
    let sink = seen.clone();
    let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            bounds,
            visible_bounds,
            content,
            ..
        } = c
        {
            sink.lock()
                .unwrap()
                .push((content.to_string(), bounds, visible_bounds));
        }
        None
    });
    for (content, bounds, visible) in seen.lock().unwrap().iter() {
        if content.is_empty() {
            continue;
        }
        assert!(
            bounds.x >= -0.5 && bounds.x + bounds.width <= window.width + 0.5,
            "{what}: text {content:?} is pushed outside the {}x{} window: x {} .. {}",
            window.width,
            window.height,
            bounds.x,
            bounds.x + bounds.width
        );
        assert!(
            bounds.width > 0.5,
            "{what}: text {content:?} is squeezed to width {}",
            bounds.width
        );
        match visible {
            Some(v) => assert!(
                (v.width - bounds.width).abs() < 0.5,
                "{what}: text {content:?} is clipped sideways: bounds {bounds:?}, visible {visible:?}"
            ),
            None => assert!(
                bounds.y >= window.height - 0.5,
                "{what}: text {content:?} is fully hidden, but not because it scrolled below \
                 the window's bottom: bounds {bounds:?}"
            ),
        }
    }
}

/// A `components::choice` option's own 44 px floor, proven across this
/// matrix (Review 339 §2.1) rather than at one control kind and one
/// window size the way `task140_controls_are_at_least_44_square`'s own
/// `a_choice_option_is_at_least_44_square` does (which stays, as the
/// single, simplest worked example -- Review 339's own "can stay as the
/// unit-level example"). `assert_matrix` cannot hold this floor itself:
/// since HANDOFF-066 follow-up §3 an option sits inside a
/// `snora::design::radio_group`, where only the *group* is a
/// `Candidate::Focusable`/`Container` -- an option's own grown hit area
/// is not on any `Candidate` at all (confirmed at the source: neither
/// `MinTarget` nor the `mouse_area` wrapping it register one of their
/// own grown bounds, both just forward into their child's `operate`) --
/// so this clicks the option's four corners instead of looking up its
/// bounds, via `task140`'s own `option_anchor` technique.
///
/// **Probes a non-chosen option.** A click on the option already
/// selected publishes nothing (`radio_group`'s own rule, confirmed by
/// `task118_choice_and_switch`'s own finding) -- asserting against the
/// chosen option here would make every corner look like a miss
/// regardless of the hit area's real size, the same reason
/// `a_choice_option_is_at_least_44_square` probes "Large", not the
/// already-selected "Default". `is_expected` takes the whole message
/// list (not one message) so a caller can also assert *which* message,
/// catching a corner that lands on the next option of a horizontal
/// group instead of the one under test.
fn assert_option_floor(
    view: iced::Element<'_, Message>,
    window: Size,
    what: &str,
    label: &str,
    is_expected: impl Fn(&[Message]) -> bool,
) {
    use crate::tests::task140_controls_are_at_least_44_square::messages_from_44_square_at_option;
    let messages = messages_from_44_square_at_option(view, window, label);
    assert_eq!(
        messages.len(),
        4,
        "{what}: not every corner of a 44x44 square around the option {label:?} \
         landed on it, got {messages:?}"
    );
    assert!(
        is_expected(&messages),
        "{what}: option {label:?} sent something other than expected: {messages:?}"
    );
}

// ── Search, with a result ───────────────────────────────────────────────

pub(crate) fn search_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        active_view: ViewId::Search,
        show_advanced: true,
        ..AppState::default()
    };
    // `search_view` renders the "no folders yet" empty state whenever
    // `state.sources` is empty, before it ever looks at `search_results`
    // -- a source must be seeded for a result to render at all.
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
    state.update(&Message::SetTextScale(scale));
    state.update(&Message::QueryChanged("report".into()));
    state.update(&Message::SubmitSearch);
    state.update(&Message::SearchResultsReady(vec![SearchResultDisplay {
        display_path: "/docs/report.md".into(),
        canonical_path: "/docs/report.md".into(),
        title: Some("Quarterly report".into()),
        heading_path: None,
        snippet: Some("a snippet".into()),
        keyword_rank: 1,
        badges: vec![],
        trust: ResultTrustDisplay::default(),
    }]));
    OrbokApp::with_state(state)
}

#[test]
fn the_search_page_with_a_result_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = search_app(locale, scale);
            let mut expect = tab_bar_labels(locale, ViewId::Search);
            expect.extend(sidebar_group_labels(locale));
            expect.push(label(tr(locale, MessageKey::SearchButton)));
            expect.push(label(tr(locale, MessageKey::SearchModeAuto)));
            expect.push(label("Quarterly report"));
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                let what = format!("search+result, {locale:?}, {scale:?}, {window:?}");
                assert_matrix(app.view(), window, &what, &expect, &natural);
                // Review 339 §2.1: the search-mode choice's own 44 px
                // floor, Default scale only (larger scales only grow a
                // `radio_group` option further). "Auto" is chosen by
                // default here, so "Exact" is probed instead -- not
                // "Conceptual", disabled without a model
                // (`search_app`'s default `SearchCapability::KeywordOnly`).
                if scale == TextScale::Default {
                    assert_option_floor(
                        app.view(),
                        window,
                        &what,
                        tr(locale, MessageKey::SearchModeExact),
                        |messages| {
                            messages.iter().all(|m| {
                                matches!(m, Message::SetSearchMode(orbok_search::SearchMode::Exact))
                            })
                        },
                    );
                }
            }
        }
    }
}

// ── Task 147 §4: the two new search-location states ─────────────────────

/// `pub(crate)`: Task 147's own evidence test (headless snapshots of
/// this same state) reuses this fixture rather than a second copy that
/// could drift from the one the matrix itself checks.
pub(crate) fn search_one_folder_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        active_view: ViewId::Search,
        ..AppState::default()
    };
    state.update(&Message::SetTextScale(scale));
    // Task 147 §1.1: the one usable folder just added becomes the
    // chosen location -- `Message::SourceAdded` is the reducer this
    // runs through, not a struct literal, so the derived selection is
    // real, not asserted by construction.
    state.update(&Message::SourceAdded(SourceCard {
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
    }));
    OrbokApp::with_state(state)
}

#[test]
fn the_search_page_with_one_folder_chosen_by_default_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = search_one_folder_app(locale, scale);
            let mut expect = tab_bar_labels(locale, ViewId::Search);
            expect.extend(sidebar_group_labels(locale));
            // "Documents" here is the folder chip (`removable_chip`,
            // Task 121's own 24 px floor, not this one); the scope
            // choice beside it is a `components::choice` option.
            expect.push(label("Documents"));
            expect.push(label(tr(locale, MessageKey::SearchScopeOnly)));
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                let what = format!(
                    "search, one folder chosen by default, {locale:?}, {scale:?}, {window:?}"
                );
                assert_matrix(app.view(), window, &what, &expect, &natural);
                // Review 339 §2.1: the search page's own "search-folder-scope"
                // choice's 44 px floor. The fixture's folder covers
                // subfolders, so "SearchScopeSubfolders" is chosen and
                // "SearchScopeOnly" is probed instead.
                if scale == TextScale::Default {
                    assert_option_floor(
                        app.view(),
                        window,
                        &what,
                        tr(locale, MessageKey::SearchScopeOnly),
                        |messages| {
                            messages.iter().all(|m| {
                                matches!(
                                    m,
                                    Message::SearchScopeChanged(
                                        crate::state::location::SearchFolderScope::FolderOnly
                                    )
                                )
                            })
                        },
                    );
                }
            }
        }
    }
}

/// `pub(crate)`: see `search_one_folder_app`'s own doc comment.
pub(crate) fn search_two_folders_no_location_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        active_view: ViewId::Search,
        ..AppState::default()
    };
    state.update(&Message::SetTextScale(scale));
    // `SourcesLoaded`, not two `SourceAdded`s: both folders present from
    // the start (the realistic trigger per Review 324 §3's own origin --
    // folders added in an earlier session), so §1.1's auto-select on add
    // never runs here. Adding them one at a time would auto-select the
    // first (its own test, `the_search_page_with_one_folder_chosen_by_default_matrix`),
    // leaving no way to reach "two folders, none chosen" through
    // `SourceAdded` alone.
    state.update(&Message::SourcesLoaded(
        [("s1", "Documents"), ("s2", "Projects")]
            .into_iter()
            .map(|(id, name)| SourceCard {
                display_name: name.into(),
                display_path: format!("/home/user/{name}"),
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
    ));
    // Review 326 §3.3: a typed query, kept -- the earlier version of
    // this fixture left the query box empty, so neither the matrix nor
    // its own evidence snapshot showed the one thing this state is
    // actually about (the query survives, it is not cleared).
    state.update(&Message::QueryChanged("report".into()));
    // Task 147 §1.2: with two usable folders, nothing was preselected --
    // this models the real app's own gate (`router.rs`'s `SubmitSearch`,
    // `!has_selected() && !sources.is_empty()`), which dispatches this
    // reducer message.
    state.update(&Message::SearchFolderChoicesPending);
    OrbokApp::with_state(state)
}

#[test]
fn the_search_page_with_two_folders_and_no_location_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = search_two_folders_no_location_app(locale, scale);
            let mut expect = tab_bar_labels(locale, ViewId::Search);
            expect.extend(sidebar_group_labels(locale));
            // Both are `components::choice` options here (no location
            // selected yet, so the existing-folders choice renders, not
            // the chip).
            expect.push(label("Documents"));
            expect.push(label("Projects"));
            expect.push(label(tr(locale, MessageKey::SearchFolderNotChosen)));
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                let what =
                    format!("search, two folders, none chosen, {locale:?}, {scale:?}, {window:?}");
                assert_matrix(app.view(), window, &what, &expect, &natural);
                // Review 339 §2.1: the existing-folders choice's own 44
                // px floor. Nothing is chosen in this fixture, so both
                // options are probed, not just one.
                if scale == TextScale::Default {
                    for (label_text, id) in [("Documents", "s1"), ("Projects", "s2")] {
                        assert_option_floor(app.view(), window, &what, label_text, |messages| {
                            messages.iter().all(|m| {
                                matches!(
                                    m,
                                    Message::ExistingSearchFolderChosen(source_id)
                                        if source_id.as_str() == id
                                )
                            })
                        });
                    }
                }
            }
        }
    }
}

// ── Folders ──────────────────────────────────────────────────────────────

pub(crate) fn folders_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        active_view: ViewId::Sources,
        ..AppState::default()
    };
    state.update(&Message::SetTextScale(scale));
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
    OrbokApp::with_state(state)
}

#[test]
fn the_folders_page_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = folders_app(locale, scale);
            let mut expect = tab_bar_labels(locale, ViewId::Sources);
            expect.extend(sidebar_group_labels(locale));
            expect.push(label(tr(locale, MessageKey::SourcesAddFolder)));
            expect.push(label(tr(locale, MessageKey::SearchScopeSubfolders)));
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                let what = format!("folders, {locale:?}, {scale:?}, {window:?}");
                assert_matrix(app.view(), window, &what, &expect, &natural);
                // Review 339 §2.1: the per-source-card scope choice's own
                // 44 px floor. The fixture's folder covers subfolders, so
                // "SearchScopeSubfolders" is chosen and "SearchScopeOnly"
                // (narrowing, Task 114) is probed instead.
                if scale == TextScale::Default {
                    assert_option_floor(
                        app.view(),
                        window,
                        &what,
                        tr(locale, MessageKey::SearchScopeOnly),
                        |messages| {
                            messages
                                .iter()
                                .all(|m| matches!(m, Message::AskNarrowFolder(id) if id == "s1"))
                        },
                    );
                }
            }
        }
    }
}

// ── Settings ─────────────────────────────────────────────────────────────

pub(crate) fn settings_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        active_view: ViewId::Settings,
        ..AppState::default()
    };
    state.update(&Message::SetTextScale(scale));
    OrbokApp::with_state(state)
}

#[test]
fn the_settings_page_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = settings_app(locale, scale);
            let mut expect = tab_bar_labels(locale, ViewId::Settings);
            expect.extend(sidebar_group_labels(locale));
            expect.extend(Locale::ALL.iter().map(|l| label(l.display_name())));
            let choice_label = |key: MessageKey| label(tr(locale, key));
            expect.extend(
                crate::theme::Theme::ALL
                    .iter()
                    .map(|t| choice_label(t.label_key())),
            );
            expect.extend(TextScale::ALL.iter().map(|t| choice_label(t.label_key())));
            // Review 339 §5: the theme choice's own hint.
            expect.push(label(tr(locale, MessageKey::SettingsThemeHint)));
            expect.push(label(tr(locale, MessageKey::ClearRecentSearches)));
            // Task 140 §3: the house 44 px minimum, now met (the switch's
            // own `size` grew to `tokens.targets.min` -- `components::switch`'s
            // own doc comment). Checked at Default only, matching the
            // task's own scope ("a minimum of 44x44 at Default"); larger
            // scales only grow further.
            for name in ["reduce-motion", "remember-recent-searches"] {
                expect.push(if scale == TextScale::Default {
                    switch_min(name, 44.0, 44.0)
                } else {
                    switch(name)
                });
            }
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                let what = format!("settings, {locale:?}, {scale:?}, {window:?}");
                assert_matrix(app.view(), window, &what, &expect, &natural);
                // Review 339 §2.1: every Settings choice's own 44 px
                // floor, Default scale only (as the switches above).
                // Each probes an option that is not the one currently
                // chosen (`locale`/`scale` themselves, or the default
                // theme): the already-chosen option publishes nothing.
                if scale == TextScale::Default {
                    let other_locale = Locale::ALL
                        .iter()
                        .copied()
                        .find(|&l| l != locale)
                        .expect("Locale::ALL has more than one locale");
                    assert_option_floor(
                        app.view(),
                        window,
                        &what,
                        other_locale.display_name(),
                        |messages| {
                            messages
                                .iter()
                                .all(|m| matches!(m, Message::SetLocale(l) if *l == other_locale))
                        },
                    );
                    assert_option_floor(
                        app.view(),
                        window,
                        &what,
                        tr(locale, crate::theme::Theme::Dark.label_key()),
                        |messages| {
                            messages
                                .iter()
                                .all(|m| matches!(m, Message::SetTheme(crate::theme::Theme::Dark)))
                        },
                    );
                    let other_scale = TextScale::ALL
                        .iter()
                        .copied()
                        .find(|&s| s != scale)
                        .expect("TextScale::ALL has more than one scale");
                    assert_option_floor(
                        app.view(),
                        window,
                        &what,
                        tr(locale, other_scale.label_key()),
                        |messages| {
                            messages
                                .iter()
                                .all(|m| matches!(m, Message::SetTextScale(s) if *s == other_scale))
                        },
                    );
                }
            }
        }
    }
}

// ── The wizard's first screen ────────────────────────────────────────────

pub(crate) fn wizard_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        wizard: Some(WizardState::NotConfigured),
        ..AppState::default()
    };
    state.update(&Message::SetTextScale(scale));
    OrbokApp::with_state(state)
}

#[test]
fn the_wizard_s_first_screen_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = wizard_app(locale, scale);
            let mut expect = vec![
                label(tr(locale, MessageKey::WizardTitleNotConfigured)),
                label(tr(locale, MessageKey::WizardDownloadAction)),
            ];
            // Task 160: RFC-066's criterion 3, "the first screen offers
            // Language and Text size" -- the same choice rows Settings
            // uses (`language_choice_row`, `text_scale_choice_row`),
            // checked here for presence and full visibility the same way
            // the Settings page matrix checks its own choice rows.
            expect.extend(Locale::ALL.iter().map(|l| label(l.display_name())));
            expect.extend(
                TextScale::ALL
                    .iter()
                    .map(|t| label(tr(locale, t.label_key()))),
            );
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                assert_matrix(
                    app.view(),
                    window,
                    &format!("wizard first screen, {locale:?}, {scale:?}, {window:?}"),
                    &expect,
                    &natural,
                );
            }
        }
    }
}

// ── The notice ───────────────────────────────────────────────────────────

pub(crate) fn notice_app(locale: Locale, scale: TextScale) -> OrbokApp {
    let mut state = AppState {
        locale,
        active_view: ViewId::Search,
        ..AppState::default()
    };
    state.update(&Message::SetTextScale(scale));
    state.update(&Message::ShowNotice(crate::notice::UserNotice::FolderAdded));
    OrbokApp::with_state(state)
}

#[test]
fn the_notice_matrix() {
    let _guard = iced_test_guard();
    for &locale in Locale::ALL {
        for &scale in TextScale::ALL {
            let app = notice_app(locale, scale);
            let mut expect = tab_bar_labels(locale, ViewId::Search);
            expect.extend(sidebar_group_labels(locale));
            expect.push(label(tr(locale, MessageKey::NoticeFolderAddedTitle)));
            expect.push(label(tr(locale, MessageKey::NoticeFolderAddedBody)));
            // Not checked: `NoticeDismiss` is a tooltip on the dismiss X
            // (`friendly_notice`'s `.dismiss_tooltip(..)`), not a text --
            // Task 127's own `the_sidebar_and_its_tooltip_take_the_scaled_tokens`
            // already hit this same `Simulator::find` limitation for a
            // tooltip and documents it the same way.
            let natural = natural_widths(app.view(), &expect);
            for window in window_sizes() {
                assert_matrix(
                    app.view(),
                    window,
                    &format!("notice, {locale:?}, {scale:?}, {window:?}"),
                    &expect,
                    &natural,
                );
            }
        }
    }
}

// ── Red-first proof (Task 148 §5: "Red first") ───────────────────────────
//
// Task 148's own stop condition names exactly what this helper must
// catch: "a fixed-width row forced too wide at x1.3 in Japanese", and "a
// missing sidebar label". Both are proved here directly, against
// `assert_matrix` itself, with a synthetic page -- not by editing
// production code and reverting it, which has no equivalent for a
// macro-built `Element` tree the way it does for a SQL string elsewhere
// in this repo.

/// A missing named element is caught, not silently skipped.
#[test]
#[should_panic(expected = "is not on the page")]
fn a_missing_named_element_is_caught() {
    let _guard = iced_test_guard();
    let app = search_app(Locale::En, TextScale::Default);
    assert_matrix(
        app.view(),
        NARROW,
        "red-first proof: missing label",
        &[label("a label this page never shows")],
        &std::collections::HashMap::new(),
    );
}

/// The exact failure mode Task 148's own stop condition names: "a
/// fixed-width row forced too wide ... in Japanese", proved against the
/// real search page (not a hand-built stand-in), at a window far
/// narrower than the matrix's own narrow window (450 px -- this
/// codebase has no such bug at either size the matrix actually tests,
/// confirmed by the full matrix passing at both). 80 px forces real
/// rows past their own minimum, where iced can no longer reflow around
/// it, which is exactly the condition `assert_matrix`'s two checks exist
/// to catch:
/// - the mode choice's "Auto" option is pushed to `x = 84` in an 80 px
///   window (confirmed by hand during this task's own development), so
///   the window-bounds check fires;
/// - its `visible_bounds` is `None` (fully clipped), so the clipping
///   check fires too.
#[test]
#[should_panic(expected = "is pushed outside the")]
fn a_real_row_forced_narrower_than_its_minimum_is_caught_overflowing() {
    let _guard = iced_test_guard();
    let app = search_app(Locale::Ja, TextScale::Larger);
    assert_matrix(
        app.view(),
        Size::new(80.0, 1400.0),
        "red-first proof: overflow",
        &[label(tr(Locale::Ja, MessageKey::SearchModeAuto))],
        &std::collections::HashMap::new(),
    );
}

/// Proves the `min` check itself fires: the reduce-motion switch, measured
/// during this task's own development at 162.75x22.4 (narrow window,
/// Default scale -- short of 44 px tall), must fail a 44x44 floor. Not
/// asserted as a standing requirement on the Settings page itself (see
/// `the_settings_page_matrix`'s own comment): Task 140 has not landed the
/// house minimum yet, so this is a test of the helper, not of the app.
#[test]
fn the_min_size_check_catches_a_control_under_the_floor() {
    let _guard = iced_test_guard();
    let app = settings_app(Locale::En, TextScale::Default);
    // Task 140 §3 fixed the reduce-motion switch itself to clear the
    // 44x44 house minimum (measured below 44 tall before that task;
    // `a_switch_is_at_least_44_square` now pins it passing at 44x44).
    // This proof still needs a floor the switch cannot meet, so it
    // asks for comfortably more than any switch renders at Default --
    // not asserting today's app is broken, only that `min` still
    // fails a control against a floor it genuinely does not reach.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_matrix(
            app.view(),
            NARROW,
            "red-first proof: hit area",
            &[switch_min("reduce-motion", 44.0, 100.0)],
            &std::collections::HashMap::new(),
        );
    }));
    assert!(
        result.is_err(),
        "a switch shorter than an unreachably tall floor must be caught"
    );
}

/// The same check does not flag a control that already meets the floor
/// it is given -- proves `min` is a real comparison, not a check that
/// always fails.
#[test]
fn the_min_size_check_passes_a_control_that_meets_its_floor() {
    let _guard = iced_test_guard();
    let app = search_app(Locale::En, TextScale::Default);
    assert_matrix(
        app.view(),
        NARROW,
        "red-first proof: hit area (passing case)",
        &[label_min(
            tr(Locale::En, MessageKey::SearchButton),
            10.0,
            10.0,
        )],
        &std::collections::HashMap::new(),
    );
}

// ── A headless snapshot helper (Review 325 §4.2) ─────────────────────────
//
// `Simulator::snapshot` renders a frame and `Snapshot::matches_image`
// compares it against a stored PNG -- writing it, the first time, rather
// than failing (a golden-file pattern) -- with no window, no compositor,
// and no host to size one on (the question Owner Task 007 has not
// settled; Review 325 §3.2). This is the headless-first answer to a
// "does it read well" / "does it read in Japanese" capture, which the
// layout matrix above cannot answer (it checks bounds, not pixels).
//
// Not a `#[test]` and not run by CI on its own: a task's own evidence
// test calls it, deliberately, for the specific combinations its own
// review request names (the GUI rule file's "captures are the worst
// case, plus a baseline" -- not every combination, unlike the layout
// matrix above). CI must not write evidence files as a side effect of
// an ordinary test run, so the caller marks its own test `#[ignore]` and
// the evidence is produced by running it by hand with
// `--ignored`, the same convention this crate already uses for a pass
// that needs something outside a plain `cargo test` (RFC013_MODEL_DIR's
// own tests, for example).
//
// The icon font is loaded the same way `orbok`'s own `main.rs` loads it
// (`.font(orbok_ui::LUCIDE_FONT_BYTES)` there; `crate::LUCIDE_FONT_BYTES`
// here, the same constant, re-exported at this crate's own root) --
// without it, every lucide glyph in the snapshot is a placeholder box
// (confirmed during this task's own development).
#[allow(dead_code)]
pub(crate) fn snapshot(
    build: fn(Locale, TextScale) -> OrbokApp,
    locale: Locale,
    scale: TextScale,
    window: Size,
    task: &str,
    name: &str,
) {
    let app = build(locale, scale);
    let settings = iced::Settings {
        fonts: vec![crate::LUCIDE_FONT_BYTES.into()],
        ..iced::Settings::default()
    };
    let mut ui = Simulator::with_size(settings, window, app.view());
    let snap = ui
        .snapshot(&iced::Theme::Light)
        .unwrap_or_else(|e| panic!("{task}/{name}: could not render a snapshot: {e}"));
    // `cargo test`'s own working directory is this crate's manifest
    // directory, not the workspace root -- anchored here so the file
    // lands at `.git-exclude/evidence/<task>/` project-root relative
    // regardless (confirmed during this task's own development: without
    // this, it wrote to `crates/ui/.git-exclude/...` instead).
    let path = format!(
        "{}/../../.git-exclude/evidence/{task}/{name}.png",
        env!("CARGO_MANIFEST_DIR")
    );
    let matches = snap
        .matches_image(&path)
        .unwrap_or_else(|e| panic!("{task}/{name}: could not read/write {path}: {e}"));
    assert!(
        matches,
        "{task}/{name}: the rendered frame no longer matches the stored \
         baseline at {path} -- if this change is correct, delete the file \
         and re-run to record the new baseline"
    );
}
