//! Pure application controller for RFC-050 model lifecycle messages.

use orbok_models::SearchCapability;
use orbok_ui::state::{
    AppState, Message, ModelDeliveryFailure, ModelPersistenceResult, ModelPersistenceState,
    ModelProvenance, PersistenceAttemptId, ReadyId, WizardFileCheck, WizardState,
};
use orbok_workers::VerifyOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModelFlowEffect {
    None,
    StartManagedDownload,
    /// Task 025 §4.1: signal the cooperative cancellation flag for the
    /// in-flight download. Does not itself change any UI state --
    /// `Message::CancelDownloadInProgress`'s own reducer arm already set
    /// `cancelling`.
    CancelManagedDownload,
    PersistReady {
        ready_id: ReadyId,
        persistence_attempt_id: PersistenceAttemptId,
        model_dir: String,
        provenance: ModelProvenance,
    },
    /// Task 055 §1(c): the model choice is saved; resolve it for search and
    /// tell the indexing host, then report `ModelActivationCompleted`.
    ActivateModel {
        ready_id: ReadyId,
        persistence_attempt_id: PersistenceAttemptId,
    },
}

/// Apply a model-lifecycle message. `None` means the message is not owned by
/// this controller; `Some(ModelFlowEffect::None)` means it was handled without
/// backend work.
pub(crate) fn reduce(state: &mut AppState, message: &Message) -> Option<ModelFlowEffect> {
    match message {
        Message::ConfirmModelDownload => {
            let Some(WizardState::DownloadConsent {
                presentation,
                return_to,
            }) = state.wizard.clone()
            else {
                return Some(ModelFlowEffect::None);
            };
            let Some(reserved_ready_id) = state.model_flow_ids.allocate_ready() else {
                tracing::error!("model Ready identity space exhausted");
                state.wizard = Some(WizardState::DownloadFailed {
                    presentation,
                    return_to,
                    failure: ModelDeliveryFailure::InternalState,
                });
                return Some(ModelFlowEffect::None);
            };
            state.wizard = Some(WizardState::Downloading {
                reserved_ready_id,
                dest_dir: presentation.destination.clone(),
                presentation,
                return_to,
                current_artifact: None,
                bytes: 0,
                total: 0,
                files_done: 0,
                files_total: 0,
                cancelling: false,
            });
            Some(ModelFlowEffect::StartManagedDownload)
        }
        // Task 025 §4.1: ask the worker to stop, but stay in `Downloading`
        // (marked `cancelling`) until its terminal message actually
        // arrives -- see the field's own doc comment for why. A repeat
        // press while already cancelling is a no-op rather than a second
        // effect, since the flag is idempotent and there's nothing new to
        // signal.
        Message::CancelDownloadInProgress => {
            let Some(WizardState::Downloading { cancelling, .. }) = state.wizard.as_mut() else {
                return Some(ModelFlowEffect::None);
            };
            if *cancelling {
                return Some(ModelFlowEffect::None);
            }
            *cancelling = true;
            Some(ModelFlowEffect::CancelManagedDownload)
        }
        Message::WizardChecked {
            model_dir,
            checks,
            all_ok,
        } => {
            if *all_ok {
                if let Some(ready_id) = state.model_flow_ids.allocate_ready() {
                    state.wizard = Some(WizardState::Ready {
                        ready_id,
                        model_dir: model_dir.clone(),
                        provenance: ModelProvenance::UserSupplied,
                        persistence: ModelPersistenceState::Idle,
                    });
                } else {
                    tracing::error!("model Ready identity space exhausted");
                    state.wizard = Some(WizardState::Checked {
                        model_dir: model_dir.clone(),
                        checks: checks.clone(),
                        all_ok: true,
                    });
                }
            } else {
                state.wizard = Some(WizardState::Checked {
                    model_dir: model_dir.clone(),
                    checks: checks.clone(),
                    all_ok: false,
                });
            }
            Some(ModelFlowEffect::None)
        }
        Message::WizardAccept => Some(begin_persistence(state)),
        Message::ModelPersistenceCompleted {
            ready_id,
            persistence_attempt_id,
            model_dir,
            provenance,
            result,
        } => Some(apply_persistence_result(
            state,
            *ready_id,
            *persistence_attempt_id,
            model_dir,
            *provenance,
            *result,
        )),
        Message::WizardRetryModelLoad => Some(retry_activation(state)),
        Message::ModelActivationCompleted {
            ready_id,
            persistence_attempt_id,
            activated,
        } => {
            apply_activation_result(state, *ready_id, *persistence_attempt_id, *activated);
            Some(ModelFlowEffect::None)
        }
        Message::DownloadFileProgress {
            artifact,
            bytes,
            total,
            files_done,
            files_total,
        } => {
            if let Some(WizardState::Downloading {
                current_artifact,
                bytes: current_bytes,
                total: current_total,
                files_done: current_files_done,
                files_total: current_files_total,
                ..
            }) = state.wizard.as_mut()
            {
                *current_artifact = Some(*artifact);
                *current_bytes = *bytes;
                *current_total = *total;
                *current_files_done = *files_done;
                *current_files_total = *files_total;
            }
            Some(ModelFlowEffect::None)
        }
        Message::DownloadAllComplete { dest_dir } => {
            let prior = state.wizard.take();
            match prior {
                Some(WizardState::Downloading {
                    reserved_ready_id, ..
                }) => {
                    state.wizard = Some(WizardState::Ready {
                        ready_id: reserved_ready_id,
                        model_dir: dest_dir.clone(),
                        provenance: ModelProvenance::AppManaged,
                        persistence: ModelPersistenceState::Idle,
                    });
                }
                other => state.wizard = other,
            }
            Some(ModelFlowEffect::None)
        }
        Message::DownloadFailed(failure) => {
            let prior = state.wizard.take();
            state.wizard = match prior {
                // A cancellation was requested: whatever the worker's
                // actual terminal error was (Cancelled, or a genuine
                // failure that happened to land in the same window),
                // honor the user's request rather than show a "download
                // failed" page for something they asked to stop.
                Some(WizardState::Downloading {
                    presentation,
                    return_to,
                    cancelling: true,
                    ..
                }) => Some(WizardState::DownloadConsent {
                    presentation,
                    return_to,
                }),
                Some(WizardState::Downloading {
                    presentation,
                    return_to,
                    ..
                }) => Some(WizardState::DownloadFailed {
                    presentation,
                    return_to,
                    failure: *failure,
                }),
                other => other,
            };
            Some(ModelFlowEffect::None)
        }
        Message::RetryModelDownload => {
            let prior = state.wizard.take();
            state.wizard = match prior {
                Some(WizardState::DownloadFailed {
                    presentation,
                    return_to,
                    ..
                }) => Some(WizardState::DownloadConsent {
                    presentation,
                    return_to,
                }),
                other => other,
            };
            Some(ModelFlowEffect::None)
        }
        _ => None,
    }
}

