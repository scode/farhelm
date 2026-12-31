//! The address field's Host picker. Its button shows the host or new environment the draft will use. One popover
//! lists existing hosts and the new environments the launcher can create from here.
//!
//! How it behaves, as the old one did:
//!
//! - **Closed**, the button shows the chosen host's mark, its name, and its phase in parentheses while it is not
//!   connected. Enter on it presses the main action, under the choice controls' Enter rule; a click, Space or an arrow
//!   opens the list, as does typing a name prefix.
//! - **Open**, the list shows every host in registry order (hosts owned by an environment only when already chosen),
//!   then the offered new environments. Unavailable hosts still show their phase and can be taken. The list is the
//!   layer manager's non-focusing popover: focus and every key stay on the
//!   button. Up and Down move the highlight (stopping at the ends), Home and End jump, and typing tries a longer
//!   name prefix before cycling on a repeated key (R-VEBV5). Enter or Space picks the highlighted host
//!   subject to R-G9KB0 and R-P2EH0. A click picks the one clicked. Escape, a press outside and focus leaving the
//!   button close it without a choice.
//! - **Held** (Restart with and Replace with keep the source's host), the row shows the host as text, wrapped so that
//!   its phase is never cut off. Hover help repeats the name.
//!
//! Browsing never changes the draft. A pick of an existing host re-seeds an untouched folder through
//! [`LaunchDraft::choose_registered_host`]. New environments use the draft's placement choice and start in the
//! environment home.
//!
//! New uses the open session's folder when it is on the chosen installation. Otherwise it uses the folder from
//! the chosen host's latest ordinary folder launch, or `~` if none is recorded or the history read fails
//! (`Launcher::settle_folder_default`).
//!
//! [`LaunchDraft::choose_registered_host`]: crate::launcher::draft::LaunchDraft::choose_registered_host

use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{LaunchTarget, ProviderKind};
use gpui::{
    AnyElement, App, AppContext as _, Context, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px, svg,
};

use super::Launcher;
use crate::assets::Icon;
use crate::components::{
    Button, HoverHelp, OptionRow, Role, Tier, Typeahead, option_heading, typeahead_char,
    with_hover_help,
};
use crate::environment_ui::{LaunchAvailability, ProviderUi};
use crate::focus::{self, Mark};
use crate::host_text::HostSentence;
use crate::hosts::identity::{display_name, host_mark};
use crate::launcher::draft::Field;
use crate::launcher::entry::{default_folder, open_session};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::theme::{self, metrics};

/// The menu can be wide enough to name a longer host without widening the address field's Host segment.
const PICKER_MIN_WIDTH: f32 = 168.;
/// Leave room for the two group headings and both environment offers with three existing hosts. Longer menus scroll.
const LIST_MAX_HEIGHT: f32 = 280.;
/// The list's widest, the old `max-width: 30em` at 14-pixel text; a longer host name wraps in its row.
const LIST_MAX_WIDTH: f32 = 420.;
const LIST_PAD: f32 = 4.;
/// The host mark's size in the button and the rows (`.host-mark` in the launcher), and its gap to the name.
const MARK: f32 = 14.;
const MARK_GAP: f32 = 8.;

/// What the host picker holds besides the draft: the open list, the highlighted host, the typed prefix and the opening's
/// note. Nothing here is shared with another surface.
#[derive(Default)]
pub(super) struct HostPicker {
    /// The open list's layer, if open; the layer manager may close it on its own, so [`Launcher::host_list_open`] asks.
    layer: Option<LayerId>,
    /// The highlighted choice's identity. New hosts and account replies can change the rows while the list is open.
    active: Option<HostChoiceId>,
    typeahead: Typeahead,
    /// The button gets the keys, but only the open list knows where it drew the highlight.
    rows: Option<WeakEntity<HostRows>>,
    /// Even a move to the same host needs a fresh reveal if the user scrolled it away.
    highlighted_at: Option<Mark>,
    /// Only an arrow selection gets the Enter exception in R-P2EH0.
    by_arrow: bool,
    /// Where the button is drawn, for the list to open under it; refreshed every frame.
    anchor: Option<Anchor>,
    /// Why the opening did not keep its source's host, said under the row until the user picks a host
    /// ([`super::open_noted`]): once they have, the host is their choice and the note no longer describes it, as the old
    /// launcher stopped saying it once the user took the host over.
    pub(super) note: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum HostChoiceId {
    Existing(i64),
    New(ProviderKind),
}

/// A pick offered by the current store and account. Rendering and keys use the same ordered list.
#[allow(
    clippy::large_enum_variant,
    reason = "a short list built per frame for the Host menu, never stored; boxing would only add allocations"
)]
enum HostChoice {
    Existing(HostView),
    New(LaunchTarget),
}

