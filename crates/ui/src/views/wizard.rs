//! Wizard views: model setup, download progress, file-check, and ready pages.
//!
//! Design (GUI spec §6 and RFC-012): The wizard runs at every launch when the
//! embedding model is missing or invalid. It has four pages:
//!
//! 1. **Setup** — shown on `NotConfigured` or `FileMissing`. Primary action is
//!    "Download from HuggingFace"; secondary is "Locate existing files".
//! 2. **Downloading** — progress bar while the model is being fetched.
//! 3. **Checked** — shows per-file ✓/✗ after the user locates files manually.
//! 4. **Ready** — confirmation that the model is loaded; wizard dismisses.
//!
//! Styling (RFC-032): sizes/paddings/spacing come from `state.tokens` via the
//! [`crate::theme`] helpers and the token spacing scale; icon glyph dimensions
//! stay explicit.

use crate::components::{self, control_padding, hrow, input_padding};
use crate::i18n::{
    Locale, MessageKey, fmt_label_value, model_exact_size, model_file_position,
    model_transfer_progress, tr, wizard_file_size_mb,
};
use crate::state::{
    AppState, Message, ModelArtifact, ModelDeliveryFailure, ModelDownloadConsent,
    ModelPersistenceState, ModelProvenance, ModelTrustPresentation, WizardFileCheck, WizardState,
};
use crate::theme;
use crate::views::{language_choice_row, text_scale_choice_row, title};
use iced::widget::{column, container, progress_bar, text, text_input};
use iced::{Element, Length, Padding};
use snora::design::Tokens;
use snora::lucide;

fn icon_text<'a>(glyph: char, size: f32) -> iced::widget::Text<'a> {
    iced::widget::text(glyph.to_string())
        .font(iced::Font::with_name("lucide"))
        .size(size)
}

/// Task 072: one required model file's check line -- a lucide check or X
/// (not a text "✓"/"✗"), the file, and for a missing file an arrow and the
/// "missing" marker, all on one centre line.
fn file_check_line<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    found: bool,
    label: String,
) -> Element<'a, Message> {
    let size = theme::meta_s(tokens, sc);
    let glyph = if found { lucide::Check } else { lucide::X };
    // no-wrap: an icon and its label, not a control
    let mut line = hrow![icon_text(char::from(glyph), size.0), text(label).size(size),]
        .spacing(tokens.spacing.sm);
    if !found {
        line = line
            .push(icon_text(char::from(lucide::ArrowLeft), size.0))
            .push(text(tr(locale, MessageKey::WizardMissingMarker)).size(size));
    }
    line.into()
}

/// Standard wizard page wrapper: token page padding, fills the window.
/// Task 122: the model folder's "Choose a folder" -- the Folders page's shape:
/// the button opens the system folder picker, the text field beside it takes a
/// typed path, and choosing (or Enter in the field) checks it. There is no
/// Validate button. Unavailable while the picker is open (one at a time).
/// `filled` only where choosing a folder is the page's one way forward
/// (Task 118: a fill means a chosen option or the page's main action).
fn choose_folder_button(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    state: &AppState,
    filled: bool,
) -> Element<'static, Message> {
    let content = || {
        hrow![
            icon_text(char::from(lucide::FolderOpen), 13.0),
            text(tr(locale, MessageKey::SearchChooseFolder)).size(theme::body_s(tokens, sc)),
        ]
        .spacing(tokens.spacing.xs)
    };
    let press = (!state.wizard_picker_in_progress).then_some(Message::WizardChooseFolder);
    if filled {
        snora::control(content(), components::direction())
            .padding(control_padding(tokens))
            .on_press_maybe(press)
            .style(components::filled(tokens))
            .into()
    } else {
        snora::control(content(), components::direction())
            .padding(control_padding(tokens))
            .on_press_maybe(press)
            .style(components::outlined(tokens))
            .into()
    }
}

