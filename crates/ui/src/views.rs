//! Page view functions (GUI external design §7, §8–§12 wireframes).
//!
//! Styling (RFC-032/035): sizes come from `state.tokens` via [`crate::theme`]
//! scaled by `state.text_scale`. No literal sizes, paddings, or colours.
//!
//! Primitives (RFC-033): cards/buttons/badges/progress via [`crate::components`].
//!
//! Formatting (RFC-035): user-facing numbers and sizes via [`crate::i18n`].

pub mod startup_failure;
pub mod wizard;
pub use wizard::wizard_view;

use crate::components::{
    self, health_cell, hrow, icon_text, job_progress, result_card, source_card,
};
use crate::i18n::{
    Locale, MessageKey, files_ready_for_search, fmt_label_value, fmt_query, fmt_rebuild_prepares,
    fmt_reset_removes, fmt_storage_bucket, fmt_storage_cache_size, fmt_storage_row,
    fmt_storage_total, preparing_folder_for_search, search_result_count, source_summary, tr,
};
use crate::state::{
    AppState, FileCountState, Message, ResultTrustDisplay, SearchFolderScope, SearchLocation,
    SourceCard,
};
use crate::theme::{self, TextScale, Theme};
use iced::widget::{column, container, scrollable, text, text_input, tooltip};
use iced::{Element, Length, Padding};
use orbok_core::SourceId;
use orbok_models::SearchCapability;
use orbok_search::{ResultRecoveryAction, ResultTrustState, ResultWarningSummary};
use snora::design::Tokens;
use snora::design::style::color::to_iced_color;
use snora::lucide;

// ── Recent searches panel (RFC-042 §11.3) ─────────────────────────────────

/// Recent searches list. Collapsed to a single "Recent searches" button when
/// closed (shown only if entries exist); expands to a panel of entries each
/// with a "Search again" action and a "Clear recent searches" footer.
///
/// "Less is more": no entry counts, no tabs, no technical labels.
fn recent_searches_panel<'a>(state: &'a AppState) -> Element<'a, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    if !state.search_ui.history_panel_open {
        if state.search_ui.history.is_empty() {
            return column![].into();
        }
        return hrow![
            snora::control(
                text(tr(locale, MessageKey::OpenRecentSearches)).size(theme::meta_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::OpenRecentSearches)
            .style(components::outlined(tokens))
        ]
        .wrap()
        .into();
    }

    let mut entries = column![].spacing(tokens.spacing.sm);

    if state.search_ui.history.is_empty() {
        entries = entries.push(
            text(tr(locale, MessageKey::NoRecentSearches))
                .size(theme::meta_s(tokens, sc))
                .color(to_iced_color(tokens.palette.text_secondary)),
        );
    } else {
        for entry in &state.search_ui.history {
            let filter_summary = entry
                .filters
                .iter()
                .map(|f| f.label())
                .collect::<Vec<_>>()
                .join(" · ");

            // The user's own past query, unbounded length -- wraps like any
            // other prose (Task 028 §2).
            let mut entry_col = column![
                text(&entry.search_text)
                    .size(theme::body_s(tokens, sc))
                    .line_height(theme::body_lh(tokens))
            ]
            .spacing(tokens.spacing.xs);

            if !filter_summary.is_empty() {
                entry_col = entry_col.push(
                    text(filter_summary)
                        .size(theme::meta_s(tokens, sc))
                        .color(to_iced_color(tokens.palette.text_secondary)),
                );
            }

            // HANDOFF-066 follow-up §1, Review 339 §2.3: a stable id made
            // from the row's own key (the history entry's own id, not
            // its place in the list), so focus stays on it when an
            // entry arrives, leaves or moves.
            let search_again = snora::control(
                text(tr(locale, MessageKey::SearchAgainButton)).size(theme::meta_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::SearchAgain(entry.id.clone()))
            .style(components::outlined(tokens))
            .id(format!("history-again-{}", entry.id.as_str()));

            entries = entries.push(column![entry_col, search_again].spacing(tokens.spacing.xs));
        }

        entries = entries.push(
            snora::control(
                text(tr(locale, MessageKey::ClearRecentSearches)).size(theme::meta_s(tokens, sc)),
                components::direction(),
            )
            .on_press(Message::AskClearRecentSearches)
            .style(components::outlined(tokens)),
        );
    }

    column![
        hrow![
            text(tr(locale, MessageKey::RecentSearchesLabel)).size(theme::label_s(tokens, sc)),
            // Task 072: an icon-only control keeps its label as a tooltip.
            // HANDOFF-066 follow-up §2: `.mark_alone()` so the mark-only
            // control does not pick up the words-wide room every other
            // control gained in 0.74.
            tooltip(
                snora::control(
                    icon_text(char::from(lucide::X), theme::meta_s(tokens, sc).0),
                    components::direction(),
                )
                .mark_alone()
                .on_press(Message::CloseRecentSearches)
                .style(components::outlined(tokens)),
                text(tr(locale, MessageKey::NoticeDismiss)).size(theme::meta_s(tokens, sc)),
                tooltip::Position::Bottom,
            ),
        ]
        .spacing(tokens.spacing.sm)
        .wrap(),
        scrollable(entries).height(Length::Shrink),
    ]
    .spacing(tokens.spacing.sm)
    .into()
}

/// Settings control for clearing recent searches (RFC-042 §11.6). Renders a
/// single "Clear recent searches" button, or an inline confirmation
/// (title + body + Cancel/Clear) when `confirm_clear_history` is set.
/// Confirmation focuses Cancel-equivalent first by listing it first.
fn recent_searches_clear_control<'a>(state: &'a AppState) -> Element<'a, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    if state.visible_confirmation() == Some(crate::state::Confirmation::ClearRecentSearches) {
        column![
            text(tr(locale, MessageKey::ClearRecentSearchesConfirmTitle))
                .size(theme::body_s(tokens, sc)),
            text(tr(locale, MessageKey::ClearRecentSearchesConfirmBody))
                .size(theme::meta_s(tokens, sc))
                .line_height(theme::meta_lh(tokens))
                .color(to_iced_color(tokens.palette.text_secondary)),
            hrow![
                snora::control(
                    text(tr(locale, MessageKey::Cancel)).size(theme::meta_s(tokens, sc)),
                    components::direction(),
                )
                .on_press(Message::CancelClearRecentSearches)
                .style(components::outlined(tokens)),
                snora::control(
                    text(tr(locale, MessageKey::ClearRecentSearches))
                        .size(theme::meta_s(tokens, sc)),
                    components::direction(),
                )
                .on_press(Message::ConfirmClearRecentSearches)
                .style(components::destructive(tokens)),
            ]
            .spacing(tokens.spacing.sm)
            .wrap(),
        ]
        .spacing(tokens.spacing.xs)
        .into()
    } else {
        snora::control(
            text(tr(locale, MessageKey::ClearRecentSearches)).size(theme::meta_s(tokens, sc)),
            components::direction(),
        )
        .on_press(Message::AskClearRecentSearches)
        .style(components::outlined(tokens))
        .into()
    }
}

// ── Search location row ───────────────────────────────────────────────────