impl HostChoice {
    fn id(&self) -> HostChoiceId {
        match self {
            Self::Existing(host) => HostChoiceId::Existing(host.id),
            Self::New(target) => HostChoiceId::New(target.provider()),
        }
    }

    /// Match a menu row by its name. Phase, description and qualification do not affect typeahead.
    fn typeahead_name(&self) -> String {
        match self {
            Self::Existing(host) => display_name(host).raw().to_owned(),
            Self::New(target) => ProviderUi(target.provider()).segment().to_owned(),
        }
    }
}

impl Launcher {
    /// Check the row that the list drew, including its group headings in the child index.
    /// A second key can arrive before the list has drawn the new highlight (R-G9FHQ).
    /// In that case the old row's position says nothing about the new selection.
    fn host_choice_clipped(&self, enter: bool, window: &Window, cx: &App) -> bool {
        if enter && self.host_picker.by_arrow {
            return false;
        }
        let Some(rows) = self.host_picker.rows.as_ref().and_then(WeakEntity::upgrade) else {
            return false;
        };
        let rows = rows.read(cx);
        let Some((index, mark)) = rows.scrolled_to else {
            return false;
        };
        if mark != self.host_picker.highlighted_at {
            return false;
        }
        let scroll = &rows.scroll;
        scroll.bounds_for_item(index).is_some_and(|bounds| {
            // GPUI records child bounds before applying the pixel-snapped scroll offset.
            let row = bounds + window.pixel_snap_point(scroll.offset());
            row.intersect(&scroll.bounds()).is_empty()
        })
    }

    /// The hosts the list offers, in the registry's order: every host but those a disposable environment owns, unless
    /// that one is chosen already (the old list's rule: an environment's host is not a place to start an unrelated
    /// session), then the new environments. Nothing before the hosts arrive: New sandbox needs no host, so it would
    /// otherwise stand alone in a menu that should say the hosts are loading (R-BN12N).
    fn host_options(&self, cx: &App) -> Vec<HostChoice> {
        let hosts = self.store.read(cx).collections().ordered::<HostView>();
        if hosts.is_empty() {
            return Vec::new();
        }
        hosts
            .into_iter()
            .filter(|host| !host.is_session_owned || Some(host.id) == self.draft.host)
            .cloned()
            .map(HostChoice::Existing)
            .chain(
                self.offered_environments(cx)
                    .into_iter()
                    .map(HostChoice::New),
            )
            .collect()
    }

    /// Whether the host list is open.
    pub(super) fn host_list_open(&self, window: &Window, cx: &App) -> bool {
        self.host_picker
            .layer
            .is_some_and(|layer| layers::is_open(layer, window, cx))
    }

    /// Start a new browse at the current choice, or the first offering if the current one is unavailable.
    fn opening_highlight(&self, choices: &[HostChoice]) -> Option<HostChoiceId> {
        let chosen = self.draft.target.as_ref().map_or_else(
            || self.draft.host.map(HostChoiceId::Existing),
            |target| Some(HostChoiceId::New(target.provider())),
        );
        chosen
            .filter(|id| choices.iter().any(|choice| choice.id() == *id))
            .or_else(|| choices.first().map(HostChoice::id))
    }

