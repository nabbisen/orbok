//! Application shell (RFC-027): snora `AppLayout` with a two-level navigation:
//! a vertical sidebar for the three top-level groups (Search, AI, Settings) and
//! a horizontal tab bar for the sub-views within each group.
//!
//! RFC-034: [`key_to_message`] is the pure keyboard-map function. It is called
//! from `orbok` via an `iced::keyboard::on_key_press` subscription. Keeping
//! it here (in `orbok-ui`) means it is unit-testable without the iced runtime.

use crate::i18n::{MessageKey, tr};
use crate::state::Confirmation;
use crate::state::{AppState, Message, NavGroup, ViewId, WizardKind};
use crate::views;
use iced::Element;
use snora::lucide;
use snora::{
    AppLayout, Icon, LayoutDirection, SideBar, SideBarItem, Tab, TabBar,
    design::widget::{app_side_bar, app_tab_bar},
    render,
};

/// Everything [`key_to_message`] needs beyond the raw key event, snapshotted
/// once per frame by `orbok`'s keyboard subscription (RFC-034 §2.1.1 / Task
/// 024).
///
/// Deliberately not `&AppState`: this travels through
/// `iced::Subscription::with`, which requires its payload to be `Hash` (and,
/// separately, cloning the whole app state into every subscription rebuild
/// would be wasteful). Each field is the smallest piece of state that
/// changes *which* keyboard shortcut applies, not the data behind it --
/// `selected_source_id` carries the one string `Enter` would need to build
/// `Message::SourceRemoved`, not the source list itself.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyboardContext {
    /// Approximates real widget focus (iced 0.14 cannot query it directly);
    /// see [`Message::FocusSearch`]'s own doc comment for why this is an
    /// approximation, not a certainty.
    pub text_input_focused: bool,
    pub active_view: ViewId,
    pub confirm_reset: bool,
    /// Task 062: the folder removal confirmation is open.
    pub confirm_remove_source: bool,
    /// Task 114: the "stop including subfolders" question is open and on
    /// screen.
    pub confirm_narrow_folder: bool,
    pub confirm_clear_history: bool,
    /// Task 099: the "prepare keyword search again" confirmation is open.
    pub confirm_delete_keyword_index: bool,
    /// Task 099: the "prepare search by meaning again" confirmation is open.
    pub confirm_delete_vector_index: bool,
    /// Task 110: the private-folder question is open **and on screen** (on
    /// whichever page asked).
    pub confirm_add_sensitive_folder: bool,
    /// `None` when the startup wizard is not active.
    pub wizard_kind: Option<WizardKind>,
    /// The source `Enter` would remove, if the Sources view has one
    /// selected. `None` either because nothing is selected or because the
    /// Sources view is not active.
    pub selected_source_id: Option<String>,
    /// The search result `Enter` would open (HANDOFF-041 §3), if the Search
    /// view has one selected. `None` either because nothing is selected or
    /// because the Search view is not active.
    pub selected_result: Option<usize>,
}