/// The shared disambiguation algorithm (Task 132 review §3.3; pulled out
/// of `disambiguated_folder_labels` by Review 313 §3 so the chosen chip's
/// own label, below, computes it the same way instead of risking a second
/// implementation that drifts from this one): one label per `(name, path)`
/// entry, in order -- each entry's bare name, unless another entry shares
/// it, in which case the shortest trailing part of its path that tells
/// every same-named entry apart (e.g. `Work/Documents` and `Home/Documents`
/// for two entries both named `Documents`). An entry whose name is unique
/// among the ones given is unaffected.
fn disambiguate_by_path(entries: &[(&str, &str)]) -> Vec<String> {
    let path_components: Vec<Vec<&str>> = entries
        .iter()
        .map(|(_, path)| path.split(['/', '\\']).rev().collect())
        .collect();

    entries
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let collides = entries
                .iter()
                .enumerate()
                .any(|(j, (other_name, _))| j != i && other_name == name);
            if !collides {
                return (*name).to_string();
            }
            let max_depth = path_components[i].len();
            let mut depth = 1;
            while depth < max_depth {
                depth += 1;
                let mine = &path_components[i][..depth];
                let distinct = entries.iter().enumerate().all(|(j, (other_name, _))| {
                    j == i || other_name != name || path_components[j].get(..depth) != Some(mine)
                });
                if distinct {
                    break;
                }
            }
            let mut suffix = path_components[i][..depth.min(max_depth)].to_vec();
            suffix.reverse();
            suffix.join("/")
        })
        .collect()
}

/// Task 132 review §3.3: a label per folder in `sources`' own order --
/// each folder's bare `display_name`, unless another folder shares it, in
/// which case the shortest trailing part of its path that tells every
/// same-named folder apart. A folder whose name is unique among the ones
/// shown is unaffected.
pub(crate) fn disambiguated_folder_labels(sources: &[SourceCard]) -> Vec<String> {
    let entries: Vec<(&str, &str)> = sources
        .iter()
        .map(|card| (card.display_name.as_str(), card.display_path.as_str()))
        .collect();
    disambiguate_by_path(&entries)
}

/// Review 313 §3: the chosen search location's own label, told apart from
/// a same-named added folder the same way the offer tells them apart --
/// computed fresh from `sources` on every draw (not stored), so a folder
/// added or removed while one is chosen is reflected immediately.
///
/// A Task 113 subfolder location (`location.limit_path()` is `Some`) is
/// disambiguated against the added folders using its own full (canonical)
/// path, through the same `disambiguate_by_path` the offer uses -- never a
/// second algorithm that could tell folders apart differently than the
/// offer did.
pub(crate) fn chosen_location_label(sources: &[SourceCard], location: &SearchLocation) -> String {
    if let Some(limit_path) = location.limit_path() {
        let mut entries: Vec<(&str, &str)> = sources
            .iter()
            .map(|card| (card.display_name.as_str(), card.display_path.as_str()))
            .collect();
        entries.push((location.display_name(), limit_path));
        disambiguate_by_path(&entries)
            .pop()
            .unwrap_or_else(|| location.display_name().to_string())
    } else {
        sources
            .iter()
            .zip(disambiguated_folder_labels(sources))
            .find(|(card, _)| {
                location
                    .source_id()
                    .is_some_and(|id| id.as_str() == card.source_id)
            })
            .map(|(_, label)| label)
            .unwrap_or_else(|| location.display_name().to_string())
    }
}

/// "Search in: [Folder and subfolders ×] [Change]" row (RFC-045 §7.3, §11).
///
/// When no folder is selected, renders a passive prompt ("Choose a folder").
/// When a folder is selected, renders a removable chip with a scope selector.
/// The scope toggle is shown only when a folder is selected (progressive
/// disclosure — RFC §2.3 / "less is more").
fn search_location_row<'a>(state: &'a AppState) -> Element<'a, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    match &state.search_location.selected {
        None if state.sources.is_empty() => {
            // Nothing added yet: the one-line prompt, and its second half is
            // the control that opens the picker (Task 105, RFC-045 §7.1
            // Amendment): after a cancelled picker the next step is
            // something to press, not only text.
            hrow![
                text(tr(locale, MessageKey::SearchInLabel)).size(theme::meta_s(tokens, sc)),
                components::link(
                    &state.snora_tokens,
                    tr(locale, MessageKey::SearchChooseFolder),
                    (!state.search_location.picker_in_progress)
                        .then_some(Message::ChooseSearchFolder),
                ),
            ]
            .spacing(tokens.spacing.xs)
            .align_y(iced::Alignment::Center)
            .wrap()
            .into()
        }
        None => {
            // Task 132 §1.1: folders already added are offered directly, in
            // the Folders page's own order (Task 126) -- no need to browse
            // the filesystem again for something already registered.
            // Review 310 §3.2: the system picker is a trailing *action*
            // ("Choose another folder", Task 105's own ghost/link style),
            // not a fourth folder pill inside the same choice row.
            let meta = theme::meta_s(tokens, sc);
            let labels = disambiguated_folder_labels(&state.sources);
            let options: Vec<components::ChoiceOption<SourceId>> = state
                .sources
                .iter()
                .zip(labels)
                .map(|(card, label)| {
                    components::ChoiceOption::new(
                        SourceId::from_string(card.source_id.clone()),
                        label,
                    )
                })
                .collect();
            let choices_row: Element<'a, Message> = hrow![
                text(tr(locale, MessageKey::SearchInLabel)).size(meta),
                components::choice(
                    tokens,
                    "search-existing-folder",
                    options,
                    None,
                    Vec::new(),
                    Message::ExistingSearchFolderChosen,
                ),
                components::link(
                    &state.snora_tokens,
                    tr(locale, MessageKey::NoticeActionChooseFolder),
                    (!state.search_location.picker_in_progress)
                        .then_some(Message::ChooseSearchFolder),
                ),
            ]
            .spacing(tokens.spacing.xs)
            .align_y(iced::Alignment::Center)
            .wrap()
            .into();
            // Task 147 §1.2: Search (or Enter) with none of these chosen
            // keeps the query and says so, instead of changing nothing
            // the user can see (Review 324 §3).
            if state.search_location.folder_not_chosen {
                column![
                    choices_row,
                    text(tr(locale, MessageKey::SearchFolderNotChosen))
                        .size(theme::meta_s(tokens, sc))
                        .line_height(theme::meta_lh(tokens)),
                ]
                .spacing(tokens.spacing.xs)
                .into()
            } else {
                choices_row
            }
        }
        Some(location) => {
            // Task 114 (RFC-064 §3.4): a folder set to "this folder only" has
            // nothing below it prepared, so its scope is fixed: one option,
            // chosen, and nothing to switch to.
            let folder_only = state.search_location_is_folder_only();
            let scope = if folder_only {
                SearchFolderScope::FolderOnly
            } else {
                location.scope()
            };
            let meta = theme::meta_s(tokens, sc);
            let scope_option = |candidate: SearchFolderScope, key: MessageKey| {
                components::ChoiceOption::new(candidate, tr(locale, key).to_string())
            };
            // Task 118: both scopes are shown, the current one chosen.
            let mut scopes = Vec::new();
            if !folder_only {
                scopes.push(scope_option(
                    SearchFolderScope::FolderAndSubfolders,
                    MessageKey::SearchScopeSubfolders,
                ));
            }
            scopes.push(scope_option(
                SearchFolderScope::FolderOnly,
                MessageKey::SearchScopeOnly,
            ));

            // Review 313 §3: told apart from a same-named added folder the
            // same way the offer told them apart -- not the bare name,
            // which a same-named sibling folder also has.
            let chip_label = chosen_location_label(&state.sources, location);
            hrow![
                text(tr(locale, MessageKey::SearchInLabel)).size(meta),
                // The folder: its name changes it (the same picker "Choose a
                // folder" opens), its `×` clears it (RFC-045 §7.3, §11.3).
                components::removable_chip(
                    &state.snora_tokens,
                    &chip_label,
                    (!state.search_location.picker_in_progress)
                        .then_some(Message::ChooseSearchFolder),
                    Message::SearchLocationCleared,
                    tr(locale, MessageKey::SearchLocationClear),
                ),
                components::choice(
                    tokens,
                    "search-folder-scope",
                    scopes,
                    Some(scope),
                    Vec::new(),
                    Message::SearchScopeChanged,
                ),
            ]
            .spacing(tokens.spacing.xs)
            .wrap()
            .into()
        }
    }
}