/// Task 140 §1.3: pages scroll rather than squeeze. Scrollable, not a
/// bare `container`: Task 140 §1.2 made this page taller (Language and
/// Text size added at its top), and without this a column that no
/// longer fits the window collapsed its last child -- the Skip button
/// -- to 0x0 instead of overflowing into a scrollbar, confirmed real at
/// Largest/1280x720 by `task148_layout_matrix`'s own every-text check.
/// The same structure `views.rs`'s own `page` helper already uses for
/// every other page.
fn wizard_page<'a>(
    tokens: &Tokens,
    col: iced::widget::Column<'a, Message>,
) -> Element<'a, Message> {
    container(
        iced::widget::scrollable(
            container(col.spacing(tokens.spacing.md))
                .padding(Padding::from([tokens.spacing.xxl, tokens.spacing.xxl]))
                .width(Length::Fill),
        )
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Dispatch to the correct wizard page.
///
/// RFC-061 §8(d): used to `.expect("wizard_view called without active
/// wizard")`. The only caller (`shell.rs`'s `view`) already checks
/// `state.wizard.is_some()` first, so this should be structurally
/// unreachable -- but a panic inside `view` is unrecoverable in `iced`
/// (it terminates the whole process, not just this frame), so the
/// defensive branch renders an empty page instead of trusting that
/// invariant to hold forever. Not given its own user-facing copy: a
/// state that should never occur does not need polished text, only to
/// not crash.
pub fn wizard_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;
    let Some(wizard) = state.wizard.as_ref() else {
        return wizard_page(tokens, column![]);
    };
    match wizard {
        WizardState::NotConfigured => page_setup(locale, state, None),
        WizardState::FileMissing {
            previous_dir,
            checks,
        } => page_setup(
            locale,
            state,
            Some((previous_dir.as_str(), checks.as_slice())),
        ),
        WizardState::DownloadConsent { presentation, .. } => {
            page_download_consent(tokens, sc, locale, presentation)
        }
        WizardState::Downloading {
            presentation,
            current_artifact,
            bytes,
            total,
            files_done,
            files_total,
            cancelling,
            ..
        } => page_downloading(
            tokens,
            sc,
            locale,
            presentation,
            *current_artifact,
            *bytes,
            *total,
            *files_done,
            *files_total,
            *cancelling,
        ),
        WizardState::Checked {
            model_dir,
            checks,
            all_ok,
        } => page_checked(locale, state, model_dir, checks, *all_ok),
        WizardState::Ready {
            model_dir,
            provenance,
            persistence,
            ..
        } => page_ready(tokens, sc, locale, model_dir, *provenance, *persistence),
        WizardState::DownloadFailed { failure, .. } => {
            page_download_failed(tokens, sc, locale, *failure)
        }
    }
}

// ── Page: setup ──────────────────────────────────────────────────────