/// Map a key event to a [`Message`], or `None` to let iced handle it normally.
///
/// **Text-input safety:** when `ctx.text_input_focused` is `true`, only
/// global shortcuts that do *not* intercept printable characters are fired
/// (Ctrl/Cmd combos, Escape, and `Tab`, which text inputs also expect to
/// move focus rather than insert). Arrow keys and Enter are suppressed
/// while text input has focus so typing is never hijacked.
///
/// This function is pure and contains no iced runtime state, so it can be
/// called from tests without a display server.
pub fn key_to_message(
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
    ctx: &KeyboardContext,
) -> Option<Message> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    match key {
        // Ctrl/Cmd + K  →  focus global search input (works from any view).
        Key::Character(c) if c.as_str() == "k" && modifiers.command() => Some(Message::FocusSearch),
        // Ctrl/Cmd + ,  →  open Settings.
        Key::Character(c) if c.as_str() == "," && modifiers.command() => {
            Some(Message::Switch(ViewId::Settings))
        }
        // Ctrl/Cmd + 1..6  →  jump directly to a view (RFC-034 §2.1.1 /
        // Task 024 §3.2), in the order the sidebar and tab bars show them
        // (Task 124 review §3.2: `ViewId::shortcut_order`, not a hand-written
        // list, so this cannot diverge from what is on screen again). The
        // same primary-modifier convention as the two shortcuts above, for
        // the same cross-platform reason Ctrl+K uses `command()` rather than
        // `Modifiers::CTRL`.
        //
        // Task 140 §1a.6: kept deliberately, not replaced by snora's own
        // `Shortcuts::digits(Digits::SideBar)`. snora's keys address the
        // sidebar's three top-level *groups*; orbok's own switch between
        // the *six views* (`ViewId::shortcut_order`) -- a different,
        // finer-grained target. Adopting snora's binding here would
        // change what Ctrl/Cmd+1..6 does, not just how it is wired.
        Key::Character(c)
            if modifiers.command()
                && c.as_str().len() == 1
                && c.as_str()
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_digit() && ch != '0') =>
        {
            let digit = c.as_str().chars().next().unwrap().to_digit(10).unwrap();
            let index = digit as usize - 1;
            ViewId::shortcut_order().nth(index).map(Message::Switch)
        }
        // Ctrl/Cmd + R  →  RFC-037 §10.2 manual refresh for the selected
        // source (Task 035). The conventional "refresh" key, and free:
        // nothing else in this map binds it. Refresh is not a confirmation
        // of anything, so it has its own key rather than Enter.
        Key::Character(c)
            if modifiers.command() && c.as_str() == "r" && ctx.active_view == ViewId::Sources =>
        {
            ctx.selected_source_id
                .clone()
                .map(Message::SourceRefreshRequested)
        }
        // Delete  →  Task 062: open the removal confirmation for the selected
        // folder. Never removes by itself. Only on Folders, only when not
        // typing (Delete in a text box deletes characters), and only with no
        // dialog open. Backspace too: on macOS the key labelled "delete" is
        // `Named::Backspace` (winit 0.30 maps kVK 0x33 to Backspace; only the
        // separate forward-delete key, absent on laptop keyboards, gives
        // `Named::Delete`).
        Key::Named(Named::Delete | Named::Backspace)
            if !ctx.text_input_focused
                && ctx.active_view == ViewId::Sources
                && !ctx.confirm_reset
                && !ctx.confirm_remove_source
                && !ctx.confirm_narrow_folder
                && !ctx.confirm_clear_history
                && !ctx.confirm_delete_keyword_index
                && !ctx.confirm_delete_vector_index
                && !ctx.confirm_add_sensitive_folder
                && ctx.wizard_kind.is_none() =>
        {
            ctx.selected_source_id.clone().map(Message::AskRemoveSource)
        }
        // Tab / Shift+Tab  →  move focus. Originally (RFC-034 §2.1.1 /
        // Task 024 §3.1) among the only widgets iced 0.14 can focus at
        // all, `text_input`/`text_editor`; Task 151 §2.3 widened what
        // this reaches without changing this match arm, by widening
        // what the *Task* does (see [`focus_traverse`]'s own comment).
        // Not gated on `text_input_focused` -- moving focus while
        // inside a text input is exactly what Tab is for. Plain Tab and
        // Shift+Tab only: a chord (Ctrl/Alt/Logo+Tab) is not Tab, the
        // same rule `snora::keyboard::traverse` itself enforces, so a
        // future "next tab" binding on one of those has nothing here to
        // conflict with. Unlike the rest of this map, the actual focus
        // movement is not this function's job: it returns the *intent*,
        // and `orbok` turns it into a `Task` via [`focus_traverse`] (see
        // that call site's own comment).
        Key::Named(Named::Tab)
            if modifiers.shift()
                && !(modifiers.control() || modifiers.alt() || modifiers.logo()) =>
        {
            Some(Message::FocusPrevious)
        }
        Key::Named(Named::Tab) if !(modifiers.control() || modifiers.alt() || modifiers.logo()) => {
            Some(Message::FocusNext)
        }
        // Escape on the Downloading page  →  request cancellation (Task
        // 027 §3.1, Task 025's Cancel button). Must come before the
        // general Escape arm below: `DismissOverlay` is handled entirely
        // by `AppState::update`, which is pure UI state and cannot issue
        // the backend effect this needs (setting the cancellation flag);
        // binding the `Message` directly here reaches `model_flow::reduce`
        // instead, exactly as the mouse-driven Cancel button already does
        // (see `main.rs:97`'s unconditional `model_flow::reduce` call).
        Key::Named(Named::Escape) if ctx.wizard_kind == Some(WizardKind::Downloading) => {
            Some(Message::CancelDownloadInProgress)
        }
        // Escape  →  close any open overlay / dialog; restore focus to
        // trigger. `AppState::update`'s `DismissOverlay` handler decides
        // what "close" means from the state it already holds (confirm
        // dialogs, the wizard, list selections) -- see that handler's own
        // comment for why the decision lives there and not here.
        Key::Named(Named::Escape) => Some(Message::DismissOverlay),
        // Enter while a text input is (approximately) focused  →  submit
        // search. Unchanged from before Task 024.
        Key::Named(Named::Enter) if ctx.text_input_focused => Some(Message::SubmitSearch),
        // Enter while NOT typing  →  whatever this screen's primary/
        // confirming action is, if any (RFC-034 §2.1.1 / Task 024 §3.4):
        // a confirm dialog's Confirm or the active wizard page's forward
        // action. Never a destructive action on a list selection (Task 062). `confirm_message` is the
        // one place that decision is made, so `Enter` and a mouse click
        // on the matching button always dispatch the identical `Message`
        // -- there is no separate "keyboard version" of any of these
        // actions to drift out of sync.
        Key::Named(Named::Enter) => confirm_message(ctx),
        // Arrow keys  →  move the selection the active view owns, only
        // when NOT typing. Search and Sources each have their own list
        // and their own pair of messages (RFC-034 §2.1.1 / Task 024 §3.3)
        // -- gating on `active_view` is what stops, say, Sources' arrows
        // from silently moving Search's selection underneath it.
        Key::Named(Named::ArrowDown)
            if !ctx.text_input_focused && ctx.active_view == ViewId::Search =>
        {
            Some(Message::SelectNextResult)
        }
        Key::Named(Named::ArrowUp)
            if !ctx.text_input_focused && ctx.active_view == ViewId::Search =>
        {
            Some(Message::SelectPrevResult)
        }
        Key::Named(Named::ArrowDown)
            if !ctx.text_input_focused && ctx.active_view == ViewId::Sources =>
        {
            Some(Message::SelectNextSource)
        }
        Key::Named(Named::ArrowUp)
            if !ctx.text_input_focused && ctx.active_view == ViewId::Sources =>
        {
            Some(Message::SelectPrevSource)
        }
        // Everything else: let iced handle it (printable keys, etc.).
        _ => None,
    }
}

