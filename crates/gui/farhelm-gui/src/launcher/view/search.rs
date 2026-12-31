//! The session launcher's command field turns a typed word into one choice in the draft. What a query offers is
//! [`crate::launcher::search`]'s. This module applies the choice and shares one results list between the left pane and
//! the narrow window popover. The empty pane's history and templates live in [`start`].
//!
//! `CONTRACT/launcher-composer.md` (the launch-composer search). Ported from the old launcher's search box and results
//! area (`list/create_form.rs`, the `.launch-composer-search` markup and its key handler, and `accept_search_result`
//! with `apply_search_result` in `list/create_form/draft.rs`) at reference commit `24bc0580`. Here's the TLDR:
//!
//! - **Typing** opens the pane's results or, in a narrow window, a non-focusing popover. Focus stays in the field,
//!   which preselects the row an exact word names ([`crate::launcher::search::Results::default`]).
//!   Up and Down move the highlighted row, wrapping, and the list keeps it in view. Escape, or a press outside, closes
//!   the results and keeps what was typed. With results closed, the dialog handles Escape (R-N11WK).
//! - **Enter** on an empty field takes the highlighted setup or template, or the main action if none is highlighted.
//!   Either choice must have reached the screen. If narrowing removes the pick and Enter beats presentation of
//!   the new action, Enter takes nothing and explains the loss (R-WHFSN). With text, Enter reopens closed results,
//!   takes the highlighted row, or explains the first refusal if only unavailable setups match. With no matches the
//!   message stays.
//!   A vanished explicit choice consumes Enter, keeps the query and shows an inline warning. A held Enter does nothing
//!   (R-9RDJC), so holding it after a pick cannot launch the pick.
//! - **Taking a row** (Enter or a click) makes the one edit it names through the same draft method a hand edit uses,
//!   then empties the box and closes the results, with focus back in the box for the next word; choosing Custom moves
//!   focus on to its flags, as choosing it by hand does. An agent type or model taken on the Command tab switches to
//!   the Agent tab, where they belong. A row that would change what this launcher holds fixed (Restart with's agent
//!   type, host, folder and name, Replace with's host and destination, or a new environment's home) shows as disabled.
//!   A refusal that reaches apply keeps the query and closes results so its reason can show below the field.
//! - **A `tl:` row** applies its template to the draft through the templates' own application path, as a template
//!   shortcut's press in the open launcher does (`crate::templates::dispatch::search_row_batch`); a template that
//!   does not apply changes nothing, and the launcher's refusal note says why below the field.
//!   Save as template disables both lists' template rows. A missing template still gets the
//!   vanished-choice warning, since closing the panel won't bring it back.
//!   While the helm cannot give its templates, `tl:` shows the helm's words in
//!   the results instead of rows.
//!
//! - **Rows from the chosen host's launch history.** A saved folder becomes the folder as a pick from the folder list
//!   does (leaving a managed checkout, keeping the tab). A model from a past launch chooses the agent type it ran with
//!   and the model as that type's custom id. A recent setup fills the draft as a click on an empty-pane row does
//!   ([`Launcher::take_recent`]) and never launches, from Enter either: the old search row only
//!   filled, and R-Q6GC6's Enter that launches is the empty pane's highlighted row. A setup carrying a retired
//!   container choice, a new environment's setup in Replace with, or a folder or setup from a history that is no longer
//!   the chosen host's, is refused below the field. A new environment's folder is its fixed home, so folder rows
//!   and Browse ignore clicks and explain why on Enter (`environment_refusal`). A setup can bring its own place.
//!
//! What the box holds besides the draft (the open results, the highlight, the last refusal) is the launcher's alone;
//! what is typed is the field's own text, read when the rows are needed, never copied.

use farhelm_proto::session_requests::LaunchHistoryEntry;
use farhelm_proto::ui_channel::HostView;
use std::cell::RefCell;

use farhelm_proto::{LaunchPermission, RETIRED_CONTAINER_REASON, join_permission_flags};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, WeakEntity,
    Window, div, px,
};

use super::field_list::{Drawn, FieldList, step};
use super::host_name_with_phase;
use super::host_picker::{HostChoiceId, environment_mark};
use super::recents::{RecentRefusal, RecentSurface, recent_hover, wrapper_tail};
use super::{LAUNCH_CANCELED, Launcher, TEMPLATE_AND_LAUNCH_DROPPED, TEMPLATE_DROPPED};
use crate::assets::{Icon, TERMINAL_FONT};
use crate::components::{
    HoverHelp, OptionRow, Role, ScrollBox, Vertical, chips_and_words, command_field,
    command_heading, command_icon_tile, key_chip, scroll_detail_page, warn_badge,
};
use crate::environment_ui::ProviderUi;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity::short_name;
use crate::launcher::custom_registration::CustomRegistration;
use crate::launcher::draft::{Field, Install, Mode, Tab, joined};
use crate::launcher::recents::{
    SetupKey, destination_label, experimental_setup, permission_presentation, setup_key,
    summary_before_permissions, summary_without_wrapper, wrapper_summary,
};
use crate::launcher::search::{Inputs, Results, Row, Scope, scoped, search};
use crate::launcher::words::EXPERIMENTAL_BADGE;
use crate::prompt::ActionFrame;
use crate::theme::{self, metrics};

mod start;

/// The mode and (for Restart) tab stay fixed. The source can start working while the
/// dialog is open, so the Return hint and help follow the live action on the button.
pub(super) struct CommandWords {
    pub(super) placeholder: &'static str,
    label: &'static str,
    help: &'static str,
    action: &'static str,
    hint: &'static str,
}

/// Keep the list and input names aligned even when typing hides the placeholder.
pub(super) fn command_words(mode: &Mode, tab: Tab, working: bool) -> CommandWords {
    match mode {
        Mode::New | Mode::Clone { .. } => CommandWords {
            placeholder: "type an agent, host, folder, model or name…",
            label: "Choose an agent, host, folder, model or session name",
            help: "Type an agent, host, folder, model, effort, permission, or session name, then press Enter to apply it. Press Enter with an empty box to launch.",
            action: "launches",
            hint: "Enter on an empty field launches",
        },
        Mode::ReplaceWith { .. } => CommandWords {
            placeholder: "type an agent, model, effort, permission or name…",
            label: "Choose an agent, model, effort, permission or session name",
            help: "Type an agent, model, effort, permission or session name and press Enter to apply it. Press Enter with an empty box to replace the session.",
            action: "replaces",
            hint: "Enter on an empty field replaces",
        },
        Mode::RestartWith(_) => {
            let (placeholder, label, help) = match tab {
                Tab::Agent => (
                    "type a model, effort or permission…",
                    "Choose a model, effort or permission",
                    "Type a model, effort or permission and press Enter to apply it.",
                ),
                Tab::Command => (
                    "edit the command below, or press Enter",
                    "Restart command",
                    "You can edit the command below.",
                ),
            };
            let (action, hint) = if working {
                (
                    "stops & restarts",
                    "Enter on an empty field stops and restarts",
                )
            } else {
                ("restarts", "Enter on an empty field restarts")
            };
            CommandWords {
                placeholder,
                label,
                help,
                action,
                hint,
            }
        }
    }
}

/// The dialog adds the source title to these words. The input keeps the short placeholder.
pub(super) const fn command_title(mode: &Mode) -> &'static str {
    match mode {
        Mode::New => "New session",
        Mode::Clone { .. } => "Clone session",
        Mode::ReplaceWith { .. } => "Replace session",
        Mode::RestartWith(_) => "Restart session",
    }
}

/// The same Return symbol appears beside what it does in the empty field and on the action itself.
pub(super) const RETURN_KEY: &str = "⏎";
/// Several lines of a message can stay visible without the header taking over a short window.
const COMMAND_NOTICE_HEIGHT: f32 = 88.;
/// The results' element id (`.launch-composer-search-results`), which tests find them by.
const SEARCH_RESULTS: &str = "launcher-search-results";
/// A row was offered when the user chose it, but that choice no longer exists.
pub(super) const STALE_ROW: &str =
    "That option is no longer available. Pick another from the list.";
/// Both template lists give this reason until the panel closes (R-B589R).
pub(super) const TEMPLATE_SAVE_PANEL_OPEN: &str =
    "Finish or cancel saving the template before applying one.";

/// The right side still needs room for the address and several agent controls to share rows.
const MIN_WIDE_FORM_WIDTH: f32 = 650.;

/// Leave room for choices at the shortest supported window height. A recent setup's longer details (its Custom
/// approval flags and wrapper prefix, R-BW6CV) page inside the footer.
const MAX_RECENT_FLAGS_HEIGHT: f32 = 140.;

