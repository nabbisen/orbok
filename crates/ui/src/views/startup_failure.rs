//! Task 071: the window shown when orbok cannot start.
//!
//! A startup failure used to reach only stderr, which a desktop launch never
//! shows -- on Windows, with no console at all, the app simply did not
//! appear. This is a separate, minimal iced application: no `AppState`, no
//! catalog, no subscriptions beyond Escape. Its only action is Close; "start
//! again" means relaunching, so nothing is ever half-open.

use crate::components;
use crate::i18n::{Locale, MessageKey, startup_failed_data_folder_body, tr};
use crate::theme::{self, TextScale, Theme};
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::widget::{column, container, text};
use iced::{Element, Length, Padding};
use snora::design::Tokens;

/// Why startup failed, as the window explains it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupFailureCause {
    /// The data folder could not be created, authorised or opened.
    DataFolder { path: String },
    /// The data was written by a newer orbok.
    NewerData,
    /// Anything else.
    Other,
}

/// The window's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupFailureMessage {
    /// Close, Escape: exit.
    Close,
    /// The OS's own color scheme and contrast preference, reported once by
    /// the boot `Task` (Review 316 §3; HANDOFF-066 follow-up §4: scheme and
    /// contrast, not scheme alone). This screen has no stored theme setting
    /// to defer to -- there is no `AppState`, and the settings file may
    /// itself be what failed -- so it always follows the system, the same
    /// as the main app's own default.
    SystemThemeMode(snora::system::SystemAppearance),
}

/// Everything the window renders. Tokens are passed in explicitly, since
/// there is no `AppState`.
#[derive(Debug, Clone)]
pub struct StartupFailureScreen {
    pub cause: StartupFailureCause,
    pub locale: Locale,
    pub theme: Theme,
    pub tokens: Tokens,
}

impl StartupFailureScreen {
    /// This screen's theme for a given OS mode (Task 138 follow-up, Review
    /// 316 §3): always `Theme::System` resolved -- there is no stored
    /// setting here to defer to, so "whatever the OS prefers right now" is
    /// the only sensible default, through the one place that turns a mode
    /// into a concrete theme ([`Theme::resolved`]), not a second,
    /// independent resolution rule.
    pub fn resolve_theme(system_appearance: snora::system::SystemAppearance) -> Theme {
        Theme::System.resolved(system_appearance)
    }

    pub fn title(&self) -> String {
        tr(self.locale, MessageKey::StartupFailedTitle).to_string()
    }

    /// The body for this cause, in this locale.
    pub fn body(&self) -> String {
        match &self.cause {
            StartupFailureCause::DataFolder { path } => {
                startup_failed_data_folder_body(self.locale, path)
            }
            StartupFailureCause::NewerData => {
                tr(self.locale, MessageKey::StartupFailedNewerDataBody).to_string()
            }
            StartupFailureCause::Other => {
                tr(self.locale, MessageKey::StartupFailedOtherBody).to_string()
            }
        }
    }

    pub fn iced_theme(&self) -> iced::Theme {
        crate::shell::iced_theme_for(self.theme, &self.tokens)
    }

    /// snora 0.77 (RFC-161): `render` answers Tab for a window that is
    /// only `render`, but this window has none -- it is not an
    /// `AppLayout`, so it gets nothing for free. Wrapped in
    /// `snora::keyboard::answer_tab` so Tab still reaches the Close
    /// button here, same as every other window.
    pub fn view(&self) -> Element<'_, StartupFailureMessage> {
        let tokens = &self.tokens;
        let sc = TextScale::default();
        let content = column![
            crate::views::title(tokens, sc, self.title()),
            text(self.body())
                .size(theme::body_s(tokens, sc))
                .line_height(theme::body_lh(tokens)),
            snora::control(
                text(tr(self.locale, MessageKey::StartupFailedClose))
                    .size(theme::body_s(tokens, sc)),
                components::direction(),
            )
            .on_press(StartupFailureMessage::Close)
            .style(components::filled(tokens)),
        ]
        .spacing(tokens.spacing.md);
        let page: Element<'_, StartupFailureMessage> = container(content)
            .padding(Padding::from([tokens.spacing.xl, tokens.spacing.xl]))
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        snora::keyboard::answer_tab(page)
    }
}

/// The window's keyboard: Escape closes, like the button.
pub fn startup_failure_key(key: &Key) -> Option<StartupFailureMessage> {
    match key {
        Key::Named(Named::Escape) => Some(StartupFailureMessage::Close),
        _ => None,
    }
}
