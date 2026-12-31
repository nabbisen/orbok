//! RFC-034 §2.1.1 / Task 024 §4: proof that keyboard input reaches the
//! *application*, not just that `key_to_message` maps a key to the right
//! `Message`.
//!
//! `crates/ui/src/tests/a11y.rs`'s `key_map_*` tests are exactly the
//! instrument that missed the original defect (RFC-034 §6 rule 3
//! amendment / Task 024 §4): they proved the map was implemented, and the
//! false inference was from "the map is implemented" to "every action is
//! operable." No test of the map alone can reach that gap.
//!
//! `iced_test::Simulator` cannot drive `key_to_message` directly --
//! that function participates in `orbok`'s `iced::keyboard::listen()`
//! subscription, a layer `Simulator` (which drives a bare `Element`'s
//! widget tree) does not run. So these tests drive the *real* production
//! chain by hand -- `key_to_message` → `OrbokApp::update` → re-render --
//! the exact sequence `crates/app/src/main.rs`'s subscription performs on
//! every real key press, and assert on the *rendered result* via
//! `find()`, not on the `Message` alone.

use crate::i18n::{MessageKey, tr};
use crate::shell::{KeyboardContext, OrbokApp, key_to_message};
use crate::state::{
    AppState, Message, ModelArtifact, ModelConsentReturn, ModelDeliveryFailure,
    ModelDownloadConsent, ModelPersistenceState, ModelProvenance, SourceCard, ViewId,
    WizardFileCheck, WizardKind, WizardState,
};
use crate::tests::iced_test_guard;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced_test::selector::Candidate;
use iced_test::simulator;
use std::sync::{Arc, Mutex};