/// Task 063: a managed download whose model store cannot be opened at start.
/// By then `reduce` has already moved the wizard to `Downloading`, and no
/// progress will ever arrive, so this is a failed download: it lands on the
/// existing `DownloadFailed` page with its store-unavailable copy, retry,
/// skip and Escape. `main.rs` dispatches it with `Task::done` so it passes
/// through `reduce` like a real delivery failure -- `app.update` reaches only
/// `AppState::update`, which does not own it.
pub(crate) fn download_could_not_start() -> Message {
    Message::DownloadFailed(ModelDeliveryFailure::StoreUnavailable)
}

fn begin_persistence(state: &mut AppState) -> ModelFlowEffect {
    let Some(WizardState::Ready {
        ready_id,
        model_dir,
        provenance,
        persistence,
    }) = state.wizard.as_ref()
    else {
        return ModelFlowEffect::None;
    };
    if matches!(persistence, ModelPersistenceState::InFlight(_)) {
        return ModelFlowEffect::None;
    }
    let (ready_id, model_dir, provenance) = (*ready_id, model_dir.clone(), *provenance);
    let Some(persistence_attempt_id) = state.model_flow_ids.allocate_persistence_attempt() else {
        tracing::error!("model persistence identity space exhausted");
        if let Some(WizardState::Ready { persistence, .. }) = state.wizard.as_mut() {
            *persistence = ModelPersistenceState::Failed;
        }
        return ModelFlowEffect::None;
    };
    if let Some(WizardState::Ready { persistence, .. }) = state.wizard.as_mut() {
        *persistence = ModelPersistenceState::InFlight(persistence_attempt_id);
    }
    ModelFlowEffect::PersistReady {
        ready_id,
        persistence_attempt_id,
        model_dir,
        provenance,
    }
}

fn apply_persistence_result(
    state: &mut AppState,
    ready_id: ReadyId,
    persistence_attempt_id: PersistenceAttemptId,
    model_dir: &str,
    provenance: ModelProvenance,
    result: ModelPersistenceResult,
) -> ModelFlowEffect {
    let matches_active = matches!(
        state.wizard.as_ref(),
        Some(WizardState::Ready {
            ready_id: active_ready,
            model_dir: active_dir,
            provenance: active_provenance,
            persistence: ModelPersistenceState::InFlight(active_attempt),
        }) if *active_ready == ready_id
            && *active_attempt == persistence_attempt_id
            && active_dir == model_dir
            && *active_provenance == provenance
    );
    if !matches_active {
        return ModelFlowEffect::None;
    }
    match result {
        // Task 055 §1(c): saved is not yet usable. This used to set
        // `capability = Hybrid` here, while search still held no model --
        // the half-second in which Conceptual, enabled by `Hybrid` since
        // Task 053, returned nothing. The wizard stays in-flight until
        // `ModelActivationCompleted` reports that search holds the model.
        ModelPersistenceResult::Saved => ModelFlowEffect::ActivateModel {
            ready_id,
            persistence_attempt_id,
        },
        ModelPersistenceResult::Failed => {
            if let Some(WizardState::Ready { persistence, .. }) = state.wizard.as_mut() {
                *persistence = ModelPersistenceState::Failed;
            }
            ModelFlowEffect::None
        }
    }
}