    /// A key on the closed or open host button. Keys it takes stop here. Tab and Escape never reach it: they are key
    /// bindings, handled first (Tab moves focus, which closes the list through the button's blur; Escape closes the
    /// open list before the launcher's dialog sees it). A modified key other than Shift goes on, and so do
    /// Shift+Enter and Shift+Space (the shared key rule: a modified key is not an activation).
    fn host_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // The picker's own arrow handling bypasses the button's busy check.
        if self.browse_pending() || self.hook_save_holds_form(cx) {
            return;
        }
        let modifiers = &event.keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
            return;
        }
        let key = event.keystroke.key.as_str();
        if modifiers.shift && (key == "enter" || key == "space") {
            return;
        }
        let choices = self.host_options(cx);
        let open = self.host_list_open(window, cx);
        match key {
            "enter" if !open => {
                // The choice controls' Enter rule (`components::enter_choice`) with nothing to apply, since the button
                // shows the host in force: press the main action, once, and take the key, held or not. Done here rather
                // than through `enter_choice`, whose main action would update this launcher again from inside its own
                // update.
                cx.stop_propagation();
                if !event.is_held {
                    self.press(window, cx);
                }
            }
            "enter" | "space" => {
                cx.stop_propagation();
                if event.is_held {
                    return;
                }
                if open {
                    if self.host_choice_clipped(key == "enter", window, cx) {
                        return;
                    }
                    if let Some(id) = self.host_picker.active {
                        self.pick_host_choice(id, window, cx);
                    }
                    self.close_host_list(window, cx);
                } else {
                    let active = self.opening_highlight(&choices);
                    self.open_host_list(active, window, cx);
                }
            }
            "down" | "up" | "home" | "end" => {
                cx.stop_propagation();
                let last = choices.len().saturating_sub(1);
                let index = choices
                    .iter()
                    .position(|choice| Some(choice.id()) == self.host_picker.active);
                let active = match (key, open, index) {
                    ("home", _, _) => choices.first().map(HostChoice::id),
                    ("end", _, _) => choices.last().map(HostChoice::id),
                    ("up", true, Some(index)) => {
                        choices.get(index.saturating_sub(1)).map(HostChoice::id)
                    }
                    ("down", true, Some(index)) => {
                        choices.get((index + 1).min(last)).map(HostChoice::id)
                    }
                    _ => self.opening_highlight(&choices),
                };
                self.host_picker.typeahead.clear();
                if open {
                    self.host_picker.active = active;
                    self.host_picker.highlighted_at = Some(Mark::take(cx));
                    // An arrow that just opens the list or restores a lost highlight
                    // lands on the default. It hasn't picked a row.
                    self.host_picker.by_arrow = index.is_some() && matches!(key, "up" | "down");
                } else {
                    self.open_host_list(active, window, cx);
                }
            }
            _ => {
                let Some(letter) = typeahead_char(&event.keystroke) else {
                    return;
                };
                cx.stop_propagation();
                if event.is_held {
                    return;
                }
                self.type_ahead(letter, &choices, open, window, cx);
            }
        }
        cx.notify();
    }

    /// Try the longer prefix before cycling (R-DB88V). Even unavailable hosts can be picked here,
    /// so every row participates. Keep the result by identity in case a registry update reorders it.
    fn type_ahead(
        &mut self,
        letter: &str,
        choices: &[HostChoice],
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !open {
            // A closed list has no browsing highlight: start from the chosen host, so an unmatched prefix cannot
            // revive an old one.
            self.host_picker.active = self.opening_highlight(choices);
            self.host_picker.typeahead.clear();
        }
        let current = choices
            .iter()
            .position(|choice| Some(choice.id()) == self.host_picker.active);
        let names: Vec<_> = choices
            .iter()
            .map(|choice| Some(choice.typeahead_name()))
            .collect();
        if let Some(found) =
            self.host_picker
                .typeahead
                .advance(letter, crate::ticker::wall_now(cx), current, &names)
        {
            self.host_picker.active = Some(choices[found].id());
            self.host_picker.highlighted_at = Some(Mark::take(cx));
            self.host_picker.by_arrow = false;
        }
        if !open {
            self.open_host_list(self.host_picker.active, window, cx);
        }
    }

    /// Resolve the pick against the live menu. A row that vanished while the list was open cannot take a new target
    /// merely because that target now occupies its old position.
    pub(super) fn pick_host_choice(
        &mut self,
        id: HostChoiceId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.browse_pending() || self.hook_save_holds_form(cx) {
            return;
        }
        match self
            .host_options(cx)
            .into_iter()
            .find(|choice| choice.id() == id)
        {
            Some(HostChoice::Existing(host)) => self.pick_host(host.id, window, cx),
            Some(HostChoice::New(target)) => self.pick_environment(target, window, cx),
            None => {}
        }
    }

    /// Choose `host` as the target. Picking the host already shown is still a pick: it makes the host the user's own
    /// choice ([`LaunchDraft::host_chosen`](crate::launcher::draft::LaunchDraft::host_chosen), which Save as template
    /// reads). It also confirms the installation the host points to now, even when the pick brings back a
    /// folder hidden behind a new environment.
    pub(super) fn pick_host(&mut self, host: i64, window: &mut Window, cx: &mut Context<Self>) {
        let open = open_session(cx);
        let folder = default_folder(self.store.read(cx).collections(), open.as_ref(), host);
        let hosts = self.hosts(cx);
        self.draft.choose_registered_host(host, folder, &hosts);
        self.host_picker.note = None;
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// Open the list under the button with the choice that started the browse highlighted.
    fn open_host_list(
        &mut self,
        active: Option<HostChoiceId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(anchor) = self.host_picker.anchor.clone() else {
            return;
        };
        self.host_picker.active = active;
        // Escape and outside presses can remove the layer before close_host_list runs.
        // No opening inherits an arrow selection from a previous browse.
        self.host_picker.by_arrow = false;
        self.host_picker.highlighted_at = Some(Mark::take(cx));
        let launcher = cx.weak_entity();
        let rows = cx.new(|cx| HostRows::new(launcher, cx));
        self.host_picker.rows = Some(rows.downgrade());
        let container = cx.focus_handle();
        let mark = Mark::take(cx);
        self.host_picker.layer = layers::open_popover(
            Popover::floating(rows, container, anchor),
            &mark,
            window,
            cx,
        );
    }

    /// Close the list if open, forgetting the browsing.
    pub(super) fn close_host_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(layer) = self.host_picker.layer.take()
            && layers::is_open(layer, window, cx)
        {
            layers::close(layer, window, cx);
        }
        self.host_picker.typeahead.clear();
        self.host_picker.rows = None;
    }

    /// A click on the button: open the list, or close an open one. Opening also moves focus to the button, because the
    /// list is driven by the button's keys and closes when the button loses focus, and on macOS a click does not focus a
    /// button (the old picker focused it on click for the same reason).
    fn host_clicked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.browse_pending() || self.hook_save_holds_form(cx) {
            return;
        }
        let mark = Mark::take(cx);
        if self.host_list_open(window, cx) {
            self.close_host_list(window, cx);
        } else {
            let active = self.opening_highlight(&self.host_options(cx));
            self.open_host_list(active, window, cx);
            focus::focus_in_layer(&self.host_focus, &mark, window, cx);
        }
        cx.notify();
    }

    /// The address field's Host segment, either the picker or a held host. The owner supplies the address border.
    pub(super) fn host_control(
        &mut self,
        palette: &theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let chosen = self.chosen_host(cx).cloned();
        let mark = chosen
            .as_ref()
            .map(|host| host_mark(host.icon, host.color, px(MARK), palette).into_any_element());
        if self.draft.holds(Field::Host) {
            // Use the same host name in the address, the tooltip and the launch action.
            let host = self.target(cx).host;
            let words = host.append_to(HostSentence::new("launcher-host-name"));
            let id = SharedString::from("launcher-host-held");
            let segment = div()
                .id(id.clone())
                .debug_selector(|| "launcher-host-held".into())
                .flex()
                .items_center()
                .gap(px(MARK_GAP))
                .px(px(8.))
                // Keeps wrapped lines off the border. A single line still fits the address line's minimum height.
                .py(px(4.))
                .min_w_0()
                .text_size(metrics::TEXT_MD)
                .children(mark)
                // Wrap instead of cutting. The phase comes last, and a press can wake a host, at a cost, that only the
                // phase calls asleep (R-XRNS6). A sandbox's generated name alone can fill this narrow field.
                .child(div().flex_1().min_w_0().child(words));
            // Escaped host text can need more lines than the short tooltip allows.
            let help = HoverHelp::paragraphs([
                host.append_to(HostSentence::new("launcher-host-held-help"))
            ]);
            return with_hover_help(segment, &id, &help, false, None, window, cx)
                .into_any_element();
        }
        if self.host_picker.layer.is_some() {
            if !self.host_list_open(window, cx) {
                self.close_host_list(window, cx);
            } else if self.host_picker.active.is_none() {
                // A menu opened while hosts are loading starts browsing when its first rows arrive. Keep that
                // identity through later pushes so Enter still means the row the user saw highlighted.
                self.host_picker.active = self.opening_highlight(&self.host_options(cx));
            }
        }
        // Empty until the chosen host is in the registry (R-BN12N: the host picker "is empty before hosts arrive").
        let environment = self
            .draft
            .target
            .as_ref()
            .map(|target| ProviderUi(target.provider()));
        let (words, mark) = if let Some(provider) = environment {
            (
                Some(HostSentence::new("launcher-host-name").text(provider.segment())),
                Some(environment_mark(provider, palette.fg_1).into_any_element()),
            )
        } else {
            (
                chosen
                    .as_ref()
                    .map(|host| host_words("launcher-host-name", host)),
                mark,
            )
        };
        let label: SharedString = match &words {
            Some(words) => format!("Host: {}", words.accessible_name()).into(),
            None => "Host".into(),
        };
        // The button is named with these words, so they are not a label of their own.
        let words = words.map(HostSentence::named_by_parent);
        // The address gives Host a fixed width. Let the menu open wider when it has longer names to show.
        let anchor = Anchor::for_element("launcher-host-anchor", window, cx);
        let tracker = anchor.track();
        self.host_picker.anchor = Some(anchor.clone());
        let (on_key, on_click) = (cx.weak_entity(), cx.weak_entity());
        // The phase comes last and tells the user that Launch can wake the host. Let the words wrap between
        // the mark and chevron so the phase stays in view even with a long name.
        let content = div()
            .flex()
            .items_center()
            .min_h(control_content_height())
            .w_full()
            .min_w_0()
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            .children(mark)
            // Leave the mark and chevron in place. A smaller gap before the chevron
            // lets “Local (this machine)” fit without making every new form taller.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(px(MARK_GAP))
                    .mr(px(4.))
                    .children(words),
            )
            .child(
                svg()
                    .path(Icon::ChevronDown.path())
                    .size(px(10.))
                    .flex_none()
                    .text_color(theme::color(palette.fg_1)),
            );
        let help = if self.browse_pending() {
            HoverHelp::tooltip(super::BROWSE_PENDING)
        } else if let Some(provider) = environment {
            // Short help cuts off the disconnected timeout and deletion warning at eight lines.
            // A user who skips the creation question still needs to be able to read both here.
            HoverHelp::paragraphs([HostSentence::new("launcher-environment-help")
                .text(format!("{label}. {}", provider.launch_help()))])
        } else if let Some(host) = &chosen {
            HoverHelp::sentence(
                super::host_name_with_phase(host).append_to(
                    HostSentence::new("launcher-host-help")
                        .text("Choose where to run the session. Current host: "),
                ),
            )
        } else {
            HoverHelp::tooltip("Choose where to run the session.")
        };
        let button = Button::new("launcher-host", label, help, Role::ComboBox)
            .busy(self.browse_pending() || self.hook_save_holds_form(cx))
            .content(content)
            .tier(Tier::Ghost)
            // Report whether the list is open without painting its host mark and chevron on an accent fill.
            .discloses(self.host_list_open(window, cx))
            .focus(&self.host_focus)
            .on_key_down(move |event, window, cx| {
                let _ = on_key.update(cx, |launcher, cx| launcher.host_key(event, window, cx));
            })
            .on_click(move |_, window, cx| {
                let _ = on_click.update(cx, |launcher, cx| launcher.host_clicked(window, cx));
            });
        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .child(button)
            .child(tracker)
            .into_any_element()
    }
}