fn page_setup<'a>(
    locale: Locale,
    state: &'a AppState,
    missing: Option<(&'a str, &'a [WizardFileCheck])>,
) -> Element<'a, Message> {
    let tokens = &state.tokens;
    let sc = state.text_scale;
    // Task 049: with a previously-used folder gone this page really is
    // "Model not found"; on a fresh install nothing is missing yet.
    let title_key = if missing.is_some() {
        MessageKey::WizardTitleFileMissing
    } else {
        MessageKey::WizardTitleNotConfigured
    };
    // Task 140 §1.2: Language and Text size, at the very top, in case
    // either is the reason the page is hard to read right now. The same
    // choice components and copy as Settings (`language_choice_row`,
    // `text_scale_choice_row`); choosing applies at once and is saved,
    // exactly as it does there -- both dispatch the same
    // `Message::SetLocale`/`SetTextScale` the Settings page's own rows
    // do, so there is no separate wizard-only save path to keep in sync.
    let mut col = column![
        text(tr(locale, MessageKey::SettingsLanguageHeading)).size(theme::body_s(tokens, sc)),
        language_choice_row(state),
        text(tr(locale, MessageKey::SettingsTextScaleHeading)).size(theme::body_s(tokens, sc)),
        text_scale_choice_row(state),
        title(tokens, sc, tr(locale, title_key)),
        text(tr(locale, MessageKey::WizardBodyNotConfigured))
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
    ]
    .spacing(tokens.spacing.sm);

    // ── Primary action: Download ──────────────────────────────────────
    let download_card = container(
        column![
            text(
                state
                    .model_download_consent
                    .as_ref()
                    .map_or("multilingual-e5-small", |offer| offer.model_name),
            )
            .size(theme::meta_s(tokens, sc)),
            snora::control(
                hrow![
                    icon_text(char::from(lucide::Download), 13.0),
                    text(tr(locale, MessageKey::WizardDownloadAction))
                        .size(theme::body_s(tokens, sc)),
                ]
                .spacing(tokens.spacing.xs),
                components::direction(),
            )
            .on_press(Message::DownloadModel)
            .style(components::filled(tokens)),
        ]
        .spacing(tokens.spacing.sm),
    )
    .padding(tokens.spacing.md);
    col = col.push(download_card);

    // ── Separator ────────────────────────────────────────────────────
    col = col.push(
        text(format!("— {} —", tr(locale, MessageKey::WizardOr))).size(theme::meta_s(tokens, sc)),
    );

    // ── Secondary action: locate existing files ───────────────────────
    // Task 049: the "no longer at its expected location" sentence belongs
    // beside the path it describes, never on a fresh install.
    if let Some((prev_dir, checks)) = missing {
        col = col.push(
            text(tr(locale, MessageKey::WizardBodyFileMissing))
                .size(theme::meta_s(tokens, sc))
                .line_height(theme::meta_lh(tokens)),
        );
        col = col.push(text(prev_dir).size(theme::meta_s(tokens, sc)));
        for fc in checks {
            col = col.push(file_check_line(
                tokens,
                sc,
                locale,
                fc.found,
                fc.relative_path.clone(),
            ));
        }
    } else {
        col = col.push(
            text(tr(locale, MessageKey::WizardBodyLocateExisting))
                .size(theme::meta_s(tokens, sc))
                .line_height(theme::meta_lh(tokens)),
        );
    }

    let path_input = text_input(
        tr(locale, MessageKey::WizardPathPlaceholder),
        &state.wizard_path_input,
    )
    .on_input(Message::WizardPathChanged)
    .on_submit(Message::WizardValidate)
    // Task 072: the same text size and vertical padding as the Validate
    // button beside it.
    .size(theme::body_s(tokens, sc))
    .padding(input_padding(tokens))
    .style(components::text_input_style(tokens));

    col = col.push(
        hrow![
            container(path_input).width(Length::Fill),
            choose_folder_button(tokens, sc, locale, state, false),
        ]
        .spacing(tokens.spacing.sm)
        .wrap(),
    );

    // ── Tertiary action: skip ─────────────────────────────────────────
    col = col.push(
        snora::control(
            text(tr(locale, MessageKey::WizardActionSkip)).size(theme::meta_s(tokens, sc)),
            components::direction(),
        )
        .on_press(Message::WizardSkip)
        .style(components::outlined(tokens)),
    );

    wizard_page(tokens, col)
}

// ── Page: explicit download consent ─────────────────────────────────

fn page_download_consent<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    presentation: &'a ModelDownloadConsent,
) -> Element<'a, Message> {
    let trust = match presentation.trust {
        ModelTrustPresentation::AppWillVerify => tr(locale, MessageKey::ModelTrustAppWillVerify),
        ModelTrustPresentation::AppVerified => tr(locale, MessageKey::ModelTrustAppVerified),
        ModelTrustPresentation::UserSupplied => tr(locale, MessageKey::ModelTrustUserSupplied),
    };
    let col = column![
        title(tokens, sc, tr(locale, MessageKey::ModelConsentTitle)),
        text(presentation.model_name).size(theme::body_s(tokens, sc)),
        text(tr(locale, MessageKey::ModelConsentBody))
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
        text(tr(locale, MessageKey::ModelConsentPrivacy))
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentProvider),
            presentation.provider
        ))
        .size(theme::body_s(tokens, sc)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentSource),
            presentation.source
        ))
        .size(theme::body_s(tokens, sc)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentRevision),
            presentation.immutable_revision
        ))
        .size(theme::body_s(tokens, sc)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentExactSize),
            model_exact_size(locale, presentation.exact_size_bytes)
        ))
        .size(theme::body_s(tokens, sc)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentLicense),
            presentation.license
        ))
        .size(theme::body_s(tokens, sc)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentLocation),
            presentation.destination.clone()
        ))
        .size(theme::body_s(tokens, sc)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelConsentVerification),
            trust
        ))
        .size(theme::body_s(tokens, sc)),
        hrow![
            snora::control(
                text(tr(locale, MessageKey::ModelConsentConfirm)).size(theme::body_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::ConfirmModelDownload)
            .style(components::filled(tokens)),
            snora::control(
                text(tr(locale, MessageKey::ModelConsentCancel)).size(theme::body_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::CancelModelDownload)
            .style(components::outlined(tokens)),
        ]
        .spacing(tokens.spacing.sm)
        .wrap(),
    ]
    .spacing(tokens.spacing.sm);

    wizard_page(tokens, col)
}

