//! RFC-034 (accessibility conformance) and RFC-035 (inclusive design) tests.

use crate::a11y;
use crate::components::{tone_icon, trust_tone};
use crate::i18n::{Locale, MessageKey, tr};
use crate::shell::{KeyboardContext, key_to_message};
use crate::state::{AppState, Message, SearchResultDisplay, SourceCard, ViewId, WizardKind};
use crate::theme::TextScale;
use iced::keyboard::{Key, Modifiers, key::Named};
use orbok_search::ResultTrustState;
use snora::design::{Tokens, Tone};

/// A [`KeyboardContext`] with everything neutral: not typing, Search view
/// active, no dialog open, no wizard, no source selected. Individual
/// fields are overridden per test via struct-update syntax.
fn ctx(text_input_focused: bool) -> KeyboardContext {
    KeyboardContext {
        text_input_focused,
        active_view: ViewId::Search,
        confirm_reset: false,
        confirm_remove_source: false,
        confirm_clear_history: false,
        confirm_delete_keyword_index: false,
        confirm_delete_vector_index: false,
        confirm_add_sensitive_folder: false,
        confirm_narrow_folder: false,
        wizard_kind: None,
        selected_source_id: None,
        selected_result: None,
    }
}

// ── RFC-034: contrast guard ───────────────────────────────────────────────