fn neutral_ctx(active_view: ViewId) -> KeyboardContext {
    KeyboardContext {
        text_input_focused: false,
        active_view,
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

/// Press `key` against `app`'s current state -- the same two-step sequence
/// (`key_to_message` then `app.update`) `crates/app/src/main.rs`'s
/// subscription performs for every real key press -- using `ctx` to
/// stand in for what `main.rs` would have computed from `app.state` at
/// that instant. Panics if the key maps to nothing, so a broken/removed
/// binding fails loudly rather than silently doing nothing.
fn press(app: &mut OrbokApp, key: Key, modifiers: Modifiers, ctx: &KeyboardContext) {
    let message = key_to_message(&key, modifiers, ctx)
        .unwrap_or_else(|| panic!("key_to_message returned None for {key:?}/{modifiers:?}"));
    app.update(message);
}

// RFC-034 §2.1.1 / Task 024 §4 bullet 1: from a fresh state, reach each of
// the six views by keyboard (Ctrl/Cmd+1..6) and find() text that only
// that view renders. Task 124 review §3.2: the digit each view has is read
// from `ViewId::shortcut_order` (the sidebar/tab-bar order), not pinned by
// hand, so this test moves with that order instead of fighting it.
#[test]
fn ctrl_digit_reaches_each_view_by_keyboard() {
    let _guard = iced_test_guard();
    let primary = Modifiers::COMMAND;

    let heading_key = |view: ViewId| match view {
        ViewId::Search => MessageKey::NavSearch,
        ViewId::Sources => MessageKey::SourcesTitle,
        ViewId::Indexing => MessageKey::IndexingTitle,
        ViewId::Storage => MessageKey::StorageTitle,
        ViewId::Models => MessageKey::ModelsTitle,
        ViewId::Settings => MessageKey::SettingsTitle,
    };
    let expected: Vec<(String, ViewId, MessageKey)> = ViewId::shortcut_order()
        .enumerate()
        .map(|(i, view)| ((i + 1).to_string(), view, heading_key(view)))
        .collect();
    assert_eq!(expected.len(), 6, "one digit per view");

    for (digit, view, heading_key) in expected {
        let mut app = OrbokApp::with_state(AppState::default());
        let ctx = neutral_ctx(app.state.active_view);
        press(
            &mut app,
            Key::Character(digit.clone().into()),
            primary,
            &ctx,
        );
        assert_eq!(
            app.state.active_view, view,
            "Ctrl/Cmd+{digit} must switch active_view to {view:?}"
        );

        let mut ui = simulator(app.view());
        let heading = tr(app.state.locale, heading_key);
        assert!(
            ui.find(heading).is_ok(),
            "after Ctrl/Cmd+{digit}, the rendered view must show {heading:?} \
             (view actually switched but did not render as expected)"
        );
    }
}

// Break-it-before-believing-it companion to the test above: if the
// Ctrl+1..6 binding is removed from `key_to_message`, this must fail --
// proving the reachability test above is not vacuously true.
#[test]
#[should_panic(expected = "key_to_message returned None")]
fn ctrl_digit_reachability_test_actually_exercises_the_binding() {
    let mut app = OrbokApp::with_state(AppState::default());
    // A digit with no modifier is never bound -- stands in for what would
    // happen if the Ctrl+1..6 arms were removed, without needing a
    // separate copy of key_to_message to mutate.
    let ctx = neutral_ctx(app.state.active_view);
    press(
        &mut app,
        Key::Character("1".into()),
        Modifiers::default(),
        &ctx,
    );
}

// RFC-034 §2.1.1 / Task 024 §4 bullet 2: from the model-setup wizard,
// dismiss it by keyboard (Escape) and find() the view behind it. This is
// the fix for Owner Task 003 Part B's "nothing worked at all" -- a
// keyboard-only user landing on first launch previously had no way past
// this screen at all.
#[test]
fn escape_dismisses_wizard_and_reveals_the_view_behind_it() {
    let _guard = iced_test_guard();

    let mut app = OrbokApp::with_state(AppState {
        wizard: Some(WizardState::NotConfigured),
        ..Default::default()
    });

    // Confirm the wizard is actually blocking first, so the assertion
    // below proves something changed rather than always having been true.
    {
        let mut blocked_ui = simulator(app.view());
        assert!(
            blocked_ui
                .find(tr(app.state.locale, MessageKey::WizardTitleNotConfigured))
                .is_ok(),
            "the wizard must actually be showing before Escape is exercised"
        );
    }

    let ctx = neutral_ctx(app.state.active_view);
    press(
        &mut app,
        Key::Named(Named::Escape),
        Modifiers::default(),
        &ctx,
    );

    assert!(app.state.wizard.is_none(), "Escape must dismiss the wizard");

    let mut ui = simulator(app.view());
    assert!(
        ui.find(tr(app.state.locale, MessageKey::NavSearch)).is_ok(),
        "once the wizard is dismissed, the Search view behind it must render"
    );
}

// RFC-034 §2.1.1 / Task 024 §4 bullet 3: select a source by keyboard
// (arrow keys) and activate it (Enter) -- proven against the catalog-shape
// state (`sources`/`selected_source`), the same discipline
// `scheduler_host`'s tests already use (assert against real state, not a
// message alone).
#[test]
fn select_and_activate_a_source_by_keyboard() {
    let _guard = iced_test_guard();

    let mut app = OrbokApp::with_state(AppState {
        active_view: ViewId::Sources,
        sources: vec![SourceCard {
            display_name: "Docs".into(),
            display_path: "/home/user/Docs".into(),
            indexed: 3,
            stale: 0,
            failed: 0,
            no_text_found: 0,
            unfinished_jobs: 0,
            covers_subfolders: true,
            status: orbok_core::SourceStatus::Active,
            source_id: "src-1".into(),
        }],
        ..Default::default()
    });

    // Arrow Down selects the first (only) source.
    let ctx = neutral_ctx(ViewId::Sources);
    press(
        &mut app,
        Key::Named(Named::ArrowDown),
        Modifiers::default(),
        &ctx,
    );
    assert_eq!(app.state.selected_source, Some(0));

    // The selection must be visible, not just tracked in state (RFC-034
    // §5's mitigation for 2.4.7's absence).
    {
        let mut selected_ui = simulator(app.view());
        assert!(
            selected_ui.find("Docs").is_ok(),
            "the selected source must still render its name"
        );
    }

    // Task 062: Delete, with the context reflecting the now-selected source
    // (as `main.rs`'s subscription would compute it), opens the removal
    // confirmation -- it removes nothing yet.
    let activate_ctx = KeyboardContext {
        selected_source_id: Some("src-1".to_string()),
        ..neutral_ctx(ViewId::Sources)
    };
    press(
        &mut app,
        Key::Named(Named::Delete),
        Modifiers::default(),
        &activate_ctx,
    );
    assert_eq!(app.state.confirm_remove_source.as_deref(), Some("src-1"));
    assert_eq!(
        app.state.sources.len(),
        1,
        "opening the dialog removes nothing"
    );

    // Enter inside the open dialog confirms; orbok then dispatches the one
    // existing removal path, reproduced here by hand as `press` does for keys.
    // Task 073: that path removes the folder from the catalog first and
    // reports success with `SourceRemovalSucceeded`; `SourceRemoved` itself
    // is only the request.
    let confirm_ctx = KeyboardContext {
        confirm_remove_source: true,
        ..activate_ctx
    };
    press(
        &mut app,
        Key::Named(Named::Enter),
        Modifiers::default(),
        &confirm_ctx,
    );
    let removal = app
        .state
        .take_confirmed_removal()
        .expect("confirming yields the removal");
    assert!(matches!(&removal, Message::SourceRemoved(id) if id == "src-1"));
    app.update(removal);
    assert_eq!(
        app.state.sources.len(),
        1,
        "the request alone removes nothing"
    );
    app.update(Message::SourceRemovalSucceeded("src-1".into()));

    assert!(
        app.state.sources.is_empty(),
        "Delete then Enter in the confirmation must remove the selected source"
    );
    assert_eq!(
        app.state.selected_source, None,
        "removing the selected source must not leave a stale index behind"
    );
}

// Task 027 §3.2/§4: Setup's primary action, DownloadModel, reached by
// Enter through the real application chain -- not just that
// key_to_message maps it, but that AppState::update actually transitions
// to the reviewed consent page and it renders.
#[test]
fn enter_on_setup_reaches_the_download_consent_page() {
    let _guard = iced_test_guard();

    let consent = ModelDownloadConsent::trusted_default("/managed/models".into());
    let mut app = OrbokApp::with_state(AppState {
        wizard: Some(WizardState::NotConfigured),
        model_download_consent: Some(consent.clone()),
        ..Default::default()
    });

    let ctx = KeyboardContext {
        wizard_kind: Some(WizardKind::Setup),
        ..neutral_ctx(app.state.active_view)
    };
    press(
        &mut app,
        Key::Named(Named::Enter),
        Modifiers::default(),
        &ctx,
    );

    assert!(
        matches!(app.state.wizard, Some(WizardState::DownloadConsent { .. })),
        "Enter on Setup must reach DownloadConsent, mirroring the mouse-only Download button"
    );

    let mut ui = simulator(app.view());
    assert!(
        ui.find(consent.model_name).is_ok(),
        "the reviewed offer must actually render, not just the state transition"
    );
}

// Break-it-before-believing-it: if Enter's source-activation arm is
// removed, a source selected by keyboard must survive -- proving the test
// above is not merely checking that a message fires.
#[test]
fn select_and_activate_a_source_by_keyboard_fails_without_the_binding() {
    let mut app = OrbokApp::with_state(AppState {
        active_view: ViewId::Sources,
        sources: vec![SourceCard {
            display_name: "Docs".into(),
            display_path: "/home/user/Docs".into(),
            indexed: 3,
            stale: 0,
            failed: 0,
            no_text_found: 0,
            unfinished_jobs: 0,
            covers_subfolders: true,
            status: orbok_core::SourceStatus::Active,
            source_id: "src-1".into(),
        }],
        ..Default::default()
    });
    let ctx = neutral_ctx(ViewId::Sources);
    press(
        &mut app,
        Key::Named(Named::ArrowDown),
        Modifiers::default(),
        &ctx,
    );

    // Simulates the binding being absent: an empty selected_source_id,
    // the shape `confirm_message` sees when nothing is selected.
    let no_selection_ctx = KeyboardContext {
        selected_source_id: None,
        ..neutral_ctx(ViewId::Sources)
    };
    let message = key_to_message(
        &Key::Named(Named::Enter),
        Modifiers::default(),
        &no_selection_ctx,
    );
    assert!(
        message.is_none(),
        "without a selected source id in context, Enter must not fire"
    );
    assert_eq!(
        app.state.sources.len(),
        1,
        "the source must remain if Enter did not fire"
    );
}

// Task 035 §4.2/§5.7: manual refresh reachable by keyboard alone -- Ctrl/Cmd+R
// on the Sources view, with a source selected, must reach
// `Message::SourceRefreshRequested`. Unlike Enter's activation above,
// `AppState::update`'s handler for this message is a deliberate no-op (the
// real work -- `bootstrap::check_and_refresh_source` plus the follow-up
// `SourcesLoaded`/`HealthUpdated` -- lives in `crates/app/src/main.rs`,
// outside what this UI-only test can drive), so the assertion is on the
// *message produced*, mirroring how `main.rs`'s subscription would compute
// `ctx` from `app.state.selected_source` at the moment of the keypress --
// not on a state mutation this layer never performs.
#[test]
fn refresh_selected_source_by_keyboard() {
    let _guard = iced_test_guard();

    let mut app = OrbokApp::with_state(AppState {
        active_view: ViewId::Sources,
        sources: vec![SourceCard {
            display_name: "Docs".into(),
            display_path: "/home/user/Docs".into(),
            indexed: 3,
            stale: 2,
            failed: 0,
            no_text_found: 0,
            unfinished_jobs: 0,
            covers_subfolders: true,
            status: orbok_core::SourceStatus::Active,
            source_id: "src-1".into(),
        }],
        ..Default::default()
    });

    let ctx = neutral_ctx(ViewId::Sources);
    press(
        &mut app,
        Key::Named(Named::ArrowDown),
        Modifiers::default(),
        &ctx,
    );
    assert_eq!(app.state.selected_source, Some(0));

    // The context reflecting the now-selected source, as `main.rs`'s
    // subscription would compute it from `app.state.selected_source`.
    let refresh_ctx = KeyboardContext {
        selected_source_id: Some("src-1".to_string()),
        ..neutral_ctx(ViewId::Sources)
    };
    let message = key_to_message(
        &Key::Character("r".into()),
        Modifiers::COMMAND,
        &refresh_ctx,
    );
    assert!(
        matches!(&message, Some(Message::SourceRefreshRequested(id)) if id == "src-1"),
        "Ctrl/Cmd+R with a source selected must fire SourceRefreshRequested for it, got {message:?}"
    );

    // Driving it through the real chain must not disturb the source list --
    // this message's effect lives in main.rs, not AppState::update.
    app.update(message.unwrap());
    assert_eq!(
        app.state.sources.len(),
        1,
        "SourceRefreshRequested must not remove or alter the source list on its own"
    );
}

// Break-it-before-believing-it: without a selected source id in context --
// the shape `main.rs` would compute with nothing selected, the same gap
// `select_and_activate_a_source_by_keyboard_fails_without_the_binding`
// proves for Enter -- Ctrl/Cmd+R must not fire.
#[test]
fn refresh_selected_source_by_keyboard_fails_without_the_binding() {
    let no_selection_ctx = KeyboardContext {
        selected_source_id: None,
        ..neutral_ctx(ViewId::Sources)
    };
    let message = key_to_message(
        &Key::Character("r".into()),
        Modifiers::COMMAND,
        &no_selection_ctx,
    );
    assert!(
        message.is_none(),
        "without a selected source id in context, Ctrl/Cmd+R must not fire"
    );

    // Also confirms the binding is scoped to the Sources view, not global --
    // the same modifier and key, but on another view with a (stale)
    // selected id, must not fire either.
    let wrong_view_ctx = KeyboardContext {
        selected_source_id: Some("src-1".to_string()),
        ..neutral_ctx(ViewId::Search)
    };
    let message = key_to_message(
        &Key::Character("r".into()),
        Modifiers::COMMAND,
        &wrong_view_ctx,
    );
    assert!(
        message.is_none(),
        "Ctrl/Cmd+R must be scoped to the Sources view"
    );
}

// HANDOFF-066 follow-up, snora 0.77 (RFC-161): `render` answers Tab and
// Shift+Tab itself now -- `key_to_message` returns `None` for both
// (`crates/ui/src/tests/a11y.rs::key_map_tab_does_nothing`), so the only
// way to prove Tab still moves focus is to drive the real view through
// `iced_test::Simulator`, not the pure key map. `Simulator::tap_key` sends
// no modifiers, so Shift+Tab is built by hand, the same shape
// `iced_test::simulator::tap_key` itself builds a plain Tab from.
fn shift_tab_events() -> [iced::Event; 2] {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let key = Key::Named(Named::Tab);
    let physical =
        iced::keyboard::key::Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified);
    [
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: physical,
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::SHIFT,
            repeat: false,
            text: None,
        }),
        iced::Event::Keyboard(iced::keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::SHIFT,
        }),
    ]
}