/// The one notice renderer (Task 064: called only from the shell, above
/// every view and the wizard).
/// Task 136: `snora::design::notice::Notice` renders its own title/body
/// text from the tokens it is given, so this takes `&SnoraTokens` --
/// tightened from a base `&Tokens` every call site already happened to
/// pass correctly (Task 127), so deref coercion alone cannot let a future
/// call quietly regress it.
pub(crate) fn friendly_notice<'a>(
    tokens: &'a theme::SnoraTokens,
    locale: Locale,
    notice: &crate::notice::UserNotice,
    has_action: bool,
) -> Element<'a, Message> {
    use snora::design::notice::Notice;
    let mut builder = Notice::new(
        tokens.for_snora_widget(),
        notice.tone(),
        notice.body(locale).to_string(),
        components::direction(),
    )
    .title(notice.title(locale).to_string());
    // Task 060: a labelled action renders only when its raise site stored the
    // concrete retry. Task 072: dismiss is always offered, beside the action
    // when there is one (Task 060 §1).
    if let (Some(action_label), true) = (notice.action(locale), has_action) {
        builder = builder.action(action_label.to_string(), Message::NoticeActionPressed);
    }
    // Snora 0.51 (Task 121): a visual tooltip on the dismiss X. It is not an
    // accessible name and is not cited as one.
    builder
        .dismiss(Message::ClearNotice)
        .dismiss_tooltip(tr(locale, MessageKey::NoticeDismiss))
        .render()
}

fn page<'a>(tokens: &Tokens, content: iced::widget::Column<'a, Message>) -> Element<'a, Message> {
    container(
        iced::widget::scrollable(
            container(content.spacing(tokens.spacing.md))
                .padding(Padding::from([tokens.spacing.xl, tokens.spacing.xxl]))
                .width(Length::Fill),
        )
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn heading<'a>(tokens: &Tokens, sc: TextScale, label: &'a str) -> iced::widget::Text<'a> {
    // Task 140 §4: every page heading is semibold; body stays regular.
    text(label.to_string())
        .size(theme::heading_s(tokens, sc))
        .font(theme::semibold())
}

/// Review 320 §4.2: every card/dialog/metric title (`theme::title_s`)
/// is semibold too, the same rule `heading` already applies at the
/// page-heading size -- `check-design-tokens.sh`'s own
/// `titles_without_semibold` check (Task 140 §4) holds every other
/// `theme::title_s`/`title_m` call site to building through this
/// helper instead of a bare `text(..).size(title_s(..))`, so a future
/// title can't quietly skip the weight the way these did.
pub(crate) fn title<'a>(
    tokens: &Tokens,
    sc: TextScale,
    label: impl ToString,
) -> iced::widget::Text<'a> {
    text(label.to_string())
        .size(theme::title_s(tokens, sc))
        .font(theme::semibold())
}

/// Task 128: a result card's heading line shows only what the title does
/// not already say -- it disappears entirely when it equals the title.
/// `title` is `heading_path` itself whenever one exists
/// (`orbok_search::service`/`hybrid`'s `enrich`/`fuse`), so the two are
/// always either both empty or identical, never partially overlapping: an
/// exact-equality check is the whole rule, not a heuristic.
pub(crate) fn card_heading_line<'a>(title: &str, heading_path: Option<&'a str>) -> &'a str {
    match heading_path {
        Some(heading) if heading != title => heading,
        _ => "",
    }
}

// ── Search view ──────────────────────────────────────────────────────────