/// The `Task` for `Message::FocusNext`/`FocusPrevious` (Task 151 §2.3):
/// `snora::keyboard::traverse`, not iced's own `focus_next`/
/// `focus_previous`. iced's own operation only ever reaches
/// `text_input`/`text_editor`; snora's own controls (`snora::control`,
/// `toggler`, `radio_group` -- Task 151 §2.1/§2.2's conversions)
/// register as focus targets through snora's own focus system, which
/// `traverse`'s operation walks and iced's does not. `traverse` also
/// carries focus on from the control last clicked (RFC-121) rather
/// than always restarting from the top, a behaviour iced's own two
/// operations do not have.
///
/// `forward` is `true` for `Message::FocusNext` (plain Tab), `false`
/// for `Message::FocusPrevious` (Shift+Tab) -- `key_to_message`'s own
/// Tab arms already decided that from the real key event (and already
/// rejected a chord), so this reconstructs only the one bit `traverse`
/// itself reads; the reconstruction is exact because snora's own rule
/// for the un-chorded case (Tab vs. Shift+Tab, nothing else) is exactly
/// what those two arms already enforce.
pub fn focus_traverse(forward: bool) -> iced::Task<Message> {
    let modifiers = if forward {
        iced::keyboard::Modifiers::empty()
    } else {
        iced::keyboard::Modifiers::SHIFT
    };
    snora::keyboard::traverse(
        iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
        modifiers,
    )
    .unwrap_or_else(iced::Task::none)
}