/// The 250-pixel pane leaves at least 650 pixels for the address and agent controls on its right. Use the same
/// horizontal inset as DialogFrame so the two-column threshold is based on the card, not the whole window.
pub(super) fn command_pane_fits(window: &Window) -> bool {
    crate::desktop::linux_title_bar::content_area(window)
        .size
        .width
        >= px(start::PANE_WIDTH + MIN_WIDE_FORM_WIDTH) + metrics::DIALOG_SIDE_MARGIN * 2.
}

/// A remembered source and an empty pane's keyboard target both follow the row, never its current index.
#[derive(Clone, Debug, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "only the source, keyboard target and its shown snapshot hold setup identities"
)]
pub(super) enum SetupSource {
    Recent(Option<Install>, SetupKey),
    Template(String),
}

impl SetupSource {
    /// A host's setup belongs to the installation that offered it. New-environment history belongs to the helm.
    pub(super) fn recent(entry: &LaunchHistoryEntry, host: Option<&HostView>) -> Self {
        let install = if entry.target.is_none() {
            host.map(Install::of)
        } else {
            None
        };
        Self::Recent(install, setup_key(entry))
    }

    /// Whether Enter on this row of the empty search is also a press of Launch (R-Q6GC6). A template only fills the form.
    pub(super) fn enter_launches(&self) -> bool {
        matches!(self, Self::Recent(..))
    }
}

/// Identity captured when an arrow or a presented row makes an explicit choice. Host history rows also carry the
/// installation that offered them, even when the next installation happens to offer an identical row.
#[derive(Clone)]
struct SearchChoice {
    row: Row,
    history_install: Option<Install>,
}

impl SearchChoice {
    /// Bind just the choices that depend on the host's history. A model already offered by the helm is independent
    /// of the installation, even if the same model was also in the current host's history.
    fn new(row: &Row, launcher: &Launcher, cx: &App) -> Self {
        let host_history = match row {
            Row::Folder(_) => true,
            Row::HistoryModel { id, harness } => !launcher.has_environment_model(*harness, id, cx),
            Row::Recent { entry, .. } => entry.target.is_none(),
            _ => false,
        };
        let history_install = if host_history {
            launcher.chosen_host(cx).map(Install::of)
        } else {
            None
        };
        Self {
            row: row.clone(),
            history_install,
        }
    }

    /// Resolve against the current results without falling back to a different row or installation.
    fn position(&self, results: &Results, host: Option<&HostView>) -> Option<usize> {
        if let Some(install) = &self.history_install
            && host.map(Install::of).as_ref() != Some(install)
        {
            return None;
        }
        results
            .rows
            .iter()
            .position(|row| same_search_choice(row, &self.row))
    }
}

/// What the search box holds besides the draft and its own text. None of it is shared with another surface.
#[derive(Default)]
pub(super) struct SearchBox {
    /// The narrow results popover. Both presentations choose their default against the current rows, since a live
    /// update can insert a row ahead of an exact match.
    list: FieldList,
    /// Wide results are part of the dialog and need no floating layer. Only one presentation is open at a time.
    inline_results: bool,
    /// The field retains focus. Down explicitly starts navigating the empty pane and Up from the first row clears it.
    start_highlight: Option<SetupSource>,
    /// Enter uses the displayed start row or main action. A resize can withdraw the row before its next frame is shown.
    start_enter_frame: ActionFrame<Option<SetupSource>>,
    /// The choice can stay valid across suspension. Its wake disclosure gates launching,
    /// independently of the choice frame that lets Enter fill the form.
    recent_wake: ActionFrame<super::WakeTarget>,
    /// The highlighted recent setup or template that was withdrawn (the pane narrowed away, even before a frame drew the
    /// pick), until a frame has been shown since.
    /// Enter in that gap explains the lost choice (R-WHFSN) instead of dropping silently, so a user who pressed it for
    /// the row does not press again thinking the key was missed: in Replace with that second Enter would delete the
    /// source, and in Restart with it would stop a working agent. Only the current snapshot can authorize Enter.
    withdrawn_start_choice: Option<SetupSource>,
    /// The last child revealed by keyboard navigation, so drawing after a mouse wheel does not undo the scroll.
    pub(super) pane_revealed: Option<usize>,
    /// The setup or last template that filled the form. Hand edits leave its provenance visible until Reset.
    pub(super) source: Option<SetupSource>,
    /// Why the last pick changed nothing, shown until another edit, pick or Reset. A reason
    /// specific to Save as template also goes away when the panel closes.
    pub(super) refusal: Option<HostSentence>,
    /// A deliberate arrow pick survives live updates until Enter can take it or explain its disappearance.
    typed_choice: Option<SearchChoice>,
    /// The matching viewport can be drawn in a separate popover after the command field itself. Share its scroll
    /// handle with the field's key listener, indexed by the same setup identity as the keyboard highlight.
    recent_detail: RefCell<Option<RecentDetail>>,
}

/// Keep wheel and key offsets through redraws of the same choice. Another setup starts at the top of its details,
/// even if it shares most of its words with this one.
struct RecentDetail {
    source: SetupSource,
    scroll: ScrollHandle,
}

impl Launcher {
    /// What the box's text offers now, against the draft, the catalog and the registry's hosts as they stand.
    pub(in crate::launcher) fn search_results(&self, cx: &App) -> Results {
        let query = self.search.text(cx);
        // The search reads hosts by value; a launcher sees a handful, so the copy is cheap.
        let hosts = self.hosts(cx);
        // Every template, as the templates' own rows give them, which the search filters; only a `tl:` query reads them.
        let templates = if scoped(&query).0 == Scope::Templates {
            crate::templates::rows::rows("", cx)
        } else {
            Ok(Vec::new())
        };
        // The chosen host's history rows name that host as its own field does, phase included; a new environment's
        // setup names its own placement.
        let host = self.chosen_host(cx).map(host_name_with_phase);
        let history = self.recent_history(cx);
        // Empty unless the query is `gh:` (`checkout`).
        let repositories = self.search_repositories(cx);
        let destination_held = self.draft.holds(Field::Destination);
        search(&Inputs {
            folder_fixed: destination_held || self.draft.target.is_some(),
            missing_setup: &|entry| self.missing_setup(entry, cx).is_some(),
            recents_held: destination_held || self.browse_pending(),
            query: &query,
            tab: self.draft.tab,
            harness: self.draft.agent.harness,
            permissions: self.draft.agent.permissions,
            model: self.draft.agent.model.as_deref(),
            catalog: self.catalog.as_deref(),
            custom_agents: &self
                .store
                .read(cx)
                .collections()
                .ordered::<farhelm_proto::custom_agents::CustomAgent>(),
            catalog_pending: self.catalog.is_none() && self.catalog_error.is_none(),
            hosts: &hosts,
            offered_environments: &if scoped(&query).0 == Scope::Host {
                self.search_providers(&hosts, cx)
            } else {
                Vec::new()
            },
            templates: templates.as_deref(),
            history: history.as_ref(),
            host_history: self.host_history_state(cx),
            environment_history: self.environment_history_state(cx),
            host: host.as_ref(),
            repositories: &repositories,
            repository_history: self.repository_read(),
        })
    }

    /// Search and stale clicks must agree with the Host menu even while the registry
    /// is empty. Keep only the identities so a pick resolves the current target.
    fn search_providers(&self, hosts: &[HostView], cx: &App) -> Vec<farhelm_proto::ProviderKind> {
        if hosts.is_empty() {
            return Vec::new();
        }
        self.offered_environments(cx)
            .iter()
            .map(|target| target.provider())
            .collect()
    }

    /// Forget the keyboard's explicit choice when the user closes the results or edits the field.
    /// This includes any pick lost to a resize, since a later Enter is a new choice.
    pub(super) fn reset_search_highlight(&mut self) {
        self.search_box.typed_choice = None;
        self.search_box.withdrawn_start_choice = None;
        self.search_box.pane_revealed = None;
        self.search_box.recent_detail.get_mut().take();
    }

    /// A sole result can look selected without an arrow pick. Rename fixtures require the explicit choice.
    #[cfg(test)]
    pub(crate) fn has_explicit_search_choice(&self) -> bool {
        self.search_box.typed_choice.is_some()
    }

    /// Whether the results are open: opened by the box and not since closed by the layer manager.
    pub(super) fn search_open(&self, window: &Window, cx: &App) -> bool {
        self.search_box.inline_results || self.search_box.list.is_open(window, cx)
    }

    /// Resolve a deliberate arrow pick by identity. A missing row takes Enter with it until another choice is made.
    fn search_highlight(&self, results: &Results, cx: &App) -> Option<usize> {
        if let Some(picked) = &self.search_box.typed_choice {
            return picked.position(results, self.chosen_host(cx));
        }
        (results.default < results.rows.len()).then_some(results.default)
    }