/// The address's outer height includes its border. Both buttons start at the folder input's height.
pub(super) fn control_content_height() -> gpui::Pixels {
    super::ADDRESS_HEIGHT - metrics::BUTTON_PAD.0 * 2. - px(4.)
}

/// A host's words in the list and the button, the footer's name for it ([`super::host_name_with_phase`]): its display
/// name, and its phase in parentheses while it is not connected (old `HostOption::label`), so an unavailable host is
/// seen as one before a press.
fn host_words(id: impl Into<gpui::ElementId>, host: &HostView) -> HostSentence {
    super::host_name_with_phase(host).append_to(HostSentence::new(id))
}

/// Use the same environment mark the sidebar shows after a successful launch into this provider.
pub(super) fn environment_mark(provider: ProviderUi, ink: theme::Token) -> impl IntoElement {
    svg()
        .path(provider.mark().path())
        .size(px(MARK))
        .flex_none()
        .text_color(theme::color(ink))
}

/// The open host list's rows, drawn from the launcher's state and kept scrolled to the highlighted host.
pub(super) struct HostRows {
    launcher: WeakEntity<Launcher>,
    scroll: ScrollHandle,
    /// Reveal a new position or a fresh match once. Ordinary redraws must leave wheel scrolling alone.
    scrolled_to: Option<(usize, Option<Mark>)>,
    _redraw: Option<gpui::Subscription>,
}