pub fn search_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    // Task 110: the private-folder question, when the search picker asked it.
    if state.visible_confirmation() == Some(crate::state::Confirmation::AddSensitiveFolderOnSearch)
    {
        return private_folder_dialog(state);
    }

    let input = text_input(tr(locale, MessageKey::SearchPlaceholder), &state.query)
        .on_input(Message::QueryChanged)
        .on_submit(Message::SubmitSearch)
        // Task 072: the same text size and vertical padding as the Search
        // button beside it, so the two are the same height.
        .size(theme::body_s(tokens, sc))
        .padding(components::input_padding(tokens))
        .style(components::text_input_style(tokens));

    let submit = components::icon_primary(
        tokens,
        sc,
        char::from(lucide::Search),
        tr(locale, MessageKey::SearchButton),
        (!state.search_running).then_some(Message::SubmitSearch),
    );

    let mut content = column![
        heading(tokens, sc, tr(locale, MessageKey::NavSearch)),
        hrow![container(input).width(Length::Fill), submit]
            .spacing(tokens.spacing.sm)
            .wrap(),
        // RFC-045: "Search in" location row.
        search_location_row(state),
    ];

    // RFC-042: Recent searches (collapsed button or expanded panel).
    content = content.push(recent_searches_panel(state));

    // RFC-036 §14.2 (RFC-056 Slice 4): a reminder that search already
    // works on prepared files while background work continues. Shown
    // only while something is actually queued, so a fully-prepared
    // profile's search view stays uncluttered -- the same "skip
    // rendering once Ready" precedent `result_trust_badge` (RFC-038
    // §6.1) already established.
    if state.health.queued > 0 {
        content = content.push(
            column![
                text(tr(locale, MessageKey::SearchFilesStillPreparing))
                    .size(theme::meta_s(tokens, sc))
                    .line_height(theme::meta_lh(tokens)),
                text(tr(locale, MessageKey::SearchResultsWillImprove))
                    .size(theme::meta_s(tokens, sc))
                    .line_height(theme::meta_lh(tokens)),
            ]
            .spacing(tokens.spacing.xs),
        );
    }

    if state.show_advanced {
        // Task 118: the mode is a choice -- the current one is marked. By
        // meaning has no keyword half, so without a model it can only return
        // nothing (Task 053): it is the one unavailable option, disabled
        // rather than hidden so all three stay discoverable.
        let meta = theme::meta_s(tokens, sc);
        let option = |key: MessageKey, mode: orbok_search::SearchMode| {
            components::ChoiceOption::new(mode, tr(locale, key).to_string())
        };
        let unavailable = if state.capability == SearchCapability::KeywordOnly {
            vec![orbok_search::SearchMode::Conceptual]
        } else {
            Vec::new()
        };
        content = content.push(
            hrow![
                text(tr(locale, MessageKey::SearchModeLabel)).size(meta),
                components::choice(
                    tokens,
                    "search-mode",
                    vec![
                        option(MessageKey::SearchModeAuto, orbok_search::SearchMode::Auto),
                        option(MessageKey::SearchModeExact, orbok_search::SearchMode::Exact),
                        option(
                            MessageKey::SearchModeConceptual,
                            orbok_search::SearchMode::Conceptual,
                        ),
                    ],
                    Some(state.search_mode),
                    unavailable,
                    Message::SetSearchMode,
                ),
            ]
            .spacing(tokens.spacing.sm)
            .wrap(),
        );
    }

    if state.sources.is_empty() {
        content = content.push(
            column![
                title(tokens, sc, tr(locale, MessageKey::SearchNoSourcesTitle)),
                text(tr(locale, MessageKey::SearchNoSourcesBody))
                    .size(theme::body_s(tokens, sc))
                    .line_height(theme::body_lh(tokens)),
                // One action, one look: the Folders page draws `SourcesAddFolder`
                // with the FolderPlus icon; this is the page's one call to
                // action, so it stays primary, at the size the Search button
                // beside it uses (Review 284 §3).
                components::icon_primary(
                    tokens,
                    sc,
                    char::from(lucide::FolderPlus),
                    tr(locale, MessageKey::SourcesAddFolder),
                    Some(Message::Switch(crate::state::ViewId::Sources)),
                ),
            ]
            .spacing(tokens.spacing.sm),
        );
    } else {
        if state.capability == SearchCapability::KeywordOnly {
            content = content.push(
                text(tr(locale, MessageKey::SearchKeywordOnlyNotice))
                    .size(theme::meta_s(tokens, sc))
                    .line_height(theme::meta_lh(tokens)),
            );
        }
        if state.search_running {
            content = content
                .push(text(tr(locale, MessageKey::SearchRunning)).size(theme::body_s(tokens, sc)));
        } else if let Some(last) = &state.last_query {
            if state.search_results.is_empty() {
                content = content.push(
                    column![
                        text(tr(locale, MessageKey::SearchNoResults))
                            .size(theme::body_s(tokens, sc)),
                        // Echoes the user's own query text back -- unbounded
                        // length, same reasoning as recent-search entries.
                        text(fmt_query(locale, last))
                            .size(theme::meta_s(tokens, sc))
                            .line_height(theme::meta_lh(tokens)),
                    ]
                    .spacing(tokens.spacing.xs),
                );
            } else {
                content = content.push(
                    text(search_result_count(locale, state.search_results.len()))
                        .size(theme::meta_s(tokens, sc)),
                );
                for (i, result) in state.search_results.iter().enumerate() {
                    let is_selected = state.selected_result == Some(i);
                    let title_raw = result.title.as_deref().unwrap_or(&result.display_path);
                    let title_str = title_raw.to_string();
                    let snippet = result
                        .snippet
                        .as_deref()
                        .unwrap_or(tr(locale, MessageKey::SearchSnippetUnavailable));
                    let heading_str = card_heading_line(&title_str, result.heading_path.as_deref());
                    content = content.push(result_card(
                        tokens,
                        sc,
                        locale,
                        title_str,
                        result.display_path.clone(),
                        heading_str.to_string(),
                        snippet.to_string(),
                        &result.badges,
                        result.trust.state,
                        state.show_advanced,
                        is_selected,
                        Message::SelectResult(i),
                        &result.canonical_path,
                    ));
                    // HANDOFF-038: what the user can do about a result that is
                    // not fully ready, and the detail behind its badge.
                    if let Some(recovery) = trust_recovery(state, i, result) {
                        content = content.push(recovery);
                    }
                    // HANDOFF-041 §3: until a preview pane exists, the
                    // selected result carries its two file actions.
                    if is_selected {
                        // HANDOFF-066 follow-up §1, Review 339 §2.3: ids
                        // from the row's own key, as `result_card`/
                        // `trust_recovery` above.
                        content = content.push(
                            hrow![
                                components::secondary_with_id(
                                    &state.snora_tokens,
                                    tr(locale, MessageKey::SearchResultOpenFile),
                                    Some(Message::OpenResult(i)),
                                    format!("result-{:?}-open", result.canonical_path),
                                ),
                                components::secondary_with_id(
                                    &state.snora_tokens,
                                    tr(locale, MessageKey::SearchResultShowInFolder),
                                    Some(Message::RevealResult(i)),
                                    format!("result-{:?}-reveal", result.canonical_path),
                                ),
                            ]
                            .spacing(tokens.spacing.sm)
                            .wrap(),
                        );
                    }
                }
            }
        }
    }
    page(tokens, content)
}

// ── Result trust recovery (HANDOFF-038) ──────────────────────────────────

/// The label of a recovery action. HANDOFF-038 §3 held `OpenAnyway` and
/// `ShowInFolder` back, reasoning orbok had no way to open a file at all;
/// Task 041 gave it one, `launch_request` (`result_launch.rs`) already maps
/// both through that same catalog-checked path, and Task 082 lifted the
/// hold on the strength of that (Review Request 254 §4, §6).
fn recovery_label(action: ResultRecoveryAction) -> Option<MessageKey> {
    match action {
        ResultRecoveryAction::PrepareAgain => Some(MessageKey::TrustActionPrepareAgain),
        ResultRecoveryAction::CheckFolder => Some(MessageKey::TrustActionCheckFolder),
        ResultRecoveryAction::RemoveFromResults => Some(MessageKey::TrustActionRemoveFromResults),
        ResultRecoveryAction::ViewDetails => Some(MessageKey::TrustActionViewDetails),
        ResultRecoveryAction::OpenAnyway => Some(MessageKey::TrustActionOpenAnyway),
        ResultRecoveryAction::ShowInFolder => Some(MessageKey::TrustActionShowInFolder),
    }
}

/// The plain-language lines behind a result's badge (RFC-038 §14): what the
/// state means, then what each extraction warning means.
fn trust_detail_keys(trust: &ResultTrustDisplay) -> Vec<MessageKey> {
    let mut keys = Vec::new();
    match trust.state {
        ResultTrustState::NeedsUpdate => keys.push(MessageKey::TrustFileChangedDetail),
        ResultTrustState::FileNotFound => keys.push(MessageKey::TrustFileNotFoundDetail),
        ResultTrustState::PartlyPrepared => keys.push(MessageKey::TrustPartlyPreparedDetail),
        ResultTrustState::CannotOpen => keys.push(MessageKey::TrustCannotOpenDetail),
        ResultTrustState::Ready | ResultTrustState::StillBeingPrepared => {}
    }
    for warning in &trust.warnings {
        match warning {
            ResultWarningSummary::PossiblyScannedPdf => {
                keys.push(MessageKey::TrustScannedPdfDetail)
            }
            ResultWarningSummary::SomePagesUnreadable => {
                keys.push(MessageKey::TrustSomePagesDetail)
            }
            ResultWarningSummary::SizeLimitReached => keys.push(MessageKey::TrustSizeLimitDetail),
            // No default copy: they change how a result is located, not
            // whether it can be trusted.
            ResultWarningSummary::UnsupportedDocumentPart
            | ResultWarningSummary::ApproximateLocation => {}
        }
    }
    keys
}