    /// The user typed in the box: forget the last refusal, preselect what the new text names, and show the results
    /// (or close them when the text offers nothing to show, an emptied box).
    pub(super) fn search_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_box.refusal = None;
        self.reset_search_highlight();
        self.search_box.start_highlight = None;
        let results = self.search_results(cx);
        if results.rows.is_empty() && results.message.is_none() && results.reason.is_none() {
            self.close_search(window, cx);
        } else if !self.search_open(window, cx) {
            self.open_search(window, cx);
        }
        cx.notify();
    }

    /// Up or Down in the box: move the highlighted row, wrapping, while the results are open and have rows.
    pub(super) fn search_arrow(
        &mut self,
        arrow: Vertical,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.search.text(cx).is_empty() && command_pane_fits(window) {
            self.search_box.refusal = None;
            self.search_box.withdrawn_start_choice = None;
            self.step_start_choice(arrow, cx);
            return;
        }
        if !self.search_open(window, cx) {
            return;
        }
        let results = self.search_results(cx);
        let from = self.search_highlight(&results, cx);
        self.search_box.refusal = None;
        self.search_box.typed_choice = step(from, arrow, results.rows.len())
            .map(|index| SearchChoice::new(&results.rows[index], self, cx));
        cx.notify();
    }

    /// Down may have picked a row since the last draw. Without invalidation a narrow frame with no
    /// highlight could reuse the main action shown before Down. Check for that loss both on
    /// redraw and at Enter, whichever sees the new width first. A pick lost before any frame drew it still counts:
    /// Down already took Enter away from the main action, so Enter explains the loss rather than doing nothing.
    fn withdraw_start_choice(&mut self) {
        if let Some(lost) = self.search_box.start_highlight.take() {
            self.search_box.start_enter_frame.clear();
            self.search_box.withdrawn_start_choice = Some(lost);
        }
    }

    /// Enter in the box (see the module docs). `held` is an auto-repeat, which does nothing.
    pub(super) fn search_enter(&mut self, held: bool, window: &mut Window, cx: &mut Context<Self>) {
        if held || self.hook_save_holds_form(cx) {
            return;
        }
        // Literally empty, as the old check was: a box holding only spaces is a query, and never launches.
        if self.search.text(cx).is_empty() {
            if !command_pane_fits(window) {
                self.withdraw_start_choice();
            }
            let row = self.search_box.start_highlight.clone();
            // Enter can take only the row or main action the user saw. An arrow step or a resize can change
            // that choice before presentation. Even a visible Stop and restart warning cannot tell us whether
            // the user meant to stop the agent or apply a template.
            if !self
                .search_box
                .start_enter_frame
                .current()
                .is_some_and(|frame| frame.shown() == Some(&row))
            {
                // An arrow step that is merely not yet shown stays silent: the user still sees a current choice,
                // and the next frame shows the one Enter will take.
                if let Some(lost) = self.search_box.withdrawn_start_choice.clone() {
                    self.refuse_stale_choice(None, window, cx);
                    if lost.enter_launches() {
                        self.drop_waiting_launch(cx);
                    }
                }
                return;
            }
            if let Some(row) = row {
                let refused = self.take_start_choice(&row, true, window, cx);
                // That Enter was the user's last press of Launch, and it was just refused.
                if refused && row.enter_launches() {
                    self.drop_waiting_launch(cx);
                }
                return;
            }
            self.close_search(window, cx);
            self.press(window, cx);
            return;
        }
        if !self.search_open(window, cx) {
            self.reset_search_highlight();
            self.open_search(window, cx);
            cx.notify();
            return;
        }
        let results = self.search_results(cx);
        if let Some(index) = self.search_highlight(&results, cx) {
            self.take_search_row(results.rows[index].clone(), window, cx);
        } else if let Some(choice) = &self.search_box.typed_choice {
            let reason = self.withdrawn_row_reason(&choice.row, cx);
            self.refuse_stale_choice(reason, window, cx);
        } else if let Some(row @ Row::Recent { .. }) = results.rows.first()
            && let Some(reason) = self.pick_refusal(row, cx)
        {
            // With only unavailable setups, nothing can be preselected. Explain
            // the first refusal without treating an unhighlighted row as a pick.
            self.search_box.refusal = Some(reason);
            self.close_search(window, cx);
            cx.notify();
        }
    }

    /// A click can arrive after the frame that offered its row is already out of date. Reuse the current choice
    /// when its identity still matches, and otherwise preserve the query for another choice.
    fn take_drawn_search_row(
        &mut self,
        picked: &SearchChoice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hook_save_holds_form(cx) {
            return;
        }
        let mut results = self.search_results(cx);
        if let Some(index) = picked.position(&results, self.chosen_host(cx)) {
            self.take_search_row(results.rows.swap_remove(index), window, cx);
        } else {
            let reason = self.withdrawn_row_reason(&picked.row, cx);
            self.refuse_stale_choice(reason, window, cx);
        }
    }

    /// A stale registration cannot reach the choice handler. Explain its absence using the live catalog,
    /// since a failed read cannot establish that the user needs to register it again.
    fn withdrawn_row_reason(&self, row: &Row, cx: &App) -> Option<HostSentence> {
        let Row::CustomAgent { id, .. } = row else {
            return None;
        };
        let registration = CustomRegistration::read(self.store.read(cx).collections(), id);
        super::choices::custom_registration_words(
            &registration,
            "That custom agent is no longer registered",
        )
    }

    /// Consume the stale choice. Closing results exposes the inline warning even in the narrow popover layout.
    fn refuse_stale_choice(
        &mut self,
        reason: Option<HostSentence>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_box.refusal = Some(
            reason.unwrap_or_else(|| HostSentence::new("launcher-refusal-reason").text(STALE_ROW)),
        );
        self.close_search(window, cx);
        cx.notify();
    }

    /// Refuse an unavailable pick below the field. A successful pick empties the box, closes
    /// the results and keeps focus in the box (Custom's flags take it instead).
    fn take_search_row(&mut self, row: Row, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(refusal) = self.pick_refusal(&row, cx) {
            self.search_box.refusal = Some(refusal);
            // The results would cover the reason; closing them keeps the query, and Enter opens them again.
            self.close_search(window, cx);
            cx.notify();
            return;
        }
        let mark = Mark::take(cx);
        self.search_box.refusal = None;
        self.search.set_text("", window, cx);
        self.close_search(window, cx);
        let custom = row == Row::Permission(crate::launcher::search::SearchPermission::Custom);
        if !custom {
            // The box keeps focus for the next word. A click on a row leaves it there anyway (the results never take
            // focus); this covers a row taken while something else held focus.
            focus::focus_in_layer(&self.search.focus_handle(cx), &mark, window, cx);
        }
        // Check the result of the edit so every route back to Agent waits for presentation.
        let tab = self.draft.tab;
        self.apply_search_row(row, window, cx);
        if self.draft.tab != tab {
            self.launch_revision += 1;
        }
        cx.notify();
    }

    /// With no default, Enter checks the first row for the same refusal as an explicit pick.
    /// A held field takes precedence over a retired setup or a withdrawn choice.
    fn pick_refusal(&self, row: &Row, cx: &App) -> Option<HostSentence> {
        self.row_disabled(row, cx).or_else(|| {
            self.search_row_refusal(row, cx)
                .map(|words| HostSentence::new("launcher-refusal-reason").text(words))
        })
    }

    /// After [`Self::row_disabled`] checks the current draft, refuse retired setups and rows since withdrawn.
    fn search_row_refusal(&self, row: &Row, cx: &App) -> Option<String> {
        let stale = match row {
            Row::Recent { entry, .. } => {
                match self.recent_refusal(entry, RecentSurface::Search, cx)? {
                    RecentRefusal::Retired => return Some(RETIRED_CONTAINER_REASON.to_owned()),
                    RecentRefusal::Stale => true,
                    // The dispatch check in `row_disabled` already refused a held destination.
                    RecentRefusal::Held => {
                        debug_assert!(
                            false,
                            "a held destination is refused before the setup is looked at"
                        );
                        false
                    }
                }
            }
            Row::Folder(path) => !self.launch_history(cx).is_some_and(|history| {
                history
                    .folders
                    .iter()
                    .any(|folder| folder.display_cwd == *path)
            }),
            Row::NewEnvironment(provider) => !self
                .search_providers(&self.hosts(cx), cx)
                .contains(provider),
            Row::Host { id, .. } => self
                .store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(*id))
                .is_none_or(|host| host.is_session_owned),
            Row::Template(name) => self
                .store
                .read(cx)
                .collections()
                .get::<farhelm_proto::launcher::LaunchTemplate>(name)
                .is_none(),
            _ => false,
        };
        stale.then(|| STALE_ROW.to_owned())
    }

    /// Both lists use the same refusal for hover, assistive technology and Enter. The save panel
    /// blocks every template, even one that would repeat a held value as a no-op.
    fn row_disabled(&self, row: &Row, cx: &App) -> Option<HostSentence> {
        if let Row::Template(name) = row {
            if self.save_panel.is_some() {
                return Some(
                    HostSentence::new("launcher-refusal-reason").text(TEMPLATE_SAVE_PANEL_OPEN),
                );
            }
            if self.draft.holds(Field::Host) {
                return crate::templates::dispatch::held_row_refusal(
                    &self.draft,
                    name,
                    &self.hosts(cx),
                    cx,
                );
            }
        }
        self.held_row_reason(row)
            .map(|words| HostSentence::new("launcher-held-choice").text(words))
            .or_else(|| match row {
                Row::Recent { entry, .. }
                    if !crate::launcher::recents::retired_setup(&entry.selection) =>
                {
                    self.missing_setup(entry, cx)
                        .map(|reason| HostSentence::new("launcher-missing-setup").text(reason))
                }
                _ => None,
            })
            .or_else(|| {
                self.draft.target.as_ref()?;
                environment_refusal(row)
                    .map(|words| HostSentence::new("launcher-refusal-reason").text(words))
            })
            // The Browse row edits Folder before it starts a read. Refuse it before that edit.
            .or_else(|| {
                (matches!(row, Row::BrowsePath(_)) && self.browse_blocked(cx))
                    .then(|| HostSentence::new("launcher-held-choice").text(super::BROWSE_BLOCKED))
            })
    }

    /// Use the same words in a held row's help and in the refusal if a keyboard pick or an outdated row reaches it.
    fn held_row_reason(&self, row: &Row) -> Option<String> {
        // A plain folder pick cancels the read, just as it does in Folder's dropdown.
        // Switching hosts or destinations, restoring a setup and starting another read still wait.
        if self.browse_pending()
            && matches!(
                row,
                Row::Host { .. }
                    | Row::NewEnvironment(_)
                    | Row::Github(_)
                    | Row::Recent { .. }
                    | Row::BrowsePath(_)
            )
        {
            return Some(super::BROWSE_PENDING.into());
        }
        let field = self.held_by_row(row)?;
        let mode = if matches!(self.draft.mode, Mode::ReplaceWith { .. }) {
            "replace"
        } else {
            "restart"
        };
        Some(format!("You can't change the {field} during a {mode}."))
    }

    /// The field, in the old refusal's words, that taking `row` would change while this launcher holds it fixed: any
    /// agent type (a model too, unless it is one of the held agent type's own on the Agent tab), host, folder or name,
    /// even one naming the current value (R-THAT6: "search results and recent setups that set a held field never apply,
    /// even when they name its current value").
    fn held_by_row(&self, row: &Row) -> Option<&'static str> {
        let (field, words) = match row {
            Row::Harness(_) | Row::CustomAgent { .. } => (Field::AgentType, "agent type"),
            Row::Model { harness, .. } | Row::HistoryModel { harness, .. }
                if self.draft.tab != Tab::Agent || self.draft.agent.harness != Some(*harness) =>
            {
                (Field::AgentType, "agent type")
            }
            Row::Host { .. } | Row::NewEnvironment(_) => (Field::Host, "host"),
            // A recent setup sets the agent type too, but the old refusal named the destination, which every mode that
            // holds the agent type also holds.
            Row::UsePath(_)
            | Row::BrowsePath(_)
            | Row::Folder(_)
            | Row::Recent { .. }
            | Row::Github(_) => (Field::Destination, "destination"),
            Row::Name(_) => (Field::Name, "session name"),
            // A template's own fields are checked against what the launcher holds when it applies, which removes the
            // ones repeating a held value and refuses the rest (`crate::templates::apply`).
            Row::Model { .. }
            | Row::HistoryModel { .. }
            | Row::Effort(_)
            | Row::Permission(_)
            | Row::Template(_) => {
                return None;
            }
        };
        self.draft.holds(field).then_some(words)
    }

    /// Make `row`'s edit through the method the matching hand edit uses, so it has every effect that edit has.
    fn apply_search_row(&mut self, row: Row, window: &mut Window, cx: &mut Context<Self>) {
        match row {
            Row::Name(name) => {
                self.draft.edit_name(name);
                self.sync_fields(window, cx);
                self.changed(cx);
            }
            Row::NewEnvironment(provider) => {
                self.pick_host_choice(HostChoiceId::New(provider), window, cx)
            }
            Row::Host { id, .. } => self.pick_host(id, window, cx),
            Row::Harness(harness) => self.choose_harness(harness, window, cx),
            Row::CustomAgent { id, .. } => self.choose_custom_agent(&id, window, cx),
            // Through the templates' application path, as a template shortcut's press in the open launcher: it waits
            // for the catalog read if that is out. A refusal changes nothing and is said below the field.
            Row::Template(name) => self.apply_batch(
                crate::templates::dispatch::search_row_batch(name),
                window,
                cx,
            ),
            Row::Model {
                ref id, harness, ..
            }
            | Row::HistoryModel { ref id, harness } => {
                let same_agent = self.draft.agent.harness == Some(harness);
                let picked_agent = !same_agent || self.draft.tab != Tab::Agent;
                // The draft needs the original tab to compare permissions,
                // even when the model belongs to the already selected agent.
                let wrapper = self.remembered_wrapper(harness, None, cx);
                let edit = if matches!(row, Row::HistoryModel { .. }) {
                    self.draft.choose_history_model(
                        harness,
                        id,
                        self.catalog.as_deref(),
                        wrapper.as_deref(),
                    )
                } else {
                    self.draft.choose_catalog_model(
                        harness,
                        id,
                        self.catalog.as_deref(),
                        wrapper.as_deref(),
                    )
                };
                self.drop_typed_model(window, cx);
                self.chose(edit, window, cx);
                if picked_agent && self.draft.agent.harness == Some(harness) {
                    self.check_hook_question(window, cx);
                }
            }
            Row::Effort(effort) => self.choose_effort(effort, window, cx),
            Row::Permission(permission) => {
                self.choose_permissions(Some(permission.permission()), window, cx)
            }
            Row::UsePath(path) => {
                self.browse.forget_pending();
                // A folder taken from search is a pick, not typing: the folder list shows every recent folder again.
                self.folder_picked();
                self.draft.edit_folder(path);
                self.sync_fields(window, cx);
                self.changed(cx);
            }
            // The typed path as the folder, as "Use this path" makes it, and then its listing (`browse`).
            Row::BrowsePath(path) => {
                self.folder_picked();
                self.draft.edit_folder(path);
                self.sync_fields(window, cx);
                self.changed(cx);
                self.browse(cx);
            }
            // A saved folder is the host's history, and stays bound to its installation.
            Row::Folder(path) => {
                self.browse.forget_pending();
                self.folder_picked();
                self.take_history_folder(path, cx);
                self.sync_fields(window, cx);
                self.changed(cx);
            }
            // The empty pane's fill, as a click on its row makes it: it never launches, from Enter here either (the old
            // search row did not). `search_row_refusal` has already said why a setup cannot be taken.
            Row::Recent { entry, .. } => {
                let _ = self.take_recent(&entry, RecentSurface::Search, window, cx);
            }
            // A managed checkout of the repository, as the repository field's pick makes it (`checkout`).
            Row::Github(repo) => self.pick_repository(repo, window, cx),
        }
    }

    /// Use the pane at wide sizes, otherwise open under the field in a popover that never takes focus.
    fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if command_pane_fits(window) {
            self.search_box.inline_results = true;
            return;
        }
        self.search_box
            .list
            .open(SEARCH_RESULTS, draw_search_rows, window, cx);
    }

    /// Close the results if they are open. What was typed stays; the highlight goes, and the next opening sets it
    /// again.
    pub(super) fn close_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_box.inline_results = false;
        self.search_box.start_highlight = None;
        self.reset_search_highlight();
        self.search_box.list.close(window, cx);
    }

    /// Close and Escape both put the command results or highlight away first. Escape reaches the narrow
    /// popover directly, but Close belongs to the dialog, even when the popover covers part of it.
    pub(super) fn command_pane_active(&self, window: &Window, cx: &App) -> bool {
        self.search_open(window, cx) || self.search_box.start_highlight.is_some()
    }

    /// Tell the dismissal hook whether this press was the command pane's.
    pub(super) fn dismiss_command_pane(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.command_pane_active(window, cx) {
            return false;
        }
        self.close_search(window, cx);
        cx.notify();
        true
    }

    /// Move open results between the pane and popover without losing the query or choice. Every draw also
    /// captures what Enter on an empty field would do, since an arrow step or losing the pane can change it.
    pub(super) fn reflow_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wide = command_pane_fits(window);
        if !wide {
            self.withdraw_start_choice();
            self.search_box.recent_wake.clear();
        }
        let inline = self.search_box.inline_results;
        if self.search_open(window, cx) && wide != inline {
            let choice = self.search_box.typed_choice.take();
            self.close_search(window, cx);
            self.search_box.typed_choice = choice;
            self.open_search(window, cx);
        }
        if self.search.text(cx).is_empty() {
            let frame = self.search_box.start_enter_frame.capture(
                self.search_box.start_highlight.clone(),
                (),
                window,
            );
            // The window can even widen again before presentation. Only a shown action supersedes the lost pick.
            if frame.shown().is_some() {
                self.search_box.withdrawn_start_choice = None;
            }
        } else {
            self.search_box.start_enter_frame.clear();
            self.search_box.withdrawn_start_choice = None;
        }
    }

    /// The command field, the detail beneath it and the tracker for the whole row it shares with Close.
    ///
    /// It also forgets results the layer manager closed on its own (Escape, a press outside), which tells the box
    /// nothing; that relies on the launcher being drawn in every frame its dialog is, as the model field does.
    pub(super) fn command_header(
        &mut self,
        protect_draft: bool,
        palette: &theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<AnyElement>, AnyElement) {
        if self.search_box.list.follow(window, cx) {
            self.reset_search_highlight();
        }
        let flags_editor = cx.weak_entity();
        let tracker = self
            .search_box
            .list
            .track_anchor("launcher-search-anchor", window, cx);
        let weak = cx.weak_entity();
        let empty = self.search.text(cx).is_empty();
        let mark = command_icon_tile(Icon::Launch, palette)
            .debug_selector(|| "launcher-command-mark".into());
        let words = command_words(&self.draft.mode, self.draft.tab, self.source_working(cx));
        let suffix = empty.then(|| {
            key_chip(
                format!("{RETURN_KEY} {}", words.action),
                palette.fg_1,
                palette,
            )
            .id("launcher-empty-launch-hint")
            .debug_selector(|| "launcher-empty-launch-hint".into())
            .role(Role::Label)
            .aria_label(words.hint)
        });
        let field = command_field(
            self.launcher_input(
                "launcher-search",
                &self.search,
                words.label,
                HoverHelp::tooltip(if matches!(self.draft.mode, Mode::RestartWith(_)) {
                    format!("{} {} the session.", words.help, words.hint)
                } else {
                    words.help.to_owned()
                }),
            ),
            mark,
            suffix,
        )
        .on_vertical(move |arrow, window, cx| {
            let _ = weak.update(cx, |launcher, cx| launcher.search_arrow(arrow, window, cx));
        });
        let field = div()
            .id("launcher-search-row")
            // Enter in the field itself can launch. Its pinned row stays in view even when the
            // user has scrolled past the field whose writing Cancel would discard.
            .when(
                protect_draft || self.card_return.is_focused(window),
                |row| {
                    crate::components::return_stop(
                        row,
                        "launcher-search-row",
                        &self.card_return,
                        Role::Region,
                        command_title(&self.draft.mode).into(),
                        crate::components::Ring {
                            ink: None,
                            inset_x: px(-2.),
                            inset_y: px(-2.),
                            radius: metrics::RADIUS_SM,
                        },
                        window,
                        cx,
                    )
                },
            )
            // Tests press the box by where its row is drawn, as they do the other fields' rows.
            .debug_selector(|| "launcher-search-row".into())
            // Kit submits both modified Enter actions in a single-line field. Only plain Enter picks or launches.
            .capture_action(|enter: &gpui_component::input::Enter, _, cx| {
                if enter.secondary || enter.shift {
                    cx.stop_propagation();
                }
            })
            .on_key_down(move |event, window, cx| {
                let scroll = flags_editor.upgrade().and_then(|launcher| {
                    let launcher = launcher.read(cx);
                    // A popover can close between frames. Do not give its last viewport the command field's keys.
                    let active = launcher.search_open(window, cx)
                        || (command_pane_fits(window)
                            && launcher.search.text(cx).is_empty()
                            && launcher.search_box.start_highlight.is_some());
                    if !active {
                        return None;
                    }
                    launcher
                        .search_box
                        .recent_detail
                        .borrow()
                        .as_ref()
                        .map(|detail| detail.scroll.clone())
                });
                if let Some(scroll) = scroll {
                    scroll_detail_page(event, &scroll, window, cx);
                }
            })
            .child(
                div()
                    .debug_selector(|| "launcher-search-box".into())
                    .relative()
                    .child(field),
            )
            .into_any_element();
        let guidance = match &self.draft.mode {
            Mode::New | Mode::Clone { .. } => empty.then(|| self.command_hints(palette, cx)),
            Mode::ReplaceWith { .. } | Mode::RestartWith(_) => {
                Some(self.command_summary(palette, cx))
            }
        };
        let notices = self.command_notices(palette, window);
        let detail = (guidance.is_some() || notices.is_some()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(guidance)
                .children(notices)
                .into_any_element()
        });
        (field, detail, tracker.into_any_element())
    }

    /// Name the original separately from the consequence. For a long name the latter needs
    /// its own line, even when it would normally be part of the sentence (R-9JKB8).
    fn command_summary(&self, palette: &theme::Palette, cx: &App) -> AnyElement {
        let replace = matches!(self.draft.mode, Mode::ReplaceWith { .. });
        let (verb, explanation, separate_line) = if replace {
            (
                "Replace",
                " — start a new session, then delete the old one",
                "Start a new session, then delete the old one",
            )
        } else {
            (
                "Restart",
                " — resume this session with different settings",
                "Resume this session with different settings",
            )
        };
        let (source, sentence, long) = if let Some(title) = self.source_title(cx) {
            let lead = HostSentence::new("launcher-mode-summary")
                .text(verb)
                .text(" “")
                .host(&title)
                .text("”");
            let sentence = lead.clone().text(explanation);
            (lead, sentence, title.drawn_characters() > 64)
        } else {
            let (source, length) = self.untitled_source(cx);
            let sentence = if replace {
                source
                    .clone()
                    .prepend_text("Start a new session, then delete the ")
            } else {
                source
                    .clone()
                    .prepend_text("Resume the ")
                    .text(" with different settings")
            };
            (
                source.prepend_text(format!("{verb} the ")),
                sentence,
                length > 64,
            )
        };
        let summary = div()
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_1));
        // Bound wrapping by the escaped spelling. A single hidden character takes eight places.
        if !long {
            return summary.child(sentence).into_any_element();
        }
        summary
            .id("launcher-mode-summary")
            .role(Role::Label)
            .aria_label(sentence.accessible_name())
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(source.with_id("launcher-summary-source").named_by_parent()),
            )
            .child(separate_line)
            .into_any_element()
    }

    /// Show command notices by the field even when the form below has scrolled away from its start. A refusal
    /// can name many competing templates, so the notice can scroll on its own without displacing the form or footer.
    ///
    /// Drawing the line about a dropped template is what lets the next press launch, once this frame is on screen
    /// ([`Launcher::template_drop_unread`]).
    fn command_notices(&mut self, palette: &theme::Palette, window: &Window) -> Option<AnyElement> {
        let canceled = self.launch_canceled;
        let (sentence, canceled) = match &self.note {
            Some(super::Note::Refusal(sentence)) => (Some(sentence.clone()), canceled),
            Some(super::Note::TemplateDropped) => {
                self.template_dropped_frame.capture((), (), window);
                let words = if canceled {
                    TEMPLATE_AND_LAUNCH_DROPPED
                } else {
                    TEMPLATE_DROPPED
                };
                let sentence = HostSentence::new("launcher-note-template-dropped").text(words);
                (Some(sentence), false)
            }
            Some(
                super::Note::Banner(_) | super::Note::WakeRefusal(_) | super::Note::StaleAnswer(_),
            )
            | None => (None, canceled),
        };
        let line = |id: &'static str, sentence: HostSentence| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .role(Role::Status)
                .aria_label(sentence.accessible_name())
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn))
                .child(sentence)
        };
        let note = sentence.map(|sentence| line("launcher-note", sentence));
        let canceled = canceled.then(|| {
            let words = HostSentence::new("launcher-canceled-words").text(LAUNCH_CANCELED);
            line("launcher-canceled", words)
        });
        let refusal = self.search_box.refusal.clone().map(|words| {
            div()
                .id("launcher-search-refusal")
                .role(Role::Status)
                .aria_label(words.accessible_name())
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn))
                .child(words)
        });
        (note.is_some() || canceled.is_some() || refusal.is_some()).then(|| {
            let messages = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(note)
                .children(canceled)
                .children(refusal);
            ScrollBox::new(
                "launcher-command-notices",
                "Command field messages",
                HoverHelp::tooltip("Read messages from the command field"),
                Role::Region,
                messages,
            )
            .max_height(px(COMMAND_NOTICE_HEIGHT))
            .into_any_element()
        })
    }

    /// Keep the examples literal so they can be typed. The Host example uses a searchable short form of a real
    /// host name so an SSH login and domain do not take up the hint row. Use the default example on an empty fleet.
    fn command_hints(&self, palette: &theme::Palette, cx: &App) -> AnyElement {
        let host = self
            .store
            .read(cx)
            .collections()
            .ordered::<HostView>()
            .into_iter()
            .filter(|host| !host.is_local() && !host.is_session_owned)
            .find_map(|host| {
                let short = short_name(host);
                let name = short.raw();
                (!name.is_empty()
                    && !name.eq_ignore_ascii_case("local")
                    && name
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-.@_".contains(&c))
                    && host
                        .name
                        .to_ascii_lowercase()
                        .contains(&name.to_ascii_lowercase()))
                .then(|| name.to_owned())
            })
            .unwrap_or_else(|| "build-box".to_owned());
        let example_host = format!("host:{host}");
        div()
            .id("launcher-command-hints")
            .debug_selector(|| "launcher-command-hints".into())
            .flex()
            .flex_wrap()
            .gap_x(px(12.))
            .gap_y(px(4.))
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_1))
            .children(
                [
                    ("claude", "pick an agent"),
                    (&example_host, "another host"),
                    ("gh:owner/repo", "clone a repo"),
                    ("tl:", "templates"),
                    ("fix login bug", "names the session"),
                ]
                .into_iter()
                .map(|(example, description)| {
                    chips_and_words([
                        key_chip(example.to_owned(), palette.accent, palette)
                            .font_family(TERMINAL_FONT)
                            .into_any_element(),
                        description.into_any_element(),
                    ])
                }),
            )
            .into_any_element()
    }
}