// ── Page: download progress ──────────────────────────────────────────

#[allow(clippy::too_many_arguments)]
fn page_downloading<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    presentation: &'a ModelDownloadConsent,
    current_artifact: Option<ModelArtifact>,
    bytes: u64,
    total: u64,
    files_done: u32,
    files_total: u32,
    cancelling: bool,
) -> Element<'a, Message> {
    let overall_label = model_file_position(locale, files_done, files_total);

    // Progress fraction for the current file (0.0 – 1.0).
    let frac: f32 = if total > 0 {
        (bytes as f32 / total as f32).min(1.0)
    } else {
        0.0
    };
    let artifact_label = match current_artifact {
        Some(ModelArtifact::Tokenizer) => tr(locale, MessageKey::ModelArtifactTokenizer),
        Some(ModelArtifact::OnnxModel) => tr(locale, MessageKey::ModelArtifactOnnx),
        None => tr(locale, MessageKey::ModelDownloadingWhatNeeded),
    };
    let transfer_label = model_transfer_progress(locale, bytes, total);

    let mut col = column![
        hrow![
            icon_text(char::from(lucide::Download), 16.0),
            title(tokens, sc, tr(locale, MessageKey::WizardDownloadProgress)),
        ]
        .spacing(tokens.spacing.sm),
        text(format!(
            "{} · {}",
            presentation.model_name, presentation.license
        ))
        .size(theme::meta_s(tokens, sc)),
        text(overall_label).size(theme::meta_s(tokens, sc)),
        hrow![
            icon_text(char::from(lucide::ArrowDown), theme::body_s(tokens, sc).0),
            text(artifact_label).size(theme::body_s(tokens, sc)),
        ]
        .spacing(tokens.spacing.sm),
        progress_bar(0.0..=1.0, frac),
        text(transfer_label).size(theme::meta_s(tokens, sc)),
    ]
    .spacing(tokens.spacing.md);

    // Task 025 §4.4: Cancel stops this transfer and returns to the consent
    // page, where the reviewed offer is still available to retry -- not
    // Skip, which abandons model setup entirely and degrades to
    // keyword-only search. A user mid-download most often wants "stop
    // this", not "give up on semantic search"; the latter is still one
    // more action away, unchanged, on the page Cancel returns to.
    col = col.push(if cancelling {
        Element::from(
            text(tr(locale, MessageKey::WizardCancellingDownload)).size(theme::meta_s(tokens, sc)),
        )
    } else {
        Element::from(
            snora::control(
                text(tr(locale, MessageKey::WizardActionCancelDownload))
                    .size(theme::meta_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::CancelDownloadInProgress)
            .style(components::outlined(tokens)),
        )
    });

    wizard_page(tokens, col)
}