/// Below a non-ready result's card: its detail (when Advanced view is on, or
/// the user asked for it), and a button for each recovery action orbok can
/// do. `None` for a Ready result, which stays uncluttered (RFC-038 §6.1).
fn trust_recovery<'a>(
    state: &'a AppState,
    index: usize,
    result: &'a crate::state::SearchResultDisplay,
) -> Option<Element<'a, Message>> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;
    if result.trust.state == ResultTrustState::Ready {
        return None;
    }
    let detail_shown = state.show_advanced
        || state
            .search_ui
            .trust_details_open
            .contains(&result.canonical_path);
    let mut block = column![].spacing(tokens.spacing.xs);
    let mut anything = false;
    if detail_shown {
        for key in trust_detail_keys(&result.trust) {
            anything = true;
            block = block.push(
                text(tr(locale, key))
                    .size(theme::meta_s(tokens, sc))
                    .line_height(theme::meta_lh(tokens)),
            );
        }
    }
    let mut buttons = hrow![].spacing(tokens.spacing.sm);
    let mut any_button = false;
    for action in &result.trust.recovery_actions {
        let Some(key) = recovery_label(*action) else {
            continue;
        };
        // Once shown, View details has nothing left to do.
        if *action == ResultRecoveryAction::ViewDetails && detail_shown {
            continue;
        }
        any_button = true;
        // HANDOFF-066 follow-up §1, Review 339 §2.3: a stable id from the
        // row's own key (`canonical_path`, unique per result -- already
        // used as one elsewhere above), not `index` (its place in the
        // list, which `TrustRecoveryAction` itself is keyed by but which
        // changes if results reorder).
        buttons = buttons.push(components::secondary_with_id(
            &state.snora_tokens,
            tr(locale, key),
            Some(Message::TrustRecoveryAction {
                result_idx: index,
                action: *action,
            }),
            format!("result-{:?}-{action:?}", result.canonical_path),
        ));
    }
    if any_button {
        anything = true;
        block = block.push(buttons.wrap());
    }
    anything.then(|| block.into())
}

// ── Sources view ─────────────────────────────────────────────────────────

/// Task 110: "Add a folder that may contain private files?" -- Task 062's
/// dialog shape: the title asks, the confirm button names the action, Cancel
/// (and Escape) add nothing. The folder's path is shown so the user knows
/// which one is being asked about. Rendered by whichever page asked
/// (`sources_view`, `search_view`).
fn private_folder_dialog(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;
    let path = state
        .pending_folder_add
        .as_ref()
        .map(|p| p.path.as_str())
        .unwrap_or_default();
    let content = column![
        title(tokens, sc, tr(locale, MessageKey::AddSensitiveTitle)),
        text(path.to_string()).size(theme::meta_s(tokens, sc)),
        text(crate::i18n::fmt_add_sensitive_body(locale))
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
        hrow![
            components::ghost(
                &state.snora_tokens,
                tr(locale, MessageKey::Cancel),
                Some(Message::CancelAddSensitiveFolder)
            ),
            components::secondary(
                &state.snora_tokens,
                tr(locale, MessageKey::AddSensitiveConfirm),
                Some(Message::ConfirmAddSensitiveFolder)
            ),
        ]
        .spacing(tokens.spacing.md)
        .wrap(),
    ]
    .spacing(tokens.spacing.lg);
    page(tokens, content)
}

pub fn sources_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    // Task 110: the private-folder question, when the Folders page asked it.
    if state.visible_confirmation() == Some(crate::state::Confirmation::AddSensitiveFolderOnFolders)
    {
        return private_folder_dialog(state);
    }

    // Task 062: the removal confirmation, laid out like the reset one.
    // Task 073: the same `removal_target` lookup `visible_confirmation` uses.
    if let Some(folder) = (state.visible_confirmation()
        == Some(crate::state::Confirmation::RemoveSource))
    .then(|| state.removal_target())
    .flatten()
    {
        let content = column![
            title(
                tokens,
                sc,
                crate::i18n::fmt_remove_source_title(locale, &folder.display_name),
            ),
            text(tr(locale, MessageKey::SourceRemoveConfirmBody))
                .size(theme::body_s(tokens, sc))
                .line_height(theme::body_lh(tokens)),
            hrow![
                components::ghost(
                    &state.snora_tokens,
                    tr(locale, MessageKey::Cancel),
                    Some(Message::CancelRemoveSource)
                ),
                components::danger(
                    &state.snora_tokens,
                    tr(locale, MessageKey::SourceRemoveConfirm),
                    Some(Message::ConfirmRemoveSource)
                ),
            ]
            .spacing(tokens.spacing.md)
            .wrap(),
        ]
        .spacing(tokens.spacing.lg);
        return page(tokens, content);
    }

    // Task 114: "Stop including subfolders?", laid out like the removal
    // confirmation (Task 062) and shown only while it is the visible one
    // (Task 069). The counted line is there only with a count.
    if let Some(folder) = (state.visible_confirmation()
        == Some(crate::state::Confirmation::NarrowFolder))
    .then(|| state.narrow_target())
    .flatten()
    {
        let mut content = column![
            title(tokens, sc, tr(locale, MessageKey::NarrowFolderTitle)),
            text(folder.display_path.clone()).size(theme::meta_s(tokens, sc)),
            text(tr(locale, MessageKey::NarrowFolderBody))
                .size(theme::body_s(tokens, sc))
                .line_height(theme::body_lh(tokens)),
        ]
        .spacing(tokens.spacing.lg);
        if let Some(files) = state.narrow_file_count {
            content = content.push(
                text(crate::i18n::fmt_narrow_folder_counted(locale, files))
                    .size(theme::body_s(tokens, sc))
                    .line_height(theme::body_lh(tokens)),
            );
        }
        content = content.push(
            hrow![
                components::ghost(
                    &state.snora_tokens,
                    tr(locale, MessageKey::Cancel),
                    Some(Message::CancelNarrowFolder)
                ),
                components::danger(
                    &state.snora_tokens,
                    tr(locale, MessageKey::NarrowFolderConfirm),
                    Some(Message::ConfirmNarrowFolder)
                ),
            ]
            .spacing(tokens.spacing.md)
            .wrap(),
        );
        return page(tokens, content);
    }

    // Task 047: no second add-folder dialog while one is open.
    let add_folder = (!state.add_source_picker_in_progress).then_some(Message::RequestAddSource);
    let add_btn = components::icon_secondary(
        tokens,
        sc,
        char::from(lucide::FolderPlus),
        tr(locale, MessageKey::SourcesAddFolder),
        add_folder.clone(),
    );
    // Task 140 §2.3: "Or type a path manually…" was only ever in the
    // placeholder, which disappears the moment someone starts typing
    // and is not reliably announced -- the same words now stand above
    // the field as a visible label too, so the instruction is not lost
    // either way. The placeholder itself is empty now, not a second
    // copy of the label.
    let add_input = text_input("", &state.source_path_input)
        .on_input(Message::SourcePathChanged)
        .on_submit(Message::SubmitSourcePath)
        // Task 072: matches the Add Folder button beside it.
        .size(theme::body_s(tokens, sc))
        .padding(components::input_padding(tokens))
        .style(components::text_input_style(tokens));

    let mut content = column![
        heading(tokens, sc, tr(locale, MessageKey::SourcesTitle)),
        text(tr(locale, MessageKey::SourcesPathInputPlaceholder)).size(theme::meta_s(tokens, sc)),
        hrow![add_btn, container(add_input).width(Length::Fill)]
            .spacing(tokens.spacing.sm)
            .wrap(),
    ];

    if state.sources.is_empty() {
        content = content.push(
            column![
                title(tokens, sc, tr(locale, MessageKey::SourcesEmptyTitle)),
                text(tr(locale, MessageKey::SourcesEmptyBody))
                    .size(theme::body_s(tokens, sc))
                    .line_height(theme::body_lh(tokens)),
            ]
            .spacing(tokens.spacing.sm),
        );
    } else {
        for (i, card) in state.sources.iter().enumerate() {
            // RFC-037 §7/§17 (Task 035): the source's persisted status
            // decides which refresh action applies. The state label is
            // `SourceCard::state_label_key` (Task 108): unreachable first,
            // then Preparing, Needs update, Ready. "Prepare again" stays
            // while a folder prepares -- asking twice is harmless, and the
            // button should not come and go.
            use orbok_core::SourceStatus;
            let status_label = tr(locale, card.state_label_key());
            let refresh_action = match card.status {
                SourceStatus::Active => Some(MessageKey::SourceActionPrepareAgain),
                SourceStatus::Missing | SourceStatus::PermissionDenied => {
                    Some(MessageKey::SourceActionCheckAgain)
                }
                SourceStatus::Paused | SourceStatus::Removed => None,
            };
            let refresh_action = refresh_action.map(|key| {
                (
                    tr(locale, key),
                    Message::SourceRefreshRequested(card.source_id.clone()),
                )
            });
            // RFC-037 §17.3 (Task 035): the "Folder not found" wireframe's
            // explanatory line -- shown only for Missing, matching §17's
            // other cards (17.1/17.2/17.4), which carry no such line.
            let detail = matches!(card.status, SourceStatus::Missing)
                .then(|| tr(locale, MessageKey::SourceFolderNotFoundDetail));
            let summary = source_summary(
                locale,
                card.indexed,
                card.stale,
                card.failed,
                card.no_text_found,
            );
            content = content.push(source_card(
                tokens,
                sc,
                &state.snora_tokens,
                card.display_name.clone(),
                card.display_path.clone(),
                summary,
                status_label,
                detail,
                components::choice(
                    tokens,
                    format!("source-scope-{}", card.source_id),
                    vec![
                        components::ChoiceOption::new(
                            true,
                            tr(locale, MessageKey::SearchScopeSubfolders).to_string(),
                        ),
                        components::ChoiceOption::new(
                            false,
                            tr(locale, MessageKey::SearchScopeOnly).to_string(),
                        ),
                    ],
                    Some(card.covers_subfolders),
                    Vec::new(),
                    {
                        let source_id = card.source_id.clone();
                        move |covers_subfolders: bool| {
                            if covers_subfolders {
                                Message::WidenFolder(source_id.clone())
                            } else {
                                // Narrowing asks first (Task 114).
                                Message::AskNarrowFolder(source_id.clone())
                            }
                        }
                    },
                ),
                refresh_action,
                state.selected_source == Some(i),
                // Task 062: the button was unlabelled, and removed directly.
                tr(locale, MessageKey::SourceActionRemoveFromOrbok),
                Message::AskRemoveSource(card.source_id.clone()),
                &card.source_id,
            ));
        }
    }
    page(tokens, content)
}