impl HostRows {
    fn new(launcher: WeakEntity<Launcher>, cx: &mut Context<Self>) -> Self {
        let redraw = launcher
            .upgrade()
            .map(|entity| cx.observe(&entity, |_, _, cx| cx.notify()));
        HostRows {
            launcher,
            scroll: ScrollHandle::new(),
            scrolled_to: None,
            _redraw: redraw,
        }
    }
}

impl Render for HostRows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let list = layers::surface(cx)
            .id("launcher-host-list")
            .debug_selector(|| "launcher-host-list".into())
            .role(Role::ListBox)
            .aria_label("Host")
            .flex()
            .flex_col()
            .p(px(LIST_PAD))
            .min_w(px(PICKER_MIN_WIDTH))
            .max_w(px(LIST_MAX_WIDTH))
            .max_h(px(LIST_MAX_HEIGHT))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .text_size(metrics::TEXT_MD);
        let Some(launcher) = self.launcher.upgrade() else {
            return list;
        };
        let launcher_ref = launcher.read(cx);
        let choices = launcher_ref.host_options(cx);
        let setup_held = launcher_ref.hook_save_holds_form(cx);
        let active = launcher_ref.host_picker.active;
        let account = launcher_ref.account.settings().ok();
        if choices.is_empty() {
            return list.child(
                div()
                    .id("launcher-host-loading")
                    .role(Role::Status)
                    .aria_label("Loading hosts…")
                    .child("Loading hosts…"),
            );
        }
        let mut rows = Vec::new();
        let mut new_environment_heading = false;
        let mut scroll_to = None;
        if matches!(choices.first(), Some(HostChoice::Existing(_))) {
            rows.push(option_heading(
                "launcher-host-existing",
                "Existing host",
                palette,
            ));
        }
        for choice in choices {
            if matches!(choice, HostChoice::New(_)) && !new_environment_heading {
                let heading = div()
                    .when(!rows.is_empty(), |heading| {
                        heading
                            .mt(px(4.))
                            .border_t_1()
                            .border_color(theme::color(palette.border_dim))
                    })
                    .child(option_heading(
                        "launcher-host-new",
                        "New environment",
                        palette,
                    ));
                rows.push(heading.into_any_element());
                new_environment_heading = true;
            }
            let selected = Some(choice.id()) == active;
            if selected {
                // The scroll handle counts the two headings among its children. The keyboard never chooses them.
                scroll_to = Some((rows.len(), launcher_ref.host_picker.highlighted_at));
            }
            rows.push(
                self.choice_row(choice, selected, account, palette)
                    .disabled(setup_held)
                    .into_any_element(),
            );
        }
        if self.scrolled_to != scroll_to {
            if let Some((index, _)) = scroll_to {
                self.scroll.scroll_to_item(index);
            }
            self.scrolled_to = scroll_to;
        }
        list.children(rows)
    }
}