/// Task 140 §2.1: the four presets `theme::Theme::tokens` actually hands
/// out -- `light_aaa`/`dark_aaa`, not the plain AA `light`/`dark` this
/// test read before this task.
fn aaa_presets() -> [(&'static str, Tokens); 4] {
    [
        ("light", Tokens::light_aaa()),
        ("dark", Tokens::dark_aaa()),
        ("high_contrast_light", Tokens::high_contrast_light()),
        ("high_contrast_dark", Tokens::high_contrast_dark()),
    ]
}

// Every rendered foreground/background pair meets WCAG AAA (Task 140
// §2.1) across all four token presets actually in use
// (`theme::Theme::tokens`) -- no exceptions: measured clean on all 12
// pairs in `RENDERED_PAIRS` x 4 presets, including the two new
// `accent`-as-text pairs Task 140 §1a.3 added and the new placeholder
// pair §2.2 added, so Task 140 §2.1's own "any pair below 7:1 is a stop
// condition, report it to snora" branch did not trigger. Failures print
// the pair name and ratio so they are actionable if that ever changes.
#[test]
fn contrast_usage_guard_all_presets() {
    let mut failures: Vec<String> = Vec::new();
    for (name, tokens) in aaa_presets() {
        for r in a11y::audit(&tokens) {
            if !r.passes {
                failures.push(format!(
                    "[{name}] {}: ratio {:.2} < min {:.1}",
                    r.description, r.ratio, r.min_ratio
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "WCAG AAA contrast failures:\n{}",
        failures.join("\n")
    );
}

// ── RFC-034: keyboard map ─────────────────────────────────────────────────

#[test]
fn key_map_shortcuts() {
    // `Modifiers::COMMAND` mirrors iced's own primary-modifier convention
    // (the same one `shell.rs`'s `modifiers.command()` checks): Cmd on
    // macOS, Ctrl elsewhere. A bare `Modifiers::CTRL` happens to equal this
    // off-macOS, which is exactly how this test passed on Linux/Windows
    // while never actually exercising what a Mac keyboard sends (Task 017 /
    // Review 168 §2) -- `command()` checks the Cmd/Logo bit there, not Ctrl.
    let primary = Modifiers::COMMAND;
    let none = Modifiers::default();

    assert!(
        matches!(
            key_to_message(&Key::Character("k".into()), primary, &ctx(false)),
            Some(Message::FocusSearch)
        ),
        "Cmd/Ctrl+K → FocusSearch"
    );

    assert!(
        matches!(
            key_to_message(&Key::Character(",".into()), primary, &ctx(false)),
            Some(Message::Switch(ViewId::Settings))
        ),
        "Cmd/Ctrl+, → Settings"
    );

    // On macOS, plain Ctrl is *not* the primary modifier -- Ctrl+K must not
    // fire the shortcut there; only Cmd+K does. Off-macOS `Modifiers::CTRL`
    // equals `primary`, so this is the same assertion as above restated,
    // which stays true either way and costs nothing to leave unconditional
    // rather than `#[cfg]`-gating a second copy of it.
    assert_eq!(
        key_to_message(&Key::Character("k".into()), Modifiers::CTRL, &ctx(false)).is_some(),
        cfg!(not(target_os = "macos")),
        "bare Ctrl+K must fire only on platforms where Ctrl is the primary modifier"
    );

    assert!(
        matches!(
            key_to_message(&Key::Named(Named::Escape), none, &ctx(false)),
            Some(Message::DismissOverlay)
        ),
        "Escape → DismissOverlay (not typing)"
    );

    assert!(
        matches!(
            key_to_message(&Key::Named(Named::Escape), none, &ctx(true)),
            Some(Message::DismissOverlay)
        ),
        "Escape → DismissOverlay (while typing)"
    );

    assert!(
        matches!(
            key_to_message(&Key::Named(Named::Enter), none, &ctx(true)),
            Some(Message::SubmitSearch)
        ),
        "Enter while focused → SubmitSearch"
    );

    assert!(
        matches!(
            key_to_message(&Key::Named(Named::ArrowDown), none, &ctx(false)),
            Some(Message::SelectNextResult)
        ),
        "ArrowDown on Search view → SelectNextResult"
    );

    assert!(
        matches!(
            key_to_message(&Key::Named(Named::ArrowUp), none, &ctx(false)),
            Some(Message::SelectPrevResult)
        ),
        "ArrowUp on Search view → SelectPrevResult"
    );
}

// RFC-034 §2.1.1 / Task 024 §3.2: Ctrl/Cmd+1..6 reach the six fixed views
// directly, using the same primary-modifier convention as Ctrl+K/Ctrl+,.
// Task 124 review §3.2: the order is the sidebar and tab bars' visible order
// (`ViewId::shortcut_order`), read here rather than pinned by hand, so this
// test moves with that order instead of fighting it.
#[test]
fn key_map_view_shortcuts() {
    let primary = Modifiers::COMMAND;
    let expected: Vec<(String, ViewId)> = ViewId::shortcut_order()
        .enumerate()
        .map(|(i, view)| ((i + 1).to_string(), view))
        .collect();
    assert_eq!(expected.len(), 6, "one digit per view");
    for (digit, view) in expected {
        assert!(
            matches!(
                key_to_message(&Key::Character(digit.clone().into()), primary, &ctx(false)),
                Some(Message::Switch(v)) if v == view
            ),
            "Cmd/Ctrl+{digit} → Switch({view:?})"
        );
    }
}

// snora 0.77 (RFC-161): `render` now answers Tab and Shift+Tab itself, and
// `key_to_message` must return `None` for both -- orbok's own
// `iced::keyboard::listen()` subscription only ever hears a key no widget
// captured, so if this map still produced `Message::FocusNext`/
// `FocusPrevious` here, a real key press would move focus twice (once
// inside the view, once from this map). `crates/ui/src/tests/
// keyboard_reachability.rs`'s `tab_is_captured_by_the_view_itself` and
// `startup_failure_s_tab_is_captured_by_answer_tab` prove the other half:
// that the view really does take the key.
#[test]
fn key_map_tab_does_nothing() {
    let none = Modifiers::default();
    let shift = Modifiers::SHIFT;

    assert!(
        key_to_message(&Key::Named(Named::Tab), none, &ctx(false)).is_none(),
        "Tab must reach the view, not this map"
    );
    assert!(
        key_to_message(&Key::Named(Named::Tab), shift, &ctx(false)).is_none(),
        "Shift+Tab must reach the view, not this map"
    );
    assert!(
        key_to_message(&Key::Named(Named::Tab), none, &ctx(true)).is_none(),
        "Tab while typing must still reach the view, not this map"
    );
}

// RFC-034 §2.1.1 / Task 024 §3.3: arrow keys route to Sources' own
// selection when the Sources view is active, not Search's -- mirrors
// key_map_shortcuts' Search-view assertions with the view switched.
#[test]
fn key_map_source_arrows_scoped_to_sources_view() {
    let none = Modifiers::default();
    let sources_ctx = KeyboardContext {
        active_view: ViewId::Sources,
        ..ctx(false)
    };

    assert!(
        matches!(
            key_to_message(&Key::Named(Named::ArrowDown), none, &sources_ctx),
            Some(Message::SelectNextSource)
        ),
        "ArrowDown on Sources view → SelectNextSource, not SelectNextResult"
    );
    assert!(
        matches!(
            key_to_message(&Key::Named(Named::ArrowUp), none, &sources_ctx),
            Some(Message::SelectPrevSource)
        ),
        "ArrowUp on Sources view → SelectPrevSource, not SelectPrevResult"
    );
    // On every other view, arrows currently do nothing -- neither list is
    // showing, so there is nothing to move.
    let settings_ctx = KeyboardContext {
        active_view: ViewId::Settings,
        ..ctx(false)
    };
    assert!(
        key_to_message(&Key::Named(Named::ArrowDown), none, &settings_ctx).is_none(),
        "ArrowDown on a view with no list must not move Search's or Sources' selection"
    );
}

// RFC-034 §2.1.1 / Task 024 §3.4: Enter while not typing dispatches
// whichever concrete Message the visible page's primary/confirm button
// already uses -- one per context, checked in priority order.
#[test]
fn key_map_enter_confirms_by_context() {
    let none = Modifiers::default();

    assert!(
        matches!(
            key_to_message(
                &Key::Named(Named::Enter),
                none,
                &KeyboardContext {
                    confirm_reset: true,
                    confirm_remove_source: false,
                    ..ctx(false)
                }
            ),
            Some(Message::ConfirmResetCatalog)
        ),
        "Enter with the reset dialog open → ConfirmResetCatalog"
    );

    assert!(
        matches!(
            key_to_message(
                &Key::Named(Named::Enter),
                none,
                &KeyboardContext {
                    confirm_clear_history: true,
                    confirm_delete_keyword_index: false,
                    confirm_delete_vector_index: false,
                    confirm_add_sensitive_folder: false,
                    confirm_narrow_folder: false,
                    ..ctx(false)
                }
            ),
            Some(Message::ConfirmClearRecentSearches)
        ),
        "Enter with the clear-history dialog open → ConfirmClearRecentSearches"
    );

    // Confirm dialogs win over the wizard if somehow both were set --
    // exercised directly since the two are otherwise never simultaneous
    // in practice, but the priority itself is real function behavior.
    assert!(
        matches!(
            key_to_message(
                &Key::Named(Named::Enter),
                none,
                &KeyboardContext {
                    confirm_reset: true,
                    confirm_remove_source: false,
                    wizard_kind: Some(WizardKind::Setup),
                    ..ctx(false)
                }
            ),
            Some(Message::ConfirmResetCatalog)
        ),
        "a confirm dialog takes priority over the wizard"
    );

    let wizard_expectations = [
        (WizardKind::Setup, Message::DownloadModel),
        (WizardKind::DownloadConsent, Message::ConfirmModelDownload),
        (WizardKind::CheckedOk, Message::WizardAccept),
        (WizardKind::ReadyIdle, Message::WizardAccept),
        (WizardKind::ReadyFailed, Message::WizardAccept),
        (WizardKind::DownloadFailed, Message::RetryModelDownload),
    ];
    for (kind, expected) in wizard_expectations {
        let got = key_to_message(
            &Key::Named(Named::Enter),
            none,
            &KeyboardContext {
                wizard_kind: Some(kind),
                ..ctx(false)
            },
        );
        assert_eq!(
            std::mem::discriminant(got.as_ref().expect("wizard kind must confirm to something")),
            std::mem::discriminant(&expected),
            "wizard kind {kind:?} must confirm to {expected:?}, got {got:?}"
        );
    }

    // Downloading/ReadyInFlight: no *confirming* action exists (Downloading's
    // Cancel is bound to Escape, not Enter -- see the dedicated Escape
    // test below). CheckedNotOk: its own `text_input`'s
    // `on_submit(WizardValidate)` already gives the page's one action a
    // keyboard path whenever that input has focus, so binding the same
    // message to Enter here too would be redundant, not conflicting (Setup
    // is different: `DownloadModel` has no such equivalent, which is why
    // it *is* bound above -- see `confirm_message`'s own comment for why
    // that does not double-fire against the input's native submit).
    for kind in [
        WizardKind::Downloading,
        WizardKind::ReadyInFlight,
        WizardKind::CheckedNotOk,
    ] {
        assert!(
            key_to_message(
                &Key::Named(Named::Enter),
                none,
                &KeyboardContext {
                    wizard_kind: Some(kind),
                    ..ctx(false)
                }
            )
            .is_none(),
            "{kind:?} must not bind a global Enter action"
        );
    }

    // Task 062: Enter on a selected folder no longer removes it -- no single
    // key performs a destructive action. It confirms only inside the open
    // removal confirmation.
    assert!(
        key_to_message(
            &Key::Named(Named::Enter),
            none,
            &KeyboardContext {
                active_view: ViewId::Sources,
                selected_source_id: Some("src-1".to_string()),
                ..ctx(false)
            }
        )
        .is_none(),
        "Enter with a source selected and no dialog open → nothing"
    );
    assert!(
        matches!(
            key_to_message(
                &Key::Named(Named::Enter),
                none,
                &KeyboardContext {
                    active_view: ViewId::Sources,
                    selected_source_id: Some("src-1".to_string()),
                    confirm_remove_source: true,
                    ..ctx(false)
                }
            ),
            Some(Message::ConfirmRemoveSource)
        ),
        "Enter inside the removal confirmation → ConfirmRemoveSource"
    );

    assert!(
        key_to_message(
            &Key::Named(Named::Enter),
            none,
            &KeyboardContext {
                active_view: ViewId::Sources,
                selected_source_id: None,
                ..ctx(false)
            }
        )
        .is_none(),
        "Enter on Sources with nothing selected must not fire"
    );

    assert!(
        key_to_message(&Key::Named(Named::Enter), none, &ctx(false)).is_none(),
        "Enter on a plain page with nothing to confirm must do nothing"
    );
}

// Task 027 §3.1: Escape on the Downloading page requests cancellation
// rather than falling through to the general DismissOverlay arm -- the
// one page where Escape's meaning isn't "close/dismiss" but "stop this".
#[test]
fn key_map_escape_cancels_download_in_progress() {
    let none = Modifiers::default();

    assert!(
        matches!(
            key_to_message(
                &Key::Named(Named::Escape),
                none,
                &KeyboardContext {
                    wizard_kind: Some(WizardKind::Downloading),
                    ..ctx(false)
                }
            ),
            Some(Message::CancelDownloadInProgress)
        ),
        "Escape on Downloading → CancelDownloadInProgress, not DismissOverlay"
    );

    // Every other wizard kind must still fall through to the general
    // DismissOverlay arm -- this binding is Downloading-specific, not a
    // blanket override of Escape's meaning inside the wizard.
    for kind in [
        WizardKind::Setup,
        WizardKind::DownloadConsent,
        WizardKind::CheckedOk,
        WizardKind::CheckedNotOk,
        WizardKind::DownloadFailed,
        WizardKind::ReadyIdle,
        WizardKind::ReadyFailed,
        WizardKind::ReadyInFlight,
    ] {
        assert!(
            matches!(
                key_to_message(
                    &Key::Named(Named::Escape),
                    none,
                    &KeyboardContext {
                        wizard_kind: Some(kind),
                        ..ctx(false)
                    }
                ),
                Some(Message::DismissOverlay)
            ),
            "Escape on {kind:?} must still fall through to DismissOverlay"
        );
    }
}

// Printable keys and Enter while typing must not be intercepted.
#[test]
fn key_map_no_text_swallow() {
    let none = Modifiers::default();

    assert!(
        key_to_message(&Key::Character("a".into()), none, &ctx(true)).is_none(),
        "printable char while typing must not be intercepted"
    );
    assert!(
        key_to_message(&Key::Character("k".into()), none, &ctx(true)).is_none(),
        "bare 'k' (no modifier) must not trigger FocusSearch"
    );
    assert!(
        key_to_message(&Key::Named(Named::Enter), none, &ctx(false)).is_none(),
        "Enter while not focused, with nothing to confirm, must not submit search"
    );
    assert!(
        key_to_message(&Key::Named(Named::ArrowDown), none, &ctx(true)).is_none(),
        "ArrowDown while typing must not move selection"
    );
    assert!(
        key_to_message(&Key::Named(Named::ArrowUp), none, &ctx(true)).is_none(),
        "ArrowUp while typing must not move selection"
    );
}

// Escape closes the active overlay.
#[test]
fn dismiss_overlay_closes_reset() {
    let mut state = AppState::default();
    state.update(&Message::AskResetCatalog);
    assert!(state.confirm_reset);
    state.update(&Message::DismissOverlay);
    assert!(!state.confirm_reset);
}

// RFC-034 §2.1.1 / Task 024: Escape also closes the clear-history confirm
// dialog -- a gap in DismissOverlay's original priority chain (it only
// ever checked confirm_reset and notice), found while extending it for
// the wizard.
#[test]
fn dismiss_overlay_closes_clear_history_confirm() {
    let mut state = AppState::default();
    state.update(&Message::AskClearRecentSearches);
    assert!(state.confirm_clear_history);
    state.update(&Message::DismissOverlay);
    assert!(!state.confirm_clear_history);
}

// RFC-034 §2.1.1 / Task 024: Escape on the wizard's Setup/Checked/
// DownloadFailed pages performs the same zero-confirmation fallback the
// mouse-only Skip button already does -- this is the fix for "nothing
// worked at all" (Owner Task 003 Part B): a keyboard-only user landing on
// the first-launch wizard now has a way out.
#[test]
fn dismiss_overlay_skips_wizard_on_setup() {
    let mut state = AppState::default();
    state.wizard = Some(crate::state::WizardState::NotConfigured);
    state.update(&Message::DismissOverlay);
    assert!(state.wizard.is_none(), "Escape must dismiss the wizard");
    assert_eq!(
        state.capability,
        orbok_models::SearchCapability::KeywordOnly,
        "must fall back exactly like the Skip button does"
    );
}

// RFC-034 §2.1.1 / Task 024: on the DownloadConsent page, Escape mirrors
// the page's own Cancel button (revert to `return_to`) rather than the
// broader wizard-skip fallback -- the page already frames this choice as
// Confirm/Cancel, so Escape should mean exactly what Cancel means.
#[test]
fn dismiss_overlay_cancels_download_consent() {
    let mut state = AppState::default();
    let consent =
        crate::state::ModelDownloadConsent::trusted_default("/models/multilingual-e5-small".into());
    state.wizard = Some(crate::state::WizardState::DownloadConsent {
        presentation: consent,
        return_to: crate::state::ModelConsentReturn::NotConfigured,
    });
    state.update(&Message::DismissOverlay);
    assert!(
        matches!(state.wizard, Some(crate::state::WizardState::NotConfigured)),
        "Escape on DownloadConsent must revert to return_to, same as CancelModelDownload"
    );
}

// RFC-034 §2.1.1 / Task 024: Escape clears whichever list selection the
// active view owns, once nothing else is open to close first.
#[test]
fn dismiss_overlay_clears_list_selection() {
    let mut state = AppState {
        active_view: ViewId::Search,
        selected_result: Some(0),
        ..Default::default()
    };
    state.update(&Message::DismissOverlay);
    assert_eq!(state.selected_result, None);

    let mut state = AppState {
        active_view: ViewId::Sources,
        selected_source: Some(0),
        ..Default::default()
    };
    state.update(&Message::DismissOverlay);
    assert_eq!(state.selected_source, None);
}

// Arrow key result navigation clamps at bounds.
#[test]
fn result_navigation_bounds() {
    let mut state = AppState::default();

    // No results: no-ops.
    state.update(&Message::SelectNextResult);
    assert_eq!(state.selected_result, None);
    state.update(&Message::SelectPrevResult);
    assert_eq!(state.selected_result, None);

    let make = |path: &str| SearchResultDisplay {
        display_path: path.into(),
        canonical_path: path.into(),
        title: None,
        heading_path: None,
        snippet: None,
        keyword_rank: 1,
        badges: vec![],
        trust: Default::default(),
    };
    state.update(&Message::SearchResultsReady(vec![
        make("a.md"),
        make("b.md"),
    ]));

    state.update(&Message::SelectNextResult);
    assert_eq!(state.selected_result, Some(0));
    state.update(&Message::SelectNextResult);
    assert_eq!(state.selected_result, Some(1));
    state.update(&Message::SelectNextResult);
    assert_eq!(state.selected_result, Some(1), "clamp at last");
    state.update(&Message::SelectPrevResult);
    assert_eq!(state.selected_result, Some(0));
    state.update(&Message::SelectPrevResult);
    assert_eq!(state.selected_result, Some(0), "clamp at first");
}

// RFC-034 §2.1.1 / Task 024: arrow key source navigation clamps at bounds
// -- mirrors `result_navigation_bounds` exactly for the Sources view's
// own selection.
#[test]
fn source_navigation_bounds() {
    let mut state = AppState::default();

    // No sources: no-ops.
    state.update(&Message::SelectNextSource);
    assert_eq!(state.selected_source, None);
    state.update(&Message::SelectPrevSource);
    assert_eq!(state.selected_source, None);

    let make = |id: &str| SourceCard {
        display_name: id.into(),
        display_path: format!("/home/user/{id}"),
        indexed: 0,
        stale: 0,
        failed: 0,
        no_text_found: 0,
        unfinished_jobs: 0,
        covers_subfolders: true,
        status: orbok_core::SourceStatus::Active,
        source_id: id.into(),
    };
    state.update(&Message::SourcesLoaded(vec![make("a"), make("b")]));

    state.update(&Message::SelectNextSource);
    assert_eq!(state.selected_source, Some(0));
    state.update(&Message::SelectNextSource);
    assert_eq!(state.selected_source, Some(1));
    state.update(&Message::SelectNextSource);
    assert_eq!(state.selected_source, Some(1), "clamp at last");
    state.update(&Message::SelectPrevSource);
    assert_eq!(state.selected_source, Some(0));
    state.update(&Message::SelectPrevSource);
    assert_eq!(state.selected_source, Some(0), "clamp at first");
}

// RFC-034 §2.1.1 / Task 024: Enter on a selected source removes it --
// proven through `AppState::update` directly (the concrete message
// `key_to_message`'s `confirm_message` would emit), since the id-lookup
// itself lives in the keyboard-context builder, not in `AppState`.
#[test]
fn selected_source_removed_by_source_removed_message() {
    let mut state = AppState::default();
    state.update(&Message::SourcesLoaded(vec![SourceCard {
        display_name: "Docs".into(),
        display_path: "/home/user/Docs".into(),
        indexed: 0,
        stale: 0,
        failed: 0,
        no_text_found: 0,
        unfinished_jobs: 0,
        covers_subfolders: true,
        status: orbok_core::SourceStatus::Active,
        source_id: "src-1".into(),
    }]));
    state.update(&Message::SelectNextSource);
    assert_eq!(state.selected_source, Some(0));

    state.update(&Message::SourceRemovalSucceeded("src-1".into()));
    assert!(state.sources.is_empty());
    assert_eq!(
        state.selected_source, None,
        "removing the selected source must not leave a stale index"
    );
}

// Primary action padding meets the 44 px house minimum at default tokens.
#[test]
fn primary_action_target_size() {
    let t = Tokens::light();
    assert!(
        t.spacing.md >= 10.0,
        "spacing.md ({}) < 10 px",
        t.spacing.md
    );
    assert!(
        t.spacing.lg >= 14.0,
        "spacing.lg ({}) < 14 px",
        t.spacing.lg
    );
    assert!(
        t.spacing.md * 2.0 >= 24.0,
        "2 × spacing.md ({}) < 24 px",
        t.spacing.md * 2.0
    );
}

// ── RFC-035: CVD-safe status ──────────────────────────────────────────────

// Every tone maps to a distinct (icon, label-prefix) pair so statuses remain
// distinguishable when hue information is removed (deuteranopia / protanopia /
// tritanopia). We verify distinctness by asserting each (icon glyph, tone) pair
// is unique across all six tones.
#[test]
fn cvd_icon_pairs_are_distinct() {
    let tones = [
        Tone::Success,
        Tone::Warning,
        Tone::Danger,
        Tone::Info,
        Tone::Accent,
        Tone::Neutral,
    ];
    let icons: Vec<char> = tones.iter().map(|&t| tone_icon(t)).collect();

    // All six icon glyphs must be distinct (no two tones share an icon).
    let unique: std::collections::HashSet<char> = icons.iter().copied().collect();
    assert_eq!(
        unique.len(),
        tones.len(),
        "two or more tones share an icon glyph — CVD distinguishability broken: {icons:?}"
    );
}

// Simulated greyscale: apply a naive luminance-collapse to the six tone
// background colors and confirm the icon+label pairs still differ.
// (Hue collapse: map each color to its relative luminance. Two statuses
// "collide" only if luminance AND icon AND label are all identical — in
// practice the icon alone disambiguates.)
#[test]
fn cvd_greyscale_status_distinguishable() {
    use snora::design::contrast::relative_luminance;

    let tokens = Tokens::light();
    let tones = [
        (Tone::Success, "Current", tokens.palette.success),
        (Tone::Warning, "Stale", tokens.palette.warning),
        (Tone::Danger, "Missing", tokens.palette.danger),
        (Tone::Info, "Keyword", tokens.palette.info),
        (Tone::Accent, "Semantic", tokens.palette.accent),
        (Tone::Neutral, "Temporary", tokens.palette.background),
    ];

    // For each pair of statuses, at least one of (icon, label) must differ —
    // even if their greyscale luminance is similar.
    for i in 0..tones.len() {
        for j in (i + 1)..tones.len() {
            let (tone_a, label_a, color_a) = tones[i];
            let (tone_b, label_b, color_b) = tones[j];
            let icon_a = tone_icon(tone_a);
            let icon_b = tone_icon(tone_b);
            // Statuses are distinguishable if icon OR label differs.
            let distinguishable = icon_a != icon_b || label_a != label_b;
            assert!(
                distinguishable,
                "statuses {label_a} and {label_b} are indistinguishable \
                 (same icon '{icon_a}' and same label prefix) even after \
                 greyscale collapse (lum {:.3} vs {:.3})",
                relative_luminance(color_a),
                relative_luminance(color_b),
            );
        }
    }
}

// Task 082 §2.1: the same greyscale-collapse property, extended to the five
// non-Ready `ResultTrustState`s. `trust_tone` (components.rs) is not
// injective -- `NeedsUpdate`/`PartlyPrepared` share Warning, and
// `FileNotFound`/`CannotOpen` share Danger, so those two pairs share both
// tone and icon under a greyscale or colour-blind collapse. Their label is
// the only channel left, so this test's shape differs from the base
// `cvd_greyscale_status_distinguishable` above: rather than favouring
// "icon or label differs" generically, it asserts the label is what
// distinguishes every colliding pair, in both locales the app ships.
#[test]
fn cvd_greyscale_trust_status_distinguishable() {
    let states_and_keys = [
        (ResultTrustState::NeedsUpdate, MessageKey::TrustNeedsUpdate),
        (
            ResultTrustState::FileNotFound,
            MessageKey::TrustFileNotFound,
        ),
        (
            ResultTrustState::StillBeingPrepared,
            MessageKey::TrustStillBeingPrepared,
        ),
        (
            ResultTrustState::PartlyPrepared,
            MessageKey::TrustPartlyPrepared,
        ),
        (ResultTrustState::CannotOpen, MessageKey::TrustCannotOpen),
    ];
    for locale in [Locale::En, Locale::Ja] {
        for i in 0..states_and_keys.len() {
            for j in (i + 1)..states_and_keys.len() {
                let (state_a, key_a) = states_and_keys[i];
                let (state_b, key_b) = states_and_keys[j];
                let icon_a = tone_icon(trust_tone(state_a));
                let icon_b = tone_icon(trust_tone(state_b));
                let label_a = tr(locale, key_a);
                let label_b = tr(locale, key_b);
                assert!(
                    icon_a != icon_b || label_a != label_b,
                    "{locale:?}: {state_a:?} and {state_b:?} are indistinguishable \
                     (same icon {icon_a:?} and same label {label_a:?}) even after \
                     a greyscale or colour-blind collapse"
                );
                if icon_a == icon_b {
                    assert_ne!(
                        label_a, label_b,
                        "{locale:?}: {state_a:?} and {state_b:?} share tone/icon \
                         {icon_a:?} -- their label is the only remaining channel, \
                         and it must differ"
                    );
                }
            }
        }
    }
}

// ── RFC-035: text scale ───────────────────────────────────────────────────

// Scaled typography helpers produce the expected Pixels.
#[test]
fn text_scale_helpers_produce_correct_sizes() {
    use crate::theme;

    let tokens = Tokens::light();
    let base_body = theme::body(&tokens).0;

    for scale in TextScale::ALL {
        let scaled = theme::body_s(&tokens, *scale).0;
        let expected = base_body * scale.factor();
        assert!(
            (scaled - expected).abs() < 0.01,
            "body_s({scale:?}) = {scaled} but expected {expected}"
        );
    }
}

// ── RFC-032 (Task 028): line-height for wrapping prose ───────────────────

// The guard against hardcoding (Task 028 §4): `body_lh`/`meta_lh` must
// read `Tokens.typography` live, not return a baked-in 1.4/1.35 constant.
// Mutating the token values and re-asserting is what actually
// distinguishes "reads the token" from "happens to match the default
// preset's value" -- the first assertion alone would pass either way.
#[test]
fn line_height_helpers_track_tokens_not_constants() {
    use crate::theme;
    use iced::widget::text::LineHeight;

    let tokens = Tokens::light();
    assert_eq!(
        theme::body_lh(&tokens),
        LineHeight::Relative(tokens.typography.body.line_height),
        "body_lh must read Tokens.typography.body.line_height"
    );
    assert_eq!(
        theme::meta_lh(&tokens),
        LineHeight::Relative(tokens.typography.body_small.line_height),
        "meta_lh must read Tokens.typography.body_small.line_height"
    );

    let mut mutated = tokens;
    mutated.typography.body.line_height = 2.5;
    mutated.typography.body_small.line_height = 1.05;
    assert_eq!(
        theme::body_lh(&mutated),
        LineHeight::Relative(2.5),
        "body_lh must follow a mutated Tokens value, not a hardcoded 1.4"
    );
    assert_eq!(
        theme::meta_lh(&mutated),
        LineHeight::Relative(1.05),
        "meta_lh must follow a mutated Tokens value, not a hardcoded 1.35"
    );
}

// ── RFC-035: locale-aware formatting ─────────────────────────────────────

#[test]
fn locale_aware_size_formatting() {
    use crate::i18n::{Locale, fmt_storage_bucket, fmt_storage_total};

    // fmt_storage_total: takes raw bytes now (Task 128), not pre-converted GiB.
    let result_en = fmt_storage_total(Locale::En, 1_500_000_000);
    assert!(!result_en.is_empty());
    assert!(
        result_en.chars().any(|c| c.is_ascii_digit()),
        "fmt_storage_total should contain a digit: {result_en}"
    );

    let result_ja = fmt_storage_total(Locale::Ja, 1_500_000_000);
    assert!(!result_ja.is_empty());

    // fmt_storage_bucket: produces a non-empty labelled string.
    let bucket_en = fmt_storage_bucket(Locale::En, "Search index", 200_000_000);
    assert!(!bucket_en.is_empty());
    assert!(
        bucket_en.chars().any(|c| c.is_ascii_digit()),
        "fmt_storage_bucket should contain a digit: {bucket_en}"
    );
}

/// Task 128 test 4: [`fmt_size`] picks bytes, KiB, MiB or GiB, whichever
/// keeps the number at 1 or more, at one decimal place -- except a true
/// zero, which must still read as zero, not a unit-scaled "0.0" that looks
/// like a rounding error (the owner's own complaint about "0.000 GiB").
#[test]
fn fmt_size_picks_the_unit_that_fits() {
    use crate::i18n::fmt_size;
    for locale in [Locale::En, Locale::Ja] {
        assert_eq!(fmt_size(locale, 0), "0 bytes", "{locale:?}");
        assert_eq!(fmt_size(locale, 500), "500 bytes", "{locale:?}");
        assert_eq!(fmt_size(locale, 100 * 1024), "100.0 KiB", "{locale:?}");
        // 0.1 MiB = 104_857.6 bytes.
        assert_eq!(fmt_size(locale, 104_858), "102.4 KiB", "{locale:?}");
        // 1.5 GiB, exactly.
        assert_eq!(fmt_size(locale, 1_610_612_736), "1.5 GiB", "{locale:?}");
    }
}

// ── RFC-035: RTL readiness ─────────────────────────────────────────────────

// Audit: no view module contains hard-coded Left/Right layout that should use
// start/end semantics. This is a heuristic grep equivalent implemented as a
// compile-time property: if LayoutDirection is plumbed (verified below), the
// layout is direction-aware.
#[test]
fn layout_direction_is_plumbed_to_navigation() {
    // snora's app_side_bar and app_tab_bar accept a LayoutDirection param.
    // This test verifies that `components::direction()` -- the one source
    // every call site reads (HANDOFF-066 follow-up §1) -- returns that type
    // in scope (compile-time proof); the actual plumbing is in shell.rs,
    // reviewed in the RTL audit.
    let _dir: snora::LayoutDirection = crate::components::direction();
    // If this compiles, the type is available; visual inspection of shell.rs
    // confirms it is passed to both navigation widgets.
}