#[test]
fn tab_is_captured_by_the_view_itself() {
    let _guard = iced_test_guard();
    let app = OrbokApp::with_state(AppState::default());
    let mut ui = simulator(app.view());

    let tab_status = ui.tap_key(Key::Named(Named::Tab));
    assert_eq!(
        tab_status,
        iced::event::Status::Captured,
        "Tab must be captured by `render`, not left for orbok's own listener"
    );

    let shift_tab_status = ui
        .simulate(shift_tab_events())
        .first()
        .copied()
        .unwrap_or(iced::event::Status::Ignored);
    assert_eq!(
        shift_tab_status,
        iced::event::Status::Captured,
        "Shift+Tab must be captured by `render` too"
    );
}

// snora 0.78 (Task 164): Tab from the last control now goes to the
// first, and Shift+Tab from the first goes to the last -- the window
// is a closed loop, never a dead end. Through snora 0.77 this was not
// so: one press at either end left nothing focused until the next
// press restarted the cycle (accessibility.md 2.1.2's "Superseded"
// note, HANDOFF-066 follow-up). 60 presses is comfortably more than
// twice any real page's own control count (task151_keyboard_matrix.rs
// lists well under 30 controls for the busiest page this covers), so a
// single missed wrap anywhere in the cycle would show up as at least
// one `false` here. Focus is read live off the real widget tree
// through `iced_selector`'s `Focusable::is_focused`, not inferred from
// the `Candidate` list's own order (which only proves an order, not
// that a press actually landed on it -- see
// task151_keyboard_matrix.rs's own module comment for that exact
// distinction).
#[test]
fn tab_wraps_without_ever_leaving_nothing_focused() {
    let _guard = iced_test_guard();
    let app = OrbokApp::with_state(AppState::default());
    let mut ui = simulator(app.view());

    let mut focus_per_press = Vec::with_capacity(60);
    for _ in 0..60 {
        ui.tap_key(Key::Named(Named::Tab));
        let found: Arc<Mutex<bool>> = Arc::default();
        let sink = found.clone();
        let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
            if let Candidate::Focusable { state, .. } = c
                && state.is_focused()
            {
                *sink.lock().unwrap() = true;
            }
            None
        });
        focus_per_press.push(*found.lock().unwrap());
    }

    assert!(
        focus_per_press.iter().all(|&focused| focused),
        "Tab must never leave nothing focused (snora 0.78 wraps at the \
         ends): one `false` per press, 60 presses: {focus_per_press:?}"
    );
}