impl HostRows {
    /// All choices use one row role and take their target through the same live eligibility check as Enter. `account`
    /// is the launcher's, once read, which decides a new environment's tag.
    fn choice_row(
        &self,
        choice: HostChoice,
        selected: bool,
        account: Option<&LaunchAvailability>,
        palette: &theme::Palette,
    ) -> OptionRow {
        let pick = choice.id();
        let content = div().flex().items_center().gap(px(MARK_GAP)).min_w_0();
        let (id, label, help, content) = match choice {
            HostChoice::Existing(host) => {
                let id = format!("launcher-host-option-{}", host.id);
                let words =
                    host_words(SharedString::from(format!("{id}-words")), &host).named_by_parent();
                let mark = host_mark(host.icon, host.color, px(MARK), palette);
                // A host's own color never sits on the solid selection fill.
                let mark = mark.when(selected, |mark| {
                    mark.text_color(theme::color(palette.on_fill))
                });
                (
                    id,
                    words.accessible_name(),
                    "Run the session on this host",
                    content.child(mark).child(words),
                )
            }
            HostChoice::New(target) => {
                let provider = ProviderUi(target.provider());
                let name = provider.segment();
                let ink = if selected {
                    palette.on_fill
                } else {
                    palette.fg_1
                };
                let tag = provider.launch_offer_tag(account);
                let label = tag.map_or_else(|| name.to_owned(), |tag| format!("{name} · {tag}"));
                let content = content
                    .child(environment_mark(provider, ink))
                    .child(name)
                    .children(tag.map(|tag| {
                        div()
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(ink))
                            .child(tag)
                    }));
                (
                    format!("launcher-host-option-{name}"),
                    label.into(),
                    provider.segment_help(),
                    content,
                )
            }
        };
        let weak = self.launcher.clone();
        OptionRow::new(id, label, HoverHelp::tooltip(help), Role::ListBoxOption)
            .in_popover()
            .selected(selected)
            .child(content)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |launcher, cx| {
                    launcher.pick_host_choice(pick, window, cx);
                    launcher.close_host_list(window, cx);
                    cx.notify();
                });
            })
    }
}