/// Keep a keyboard target through a rename or other display update. The ID says which live choice the user meant.
fn same_search_choice(a: &Row, b: &Row) -> bool {
    match (a, b) {
        (Row::Host { id: a, .. }, Row::Host { id: b, .. }) => a == b,
        (Row::CustomAgent { id: a, .. }, Row::CustomAgent { id: b, .. }) => a == b,
        (
            Row::Model {
                id: a, harness: x, ..
            },
            Row::Model {
                id: b, harness: y, ..
            },
        ) => a == b && x == y,
        (Row::Recent { entry: a, .. }, Row::Recent { entry: b, .. }) => {
            a.host == b.host && setup_key(a) == setup_key(b)
        }
        _ => a == b,
    }
}

/// The element id of a typed search result: the choice it offers, never its slot (R-SAMRN). GPUI keeps a row's hover
/// state, its tooltip owner and a pending mouse-down under this id, so a slot id handed all three to whichever choice
/// a live update shifted into the slot: the removed template's Experimental tooltip stayed up over its replacement,
/// and a release after a mid-press redraw clicked the replacement. Keyed by the choice, a shifted row is a new element
/// with no hover, tooltip or press of its own, so a press whose row vanished across a redraw simply does nothing.
///
/// Two rows share an id exactly when [`same_search_choice`] calls them the same choice (for recent setups, up to a
/// 64-bit hash collision), so a rename keeps a host's or a registration's row (and its tooltip) while a different model
/// or template never inherits one. Results therefore must not offer one choice twice; `search` keeps them distinct.
/// Agent types, efforts and permissions are spelled by their Rust names, which the docs screenshot steps
/// (`scripts/docs-shots/`) also name, so renaming a variant moves those ids. Every free-text
/// part is written with its length in front, so no id is another's prefix plus a suffix: the row's own child ids
/// (`-words`, `-help`, `-tooltip-owner`) can never equal the id of a row whose name happens to end that way, which
/// would hand two element types one id (R-VZ0AB). A recent setup has no short spelling, so its identity is hashed.
fn search_option_id(row: &Row) -> String {
    let harness = |harness: &farhelm_proto::launch::LaunchHarness| format!("{harness:?}");
    let (kind, parts): (&str, Vec<String>) = match row {
        Row::Name(name) => ("name", vec![name.clone()]),
        Row::NewEnvironment(provider) => ("new-environment", vec![format!("{provider:?}")]),
        Row::Host { id, .. } => ("host", vec![id.to_string()]),
        Row::Harness(agent) => ("agent", vec![harness(agent)]),
        Row::CustomAgent { id, .. } => ("custom-agent", vec![id.clone()]),
        Row::Template(name) => ("template", vec![name.clone()]),
        Row::Model {
            id, harness: agent, ..
        } => ("model", vec![harness(agent), id.clone()]),
        Row::HistoryModel { id, harness: agent } => {
            ("past-model", vec![harness(agent), id.clone()])
        }
        Row::Effort(effort) => (
            "effort",
            vec![effort.map_or_else(|| "default".to_owned(), |effort| format!("{effort:?}"))],
        ),
        Row::Permission(permission) => ("permission", vec![format!("{permission:?}")]),
        Row::UsePath(path) => ("use-path", vec![path.clone()]),
        Row::BrowsePath(path) => ("browse-path", vec![path.clone()]),
        Row::Folder(folder) => ("folder", vec![folder.clone()]),
        Row::Recent { entry, .. } => ("recent", vec![recent_id(entry)]),
        Row::Github(repo) => ("github", vec![repo.owner.clone(), repo.name.clone()]),
    };
    let mut id = format!("launcher-search-option-{kind}");
    for part in parts {
        id.push_str(&format!("-{}-{part}", part.len()));
    }
    id
}