/// What `Enter` (while not typing) confirms, if anything -- the single
/// place that decision is made for [`key_to_message`]. Each arm returns
/// the *exact* `Message` the corresponding button's `on_press` already
/// uses, so this never introduces a second, keyboard-only code path for
/// any of these actions; `model_flow::reduce` and the handlers in
/// `crates/app/src/main.rs` that give some of them real backend effects
/// (starting a download, resetting the catalog, clearing history) run
/// identically regardless of whether the message originated from a click
/// or from here.
fn confirm_message(ctx: &KeyboardContext) -> Option<Message> {
    if ctx.confirm_reset {
        return Some(Message::ConfirmResetCatalog);
    }
    // Task 062: Enter confirms only inside an open confirmation -- iced 0.14
    // buttons cannot take focus, so without it keyboard-only users could not
    // confirm at all (RFC-034 §5.3 amendment).
    if ctx.confirm_remove_source {
        return Some(Message::ConfirmRemoveSource);
    }
    if ctx.confirm_narrow_folder {
        return Some(Message::ConfirmNarrowFolder);
    }
    if ctx.confirm_delete_keyword_index {
        return Some(Message::ConfirmDeleteKeywordIndex);
    }
    if ctx.confirm_delete_vector_index {
        return Some(Message::ConfirmDeleteVectorIndex);
    }
    if ctx.confirm_add_sensitive_folder {
        return Some(Message::ConfirmAddSensitiveFolder);
    }
    if ctx.confirm_clear_history {
        return Some(Message::ConfirmClearRecentSearches);
    }
    if let Some(kind) = ctx.wizard_kind {
        return match kind {
            // Setup's primary action, DownloadModel (Task 027 §3.2/§3.3
            // in the review request -- corrects Review 185 §4's reasoning,
            // verified live before relying on it). Setup and CheckedNotOk
            // each also render a `text_input` with its own
            // `on_submit(WizardValidate)`; the concern when Task 024 first
            // shipped this map was that a global Enter binding here could
            // fire *alongside* that native submit and double-dispatch.
            // That concern does not hold: iced's `text_input` calls
            // `shell.capture_event()` on every Enter it receives while it
            // genuinely has focus (`iced_widget::text_input`, the
            // `Key::Named(Named::Enter)` arm inside its `is_focused` guard
            // -- unconditional on modifiers), and `iced::keyboard::listen()`
            // -- the subscription `key_to_message` runs through -- only
            // ever receives events the widget tree left
            // `Status::Ignored` (`iced_futures::keyboard::listen`'s own
            // filter). A captured Enter never reaches this function at
            // all. Verified against the real running app, not just read
            // from source: with the path input Tab-focused and text
            // typed, Enter reached only `WizardValidate` (the Checked
            // page rendered, not DownloadConsent); with nothing focused,
            // the same Enter reached only this arm (DownloadConsent
            // rendered). No path produced both. `CheckedNotOk`'s own
            // primary action is `WizardValidate` itself -- already
            // reachable through the text input's native submit whenever
            // it has focus -- so it stays unbound here rather than bind a
            // second, redundant path to the same message; not reconsidered
            // further since it was outside this task's scope.
            WizardKind::Setup => Some(Message::DownloadModel),
            WizardKind::CheckedNotOk => None,
            WizardKind::DownloadConsent => Some(Message::ConfirmModelDownload),
            WizardKind::CheckedOk | WizardKind::ReadyIdle | WizardKind::ReadyFailed => {
                Some(Message::WizardAccept)
            }
            // Task 057: the load-failed step's "Try again".
            WizardKind::ReadyLoadFailed => Some(Message::WizardRetryModelLoad),
            WizardKind::DownloadFailed => Some(Message::RetryModelDownload),
            // Downloading's only action is Cancel (Task 025), reachable
            // via Escape above -- not Enter, since Escape is already the
            // convention this map uses for "stop/back out" actions
            // (DownloadConsent's own Cancel mirrors the same key). Ready
            // while a save is in flight has nothing to confirm either.
            WizardKind::Downloading | WizardKind::ReadyInFlight => None,
        };
    }
    // HANDOFF-041 §3: the same `OpenResult` the selected row's Open file
    // button sends. Reached only when not typing -- Enter in the search box
    // is `SubmitSearch`, above.
    if ctx.active_view == ViewId::Search {
        return ctx.selected_result.map(Message::OpenResult);
    }
    None
}

fn tab_action_to_msg(action: snora::TabAction<ViewId>) -> Message {
    let snora::TabAction::Pressed(id) = action;
    Message::Switch(id)
}