// ── Indexing view ────────────────────────────────────────────────────────

pub fn indexing_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;
    let h = state.health;

    let mut cells = hrow![health_cell(
        tokens,
        sc,
        tr(locale, FileCountState::Ready.label_key()),
        h.indexed
    )]
    .spacing(tokens.spacing.sm);
    if h.queued > 0 || state.show_advanced {
        cells = cells.push(health_cell(
            tokens,
            sc,
            tr(locale, MessageKey::IndexingHealthQueued),
            h.queued,
        ));
    }
    if h.stale > 0 || state.show_advanced {
        cells = cells.push(health_cell(
            tokens,
            sc,
            tr(locale, FileCountState::NeedsUpdate.label_key()),
            h.stale,
        ));
    }
    if h.failed > 0 || state.show_advanced {
        cells = cells.push(health_cell(
            tokens,
            sc,
            tr(locale, FileCountState::Failed.label_key()),
            h.failed,
        ));
    }

    // RFC-036 §14.1 (RFC-056 Slice 4): the literal "preparing"/"ready"
    // copy, not RFC-041's abandoned `SearchPreparingFolder`/
    // `SearchPartialReadiness` (removed -- see `i18n.rs`). Named to a
    // specific folder when exactly one folder has unfinished work (Task 108:
    // the cards follow preparation now, so which one is known).
    let status = if h.queued == 0 {
        files_ready_for_search(locale, h.indexed)
    } else {
        let mut preparing = state.sources.iter().filter(|c| c.is_preparing());
        match (preparing.next(), preparing.next()) {
            (Some(only), None) => preparing_folder_for_search(locale, &only.display_name),
            _ => tr(locale, MessageKey::IndexingRunning).to_string(),
        }
    };

    let mut content = column![
        heading(tokens, sc, tr(locale, MessageKey::IndexingTitle)),
        cells.wrap(),
        // Review 189 §2: two of the three possible contents can wrap --
        // the "ready" branch is two sentences, and the "preparing"
        // branch embeds a user-supplied, unbounded folder name, the same
        // reasoning already applied to recent-search entries and
        // fmt_query above. Harmless on the short "Indexing…" branch.
        text(status)
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
    ];

    if h.queued > 0 {
        content = content.push(job_progress(
            &state.snora_tokens,
            tr(locale, MessageKey::IndexingRunning),
            None,
        ));
    }

    page(tokens, content)
}

// ── Storage view ─────────────────────────────────────────────────────────

/// Task 081: the Advanced-view label for one RFC-011 §11 storage category.
fn storage_category_label(locale: Locale, category: orbok_core::StorageCategory) -> String {
    use orbok_core::StorageCategory::*;
    let key = match category {
        PersistentCatalog => MessageKey::StorageCategoryPersistentCatalog,
        KeywordIndex => MessageKey::StorageCategoryKeywordIndex,
        VectorIndex => MessageKey::StorageCategoryVectorIndex,
        SnippetCache => MessageKey::StorageCategorySnippetCache,
        SearchCache => MessageKey::StorageCategorySearchCache,
        TemporaryExtraction => MessageKey::StorageCategoryTemporaryExtraction,
        ModelFiles => MessageKey::StorageCategoryModelFiles,
        Logs => MessageKey::StorageCategoryLogs,
    };
    tr(locale, key).to_string()
}