fn page_download_failed(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    failure: ModelDeliveryFailure,
) -> Element<'static, Message> {
    let detail = match failure {
        ModelDeliveryFailure::StoreUnavailable => {
            tr(locale, MessageKey::ModelDeliveryStoreUnavailable)
        }
        ModelDeliveryFailure::Connection => tr(locale, MessageKey::ModelDeliveryConnection),
        ModelDeliveryFailure::TrustPolicy => tr(locale, MessageKey::ModelDeliveryTrustPolicy),
        ModelDeliveryFailure::Verification => tr(locale, MessageKey::ModelDeliveryVerification),
        ModelDeliveryFailure::LocalStorage => tr(locale, MessageKey::ModelDeliveryLocalStorage),
        ModelDeliveryFailure::InternalState => tr(locale, MessageKey::ModelDeliveryInternalState),
        // Never reached in practice -- see `ModelDeliveryFailure::Cancelled`'s
        // own doc comment. Real copy anyway, not a placeholder, in case
        // that invariant is ever wrong.
        ModelDeliveryFailure::Cancelled => tr(locale, MessageKey::ModelDeliveryCancelled),
    };
    let col = column![
        title(tokens, sc, tr(locale, MessageKey::ModelDownloadFailed)),
        text(detail)
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
        snora::control(
            text(tr(locale, MessageKey::ModelDownloadRetry)).size(theme::body_s(tokens, sc)),
            components::direction(),
        )
        .on_press(Message::RetryModelDownload)
        .style(components::filled(tokens)),
        snora::control(
            text(tr(locale, MessageKey::WizardActionSkip)).size(theme::meta_s(tokens, sc)),
            components::direction(),
        )
        .on_press(Message::WizardSkip)
        .style(components::outlined(tokens)),
    ]
    .spacing(tokens.spacing.md);
    wizard_page(tokens, col)
}

// ── Page: file check results ─────────────────────────────────────────

fn page_checked<'a>(
    locale: Locale,
    state: &'a AppState,
    model_dir: &'a str,
    checks: &'a [WizardFileCheck],
    all_ok: bool,
) -> Element<'a, Message> {
    let tokens = &state.tokens;
    let sc = state.text_scale;
    let mut col = column![
        title(tokens, sc, tr(locale, MessageKey::WizardTitleValidating)),
        text(model_dir).size(theme::meta_s(tokens, sc)),
    ]
    .spacing(tokens.spacing.sm);

    for fc in checks {
        let size_info = fc
            .size_mb
            .map(|m| format!("  {}", wizard_file_size_mb(locale, m)))
            .unwrap_or_default();
        col = col.push(file_check_line(
            tokens,
            sc,
            locale,
            fc.found,
            format!("{}{size_info}", fc.relative_path),
        ));
    }

    if all_ok {
        col = col.push(
            snora::control(
                hrow![
                    icon_text(char::from(lucide::CheckCircle), 13.0),
                    text(tr(locale, MessageKey::WizardActionUseModel))
                        .size(theme::body_s(tokens, sc)),
                ]
                .spacing(tokens.spacing.xs),
                components::direction(),
            )
            .on_press(Message::WizardAccept)
            .style(components::filled(tokens)),
        );
    } else {
        col = col.push(
            text(tr(locale, MessageKey::WizardBodyFilesIncomplete))
                .size(theme::meta_s(tokens, sc))
                .line_height(theme::meta_lh(tokens)),
        );
        let path_input = text_input(
            tr(locale, MessageKey::WizardPathPlaceholder),
            &state.wizard_path_input,
        )
        .on_input(Message::WizardPathChanged)
        .on_submit(Message::WizardValidate)
        // Task 072: matches the Choose a folder button beside it.
        .size(theme::body_s(tokens, sc))
        .padding(input_padding(tokens))
        .style(components::text_input_style(tokens));
        col = col.push(
            hrow![
                container(path_input).width(Length::Fill),
                choose_folder_button(tokens, sc, locale, state, true),
            ]
            .spacing(tokens.spacing.sm)
            .wrap(),
        );
    }

    col = col.push(
        hrow![
            snora::control(
                hrow![
                    icon_text(char::from(lucide::ArrowLeft), theme::meta_s(tokens, sc).0),
                    text(tr(locale, MessageKey::WizardBack)).size(theme::meta_s(tokens, sc)),
                ]
                .spacing(tokens.spacing.xs),
                components::direction(),
            )
            .on_press(Message::WizardBack)
            .style(components::outlined(tokens)),
            snora::control(
                text(tr(locale, MessageKey::WizardActionSkip)).size(theme::meta_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::WizardSkip)
            .style(components::outlined(tokens)),
        ]
        .spacing(tokens.spacing.sm)
        .wrap(),
    );

    wizard_page(tokens, col)
}

// ── Page: ready ───────────────────────────────────────────────────────