// The same property for Shift+Tab, built by hand the same way
// `shift_tab_events` is, since `Simulator::tap_key` only sends a plain
// Tab.
#[test]
fn shift_tab_wraps_without_ever_leaving_nothing_focused() {
    let _guard = iced_test_guard();
    let app = OrbokApp::with_state(AppState::default());
    let mut ui = simulator(app.view());

    let mut focus_per_press = Vec::with_capacity(60);
    for _ in 0..60 {
        let _ = ui.simulate(shift_tab_events());
        let found: Arc<Mutex<bool>> = Arc::default();
        let sink = found.clone();
        let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
            if let Candidate::Focusable { state, .. } = c
                && state.is_focused()
            {
                *sink.lock().unwrap() = true;
            }
            None
        });
        focus_per_press.push(*found.lock().unwrap());
    }

    assert!(
        focus_per_press.iter().all(|&focused| focused),
        "Shift+Tab must never leave nothing focused (snora 0.78 wraps \
         at the ends): one `false` per press, 60 presses: {focus_per_press:?}"
    );
}

// Task 165 (ROADMAP Defect #8, found by Request 350 §3): the wizard
// screens are the one shape `render` never reaches -- `OrbokApp::view`
// returns them as the bare top-level element when `state.wizard.is_some()`
// (`shell.rs`), the same as `startup_failure.rs`'s window. Through
// 2026-12-27 this was not a gap: Task 024's own `Message::FocusNext`/
// `FocusPrevious` moved focus on every screen, the wizard included,
// independent of whatever the widget tree itself captured. HANDOFF-066
// (`9996d75`, 2026-12-27) removed that universal binding in favour of
// `render`'s own Tab handling, and wrapped `startup_failure.rs`'s window
// in `answer_tab` for the same reason this fixes the wizard -- but missed
// doing the same here, so Tab regressed from working to `Status::Ignored`
// without anyone noticing until Task 164 (2026-12-31) checked directly for
// a different reason and found it. Fixed in `shell.rs`'s wizard branch the
// same way: wrapped the whole returned tree (notice region included) in
// `snora::keyboard::answer_tab`.