/// Task 057: "Try again" on the load-failed step. The choice is already
/// saved, so this re-runs activation only -- the same `ActivateModel` effect
/// a completed save produces, under the same correlation.
fn retry_activation(state: &mut AppState) -> ModelFlowEffect {
    let Some(WizardState::Ready {
        ready_id,
        persistence,
        ..
    }) = state.wizard.as_mut()
    else {
        return ModelFlowEffect::None;
    };
    let ModelPersistenceState::LoadFailed(persistence_attempt_id) = *persistence else {
        return ModelFlowEffect::None;
    };
    *persistence = ModelPersistenceState::InFlight(persistence_attempt_id);
    ModelFlowEffect::ActivateModel {
        ready_id: *ready_id,
        persistence_attempt_id,
    }
}

/// Task 055 §1(c): the one place `capability` becomes `Hybrid` during a
/// session, reached only after the search handle holds the new model. A
/// model that could not be resolved leaves `KeywordOnly` and moves the wizard
/// to its load-failed step (Task 057) -- not the save-failed one, because the
/// choice was saved.
fn apply_activation_result(
    state: &mut AppState,
    ready_id: ReadyId,
    persistence_attempt_id: PersistenceAttemptId,
    activated: bool,
) {
    let Some(WizardState::Ready {
        ready_id: active_ready,
        provenance,
        persistence,
        ..
    }) = state.wizard.as_mut()
    else {
        return;
    };
    if *active_ready != ready_id
        || *persistence != ModelPersistenceState::InFlight(persistence_attempt_id)
    {
        return;
    }
    if activated {
        state.active_model_provenance = Some(*provenance);
        state.capability = SearchCapability::Hybrid;
        state.wizard = None;
        state.wizard_path_input.clear();
    } else {
        *persistence = ModelPersistenceState::LoadFailed(persistence_attempt_id);
    }
}

pub(crate) struct StartupProjection {
    pub capability: SearchCapability,
    pub wizard: Option<WizardState>,
    pub active_provenance: Option<ModelProvenance>,
}

pub(crate) fn project_startup(
    outcome: VerifyOutcome,
    resolved_provenance: Option<ModelProvenance>,
) -> StartupProjection {
    match outcome {
        VerifyOutcome::Ready => StartupProjection {
            capability: SearchCapability::Hybrid,
            wizard: None,
            active_provenance: resolved_provenance,
        },
        VerifyOutcome::NotConfigured => StartupProjection {
            capability: SearchCapability::KeywordOnly,
            wizard: Some(WizardState::NotConfigured),
            active_provenance: None,
        },
        VerifyOutcome::FilesInvalid { model_dir, issues } => {
            let checks = orbok_workers::model_verifier::REQUIRED_MODEL_FILES
                .iter()
                .map(|relative_path| WizardFileCheck {
                    relative_path: (*relative_path).to_string(),
                    found: !issues
                        .iter()
                        .any(|issue| issue.relative_path == *relative_path),
                    size_mb: None,
                })
                .collect();
            StartupProjection {
                capability: SearchCapability::KeywordOnly,
                wizard: Some(WizardState::FileMissing {
                    previous_dir: model_dir,
                    checks,
                }),
                active_provenance: None,
            }
        }
    }
}

pub(crate) trait ModelPreferenceStore {
    fn accept_user_supplied(&self, model_dir: &str) -> Result<(), ()>;
    fn accept_app_managed(&self) -> Result<(), ()>;
}

struct ProductionModelPreferenceStore {
    runtime: orbok::runtime_context::RuntimeContext,
}

impl ModelPreferenceStore for ProductionModelPreferenceStore {
    fn accept_user_supplied(&self, model_dir: &str) -> Result<(), ()> {
        crate::bootstrap::persist_model_dir(&self.runtime, model_dir).map_err(|error| {
            tracing::error!(category = "settings", %error, "failed to save model preference");
        })
    }

    fn accept_app_managed(&self) -> Result<(), ()> {
        crate::bootstrap::remove_managed_model_dir_setting(&self.runtime).map_err(|error| {
            tracing::error!(category = "settings", %error, "failed to save model preference");
        })
    }
}

pub(crate) fn execute_production_persistence(
    effect: ModelFlowEffect,
    runtime: &orbok::runtime_context::RuntimeContext,
) -> Option<Message> {
    let store = ProductionModelPreferenceStore {
        runtime: runtime.clone(),
    };
    execute_persistence(&store, effect)
}