pub fn storage_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    if state.visible_confirmation() == Some(crate::state::Confirmation::ResetCatalog) {
        let mut content = column![
            title(tokens, sc, tr(locale, MessageKey::StorageResetConfirmTitle)),
            text(tr(locale, MessageKey::StorageResetWarning))
                .size(theme::body_s(tokens, sc))
                .line_height(theme::body_lh(tokens)),
        ]
        .spacing(tokens.spacing.lg);
        // Task 092/094: counted, never estimated -- absent while the count
        // is in flight or unreadable (`reset_counts` is `None`), never a
        // placeholder zero. Reset itself never waits on this. The history
        // clause needs both a non-zero count and the "Remember recent
        // searches" setting itself -- a count alone cannot tell whether
        // the list showing is one reset is about to clear or one that
        // was already off and stale.
        if let Some(counts) = state.reset_counts {
            let includes_history = state.remember_recent_searches && counts.history > 0;
            content = content.push(
                text(fmt_reset_removes(
                    locale,
                    counts.folders,
                    counts.files,
                    includes_history,
                ))
                .size(theme::body_s(tokens, sc))
                .line_height(theme::body_lh(tokens)),
            );
        }
        content = content.push(
            hrow![
                components::ghost(
                    &state.snora_tokens,
                    tr(locale, MessageKey::Cancel),
                    Some(Message::CancelResetCatalog)
                ),
                components::danger(
                    &state.snora_tokens,
                    tr(locale, MessageKey::StorageResetConfirm),
                    Some(Message::ConfirmResetCatalog)
                ),
            ]
            .spacing(tokens.spacing.md)
            .wrap(),
        );
        return page(tokens, content);
    }

    // Task 099: the two rebuild confirmations share one shape, differing
    // only in title/button key and which message they send -- both read
    // `state.rebuild_file_count`, cleared and re-fetched whenever either
    // opens (`Message::AskDeleteKeywordIndex`/`AskDeleteVectorIndex`).
    for (confirmation, title_key, cancel_msg, confirm_msg) in [
        (
            crate::state::Confirmation::DeleteKeywordIndex,
            MessageKey::RebuildKeywordConfirmTitle,
            Message::CancelDeleteKeywordIndex,
            Message::ConfirmDeleteKeywordIndex,
        ),
        (
            crate::state::Confirmation::DeleteVectorIndex,
            MessageKey::RebuildVectorConfirmTitle,
            Message::CancelDeleteVectorIndex,
            Message::ConfirmDeleteVectorIndex,
        ),
    ] {
        if state.visible_confirmation() != Some(confirmation) {
            continue;
        }
        let mut content = column![
            title(tokens, sc, tr(locale, title_key)),
            text(tr(locale, MessageKey::RebuildConfirmBody))
                .size(theme::body_s(tokens, sc))
                .line_height(theme::body_lh(tokens)),
        ]
        .spacing(tokens.spacing.lg);
        // §2.3: counted, never estimated; no count (in flight, unreadable,
        // or genuinely zero -- `rebuild_file_count` is already `None` for
        // all three), no line.
        if let Some(files) = state.rebuild_file_count {
            content = content.push(
                text(fmt_rebuild_prepares(locale, files))
                    .size(theme::body_s(tokens, sc))
                    .line_height(theme::body_lh(tokens)),
            );
        }
        content = content.push(
            hrow![
                components::ghost(
                    &state.snora_tokens,
                    tr(locale, MessageKey::Cancel),
                    Some(cancel_msg)
                ),
                components::danger(
                    &state.snora_tokens,
                    tr(locale, MessageKey::RebuildConfirm),
                    Some(confirm_msg)
                ),
            ]
            .spacing(tokens.spacing.md)
            .wrap(),
        );
        return page(tokens, content);
    }

    let mut breakdown = column![
        text(tr(locale, MessageKey::StorageTitle)).size(theme::heading_s(tokens, sc)),
        text(tr(locale, MessageKey::StorageIntro))
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
    ]
    .spacing(tokens.spacing.xs);

    if state.storage_rows.is_empty() {
        // Task 081 (RFC-011 §13.1): never measured this session -- not a
        // zero, an explicit "ask for it" state, exact owner-approved copy.
        breakdown = breakdown.push(
            text(tr(locale, MessageKey::StorageNotCalculatedYet)).size(theme::body_s(tokens, sc)),
        );
        breakdown = breakdown.push(components::secondary(
            &state.snora_tokens,
            tr(locale, MessageKey::StorageCalculateNow),
            Some(Message::StorageMeasurementRequested),
        ));
    } else {
        // Task 081: the total is the sum of every *measured* category
        // except keyword_index/vector_index, whose bytes already live
        // inside persistent_catalog's own file-size measurement -- summing
        // them too would double-count. An Unknown category is left out of
        // the sum silently, not counted as zero: the total is honestly
        // "at least this many bytes", never claimed complete.
        let total_bytes: u64 = state
            .storage_rows
            .iter()
            .filter(|(cat, _)| {
                !matches!(
                    cat,
                    orbok_core::StorageCategory::KeywordIndex
                        | orbok_core::StorageCategory::VectorIndex
                )
            })
            .filter_map(|(_, m)| match m {
                orbok_core::StorageMeasurement::Measured { bytes, .. } => Some(*bytes),
                orbok_core::StorageMeasurement::Unknown => None,
            })
            .sum();
        breakdown = breakdown.push(title(tokens, sc, fmt_storage_total(locale, total_bytes)));
        breakdown = breakdown.push(components::secondary(
            &state.snora_tokens,
            tr(locale, MessageKey::StorageCalculateNow),
            Some(Message::StorageMeasurementRequested),
        ));

        if state.show_advanced {
            for (category, measurement) in &state.storage_rows {
                let label = storage_category_label(locale, *category);
                let line = match measurement {
                    orbok_core::StorageMeasurement::Measured { bytes, items } => {
                        fmt_storage_row(locale, &label, *bytes, *items)
                    }
                    orbok_core::StorageMeasurement::Unknown => format!(
                        "  {}",
                        fmt_label_value(
                            locale,
                            &label,
                            tr(locale, MessageKey::StorageValueUnknown)
                        )
                    ),
                };
                breakdown = breakdown.push(text(line).size(theme::meta_s(tokens, sc)));
            }
            // Task 081 §2: the cache file's own size, shown here since it
            // is a technical detail (several categories' bytes live inside
            // it, and it does not shrink to match them until a VACUUM --
            // Task 079 §2) rather than one of RFC-011's eight categories.
            if let Some(cache_bytes) = state.storage_cache_file_bytes {
                breakdown = breakdown.push(
                    text(fmt_storage_cache_size(locale, cache_bytes))
                        .size(theme::meta_s(tokens, sc)),
                );
            }
        } else {
            let mut search_index = 0u64;
            let mut ai_models = 0u64;
            let mut caches = 0u64;
            for (category, measurement) in &state.storage_rows {
                let bytes = match measurement {
                    orbok_core::StorageMeasurement::Measured { bytes, .. } => *bytes,
                    orbok_core::StorageMeasurement::Unknown => continue,
                };
                match category {
                    orbok_core::StorageCategory::KeywordIndex
                    | orbok_core::StorageCategory::VectorIndex => search_index += bytes,
                    orbok_core::StorageCategory::ModelFiles => ai_models += bytes,
                    orbok_core::StorageCategory::SnippetCache
                    | orbok_core::StorageCategory::SearchCache
                    | orbok_core::StorageCategory::TemporaryExtraction => caches += bytes,
                    _ => {}
                }
            }
            for (label, bytes) in [
                (
                    tr(locale, MessageKey::StorageGroupSearchIndex),
                    search_index,
                ),
                (tr(locale, MessageKey::StorageGroupModels), ai_models),
                (tr(locale, MessageKey::StorageGroupCaches), caches),
            ] {
                if bytes > 0 {
                    breakdown = breakdown.push(
                        text(fmt_storage_bucket(locale, label, bytes))
                            .size(theme::body_s(tokens, sc)),
                    );
                }
            }
        }
    }

    let mut content = column![
        breakdown,
        text(tr(locale, MessageKey::StorageSafeCleanupHeading)).size(theme::body_s(tokens, sc)),
        hrow![
            components::secondary(
                &state.snora_tokens,
                tr(locale, MessageKey::StorageClearSnippets),
                Some(Message::CleanSnippets)
            ),
            components::secondary(
                &state.snora_tokens,
                tr(locale, MessageKey::StorageClearSearchCache),
                Some(Message::CleanSearchCache)
            ),
            components::secondary(
                &state.snora_tokens,
                tr(locale, MessageKey::StorageClearTemporaryExtraction),
                Some(Message::CleanTemporaryExtraction)
            ),
            components::secondary(
                &state.snora_tokens,
                tr(locale, MessageKey::StorageRemoveReplacedStaleIndexes),
                Some(Message::RemoveReplacedStaleIndexes)
            ),
        ]
        .spacing(tokens.spacing.sm)
        .wrap(),
    ];

    // Task 099 (RFC-011 §14 criteria 5/6): rebuild actions, Advanced view
    // only -- they force hours of work on a large corpus (§2.1), so they
    // do not belong beside the ordinary Safe cleanup row. Keyword search
    // always works, so its button is unconditional; "search by meaning"
    // only has an index to rebuild when a model is actually configured.
    if state.show_advanced {
        let mut rebuild_row = hrow![components::secondary(
            &state.snora_tokens,
            tr(locale, MessageKey::StorageRebuildKeywordButton),
            Some(Message::AskDeleteKeywordIndex)
        )];
        if state.capability != SearchCapability::KeywordOnly {
            rebuild_row = rebuild_row.push(components::secondary(
                &state.snora_tokens,
                tr(locale, MessageKey::StorageRebuildVectorButton),
                Some(Message::AskDeleteVectorIndex),
            ));
        }
        content = content.push(rebuild_row.spacing(tokens.spacing.sm).wrap());
    }

    content = content
        .push(text(tr(locale, MessageKey::StorageDangerHeading)).size(theme::body_s(tokens, sc)));
    content = content.push(components::danger(
        &state.snora_tokens,
        tr(locale, MessageKey::StorageResetCatalog),
        Some(Message::AskResetCatalog),
    ));
    content = content.push(
        text(tr(locale, MessageKey::StorageResetWarning))
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
    );
    page(tokens, content)
}