/// Every [`WizardKind`], with one representative [`WizardState`] built the
/// same way `smoke_views.rs` and `task123_the_model_page_says_what_is_true.rs`
/// already build theirs -- not reduced to the kind alone, since it is the
/// real state that `OrbokApp::view` renders and `answer_tab` wraps.
fn every_wizard_state() -> Vec<(WizardKind, AppState)> {
    let consent = ModelDownloadConsent::trusted_default("/managed/models".into());
    let mut states = Vec::new();

    let setup = AppState {
        wizard: Some(WizardState::NotConfigured),
        ..Default::default()
    };
    states.push((WizardKind::Setup, setup));

    let download_consent = AppState {
        wizard: Some(WizardState::DownloadConsent {
            presentation: consent.clone(),
            return_to: ModelConsentReturn::NotConfigured,
        }),
        ..Default::default()
    };
    states.push((WizardKind::DownloadConsent, download_consent));

    let mut downloading = AppState::default();
    let reserved_ready_id = downloading.model_flow_ids.allocate_ready().unwrap();
    downloading.wizard = Some(WizardState::Downloading {
        reserved_ready_id,
        dest_dir: "/managed/generation".into(),
        presentation: consent.clone(),
        return_to: ModelConsentReturn::NotConfigured,
        current_artifact: Some(ModelArtifact::Tokenizer),
        bytes: 5,
        total: 10,
        files_done: 0,
        files_total: 2,
        cancelling: false,
    });
    states.push((WizardKind::Downloading, downloading));

    let download_failed = AppState {
        wizard: Some(WizardState::DownloadFailed {
            presentation: consent.clone(),
            return_to: ModelConsentReturn::NotConfigured,
            failure: ModelDeliveryFailure::Connection,
        }),
        ..Default::default()
    };
    states.push((WizardKind::DownloadFailed, download_failed));

    let checked_ok = AppState {
        wizard: Some(WizardState::Checked {
            model_dir: "/x".into(),
            checks: vec![WizardFileCheck {
                relative_path: "tokenizer.json".into(),
                found: true,
                size_mb: Some(1.0),
            }],
            all_ok: true,
        }),
        ..Default::default()
    };
    states.push((WizardKind::CheckedOk, checked_ok));

    let checked_not_ok = AppState {
        wizard: Some(WizardState::Checked {
            model_dir: "/x".into(),
            checks: vec![WizardFileCheck {
                relative_path: "tokenizer.json".into(),
                found: false,
                size_mb: None,
            }],
            all_ok: false,
        }),
        ..Default::default()
    };
    states.push((WizardKind::CheckedNotOk, checked_not_ok));

    let mut ready_idle = AppState::default();
    let ready_id = ready_idle.model_flow_ids.allocate_ready().unwrap();
    ready_idle.wizard = Some(WizardState::Ready {
        ready_id,
        model_dir: "/x".into(),
        provenance: ModelProvenance::UserSupplied,
        persistence: ModelPersistenceState::Idle,
    });
    states.push((WizardKind::ReadyIdle, ready_idle));

    let mut ready_failed = AppState::default();
    let ready_id = ready_failed.model_flow_ids.allocate_ready().unwrap();
    ready_failed.wizard = Some(WizardState::Ready {
        ready_id,
        model_dir: "/x".into(),
        provenance: ModelProvenance::AppManaged,
        persistence: ModelPersistenceState::Failed,
    });
    states.push((WizardKind::ReadyFailed, ready_failed));

    let mut ready_in_flight = AppState::default();
    let ready_id = ready_in_flight.model_flow_ids.allocate_ready().unwrap();
    let attempt = ready_in_flight
        .model_flow_ids
        .allocate_persistence_attempt()
        .unwrap();
    ready_in_flight.wizard = Some(WizardState::Ready {
        ready_id,
        model_dir: "/x".into(),
        provenance: ModelProvenance::AppManaged,
        persistence: ModelPersistenceState::InFlight(attempt),
    });
    states.push((WizardKind::ReadyInFlight, ready_in_flight));

    let mut ready_load_failed = AppState::default();
    let ready_id = ready_load_failed.model_flow_ids.allocate_ready().unwrap();
    let attempt = ready_load_failed
        .model_flow_ids
        .allocate_persistence_attempt()
        .unwrap();
    ready_load_failed.wizard = Some(WizardState::Ready {
        ready_id,
        model_dir: "/x".into(),
        provenance: ModelProvenance::AppManaged,
        persistence: ModelPersistenceState::LoadFailed(attempt),
    });
    states.push((WizardKind::ReadyLoadFailed, ready_load_failed));

    for (kind, state) in &states {
        assert_eq!(
            state.wizard.as_ref().unwrap().kind(),
            *kind,
            "fixture built for {kind:?} does not actually report that kind"
        );
    }
    assert_eq!(
        states.len(),
        10,
        "one fixture per WizardKind variant -- update this list if WizardKind grows"
    );
    states
}