/// The part of an element id that names `entry`'s recent setup, in the search results and in the empty field's list
/// alike. Two launches of one setup on one host share it and another setup does not, so a press or a tooltip on a row
/// does not pass to the setup that takes its slot (R-SAMRN, R-WHFSN). It is hexadecimal, so no setup can produce the id
/// of something else in the list, such as `launcher-recent-heading`.
///
/// It names the host by its registry id, so the same setup on a machine that replaced the host has the same id. A press
/// does not survive that change because the old history is hidden before the new one is asked for, so at least one
/// frame is drawn without the row.
fn recent_id(entry: &LaunchHistoryEntry) -> String {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    // The same fields `same_search_choice` compares. `DefaultHasher::new` uses fixed keys, so the id is the same in
    // every frame of this process, which is all an element id needs.
    let mut hasher = DefaultHasher::new();
    format!("{:?} {:?}", entry.host, setup_key(entry)).hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Why `row` cannot apply while a new environment is chosen, or `None` when it can (R-GMYWK: folder destinations "use
/// its home without Browse or recents"). A folder row would move the folder off the environment's fixed home, and
/// Browse would list a machine that does not exist yet; both are refused in the old search's words. A recent setup
/// applies: it carries its own place (R-RHA5A), so taking one goes back to that place
/// ([`Launcher::take_recent`]), as the old search did.
fn environment_refusal(row: &Row) -> Option<&'static str> {
    match row {
        Row::UsePath(_) | Row::Folder(_) => {
            Some("New containers and sandboxes always start in their home folder.")
        }
        Row::BrowsePath(_) => {
            Some("You can't browse folders in a new container or sandbox before it starts.")
        }
        Row::Recent { .. }
        | Row::Github(_)
        | Row::Name(_)
        | Row::Host { .. }
        | Row::NewEnvironment(_)
        | Row::Harness(_)
        | Row::CustomAgent { .. }
        | Row::Template(_)
        | Row::Model { .. }
        | Row::HistoryModel { .. }
        | Row::Effort(_)
        | Row::Permission(_) => None,
    }
}

/// The results area's status line under `id`, in place of rows: the search's own message, or why the templates cannot
/// be listed. `label` is its accessible name.
fn status_line(
    id: &'static str,
    label: SharedString,
    ink: theme::Token,
    child: impl IntoElement,
) -> AnyElement {
    div()
        .id(id)
        .role(Role::Status)
        .aria_label(label)
        .p(px(6.))
        .text_size(metrics::TEXT_MD)
        .text_color(theme::color(ink))
        .child(child)
        .into_any_element()
}

/// The open results (`field_list`): the search's message or the helm's reason if it has one, then each group's heading
/// and rows, with the highlighted row selected.
fn draw_search_rows(
    launcher: &Launcher,
    list: Stateful<Div>,
    weak: &WeakEntity<Launcher>,
    window: &Window,
    cx: &App,
) -> Drawn {
    let palette = theme::palette(cx);
    let inline = command_pane_fits(window);
    let text = launcher.search.text(cx);
    let (_, query) = scoped(&text);
    let results = launcher.search_results(cx);
    let setup_held = launcher.hook_save_holds_form(cx);
    // For a Guarded row's help. An agent type no longer offered counts as none in search (R-6HS4Y), and the row must not
    // explain a guarded mode nobody can start.
    let harness = launcher
        .draft
        .agent
        .harness
        .filter(|harness| !harness.is_retired());
    let active = launcher.search_highlight(&results, cx);
    // With rows the area is a list box; with none, it holds only its message, which is the status line the old
    // area was (`role="status"`).
    let list = if results.rows.is_empty() {
        list
    } else {
        list.role(Role::ListBox)
            .aria_label(command_words(&launcher.draft.mode, launcher.draft.tab, false).label)
    };
    let mut children: Vec<AnyElement> = Vec::new();
    if let Some(message) = results.message {
        let ink = if message.warning {
            palette.warn_bright
        } else {
            palette.fg_1
        };
        children.push(status_line(
            "launcher-search-message",
            message.text.into(),
            ink,
            message.text,
        ));
    }
    // Why `tl:` offers no rows while the helm cannot give its templates: the helm's words, escaped.
    if let Some(reason) = results.reason.clone() {
        let label = reason.accessible_name();
        children.push(status_line(
            "launcher-search-reason",
            label,
            palette.warn_bright,
            reason,
        ));
    }
    // The child index of the highlighted row, for scrolling it into view. Headings and rows are all the list's
    // own children, so the scroll handle can find any row; the old list nested each group in a `role="group"`
    // node, which this leaves out (a recorded deviation): a nested row would scroll only its whole group into view.
    let mut active_child = None;
    let collections = launcher.store.read(cx).collections();
    let orphans = orphaned_agent_names(
        results.rows.iter().filter_map(|row| match row {
            Row::Recent { entry, .. } => Some(&entry.selection),
            _ => None,
        }),
        collections,
    );
    for (group, rows) in results.groups() {
        children.push(command_heading(
            SharedString::from(format!("launcher-search-group-{}", group.label())),
            group.label(),
            palette,
        ));
        for (index, row) in rows {
            let selected = Some(index) == active;
            if selected {
                active_child = Some(children.len());
            }
            let id = search_option_id(row);
            // The row takes these words into its own name.
            let words = row
                .words(SharedString::from(format!("{id}-words")), collections)
                .named_by_parent();
            // Keep the account qualification in both layouts and in the accessible name.
            // It may change while a provider stays available.
            let words = if let Row::NewEnvironment(provider) = row
                && let Some(tag) =
                    ProviderUi(*provider).launch_offer_tag(launcher.account.settings().ok())
            {
                words.text(" · ").text(tag)
            } else {
                words
            };
            let label = row.label(&words, collections);
            let help = row.help(
                harness,
                SharedString::from(format!("{id}-help")),
                collections,
            );
            let refusal = launcher.row_disabled(row, cx);
            let disabled = refusal.is_some();
            let help = match row {
                // Guarded's warning can run past the short card's last line. Permission guidance
                // contains no host values, so we can split the displayed text. Refusals still win.
                Row::Permission(_) if !disabled => {
                    super::choices::permission_paragraphs(&id, &help.shown_text())
                }
                Row::Recent { entry, .. } => recent_hover(
                    help,
                    entry.selection.wrapper_prefix.is_some(),
                    experimental_setup(&entry.selection),
                    refusal,
                ),
                // A refused experimental row says why first and keeps the sentence that explains its badge after it,
                // as a refused recent setup keeps its summary (R-4J7VJ).
                _ => match refusal {
                    Some(reason) if row.experimental(collections) => {
                        HoverHelp::paragraphs([reason, help])
                    }
                    refusal => HoverHelp::sentence(refusal.unwrap_or(help)),
                },
            };
            let weak = weak.clone();
            let taken = SearchChoice::new(row, launcher, cx);
            let content = if inline {
                start::typed_choice(
                    launcher,
                    row,
                    words,
                    query,
                    selected && !disabled,
                    selected,
                    palette,
                    &orphans,
                    cx,
                )
            } else {
                match row {
                    Row::NewEnvironment(provider) => div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(environment_mark(
                            ProviderUi(*provider),
                            if selected {
                                palette.on_fill
                            } else {
                                palette.fg_1
                            },
                        ))
                        .child(words.underline_matches(query))
                        .into_any_element(),
                    Row::Recent { entry, placement } => recent_lines(
                        &id,
                        entry,
                        placement,
                        selected,
                        query,
                        palette,
                        collections,
                        &orphans,
                    ),
                    Row::Template(_) => badged_wrapping(
                        words.underline_template_matches(query),
                        row.experimental(collections),
                        selected,
                        palette,
                    ),
                    _ => badged_wrapping(
                        words.underline_matches(query),
                        row.experimental(collections),
                        selected,
                        palette,
                    ),
                }
            };
            children.push(
                OptionRow::new(id, label, help, Role::ListBoxOption)
                    .when(inline, OptionRow::compact)
                    .when(!inline, OptionRow::in_popover)
                    .selected(selected)
                    .disabled(disabled || setup_held)
                    .child(content)
                    .on_click(move |_, window, cx| {
                        let _ = weak.update(cx, |launcher, cx| {
                            launcher.take_drawn_search_row(&taken, window, cx)
                        });
                    })
                    .into_any_element(),
            );
        }
    }
    let recent = active.and_then(|index| match &results.rows[index] {
        Row::Recent { entry, .. } => Some(entry.as_ref()),
        _ => None,
    });
    Drawn {
        list,
        children,
        highlighted: active_child,
        footer: launcher.recent_permission_footer(recent, palette, cx),
    }
}

impl Launcher {
    /// Keep the exact saved arguments readable when two choices share a row summary (R-BW6CV): the highlighted
    /// recent setup's Custom approval flags and its wrapper prefix, each in full. The rows cap both (the narrow row
    /// middle-ellipsizes the wrapper, the wide row cuts its one details line at the end), and a keyboard user has no
    /// hover help to read the rest before Enter launches or fills the setup. The footer sits outside the list, and
    /// paging inside it leaves the highlighted row and its Enter action alone.
    fn recent_permission_footer(
        &self,
        recent: Option<&LaunchHistoryEntry>,
        palette: &theme::Palette,
        cx: &App,
    ) -> Option<AnyElement> {
        let recent = recent.and_then(|entry| {
            let selection = &entry.selection;
            let flags = selection.permission_flags.as_deref().filter(|flags| {
                selection.permissions == Some(LaunchPermission::Custom) && !flags.is_empty()
            });
            // The words as the wrapper editor shows them, quotes and escapes kept (R-EK891).
            let wrapper = Some(joined(selection.wrapper_prefix.as_deref()))
                .filter(|wrapper| !wrapper.is_empty());
            (flags.is_some() || wrapper.is_some()).then_some((entry, flags, wrapper))
        });
        let mut viewport = self.search_box.recent_detail.borrow_mut();
        let Some((entry, flags, wrapper)) = recent else {
            viewport.take();
            return None;
        };
        let source = SetupSource::recent(entry, self.chosen_host(cx));
        if viewport
            .as_ref()
            .is_some_and(|detail| detail.source != source)
        {
            viewport.take();
        }
        let scroll = &viewport
            .get_or_insert_with(|| RecentDetail {
                source,
                scroll: ScrollHandle::new(),
            })
            .scroll;
        // One scrolling viewport holds both parts, so Page Up and Page Down reach every word with a single offset.
        // Neither order keeps both parts in view when they overflow together, and the footer shows no overflow cue.
        // The flags come first: a typical Custom flag list then fits whole above the fold, last word included, which
        // is where two setups that share a wrapper tell themselves apart. Leading with the wrapper pushed that word
        // out of view in the wide pane; paging reaches whichever part sits below.
        let flags = flags.map(|flags| HostText::from_host(join_permission_flags(flags)));
        let wrapper = wrapper.map(HostText::from_host);
        // Each label stays with its own text, and the wider gap between the two groups keeps the wrapper's label from
        // reading as more flag text.
        let section = |label: &'static str, id: &'static str, text: &HostText| {
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(label)
                .child(HostSentence::new(id).mono(text))
        };
        Some(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .min_w_0()
                .p(px(10.))
                .border_t_1()
                .border_color(theme::color(palette.border_dim))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(
                    div()
                        .id("launcher-recent-flags-scroll")
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .max_h(px(MAX_RECENT_FLAGS_HEIGHT))
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .when_some(flags, |viewport, flags| {
                            viewport.child(section(
                                "Custom permission flags",
                                "launcher-recent-permission-flags",
                                &flags,
                            ))
                        })
                        .when_some(wrapper, |viewport, wrapper| {
                            viewport.child(section(
                                "Wrapper prefix",
                                "launcher-recent-wrapper-prefix",
                                &wrapper,
                            ))
                        }),
                )
                .into_any_element(),
        )
    }
}

/// The narrow popover's result row: its words followed by the amber Experimental badge when the row stands for an
/// experimental integration (R-X7A0R), or the words alone when it does not. The words wrap as an unbadged row's do and
/// the badge wraps under them when the line is full, so nothing is cut away.
///
/// Why not [`badged`]: its tail ellipsis cut the end of a long template name or model ID, and two experimental results
/// that differ only there (a model ID can run to 256 bytes before its agent suffix) drew identically in a narrow window.
/// Middle truncation, which the wide pane uses for its words, cannot guarantee the distinguishing part survives: IDs
/// can differ anywhere, and the model row's words end with an agent suffix such as " · Antigravity (Farhelm) · past
/// launch" that takes part of the kept tail. The wide pane's experimental title wraps its badge the same way
/// (`start::typed_choice`), so the badge sits the same way in both layouts (R-W091R).
fn badged_wrapping(
    words: impl IntoElement,
    experimental: bool,
    selected: bool,
    palette: &theme::Palette,
) -> AnyElement {
    if !experimental {
        return words.into_any_element();
    }
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .child(div().min_w_0().child(words))
        .child(warn_badge(EXPERIMENTAL_BADGE, selected, palette))
        .into_any_element()
}

/// A list row's words followed by the amber Experimental badge when the row stands for an experimental integration
/// (R-X7A0R), or the words alone, drawn as before, when it does not: for the rows that stay on one line, in the model
/// list and the wide start column. Beside a badge the words truncate and the badge never shrinks, so a long line gives
/// up its own words to the ellipsis before it hides the warning; on the selected row's accent fill the badge takes its
/// inverted look. The row's accessible name says the badge's word separately ([`Row::label`]). Narrow search results
/// wrap instead ([`badged_wrapping`]).
pub(super) fn badged(
    words: impl IntoElement,
    experimental: bool,
    selected: bool,
    palette: &theme::Palette,
) -> AnyElement {
    if !experimental {
        return words.into_any_element();
    }
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .child(div().min_w_0().truncate().child(words))
        .child(warn_badge(EXPERIMENTAL_BADGE, selected, palette))
        .into_any_element()
}

/// Show the current name of the saved registration, with its ID beside the name in two cases. When another
/// registered custom agent, or another drawn recent setup, shows the same name, the ID is the only painted difference
/// between their rows, and a keyboard user choosing an empty-field recent setup launches it on Enter (R-Q6GC6) with no
/// hover help to read first. When search matched the ID alone, the ID gives the match visible text to underline.
///
/// A deleted registration's setup shows its saved ID as its name, so it never needs the ID twice; `orphans` holds
/// those names for the rows drawn beside this one ([`orphaned_agent_names`]), since a live registration may have taken
/// one of them as its display name. Names compare with outer spaces trimmed, because nothing trims a display name and
/// the painted rows would not show the difference.
pub(super) fn recent_agent_words(
    sentence: HostSentence,
    selection: &farhelm_proto::LaunchSelection,
    query: &str,
    collections: &farhelm_helm_client::Collections,
    orphans: &[&str],
) -> HostSentence {
    let Some(id) = selection.custom_agent.as_deref() else {
        return sentence
            .text(super::harness_label(selection.harness))
            .underline_matches(query);
    };
    let name = crate::harness::custom_name(id, collections);
    let term = query.to_lowercase();
    let shown = name.raw().trim();
    let shared_name = name.raw() != id
        && (orphans.contains(&shown)
            || collections
                .ordered::<farhelm_proto::custom_agents::CustomAgent>()
                .into_iter()
                .any(|other| other.id != id && other.display_name.trim() == shown));
    let id_matched =
        !term.is_empty() && id.contains(&term) && !name.raw().to_lowercase().contains(&term);
    let sentence = sentence.host(&name);
    let sentence = if shared_name || id_matched {
        sentence.text(" (").host(&HostText::from_host(id)).text(")")
    } else {
        sentence
    };
    sentence.underline_template_matches(query)
}

/// The names that the drawn recent setups of deleted custom agent registrations show: each shows its saved ID, trimmed
/// for [`recent_agent_words`]'s comparison. A list rather than a set, since a launcher draws a few dozen rows at most.
pub(super) fn orphaned_agent_names<'a>(
    selections: impl IntoIterator<Item = &'a farhelm_proto::LaunchSelection>,
    collections: &farhelm_helm_client::Collections,
) -> Vec<&'a str> {
    selections
        .into_iter()
        .filter_map(|selection| selection.custom_agent.as_deref())
        .filter(|id| {
            collections
                .get::<farhelm_proto::custom_agents::CustomAgent>(id)
                .is_none()
        })
        .map(str::trim)
        .collect()
}