fn execute_persistence(
    store: &impl ModelPreferenceStore,
    effect: ModelFlowEffect,
) -> Option<Message> {
    let ModelFlowEffect::PersistReady {
        ready_id,
        persistence_attempt_id,
        model_dir,
        provenance,
    } = effect
    else {
        return None;
    };
    let saved = match provenance {
        ModelProvenance::UserSupplied => store.accept_user_supplied(&model_dir),
        ModelProvenance::AppManaged => store.accept_app_managed(),
    };
    Some(Message::ModelPersistenceCompleted {
        ready_id,
        persistence_attempt_id,
        model_dir,
        provenance,
        result: if saved.is_ok() {
            ModelPersistenceResult::Saved
        } else {
            ModelPersistenceResult::Failed
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::{SinkExt as _, StreamExt as _};
    use orbok_models::ManagedGenerationId;
    use orbok_ui::{ModelConsentReturn, ModelDownloadConsent};
    use orbok_workers::{ModelDeliveryError, ModelDeliveryEvent, ModelDeliveryOutcome};
    use std::cell::RefCell;

    fn consent_state() -> AppState {
        AppState {
            wizard: Some(WizardState::DownloadConsent {
                presentation: ModelDownloadConsent::trusted_default("/managed/models".into()),
                return_to: ModelConsentReturn::NotConfigured,
            }),
            ..AppState::default()
        }
    }

    /// Apply `message` the way `main.rs`'s `update` does: `model_flow::reduce`
    /// first, and the plain state update when it does not own the message.
    fn apply_as_main_does(state: &mut AppState, message: &Message) {
        if reduce(state, message).is_none() {
            state.update(message);
        }
    }

    /// Task 063 §3 test 1: a download whose model store is unavailable at
    /// start leaves Downloading for the DownloadFailed page.
    #[test]
    fn a_download_that_cannot_start_shows_the_failed_page() {
        let mut state = consent_state();
        assert_eq!(
            reduce(&mut state, &Message::ConfirmModelDownload),
            Some(ModelFlowEffect::StartManagedDownload)
        );
        assert_eq!(
            state.wizard.as_ref().map(WizardState::kind),
            Some(orbok_ui::state::WizardKind::Downloading)
        );
        apply_as_main_does(&mut state, &download_could_not_start());
        assert!(
            matches!(
                state.wizard,
                Some(WizardState::DownloadFailed {
                    failure: ModelDeliveryFailure::StoreUnavailable,
                    ..
                })
            ),
            "a download that cannot start must not stay Downloading, got {:?}",
            state.wizard.as_ref().map(WizardState::kind)
        );
    }

    /// The failed page reached from a download that could not start.
    fn start_failed_state() -> AppState {
        let mut state = consent_state();
        reduce(&mut state, &Message::ConfirmModelDownload);
        apply_as_main_does(&mut state, &download_could_not_start());
        state
    }

    /// Task 063 §3 test 2: the failed page's ways out work. Escape leaves the
    /// wizard as the existing DownloadFailed skip does; retry returns to the
    /// consent page (it never starts work by itself --
    /// `delivery_failure_retains_consent_and_retry_never_starts_work`), and
    /// confirming there starts the download again.
    #[test]
    fn a_download_that_could_not_start_can_be_left_or_retried() {
        let mut state = start_failed_state();
        apply_as_main_does(&mut state, &Message::DismissOverlay);
        assert!(state.wizard.is_none(), "Escape leaves the failed page");
        assert_eq!(state.capability, SearchCapability::KeywordOnly);

        let mut state = start_failed_state();
        assert_eq!(
            reduce(&mut state, &Message::RetryModelDownload),
            Some(ModelFlowEffect::None)
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::DownloadConsent { .. })
        ));
        assert_eq!(
            reduce(&mut state, &Message::ConfirmModelDownload),
            Some(ModelFlowEffect::StartManagedDownload),
            "a store that became available can start again"
        );
    }

    #[test]
    fn confirmation_is_synchronous_and_duplicate_safe() {
        let mut state = consent_state();
        assert_eq!(
            reduce(&mut state, &Message::ConfirmModelDownload),
            Some(ModelFlowEffect::StartManagedDownload)
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::Downloading { .. })
        ));
        assert_eq!(
            reduce(&mut state, &Message::ConfirmModelDownload),
            Some(ModelFlowEffect::None)
        );
    }

    // Task 163 §2: `network_start_requires_the_explicit_consent_state`
    // (the pre-rewrite design's version of this test) was removed when
    // this controller replaced it in d4e958b and never replaced in turn.
    // `confirmation_is_synchronous_and_duplicate_safe` above only proves
    // the *consent* screen is idempotent; nothing proved that every other
    // screen refuses the message outright. One case per real
    // `WizardState` variant that is not `DownloadConsent`, plus no wizard
    // open at all.
    #[test]
    fn confirm_model_download_only_starts_from_the_open_consent_screen() {
        fn assert_refused(label: &str, mut state: AppState) {
            let before = state.wizard.clone();
            assert_eq!(
                reduce(&mut state, &Message::ConfirmModelDownload),
                Some(ModelFlowEffect::None),
                "{label}: must not start a download"
            );
            assert_eq!(
                state.wizard, before,
                "{label}: wizard state must be untouched"
            );
        }

        assert_refused("no wizard open", AppState::default());

        assert_refused(
            "NotConfigured",
            AppState {
                wizard: Some(WizardState::NotConfigured),
                ..AppState::default()
            },
        );

        assert_refused(
            "FileMissing",
            AppState {
                wizard: Some(WizardState::FileMissing {
                    previous_dir: "/old/model".into(),
                    checks: Vec::new(),
                }),
                ..AppState::default()
            },
        );

        assert_refused(
            "Checked",
            AppState {
                wizard: Some(WizardState::Checked {
                    model_dir: "/user/model".into(),
                    checks: Vec::new(),
                    all_ok: false,
                }),
                ..AppState::default()
            },
        );

        assert_refused("Ready", ready_state());

        let mut downloading = consent_state();
        reduce(&mut downloading, &Message::ConfirmModelDownload);
        assert!(matches!(
            downloading.wizard,
            Some(WizardState::Downloading { .. })
        ));
        assert_refused("Downloading", downloading);

        assert_refused(
            "DownloadFailed",
            AppState {
                wizard: Some(WizardState::DownloadFailed {
                    presentation: ModelDownloadConsent::trusted_default("/managed/models".into()),
                    return_to: ModelConsentReturn::NotConfigured,
                    failure: ModelDeliveryFailure::Connection,
                }),
                ..AppState::default()
            },
        );
    }

    // Task 025 §4.1/§4.5: cancelling marks the state without leaving
    // `Downloading` yet (see `WizardState::Downloading::cancelling`'s doc
    // comment for why staying put matters), and asks for the real effect
    // exactly once even under a repeat press.
    #[test]
    fn cancelling_a_download_marks_it_and_signals_the_flag_once() {
        let mut state = consent_state();
        reduce(&mut state, &Message::ConfirmModelDownload);
        assert_eq!(
            reduce(&mut state, &Message::CancelDownloadInProgress),
            Some(ModelFlowEffect::CancelManagedDownload)
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::Downloading {
                cancelling: true,
                ..
            })
        ));
        assert_eq!(
            reduce(&mut state, &Message::CancelDownloadInProgress),
            Some(ModelFlowEffect::None),
            "a repeat press while already cancelling must not signal again"
        );
    }

    // Task 027 §3.1/§4: Escape's actual consequence on the Downloading
    // page, through the real chain -- `key_to_message` then
    // `model_flow::reduce`, exactly what `crates/app/src/main.rs`'s
    // subscription and update closure do for every real key press.
    // `orbok_ui`'s own `keyboard_reachability.rs` can only drive
    // `key_to_message` → `AppState::update`, since it has no access to
    // this crate's `model_flow::reduce` -- and `AppState::update` alone
    // does *not* handle `CancelDownloadInProgress` (it is a no-op there
    // by design; see `state.rs`'s own comment on that arm), so proving
    // this message's actual consequence has to live here, where the
    // reducer that owns it does.
    #[test]
    fn escape_on_downloading_requests_cancellation_through_the_real_chain() {
        let mut state = consent_state();
        reduce(&mut state, &Message::ConfirmModelDownload);
        assert!(matches!(
            state.wizard,
            Some(WizardState::Downloading {
                cancelling: false,
                ..
            })
        ));

        let ctx = orbok_ui::KeyboardContext {
            text_input_focused: false,
            active_view: orbok_ui::state::ViewId::Search,
            confirm_reset: false,
            confirm_clear_history: false,
            confirm_delete_keyword_index: false,
            confirm_delete_vector_index: false,
            confirm_add_sensitive_folder: false,
            confirm_narrow_folder: false,
            wizard_kind: state.wizard.as_ref().map(WizardState::kind),
            selected_source_id: None,
            selected_result: None,
            confirm_remove_source: false,
        };
        let message = orbok_ui::key_to_message(
            &iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::default(),
            &ctx,
        )
        .expect("Escape on the Downloading page must map to a Message");

        assert_eq!(
            reduce(&mut state, &message),
            Some(ModelFlowEffect::CancelManagedDownload),
            "Escape's Message must reach the same effect the Cancel button does"
        );
        assert!(
            matches!(
                state.wizard,
                Some(WizardState::Downloading {
                    cancelling: true,
                    ..
                })
            ),
            "cancellation must actually be recorded, not just the right effect returned"
        );
    }

    #[test]
    fn cancel_in_progress_outside_downloading_is_defensive() {
        let mut state = consent_state();
        assert_eq!(
            reduce(&mut state, &Message::CancelDownloadInProgress),
            Some(ModelFlowEffect::None)
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::DownloadConsent { .. })
        ));
    }

    // Task 025 §4.5: the eventual terminal message for a cancelled
    // download must land back on `DownloadConsent` (actionable -- the
    // reviewed offer is still there to retry), never on `DownloadFailed`
    // (which would misreport a cancellation the user asked for as an
    // error), regardless of which `ModelDeliveryFailure` the worker
    // actually produced.
    #[test]
    fn cancelled_downloads_terminal_message_returns_to_consent_not_failed() {
        let mut state = consent_state();
        reduce(&mut state, &Message::ConfirmModelDownload);
        reduce(&mut state, &Message::CancelDownloadInProgress);

        reduce(
            &mut state,
            &Message::DownloadFailed(ModelDeliveryFailure::Connection),
        );

        assert!(
            matches!(state.wizard, Some(WizardState::DownloadConsent { .. })),
            "a failure arriving after cancellation was requested must still \
             land on DownloadConsent, not DownloadFailed"
        );
    }

    #[test]
    fn wizard_accept_outside_ready_is_defensive() {
        let mut state = AppState {
            wizard: Some(WizardState::NotConfigured),
            ..AppState::default()
        };
        assert_eq!(
            reduce(&mut state, &Message::WizardAccept),
            Some(ModelFlowEffect::None)
        );
        assert_eq!(state.capability, SearchCapability::KeywordOnly);
        assert_eq!(state.wizard, Some(WizardState::NotConfigured));
    }

    fn ready_state() -> AppState {
        let mut state = AppState::default();
        reduce(
            &mut state,
            &Message::WizardChecked {
                model_dir: "/user/model".into(),
                checks: Vec::new(),
                all_ok: true,
            },
        );
        state
    }

    fn persistence_effect(state: &mut AppState) -> ModelFlowEffect {
        reduce(state, &Message::WizardAccept).unwrap()
    }

    fn worker_outcome(path: &str) -> ModelDeliveryOutcome {
        ModelDeliveryOutcome {
            generation_id: ManagedGenerationId::generate(),
            generation_dir: path.into(),
        }
    }

    #[tokio::test]
    async fn compiled_adapter_controller_and_executor_complete_managed_success() {
        let mut state = consent_state();
        assert_eq!(
            reduce(&mut state, &Message::ConfirmModelDownload),
            Some(ModelFlowEffect::StartManagedDownload)
        );
        let reserved_ready_id = match state.wizard.as_ref() {
            Some(WizardState::Downloading {
                reserved_ready_id, ..
            }) => *reserved_ready_id,
            other => panic!("expected Downloading, got {other:?}"),
        };

        let (ui_tx, mut ui_rx) = futures::channel::mpsc::channel(8);
        crate::download::run_with_installer(ui_tx, |mut events| {
            Box::pin(async move {
                events
                    .send(ModelDeliveryEvent::FileProgress {
                        logical_name: "tokenizer",
                        bytes: 5,
                        total: 10,
                        files_done: 0,
                        files_total: 2,
                    })
                    .await
                    .unwrap();
                Ok(worker_outcome("/managed/generation"))
            })
        })
        .await;
        ui_rx.close();
        let messages: Vec<_> = ui_rx.collect().await;
        assert_eq!(messages.len(), 2);

        assert!(matches!(messages[0], Message::DownloadFileProgress { .. }));
        reduce(&mut state, &messages[0]);
        assert!(
            matches!(state.wizard.as_ref(), Some(WizardState::Downloading { .. })),
            "progress must not create Ready"
        );

        assert!(matches!(messages[1], Message::DownloadAllComplete { .. }));
        reduce(&mut state, &messages[1]);
        assert!(matches!(
            state.wizard.as_ref(),
            Some(WizardState::Ready {
                ready_id,
                provenance: ModelProvenance::AppManaged,
                persistence: ModelPersistenceState::Idle,
                ..
            }) if *ready_id == reserved_ready_id
        ));

        let persistence = persistence_effect(&mut state);
        assert!(matches!(
            persistence,
            ModelFlowEffect::PersistReady {
                ready_id,
                provenance: ModelProvenance::AppManaged,
                ..
            } if ready_id == reserved_ready_id
        ));
        let store = RecordingStore(RefCell::new(Vec::new()));
        let completion = execute_persistence(&store, persistence).unwrap();
        let activation = reduce(&mut state, &completion);

        assert_eq!(store.0.borrow().as_slice(), ["managed"]);
        // Task 055 §1(c): saved, then activated for search, then Hybrid.
        assert_eq!(state.capability, SearchCapability::KeywordOnly);
        let Some(ModelFlowEffect::ActivateModel {
            ready_id,
            persistence_attempt_id,
        }) = activation
        else {
            panic!("a saved model must be activated, got {activation:?}")
        };
        reduce(
            &mut state,
            &Message::ModelActivationCompleted {
                ready_id,
                persistence_attempt_id,
                activated: true,
            },
        );
        assert_eq!(state.capability, SearchCapability::Hybrid);
        assert_eq!(
            state.active_model_provenance,
            Some(ModelProvenance::AppManaged)
        );
        assert!(state.wizard.is_none());
    }

    #[tokio::test]
    async fn compiled_adapter_failure_never_creates_ready() {
        let mut state = consent_state();
        reduce(&mut state, &Message::ConfirmModelDownload);
        let (ui_tx, mut ui_rx) = futures::channel::mpsc::channel(2);
        crate::download::run_with_installer(ui_tx, |_events| {
            Box::pin(async { Err(ModelDeliveryError::Network) })
        })
        .await;
        ui_rx.close();
        let messages: Vec<_> = ui_rx.collect().await;
        assert_eq!(messages.len(), 1);
        assert!(matches!(
            messages[0],
            Message::DownloadFailed(ModelDeliveryFailure::Connection)
        ));
        reduce(&mut state, &messages[0]);
        assert!(matches!(
            state.wizard,
            Some(WizardState::DownloadFailed {
                failure: ModelDeliveryFailure::Connection,
                ..
            })
        ));
    }

    #[test]
    fn persistence_requires_an_exact_correlated_completion() {
        let mut state = ready_state();
        let effect = persistence_effect(&mut state);
        let ModelFlowEffect::PersistReady {
            ready_id,
            persistence_attempt_id,
            model_dir,
            provenance,
        } = effect
        else {
            panic!("expected persistence effect")
        };
        let wrong_attempt = state
            .model_flow_ids
            .allocate_persistence_attempt()
            .expect("a distinct test attempt");
        let wrong_ready = state
            .model_flow_ids
            .allocate_ready()
            .expect("a distinct test Ready identity");

        for message in [
            Message::ModelPersistenceCompleted {
                ready_id: wrong_ready,
                persistence_attempt_id,
                model_dir: model_dir.clone(),
                provenance,
                result: ModelPersistenceResult::Saved,
            },
            Message::ModelPersistenceCompleted {
                ready_id,
                persistence_attempt_id: wrong_attempt,
                model_dir: model_dir.clone(),
                provenance,
                result: ModelPersistenceResult::Saved,
            },
            Message::ModelPersistenceCompleted {
                ready_id,
                persistence_attempt_id,
                model_dir: "/wrong".into(),
                provenance,
                result: ModelPersistenceResult::Saved,
            },
            Message::ModelPersistenceCompleted {
                ready_id,
                persistence_attempt_id,
                model_dir: model_dir.clone(),
                provenance: ModelProvenance::AppManaged,
                result: ModelPersistenceResult::Saved,
            },
        ] {
            reduce(&mut state, &message);
            assert!(matches!(state.wizard, Some(WizardState::Ready { .. })));
            assert_eq!(state.capability, SearchCapability::KeywordOnly);
        }

        // Task 055 §2 test 4: saved is not usable yet -- capability stays
        // `KeywordOnly` and the wizard stays in flight until search holds
        // the model.
        assert_eq!(
            reduce(
                &mut state,
                &Message::ModelPersistenceCompleted {
                    ready_id,
                    persistence_attempt_id,
                    model_dir,
                    provenance,
                    result: ModelPersistenceResult::Saved,
                },
            ),
            Some(ModelFlowEffect::ActivateModel {
                ready_id,
                persistence_attempt_id,
            })
        );
        assert_eq!(
            state.capability,
            SearchCapability::KeywordOnly,
            "capability must not read Hybrid while search has no model"
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::Ready {
                persistence: ModelPersistenceState::InFlight(_),
                ..
            })
        ));
        reduce(
            &mut state,
            &Message::ModelActivationCompleted {
                ready_id: wrong_ready,
                persistence_attempt_id,
                activated: true,
            },
        );
        assert_eq!(state.capability, SearchCapability::KeywordOnly);
        reduce(
            &mut state,
            &Message::ModelActivationCompleted {
                ready_id,
                persistence_attempt_id,
                activated: true,
            },
        );
        assert!(state.wizard.is_none());
        assert_eq!(state.capability, SearchCapability::Hybrid);
        assert_eq!(state.active_model_provenance, Some(provenance));
        reduce(
            &mut state,
            &Message::ModelPersistenceCompleted {
                ready_id,
                persistence_attempt_id,
                model_dir: "/user/model".into(),
                provenance,
                result: ModelPersistenceResult::Saved,
            },
        );
        assert!(state.wizard.is_none(), "duplicate completion is a no-op");
    }

    /// Task 055 §1(c) / Task 057 §3 tests 1-2: a saved model that cannot be
    /// resolved for search leaves `KeywordOnly`, moves the wizard to the
    /// load-failed step (not the save-failed one), and "Try again" there
    /// re-runs activation under the same correlation -- never persistence.
    #[test]
    fn a_saved_model_that_cannot_be_activated_stays_keyword_only() {
        let mut state = ready_state();
        let ModelFlowEffect::PersistReady {
            ready_id,
            persistence_attempt_id,
            model_dir,
            provenance,
        } = persistence_effect(&mut state)
        else {
            panic!("expected persistence effect")
        };
        reduce(
            &mut state,
            &Message::ModelPersistenceCompleted {
                ready_id,
                persistence_attempt_id,
                model_dir,
                provenance,
                result: ModelPersistenceResult::Saved,
            },
        );
        reduce(
            &mut state,
            &Message::ModelActivationCompleted {
                ready_id,
                persistence_attempt_id,
                activated: false,
            },
        );
        assert_eq!(state.capability, SearchCapability::KeywordOnly);
        assert_eq!(
            state.wizard.as_ref().map(WizardState::kind),
            Some(orbok_ui::state::WizardKind::ReadyLoadFailed),
            "a saved model that failed to load is not a failed save"
        );

        assert_eq!(
            reduce(&mut state, &Message::WizardRetryModelLoad),
            Some(ModelFlowEffect::ActivateModel {
                ready_id,
                persistence_attempt_id,
            }),
            "Try again re-runs activation, not persistence"
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::Ready {
                persistence: ModelPersistenceState::InFlight(attempt),
                ..
            }) if attempt == persistence_attempt_id
        ));
        reduce(
            &mut state,
            &Message::ModelActivationCompleted {
                ready_id,
                persistence_attempt_id,
                activated: true,
            },
        );
        assert_eq!(state.capability, SearchCapability::Hybrid);
        assert_eq!(
            reduce(&mut state, &Message::WizardRetryModelLoad),
            Some(ModelFlowEffect::None),
            "outside the load-failed step, Try again does nothing"
        );
    }

    #[test]
    fn duplicate_accept_during_persistence_emits_no_second_write() {
        let mut state = ready_state();
        assert!(matches!(
            persistence_effect(&mut state),
            ModelFlowEffect::PersistReady { .. }
        ));
        assert_eq!(
            persistence_effect(&mut state),
            ModelFlowEffect::None,
            "an in-flight write must not be duplicated"
        );
    }

    #[test]
    fn failed_persistence_retries_with_a_fresh_attempt_without_downloading() {
        let mut state = ready_state();
        let first = persistence_effect(&mut state);
        let completion = execute_persistence(&FailingStore, first.clone()).unwrap();
        reduce(&mut state, &completion);
        assert!(matches!(
            state.wizard,
            Some(WizardState::Ready {
                persistence: ModelPersistenceState::Failed,
                ..
            })
        ));

        let second = persistence_effect(&mut state);
        let (
            ModelFlowEffect::PersistReady {
                persistence_attempt_id: first_id,
                ..
            },
            ModelFlowEffect::PersistReady {
                persistence_attempt_id: second_id,
                ..
            },
        ) = (first, second)
        else {
            panic!("expected persistence effects")
        };
        assert_ne!(first_id, second_id);
    }

    #[test]
    fn delivery_failure_retains_consent_and_retry_never_starts_work() {
        let mut state = consent_state();
        reduce(&mut state, &Message::ConfirmModelDownload);
        reduce(
            &mut state,
            &Message::DownloadFailed(ModelDeliveryFailure::Connection),
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::DownloadFailed {
                failure: ModelDeliveryFailure::Connection,
                ..
            })
        ));
        assert_eq!(
            reduce(&mut state, &Message::RetryModelDownload),
            Some(ModelFlowEffect::None)
        );
        assert!(matches!(
            state.wizard,
            Some(WizardState::DownloadConsent { .. })
        ));
    }

    struct FailingStore;

    impl ModelPreferenceStore for FailingStore {
        fn accept_user_supplied(&self, _model_dir: &str) -> Result<(), ()> {
            Err(())
        }

        fn accept_app_managed(&self) -> Result<(), ()> {
            Err(())
        }
    }

    struct RecordingStore(RefCell<Vec<String>>);

    impl ModelPreferenceStore for RecordingStore {
        fn accept_user_supplied(&self, model_dir: &str) -> Result<(), ()> {
            self.0.borrow_mut().push(model_dir.to_string());
            Ok(())
        }

        fn accept_app_managed(&self) -> Result<(), ()> {
            self.0.borrow_mut().push("managed".into());
            Ok(())
        }
    }

    #[test]
    fn executor_echoes_the_exact_effect_identity() {
        let mut state = ready_state();
        let effect = persistence_effect(&mut state);
        let store = RecordingStore(RefCell::new(Vec::new()));
        let completion = execute_persistence(&store, effect.clone()).unwrap();
        let ModelFlowEffect::PersistReady {
            ready_id,
            persistence_attempt_id,
            model_dir,
            provenance,
        } = effect
        else {
            unreachable!()
        };
        assert!(matches!(
            completion,
            Message::ModelPersistenceCompleted {
                ready_id: actual_ready,
                persistence_attempt_id: actual_attempt,
                model_dir: ref actual_dir,
                provenance: actual_provenance,
                result: ModelPersistenceResult::Saved,
            } if actual_ready == ready_id
                && actual_attempt == persistence_attempt_id
                && actual_dir == &model_dir
                && actual_provenance == provenance
        ));
        assert_eq!(store.0.borrow().as_slice(), ["/user/model"]);
    }
}