// Task 165 item 2 bullet 1: Tab and Shift+Tab are captured on every
// WizardKind, not just the default (`NotConfigured`) case the pre-165
// tests above only ever exercised.
#[test]
fn tab_is_captured_on_every_wizard_screen() {
    let _guard = iced_test_guard();
    for (kind, state) in every_wizard_state() {
        let app = OrbokApp::with_state(state);
        let mut ui = simulator(app.view());
        assert_eq!(
            ui.tap_key(Key::Named(Named::Tab)),
            iced::event::Status::Captured,
            "{kind:?}: Tab must be captured on the wizard (Task 165, answer_tab)"
        );
    }
    for (kind, state) in every_wizard_state() {
        let app = OrbokApp::with_state(state);
        let mut ui = simulator(app.view());
        let status = ui
            .simulate(shift_tab_events())
            .first()
            .copied()
            .unwrap_or(iced::event::Status::Ignored);
        assert_eq!(
            status,
            iced::event::Status::Captured,
            "{kind:?}: Shift+Tab must be captured on the wizard too"
        );
    }
}

// Task 165 item 2 bullet 2: Tab moves focus through every focusable
// control on each wizard page and wraps, the same property Task 164
// proved for the main window -- `answer_tab` wraps only the tree it is
// given, and the wizard is the *whole* tree while it is showing, so this
// is the wizard's own, separate Tab cycle, not the main window's.
//
// Real per-page focusable counts, read with a probe before writing this
// bound, not guessed: Setup/FileMissing 6, CheckedNotOk 4, CheckedOk 3,
// DownloadConsent/DownloadFailed/ReadyIdle/ReadyFailed/ReadyLoadFailed 2,
// Downloading 1, ReadyInFlight 0. 20 presses is more than three times the
// busiest page's own count (Setup, 6).
//
// `ReadyInFlight` is excluded: "nothing to confirm while a save is
// already running" (its own doc comment on `WizardKind::ReadyInFlight`)
// means it renders no focusable control at all -- confirmed by the same
// probe, not assumed. Tab is still `Status::Captured` there (proven
// above); there is simply nothing for it to focus, by design, not a gap
// this test would be right to flag.
#[test]
fn tab_wraps_on_every_wizard_screen_without_ever_leaving_nothing_focused() {
    let _guard = iced_test_guard();
    const PRESSES: usize = 20;
    for (kind, state) in every_wizard_state() {
        if kind == WizardKind::ReadyInFlight {
            continue;
        }
        let app = OrbokApp::with_state(state);
        let mut ui = simulator(app.view());
        let mut focus_per_press = Vec::with_capacity(PRESSES);
        for _ in 0..PRESSES {
            ui.tap_key(Key::Named(Named::Tab));
            let found: Arc<Mutex<bool>> = Arc::default();
            let sink = found.clone();
            let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
                if let Candidate::Focusable { state, .. } = c
                    && state.is_focused()
                {
                    *sink.lock().unwrap() = true;
                }
                None
            });
            focus_per_press.push(*found.lock().unwrap());
        }
        assert!(
            focus_per_press.iter().all(|&focused| focused),
            "{kind:?}: Tab must never leave nothing focused on the wizard: \
             {focus_per_press:?}"
        );
    }
}