/// Task 136: `app_tab_bar` derives its own label geometry from the tokens
/// it is given, so this takes `&SnoraTokens` -- tightened from a base
/// `&Tokens` every call site already happened to pass correctly (Task
/// 127), so deref coercion alone cannot let a future call quietly regress
/// it.
fn build_tab_bar(
    tokens: &crate::theme::SnoraTokens,
    tabs: Vec<Tab<ViewId>>,
    active: ViewId,
) -> Element<'static, Message> {
    app_tab_bar(
        tokens.for_snora_widget(),
        TabBar { tabs, active },
        &tab_action_to_msg,
        LayoutDirection::Ltr,
    )
}

/// The iced application wrapper around [`AppState`].
#[derive(Default)]
pub struct OrbokApp {
    pub state: AppState,
    /// Whether the global search text input currently holds keyboard focus.
    /// Tracked so [`key_to_message`] can distinguish text entry from navigation.
    pub search_focused: bool,
}

impl OrbokApp {
    /// The `KeyboardContext` the key subscription is built from (Task 069:
    /// one construction, shared by `orbok` and the tests, so a test can never
    /// check a hand-built copy of this logic).
    pub fn keyboard_context(&self) -> KeyboardContext {
        let state = &self.state;
        KeyboardContext {
            text_input_focused: self.search_focused,
            active_view: state.active_view,
            // Task 069: only the confirmation on screen can be confirmed.
            confirm_reset: state.visible_confirmation() == Some(Confirmation::ResetCatalog),
            confirm_remove_source: state.visible_confirmation() == Some(Confirmation::RemoveSource),
            confirm_narrow_folder: state.visible_confirmation() == Some(Confirmation::NarrowFolder),
            confirm_clear_history: state.visible_confirmation()
                == Some(Confirmation::ClearRecentSearches),
            confirm_delete_keyword_index: state.visible_confirmation()
                == Some(Confirmation::DeleteKeywordIndex),
            confirm_delete_vector_index: state.visible_confirmation()
                == Some(Confirmation::DeleteVectorIndex),
            confirm_add_sensitive_folder: matches!(
                state.visible_confirmation(),
                Some(
                    Confirmation::AddSensitiveFolderOnFolders
                        | Confirmation::AddSensitiveFolderOnSearch
                )
            ),
            wizard_kind: state.wizard.as_ref().map(crate::state::WizardState::kind),
            selected_source_id: state
                .selected_source
                .and_then(|i| state.sources.get(i))
                .map(|card| card.source_id.clone()),
            selected_result: (state.active_view == ViewId::Search)
                .then_some(state.selected_result)
                .flatten(),
        }
    }

    pub fn with_state(state: AppState) -> Self {
        Self {
            state,
            search_focused: false,
        }
    }

    pub fn update(&mut self, message: Message) {
        if matches!(message, Message::FocusSearch) {
            self.search_focused = true;
        }
        // Typing in search clears the focus flag (next keypress will be text).
        if matches!(message, Message::QueryChanged(_)) {
            self.search_focused = false;
        }
        self.state.update(&message);
    }

    pub fn view(&self) -> Element<'_, Message> {
        let locale = self.state.locale;
        // Task 127, Review 305 §2: `AppState::snora_tokens` is the one Tokens
        // copy every snora-drawn surface reads, so Text size reaches all of
        // them -- see `theme::snora_tokens`'s own doc comment for the rule
        // and for why this must never reach `body_s`/`title_s`/`heading_s`.
        // A field, not a local: `snora::design::notice::Notice` stores its
        // `&'a Tokens` reference for as long as the `Element<'a, _>` it
        // returns, and `view()`'s own output is tied to `&self`'s lifetime --
        // a value computed fresh inside this function cannot outlive it.
        let snora_tokens = &self.state.snora_tokens;

        // Task 064: the one notice region, above the wizard and above every
        // view, so a notice is visible wherever the user acted.
        let notice_region: Option<Element<'_, Message>> =
            self.state.notice.as_ref().map(|notice| {
                iced::widget::container(views::friendly_notice(
                    snora_tokens,
                    locale,
                    notice,
                    self.state.notice_action.is_some(),
                ))
                .padding(self.state.tokens.spacing.md)
                .into()
            });