fn page_ready<'a>(
    tokens: &Tokens,
    sc: crate::theme::TextScale,
    locale: Locale,
    model_dir: &'a str,
    provenance: ModelProvenance,
    persistence: ModelPersistenceState,
) -> Element<'a, Message> {
    let trust = match provenance {
        ModelProvenance::AppManaged => tr(locale, MessageKey::ModelTrustAppVerified),
        ModelProvenance::UserSupplied => tr(locale, MessageKey::ModelTrustUserSupplied),
    };
    let mut col = column![
        hrow![
            icon_text(char::from(lucide::CheckCircle), 18.0),
            title(tokens, sc, tr(locale, MessageKey::WizardTitleReady)),
        ]
        .spacing(tokens.spacing.sm),
        text(model_dir).size(theme::meta_s(tokens, sc)),
        text(trust).size(theme::meta_s(tokens, sc)),
    ]
    .spacing(tokens.spacing.md);

    match persistence {
        ModelPersistenceState::Idle => {
            // Task 123: the body says what pressing the button does, so it shows
            // only while the button is offered; and Back returns to where the
            // user came from (the folder choice, or the first page).
            col = col
                .push(
                    text(crate::i18n::fmt_wizard_ready_body(locale))
                        .size(theme::body_s(tokens, sc)),
                )
                .push(
                    hrow![
                        snora::control(
                            hrow![
                                icon_text(char::from(lucide::CheckCircle), 13.0),
                                text(tr(locale, MessageKey::WizardActionUseModel))
                                    .size(theme::body_s(tokens, sc)),
                            ]
                            .spacing(tokens.spacing.xs),
                            components::direction(),
                        )
                        .on_press(Message::WizardAccept)
                        .style(components::filled(tokens)),
                        snora::control(
                            hrow![
                                icon_text(
                                    char::from(lucide::ArrowLeft),
                                    theme::meta_s(tokens, sc).0
                                ),
                                text(tr(locale, MessageKey::WizardBack))
                                    .size(theme::meta_s(tokens, sc)),
                            ]
                            .spacing(tokens.spacing.xs),
                            components::direction(),
                        )
                        .on_press(Message::WizardBack)
                        .style(components::outlined(tokens)),
                    ]
                    .spacing(tokens.spacing.sm)
                    .wrap(),
                );
        }
        ModelPersistenceState::InFlight(_) => {
            col = col.push(
                text(tr(locale, MessageKey::ModelPersistenceSaving))
                    .size(theme::body_s(tokens, sc)),
            );
        }
        ModelPersistenceState::LoadFailed(_) => {
            col = col
                .push(
                    text(tr(locale, MessageKey::ModelLoadFailed))
                        .size(theme::body_s(tokens, sc))
                        .line_height(theme::body_lh(tokens)),
                )
                .push(
                    snora::control(
                        text(tr(locale, MessageKey::ModelLoadRetry))
                            .size(theme::body_s(tokens, sc)),
                        components::direction(),
                    )
                    .on_press(Message::WizardRetryModelLoad)
                    .style(components::filled(tokens)),
                )
                // Task 059: a way out. The model stays saved, so the next
                // startup tries to load it again.
                .push(
                    snora::control(
                        text(tr(locale, MessageKey::WizardActionSkip))
                            .size(theme::meta_s(tokens, sc)),
                        components::direction(),
                    )
                    .on_press(Message::WizardSkip)
                    .style(components::outlined(tokens)),
                );
        }
        ModelPersistenceState::Failed => {
            col = col
                .push(
                    text(tr(locale, MessageKey::ModelPersistenceFailed))
                        .size(theme::body_s(tokens, sc))
                        .line_height(theme::body_lh(tokens)),
                )
                .push(
                    snora::control(
                        text(tr(locale, MessageKey::ModelPersistenceRetry))
                            .size(theme::body_s(tokens, sc)),
                        components::direction(),
                    )
                    .on_press(Message::WizardAccept)
                    .style(components::filled(tokens)),
                )
                // Task 059: a way out of a save that keeps failing.
                .push(
                    snora::control(
                        text(tr(locale, MessageKey::WizardActionSkip))
                            .size(theme::meta_s(tokens, sc)),
                        components::direction(),
                    )
                    .on_press(Message::WizardSkip)
                    .style(components::outlined(tokens)),
                );
        }
    }

    wizard_page(tokens, col)
}