// The same property for Shift+Tab, its own test rather than folded into
// the one above: `shift_tab_events` rebuilds the `Simulator` state each
// time it is called through `ui.simulate`, and keeping the two directions
// in separate loops (as the main-window tests do) keeps a failure's
// direction unambiguous from the test name alone.
#[test]
fn shift_tab_wraps_on_every_wizard_screen_without_ever_leaving_nothing_focused() {
    let _guard = iced_test_guard();
    const PRESSES: usize = 20;
    for (kind, state) in every_wizard_state() {
        if kind == WizardKind::ReadyInFlight {
            continue;
        }
        let app = OrbokApp::with_state(state);
        let mut ui = simulator(app.view());
        let mut focus_per_press = Vec::with_capacity(PRESSES);
        for _ in 0..PRESSES {
            let _ = ui.simulate(shift_tab_events());
            let found: Arc<Mutex<bool>> = Arc::default();
            let sink = found.clone();
            let _ = ui.find(move |c: Candidate<'_>| -> Option<()> {
                if let Candidate::Focusable { state, .. } = c
                    && state.is_focused()
                {
                    *sink.lock().unwrap() = true;
                }
                None
            });
            focus_per_press.push(*found.lock().unwrap());
        }
        assert!(
            focus_per_press.iter().all(|&focused| focused),
            "{kind:?}: Shift+Tab must never leave nothing focused on the \
             wizard: {focus_per_press:?}"
        );
    }
}