/// Keep a registration's name ahead of the destination in narrow results, where a deep path could otherwise
/// hide the match, and an experimental agent's name with its badge ahead of it for the same reason (R-X7A0R). The
/// quieter second line names the saved model, effort and permissions.
#[expect(
    clippy::too_many_arguments,
    reason = "the row's drawn facts and the names drawn beside it, passed through once"
)]
fn recent_lines(
    id: &str,
    entry: &LaunchHistoryEntry,
    placement: &super::HostLabel,
    selected: bool,
    query: &str,
    palette: &theme::Palette,
    collections: &farhelm_helm_client::Collections,
    orphans: &[&str],
) -> AnyElement {
    // One drawn piece of the row. The row's name already gives the whole setup, so no piece is a label of its own.
    let part = |name: &str| {
        HostSentence::new(SharedString::from(format!("{id}-{name}"))).named_by_parent()
    };
    let selection = &entry.selection;
    let permission = permission_presentation(selection);
    let destination = HostText::from_host(destination_label(entry));
    // An experimental agent's name leads, with its badge right after it, and the destination and host take a line of
    // their own under both. At the end of one truncating sentence, a deep path would push the name out of view and
    // leave the badge warning about an agent nobody can read; after the name and badge on the same line, the path
    // would get half the row, and two setups whose folders differ only at the end would read alike. Only built-in
    // agent types are experimental, so such a setup is never a registered agent's, whose name already leads.
    let experimental = experimental_setup(selection);
    let first = part("destination").text(if experimental { "" } else { "Recent setup: " });
    let registered = selection.custom_agent.is_some();
    let first = if registered {
        recent_agent_words(first, selection, query, collections, orphans).text(" · ")
    } else {
        first
    };
    let first = if entry.github_repo.is_none() {
        first.mono(&destination)
    } else {
        first.host(&destination)
    };
    let first = placement.append_to(first.text(" · "));
    let shell = selection.harness.is_shell();
    let first = if experimental {
        let agent = recent_agent_words(
            part("agent").text("Recent setup: "),
            selection,
            query,
            collections,
            orphans,
        );
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w_0()
                    .child(div().flex_none().child(agent))
                    .child(warn_badge(EXPERIMENTAL_BADGE, selected, palette)),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(first.underline_matches(query)),
            )
            .into_any_element()
    } else if registered {
        div().min_w_0().truncate().child(first).into_any_element()
    } else {
        let first = recent_agent_words(first.text(" · "), selection, query, collections, orphans);
        div().min_w_0().truncate().child(first).into_any_element()
    };
    // The old second line's `--fg-1`, and `--on-accent-dim` on the selected row's fill.
    let quiet = if selected {
        palette.on_accent_dim
    } else {
        palette.fg_1
    };
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(first)
        .child(
            div()
                .flex()
                .min_w_0()
                .truncate()
                .mt(px(2.))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(quiet))
                .when(shell, |line| {
                    line.child(
                        summary_without_wrapper(part("selection"), selection, collections)
                            .underline_matches(query),
                    )
                })
                .when(!shell, |line| {
                    // Let long model and effort details truncate ahead of the permission label so neither the label
                    // nor a high-risk permission word gets pushed off narrow search rows. A custom model id is
                    // host-supplied text, so it is drawn escaped in an isolate of its own.
                    line.child(
                        div().min_w_0().truncate().child(
                            summary_before_permissions(part("selection"), selection)
                                .underline_matches(query),
                        ),
                    )
                    .child(
                        div().flex_none().child(
                            part("permission-label")
                                .text(" · Permissions: ")
                                .underline_matches(query),
                        ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .when(permission.high_risk, |word| {
                                // Give red its own background on the accent fill so a selected narrow row keeps
                                // legible contrast in both light and dark themes (matching the side-column chip).
                                word.text_color(theme::color(palette.danger)).when(
                                    selected,
                                    |word| {
                                        word.px(px(4.))
                                            .rounded(metrics::RADIUS_CAP)
                                            .bg(theme::color(palette.bg_0))
                                    },
                                )
                            })
                            .child(
                                part("permission")
                                    .text(permission.word)
                                    .underline_matches(query),
                            ),
                    )
                })
                .when_some(wrapper_summary(selection), |line, wrapper| {
                    line.child(wrapper_tail(
                        wrapper
                            .append_to(part("wrapper").text(" · "))
                            .underline_matches(query),
                    ))
                }),
        )
        .into_any_element()
}