        // ── Startup wizard takes priority ──────────────────────────────
        if self.state.wizard.is_some() {
            let wizard = views::wizard_view(&self.state);
            return match notice_region {
                Some(notice) => iced::widget::column![notice, wizard].into(),
                None => wizard,
            };
        }

        // ── Sidebar: three top-level groups ───────────────────────────
        let sidebar_items: Vec<SideBarItem<Message, NavGroup>> = vec![
            SideBarItem {
                view_id: NavGroup::Search,
                icon: Icon::Lucide(lucide::Search),
                tooltip: tr(locale, MessageKey::NavSearch).to_string(),
                on_press: Message::SwitchGroup(NavGroup::Search),
            },
            SideBarItem {
                view_id: NavGroup::Ai,
                icon: Icon::Lucide(lucide::BrainCircuit),
                tooltip: tr(locale, MessageKey::NavAi).to_string(),
                on_press: Message::SwitchGroup(NavGroup::Ai),
            },
            SideBarItem {
                view_id: NavGroup::Settings,
                icon: Icon::Lucide(lucide::Settings),
                tooltip: tr(locale, MessageKey::NavSettings).to_string(),
                on_press: Message::SwitchGroup(NavGroup::Settings),
            },
        ];
        let side_bar = app_side_bar(
            snora_tokens.for_snora_widget(),
            SideBar {
                items: sidebar_items,
                active: self.state.active_view.group(),
            },
            LayoutDirection::Ltr,
        );

        // ── Tab bar: the pages of the active group, from the one list ────
        // Task 124 review: every group shows its bar, a one-page group included
        // (Search shows a single "Search" tab), so every page's title starts at
        // the same height and the bar always names where the user is.
        let group = self.state.active_view.group();
        let tab_bar_el: Element<'_, Message> = build_tab_bar(
            snora_tokens,
            ViewId::pages(group)
                .iter()
                .map(|view| Tab {
                    id: *view,
                    label: tr(locale, view.label_key()).to_string(),
                    icon: None,
                })
                .collect(),
            self.state.active_view,
        );

        // ── Active page body ───────────────────────────────────────────
        let page_body = match self.state.active_view {
            ViewId::Search => views::search_view(&self.state),
            ViewId::Sources => views::sources_view(&self.state),
            ViewId::Indexing => views::indexing_view(&self.state),
            ViewId::Storage => views::storage_view(&self.state),
            ViewId::Models => views::models_view(&self.state),
            ViewId::Settings => views::settings_view(&self.state),
        };

        // Compose: the notice region (if any), then the tab bar (if any),
        // then the page body.
        let mut body = iced::widget::column![].spacing(0);
        if let Some(notice) = notice_region {
            body = body.push(notice);
        }
        body = body.push(tab_bar_el);
        let body: Element<'_, Message> = body.push(page_body).into();

        render(AppLayout::new(body).side_bar(side_bar))
    }

    pub fn title(&self) -> String {
        tr(self.state.locale, MessageKey::AppTitle).to_string()
    }

    /// Map the active snora token palette to an `iced::Theme` so iced uses
    /// the correct background, text, and accent colors. Without this, iced
    /// always renders with its built-in Light theme regardless of which snora
    /// preset is active.
    ///
    /// `iced::Theme::Custom` accepts an `iced::theme::Palette` with six roles.
    /// We map the snora palette's semantic roles to those six fields.
    pub fn iced_theme(&self) -> iced::Theme {
        iced_theme_for(self.state.theme, &self.state.tokens)
    }
}

/// The `iced::Theme` for a snora token palette. Shared by the main window
/// and the startup-failure window (Task 071), which has no `AppState`.
pub fn iced_theme_for(theme: crate::theme::Theme, tokens: &snora::design::Tokens) -> iced::Theme {
    use snora::design::style::color::to_iced_color;
    let p = &tokens.palette;
    let is_dark = matches!(
        theme,
        crate::theme::Theme::Dark | crate::theme::Theme::HighContrastDark
    );
    let palette = iced::theme::Palette {
        background: to_iced_color(p.background),
        text: to_iced_color(p.text_primary),
        primary: to_iced_color(p.accent),
        success: to_iced_color(p.success),
        warning: to_iced_color(p.warning),
        danger: to_iced_color(p.danger),
    };
    let name = if is_dark { "orbok-dark" } else { "orbok-light" };
    iced::Theme::custom(name, palette)
}