// ── Models view ──────────────────────────────────────────────────────────

pub fn models_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;
    let available = tr(locale, MessageKey::ModelsStatusAvailable);
    let missing = tr(locale, MessageKey::ModelsStatusMissing);
    // Task 128: orbok has no reranker (Task 040 kept the contract, deleted
    // the wiring -- `SearchCapability` itself now has only the two
    // capabilities a user can actually have).
    let embedding = match state.capability {
        SearchCapability::KeywordOnly => missing,
        SearchCapability::Hybrid => available,
    };
    let mut content = column![
        heading(tokens, sc, tr(locale, MessageKey::ModelsTitle)),
        text(fmt_label_value(
            locale,
            tr(locale, MessageKey::ModelsEmbeddingRole),
            embedding
        ))
        .size(theme::body_s(tokens, sc)),
    ];
    if state.capability == SearchCapability::KeywordOnly {
        content = content.push(
            text(tr(locale, MessageKey::ModelsKeywordOnlyHint))
                .size(theme::meta_s(tokens, sc))
                .line_height(theme::meta_lh(tokens)),
        );
    }
    if let Some(provenance) = state.active_model_provenance {
        let status = match provenance {
            crate::state::ModelProvenance::AppManaged => {
                tr(locale, MessageKey::ModelTrustAppVerified)
            }
            crate::state::ModelProvenance::UserSupplied => {
                tr(locale, MessageKey::ModelTrustUserSupplied)
            }
        };
        content = content.push(
            text(fmt_label_value(
                locale,
                tr(locale, MessageKey::ModelsVerification),
                status,
            ))
            .size(theme::body_s(tokens, sc)),
        );
    }
    page(tokens, content)
}

/// Language, as a choice row (Task 118). Task 140 §1.2: shared between
/// Settings and the wizard's first screen -- the same component, the
/// same copy, not a lookalike built twice.
pub(crate) fn language_choice_row(state: &AppState) -> Element<'_, Message> {
    let tokens = &state.tokens;
    components::choice(
        tokens,
        "language",
        Locale::ALL
            .iter()
            .map(|candidate| components::ChoiceOption::new(*candidate, candidate.display_name()))
            .collect(),
        Some(state.locale),
        Vec::new(),
        Message::SetLocale,
    )
}

/// Text size, as a choice row (Task 118). See
/// [`language_choice_row`]'s own comment for why this is shared with
/// the wizard rather than duplicated.
pub(crate) fn text_scale_choice_row(state: &AppState) -> Element<'_, Message> {
    let tokens = &state.tokens;
    let sc = state.text_scale;
    let locale = state.locale;
    components::choice(
        tokens,
        "text-scale",
        TextScale::ALL
            .iter()
            .map(|candidate| {
                components::ChoiceOption::new(*candidate, tr(locale, candidate.label_key()))
            })
            .collect(),
        Some(sc),
        Vec::new(),
        Message::SetTextScale,
    )
}

// ── Settings view ────────────────────────────────────────────────────────

pub fn settings_view(state: &AppState) -> Element<'_, Message> {
    let locale = state.locale;
    let tokens = &state.tokens;
    let sc = state.text_scale;

    // Task 118: theme is a choice too, shown as `components::choice`
    // (the chosen option marked, none drawn disabled) -- language and
    // text size are the same shape, built above and shared with the
    // wizard's first screen (Task 140 §1.2).
    let theme_row = components::choice(
        tokens,
        "theme",
        Theme::ALL
            .iter()
            .map(|candidate| {
                components::ChoiceOption::new(*candidate, tr(locale, candidate.label_key()))
            })
            .collect(),
        Some(state.theme),
        Vec::new(),
        Message::SetTheme,
    );

    let content = column![
        heading(tokens, sc, tr(locale, MessageKey::SettingsTitle)),
        // Language
        text(tr(locale, MessageKey::SettingsLanguageHeading)).size(theme::body_s(tokens, sc)),
        language_choice_row(state),
        // Theme
        text(tr(locale, MessageKey::SettingsThemeHeading)).size(theme::body_s(tokens, sc)),
        theme_row,
        text(tr(locale, MessageKey::SettingsThemeHint))
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
        // Text size
        text(tr(locale, MessageKey::SettingsTextScaleHeading)).size(theme::body_s(tokens, sc)),
        text_scale_choice_row(state),
        // Accessibility: a switch, and what it does beneath it.
        components::switch(
            &state.snora_tokens,
            "reduce-motion",
            tr(locale, MessageKey::SettingsReduceMotion),
            state.reduced_motion,
            Message::SetReducedMotion,
        ),
        text(tr(locale, MessageKey::SettingsReduceMotionHint))
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
        // CVD note (always-on — informational, not a toggle)
        text(tr(locale, MessageKey::SettingsCvdNote))
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
        // Privacy
        text(tr(locale, MessageKey::SettingsPrivacyHeading)).size(theme::body_s(tokens, sc)),
        text(tr(locale, MessageKey::SettingsPrivacyLocalOnly))
            .size(theme::body_s(tokens, sc))
            .line_height(theme::body_lh(tokens)),
        // RFC-042: Remember recent searches, a switch, and its note.
        components::switch(
            &state.snora_tokens,
            "remember-recent-searches",
            tr(locale, MessageKey::RememberRecentSearches),
            state.remember_recent_searches,
            Message::ToggleRememberRecentSearches,
        ),
        text(tr(locale, MessageKey::RecentSearchesPrivacyNote))
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
        recent_searches_clear_control(state),
        // Advanced view: a switch (its label is the heading), and its hint.
        components::switch(
            &state.snora_tokens,
            "advanced-view",
            tr(locale, MessageKey::SettingsAdvancedHeading),
            state.show_advanced,
            |_| Message::ToggleAdvanced,
        ),
        text(tr(locale, MessageKey::SettingsAdvancedHint))
            .size(theme::meta_s(tokens, sc))
            .line_height(theme::meta_lh(tokens)),
    ];
    page(tokens, content)
}
