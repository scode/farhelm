//! The select: a closed control showing the chosen option, which opens a list of the options under itself. The old app's
//! native `<select>`.
//!
//! Ported from the old app's selects at the reference commit (`24bc0580`): the launcher's Effort select
//! (`launch_controls.rs`, shown when a harness offers more efforts than the segments hold) and Agent type select
//! (`list/create_form.rs`), and the environment selects (Recipe and Container host, `environment_ui.rs`), whose
//! unavailable and retained options this carries. Here's the TLDR of how it behaves:
//!
//! - **The closed control** is the old stylesheet's select box (`.launch-composer-effort-select`, which the templates'
//!   selects match but for two pixels of height and two of side padding): the recessed `--well`, a one-pixel
//!   `--border`, the small radius, 13-pixel text 6 by 10 pixels in, at least 36 pixels high, and the chevron at its
//!   right end. It fills the width it is given, as the old ones were `width: 100%`, and cuts a long option with an
//!   ellipsis.
//! - **The list** is a menu of the layer manager's, below the control and exactly as wide ([`Anchor::matching_width`]),
//!   drawn with the shared menu items ([`MenuItem::choice`]); the chosen option carries a tick, as the platform's
//!   pop-up menu marked it. It is never taller than the window's content area allows
//!   ([`crate::notices_bell::window_cap`], as the session row's menu is) and reveals each keyboard destination
//!   ([`focus::scroll_region`]). The layer manager can shift a popover but cannot shrink it, so without the cap
//!   a long list like ntfy's 24 quiet hours can run past the window's bottom. The opening highlight defaults to
//!   the chosen option if available, then the first available option, then the first row if none can be chosen.
//!   The panel handles arrows and Home/End (R-D7J94). Page Up and Page Down
//!   scroll without moving the highlight, so even a run of unavailable options can be read. Typing can open the list
//!   on a match or move the same highlight in an open list (R-PNDBS). Enter, Space or a click chooses and closes.
//!   Escape, a press outside or a press on the closed control closes without choosing. Closing returns focus to the
//!   closed control. GPUI Kit's `Select` is banned (it draws its own overlay), so this is the component layer's own.
//! - **Keys on the closed control** are WebKit's on macOS, where the old app shipped: Space, Up and Down open the list
//!   rather than stepping the value, and Alt+Down or Alt+Up (the convention of the other desktops) open it too
//!   ([`closed_key`]). Enter does not open it: in WebKit a Return on a closed select submitted its form. So Enter goes
//!   on to whatever holds the control, unless the owner gave the dialog's main action ([`Select::on_enter`]), which
//!   Enter then runs with the value shown, under the choice controls' shared Enter rule ([`super::enter_choice`]). A
//!   closed select has no focused choice to apply first, and the old launcher applied none: its selects' Enter called
//!   `enter_choice` with nothing to apply, since each pick had already reached the owner on its own, and R-YPHS5
//!   has Enter on "the closed host picker, agent-type or effort dropdown" launch "with the values shown".
//! - **Focus** follows the pop-up rule ([`focus::OnPress::Focus`]): a press on it focuses it on every platform, and Tab
//!   reaches it even on macOS with Keyboard navigation off, where Tab skips ordinary buttons (R-HHRNV).
//!   With the button rule it would drop out of Tab's order there.
//! - **The owner holds the value** and hears each choice. The typed prefix lives only as long as the open list
//!   does. As with the checkbox, the owner can refuse a change from [`Select::on_choose`] by drawing the old value. A
//!   choice of the option already chosen closes the list and tells the owner nothing, as a native select fired no
//!   change for it. A control for which a repeat choice means something, such as a retry or a confirmation, uses
//!   [`Select::on_pick`].
//!
//! An option can be unavailable ([`SelectOption::unavailable`]): drawn dimmed with its reason after its label (" · "
//! and the reason, the old options' wording), which also opens its accessible description, and impossible to choose;
//! the arrow keys pass over it. A select whose stored value is no longer among its options can keep showing it, chosen,
//! until the user picks another ([`Select::retained`]), as Recipe does with "web (unavailable)".
//! A select with nothing chosen shows a placeholder in the closed control ([`Select::placeholder`]),
//! as the old "Choose a host" and "Choose a recipe" options did. An option can carry a mark drawn before its label, in
//! the list and in the closed control while it is chosen ([`SelectOption::mark`]), for R-X40DV's New sandbox recipes
//! "with a cube mark"; a native `<option>` could hold no image, so the old selects had none.
//!
//! NOTE: Deviations from the old native control, all decided or accepted as part of the GPUI migration. The pop-up was
//! the platform's own menu, which on macOS opened over the control with the chosen option on top of it and was at
//! least as wide as the control; this list is an anchored menu below the control (above it when there is no room
//! below), exactly as wide as the control, so an option longer than that is cut with an ellipsis (the migration's
//! orchestrator chose "exactly" for the launcher's floating lists on 2026-11-14). The arrow keys wrap from the last
//! option to the first, as in every menu here; the native menu stopped at the ends. The old "Choose a recipe"
//! placeholder was also a disabled first entry of the list; here a placeholder shows in the closed control only.
//!
//! An option's label is the app's own words ([`SelectOption::new`]) or a sentence that holds a host's value
//! ([`SelectOption::sentence`]): a recipe's label can be right-to-left text, which drawn as part of a plain string would
//! reorder the name and size beside it.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, ClickEvent, Context, ElementId, Entity, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, Keystroke, Modifiers, ParentElement, Render, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px, svg,
};

use super::{Handler, HoverHelp, MainAction, MenuItem, Typeahead, typeahead_char};
use crate::assets::Icon;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, Line};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::theme::{self, metrics};

/// `.launch-composer-effort-select`'s padding, vertical then horizontal.
const PAD: (f32, f32) = (6., 10.);
/// `.launch-composer-effort-select`'s `min-height`.
const MIN_HEIGHT: f32 = 36.;

/// What a choice does with the chosen option's value.
type OnChoose = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// The options as of the opening gesture, before the list takes focus.
type RefreshOptions = Rc<dyn Fn(&mut App) -> Vec<SelectOption>>;

/// One option of a [`Select`]: the value its owner stores, the words shown for it, and its hover help.
#[derive(Clone)]
pub struct SelectOption {
    value: SharedString,
    /// The app's own words, or a sentence that holds a host's value ([`SelectOption::sentence`]).
    label: Line,
    help: HoverHelp,
    /// Why it cannot be chosen, if it cannot.
    unavailable: Option<Line>,
    discards: bool,
    /// The mark drawn before its label, if any ([`SelectOption::mark`]).
    mark: Option<Icon>,
}

impl SelectOption {
    /// An option worth `value` to the select's owner, shown as `label` (the app's own words) with hover help `help`.
    /// `value` must be unique among the select's options: it keys the option's element and its focus.
    pub fn new(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        help: HoverHelp,
    ) -> Self {
        SelectOption {
            value: value.into(),
            label: Line::App(label.into()),
            help,
            unavailable: None,
            discards: false,
            mark: None,
        }
    }

    /// Apply to the option that erases text. Opening the list is harmless.
    pub(crate) fn discards(mut self, discards: bool) -> Self {
        self.discards = discards;
        self
    }

    /// [`SelectOption::new`] for a label that holds a host's value, drawn with each value isolated and escaped, in the
    /// list and in the closed control. The option is announced by the sentence's accessible name.
    pub(crate) fn sentence(
        value: impl Into<SharedString>,
        label: HostSentence,
        help: HoverHelp,
    ) -> Self {
        SelectOption {
            label: Line::Sentence(label),
            ..SelectOption::new(value, "", help)
        }
    }

    /// Draw `mark` before the option's label: in the open list, after the slot the chosen option's tick takes, and in
    /// the closed control while this option is chosen. Decoration only: the label stays the option's whole name.
    pub fn mark(mut self, mark: Icon) -> Self {
        self.mark = Some(mark);
        self
    }

    /// An option that cannot be chosen now, for `reason` ("Needs setup"): drawn dimmed with the reason after its label,
    /// described by the reason and by any help that adds to it, and skipped by the arrow keys. It still shows in the
    /// closed control, with its reason, when it is the chosen one.
    ///
    /// A reason that quotes a host (a container host's own command output) is a sentence with that part as host text,
    /// so it is drawn isolated and announced in the same escaped spelling. Never pass such a reason as a string.
    pub fn unavailable(mut self, reason: impl Into<Line>) -> Self {
        self.unavailable = Some(reason.into());
        self
    }

    /// What the closed control shows for this option: its label, and its reason when it is unavailable. The control
    /// draws it and announces its accessible text as the value.
    fn shown(&self) -> Line {
        match &self.unavailable {
            Some(reason) => self
                .label
                .clone()
                .followed_by(&" · ".into())
                .followed_by(reason),
            None => self.label.clone(),
        }
    }
}

/// A select. See the module docs.
#[derive(IntoElement)]
pub struct Select {
    id: SharedString,
    label: SharedString,
    help: HoverHelp,
    role: Role,
    options: Vec<SelectOption>,
    chosen: Option<SharedString>,
    retained: Option<(Line, HoverHelp)>,
    placeholder: Option<SharedString>,
    disabled: bool,
    on_choose: Option<OnChoose>,
    include_reselection: bool,
    on_enter: Option<MainAction>,
    before_open: Option<RefreshOptions>,
    focus: Option<FocusHandle>,
    look: SelectLook,
}

/// Placement controls line up with the launcher's 34px form fields. The address itself owns a joined segment's edge.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SelectLook {
    Standard,
    Form,
    AddressSegment,
}

impl Select {
    /// A select. `id` must be stable and unique among its siblings (it keys the control's element state, its list's
    /// among it, and the test bridge finds the control by it); `label` is its accessible name ("Effort"), which the
    /// form around it shows as the row's label; `role` is what assistive technology and the test bridge see,
    /// [`Role::ComboBox`] for a select.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        help: HoverHelp,
        role: Role,
    ) -> Self {
        Select {
            id: id.into(),
            label: label.into(),
            help,
            role,
            options: Vec::new(),
            chosen: None,
            retained: None,
            placeholder: None,
            disabled: false,
            on_choose: None,
            include_reselection: false,
            on_enter: None,
            before_open: None,
            focus: None,
            look: SelectLook::Standard,
        }
    }

    /// Return the same options the owner will draw after refreshing (e.g. attached microphones).
    /// Waiting for that draw would match the opening keystroke against the old list.
    pub(crate) fn before_open(
        mut self,
        handler: impl Fn(&mut App) -> Vec<SelectOption> + 'static,
    ) -> Self {
        self.before_open = Some(Rc::new(handler));
        self
    }

    /// The options, in the order the list shows them.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Align a placement select with the other controls on the destination address's line.
    pub(crate) fn compact(mut self) -> Self {
        self.look = SelectLook::Form;
        self
    }

    /// Use the address's shared well and edge while leaving the choice list and focus behavior on the select.
    pub(crate) fn address_segment(mut self) -> Self {
        self.look = SelectLook::AddressSegment;
        self
    }

    /// The value of the chosen option. Without one nothing is chosen, and the closed control shows its placeholder.
    pub fn chosen(mut self, value: impl Into<SharedString>) -> Self {
        self.chosen = Some(value.into());
        self
    }

    /// Keep a chosen value missing from the options visible as the list's first option until the user picks another.
    /// Pass a host sentence for a label naming a stored value ("web (unavailable)") so the list and the closed
    /// control both escape and isolate it. The closed control still takes its own help from [`Select::new`].
    pub fn retained(mut self, label: impl Into<Line>, help: HoverHelp) -> Self {
        self.retained = Some((label.into(), help));
        self
    }

    /// What the closed control shows while nothing is chosen ("Choose a host").
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// An unavailable select: drawn at half opacity, ignoring presses and keys, not focusable, and its list, if open,
    /// closes.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a choice does: called with the value of the option the user chose, after the list has closed, and only
    /// when it differs from the chosen one.
    pub fn on_choose(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_choose = Some(Rc::new(handler));
        self.include_reselection = false;
        self
    }

    /// Report every explicit pick, even of the saved value. A microphone
    /// can become available again without the preference ever changing.
    pub(crate) fn on_pick(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_choose = Some(Rc::new(handler));
        self.include_reselection = true;
        self
    }

    /// The owner's main action (the launcher's Launch), which Enter on the closed control runs with the value shown,
    /// under the choice controls' shared Enter rule (`components::enter_choice`, which says what the action must
    /// guard itself); see the module docs. Without it, Enter goes on to whatever holds the control. The open list
    /// keeps its own Enter, which chooses and closes.
    pub fn on_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_enter = Some(Rc::new(handler));
        self
    }

    /// Use `handle` as the closed control's focus handle, so its owner can make it where focus starts. Without it the
    /// control keeps its own handle in its element state.
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }
}

/// What a key pressed on the closed control does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClosedKey<'a> {
    /// Open the list.
    Open,
    /// Open with this character already part of the list's search.
    Typeahead(&'a str),
    /// Not the select's: the key goes on to whatever holds the control.
    PassOn,
}

/// Typing opens the list and seeds its search even on a miss. Space, Up, Down, Alt+Down and Alt+Up open it
/// without a search. Everything else goes on, Enter included. WebKit submitted the form on a closed select's
/// Return. When the owner gave its main action, the choice controls' shared Enter rule
/// ([`super::enter_choice`]) takes Enter before these keys are asked. A held key opens nothing, so a repeat that
/// arrives after the list closed does not reopen it. These are key listeners, and GPUI dispatches key bindings first: a
/// binding for `up` or `down` in a context around the select (only the menu context binds them today) would take the
/// arrows before they reach it.
fn closed_key(keystroke: &Keystroke, held: bool) -> ClosedKey<'_> {
    if held {
        return ClosedKey::PassOn;
    }
    let plain = !keystroke.modifiers.modified();
    match keystroke.key.as_str() {
        "space" if plain => ClosedKey::Open,
        "up" | "down" if plain || keystroke.modifiers == Modifiers::alt() => ClosedKey::Open,
        _ => typeahead_char(keystroke).map_or(ClosedKey::PassOn, ClosedKey::Typeahead),
    }
}

/// Whether a select's list is open, kept in the closed control's element state: the one thing the select remembers
/// between frames. Weak, so a list the layer manager has let go of is not kept alive here.
#[derive(Default)]
struct SelectState {
    open: Option<(LayerId, WeakEntity<SelectList>)>,
    /// Whether the latest press on the closed control closed its list ([`Opening::press`]), so the click that press
    /// ends in does not open it again. Set afresh by every press, so a press that was dragged off the control and
    /// never became a click leaves nothing behind for the next one.
    closed_by_press: bool,
}

/// The owner supplies the list's options on each draw and can refresh them on open
/// so the first key sees the same options as the first frame.
#[derive(Clone)]
struct Choices {
    /// The select's id, which the options' element ids start with.
    id: SharedString,
    /// The select's accessible name, which the list carries too.
    label: SharedString,
    entries: Vec<SelectOption>,
    chosen: Option<SharedString>,
    on_choose: Option<OnChoose>,
    include_reselection: bool,
}

impl Choices {
    /// The chosen value can disappear or come back between drawing the control and opening
    /// its list. Apply [`Select::retained`] to each snapshot independently.
    fn retain_chosen(&mut self, retained: Option<&(Line, HoverHelp)>) {
        if let (Some(chosen), Some((label, help))) = (&self.chosen, retained)
            && self.entry(chosen).is_none()
        {
            self.entries.insert(
                0,
                SelectOption {
                    label: label.clone(),
                    ..SelectOption::new(chosen.clone(), "", help.clone())
                },
            );
        }
    }

    /// The entry whose value is `value`, if any.
    fn entry(&self, value: &SharedString) -> Option<&SelectOption> {
        self.entries.iter().find(|entry| &entry.value == value)
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = theme::palette(cx);
        let focus = self.focus.clone().unwrap_or_else(|| {
            focus::control_handle(
                ElementId::Name(format!("{}-focus", self.id).into()),
                window,
                cx,
            )
        });
        let anchor = Anchor::for_element(
            ElementId::Name(format!("{}-anchor", self.id).into()),
            window,
            cx,
        )
        .matching_width();
        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-list-state", self.id).into()),
            cx,
            |_, _| SelectState::default(),
        );
        let enabled = !self.disabled;
        let mut choices = Choices {
            id: self.id.clone(),
            label: self.label.clone(),
            entries: self.options,
            chosen: self.chosen.clone(),
            on_choose: self.on_choose.clone(),
            include_reselection: self.include_reselection,
        };
        choices.retain_chosen(self.retained.as_ref());

        // The list follows what its owner draws now. Written without a notify: the list is drawn later in this same
        // frame, in the overlay, so it reads the fresh copy without asking for another frame.
        let open = state.read(cx).open.clone();
        let open = open.filter(|(layer, _)| layers::is_open(*layer, window, cx));
        if let Some((layer, list)) = &open {
            let _ = list.update(cx, |list, _| list.choices = choices.clone());
            if !enabled {
                // Not closed from inside the frame being drawn: the close moves focus, which belongs to an event.
                let layer = *layer;
                window.defer(cx, move |window, cx| layers::close(layer, window, cx));
            }
        }

        let chosen_entry = self
            .chosen
            .as_ref()
            .and_then(|chosen| choices.entry(chosen));
        let shown_mark = chosen_entry.and_then(|entry| entry.mark);
        let shown = chosen_entry
            .map(SelectOption::shown)
            .unwrap_or_else(|| Line::App(self.placeholder.clone().unwrap_or_default()));
        let value = shown.accessible_text();
        let shown_words = shown.label_element(ElementId::Name(format!("{}-shown", self.id).into()));
        let ring = enabled && focus::shows_ring(&focus, window, cx);
        let (height, pad_y, chevron) = match self.look {
            SelectLook::Standard => (MIN_HEIGHT, PAD.0, 14.),
            SelectLook::Form => (34., 4., 10.),
            SelectLook::AddressSegment => (32., 4., 10.),
        };
        let mut control = div()
            .id(ElementId::Name(self.id.clone()))
            .relative()
            // Tests find a control by its id; this records nothing outside test builds.
            .debug_selector(|| self.id.to_string())
            .role(self.role)
            .aria_label(self.label.clone())
            .aria_value(value)
            .aria_expanded(open.is_some())
            .aria_disabled(!enabled)
            .w_full()
            .min_w_0()
            .min_h(px(height))
            .flex()
            .items_center()
            .gap(px(8.))
            .py(px(pad_y))
            .px(px(PAD.1))
            .when(self.look != SelectLook::AddressSegment, |control| {
                control
                    .bg(theme::color(palette.well))
                    .border_1()
                    .border_color(theme::color(palette.border))
                    .rounded(metrics::RADIUS_SM)
            })
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            .when_some(shown_mark, |control, mark| {
                let id = format!("{}-mark", self.id);
                control.child(
                    svg()
                        .path(mark.path())
                        .size(px(14.))
                        .flex_none()
                        .debug_selector(move || id)
                        .text_color(theme::color(palette.fg_1)),
                )
            })
            .child(div().flex_1().min_w_0().truncate().child(shown_words))
            .child(
                svg()
                    .path(Icon::ChevronDown.path())
                    .size(px(chevron))
                    .flex_none()
                    .text_color(theme::color(if self.look == SelectLook::Standard {
                        palette.fg_0
                    } else {
                        palette.fg_1
                    })),
            )
            // A native disabled select dimmed as a whole.
            .when(!enabled, |control| control.opacity(0.5));
        if ring {
            // The old global `:focus-visible` ring, as the buttons draw it: two pixels of accent, one pixel clear.
            control = control.child(
                super::focus_ring(px(-3.).into(), palette.accent)
                    .rounded(metrics::RADIUS_SM + px(3.)),
            );
        }
        let control = super::with_hover_help(
            control,
            &self.id,
            &self.help.unavailable(!enabled),
            true,
            Some(&focus),
            window,
            cx,
        );
        // The anchor's tracker sits on a borderless wrapper rather than on the control: an absolute child is placed
        // inside its parent's border, so on the control it would measure a box one pixel in on every side, and the
        // list would be two pixels narrower than the control and one pixel to the right.
        let tracked = anchor.track();
        let wrap = |control| {
            div()
                .relative()
                .w_full()
                .min_w_0()
                .child(control)
                .child(tracked)
        };
        if !enabled {
            // Not tracked, so neither Tab nor a click can focus it; a press of any mouse button is still this
            // control's, so it does not reach the page's empty-space handler and move focus.
            return wrap(control.on_any_mouse_down(|_, window, _| window.prevent_default()));
        }

        let opening = Rc::new(Opening {
            before_open: self.before_open,
            retained: self.retained,
            state,
            anchor: anchor.clone(),
            choices,
        });
        let (on_key, on_press) = (opening.clone(), opening.clone());
        let on_enter = self.on_enter.clone();
        let clicked: Handler = Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            opening.click(window, cx)
        });
        let control = focus::track(control, &focus, focus::OnPress::Focus)
            .on_key_down(move |event, window, cx| {
                // Nothing to apply: a closed select has no focused choice, and its value is the one shown.
                if super::enter_choice(event, on_enter.as_ref(), |_, _| {}, window, cx) {
                    return;
                }
                let initial = match closed_key(&event.keystroke, event.is_held) {
                    ClosedKey::Open => None,
                    ClosedKey::Typeahead(letter) => Some(letter),
                    ClosedKey::PassOn => return,
                };
                cx.stop_propagation();
                on_key.open(initial, window, cx);
            })
            .on_any_mouse_down(move |_, window, cx| on_press.press(window, cx));
        // A pointer click opens the list (a press already closed an open one). GPUI's keyboard "click" (the release
        // of an Enter or Space pressed on the closed control) is dropped by the shared click rule: Enter must open
        // nothing, and Space opened the list on its press already.
        wrap(super::activate_on_click(control, Some(clicked)))
    }
}

/// Everything the closed control needs to open its list: its state, its anchor and what the list shows.
struct Opening {
    before_open: Option<RefreshOptions>,
    retained: Option<(Line, HoverHelp)>,
    state: Entity<SelectState>,
    anchor: Anchor,
    choices: Choices,
}

impl Opening {
    /// The list that is open now, if any.
    fn open_layer(&self, window: &Window, cx: &App) -> Option<LayerId> {
        let (layer, _) = self.state.read(cx).open.clone()?;
        layers::is_open(layer, window, cx).then_some(layer)
    }

    /// A press of any mouse button on the closed control: it closes the list if the list is open. On the press rather
    /// than the click, because the press has already focused the control (the pop-up press rule, which a press of any
    /// mouse button follows), taking focus out of the open list; a press dragged off the control before its release
    /// makes no click, and a right or middle press makes none at all, and either would leave the list open with focus
    /// outside it, its keys gone. The layer manager leaves a press on the anchor to the anchor, so nothing else closes
    /// the list on this press.
    fn press(&self, window: &mut Window, cx: &mut App) {
        let open = self.open_layer(window, cx);
        // A right or middle press may record this too: it makes no click, and the next primary press overwrites the
        // record before its own click reads it.
        self.state
            .update(cx, |state, _| state.closed_by_press = open.is_some());
        if let Some(layer) = open {
            layers::close(layer, window, cx);
        }
    }

    /// A pointer click on the closed control: it opens the list, unless the click's own press just closed it.
    fn click(&self, window: &mut Window, cx: &mut App) {
        let closed_by_press = self
            .state
            .update(cx, |state, _| std::mem::take(&mut state.closed_by_press));
        if !closed_by_press {
            self.open(None, window, cx);
        }
    }

    /// All opening gestures run the same refresh. A typed character belongs to the new list,
    /// even on a miss, so the next key extends the same prefix (R-G9FHQ).
    fn open(&self, initial_letter: Option<&str>, window: &mut Window, cx: &mut App) {
        if self.open_layer(window, cx).is_some() {
            return;
        }
        let mark = Mark::take(cx);
        let mut choices = self.choices.clone();
        if let Some(refresh) = &self.before_open {
            choices.entries = refresh(cx);
            choices.retain_chosen(self.retained.as_ref());
        }
        let list = cx.new(|cx| SelectList::new(choices, cx));
        // A select with no options opens nothing, as there is nowhere for focus to go.
        let Some(start) = list.update(cx, |list, cx| {
            initial_letter
                .and_then(|letter| list.match_letter(letter, None, cx))
                .or_else(|| list.start())
        }) else {
            return;
        };
        let container = cx.focus_handle();
        let opened = layers::open_popover(
            Popover::menu(list.clone(), container, self.anchor.clone(), start.clone()).non_menu(),
            &mark,
            window,
            cx,
        );
        if let Some(layer) = opened {
            list.update(cx, |list, _| {
                list.layer = Some(layer);
                list.reveal_target = Some((start, window.focus_generation()));
            });
            self.state
                .update(cx, |state, _| state.open = Some((layer, list.downgrade())));
        }
    }
}

/// The open list: a menu panel of the options, one [`MenuItem::choice`] each.
struct SelectList {
    choices: Choices,
    /// Each option's focus handle, by value: the arrow keys and the pointer move focus among them.
    handles: HashMap<SharedString, FocusHandle>,
    /// The layer it is drawn in, so a choice can close it.
    layer: Option<LayerId>,
    /// The panel's scroll position, kept across frames so a list capped at the content area stays where the wheel or
    /// a keyboard move scrolled it.
    scroll: ScrollHandle,
    /// The actual opening highlight and its focus generation.
    /// An early arrow away and back can return to this row before the first reveal (R-P2EH0).
    reveal_target: Option<(FocusHandle, u64)>,
    typeahead: Typeahead,
}

impl SelectList {
    fn new(choices: Choices, cx: &mut Context<Self>) -> Self {
        let handles = choices
            .entries
            .iter()
            .map(|entry| (entry.value.clone(), cx.focus_handle()))
            .collect();
        SelectList {
            choices,
            handles,
            layer: None,
            scroll: ScrollHandle::new(),
            reveal_target: None,
            typeahead: Typeahead::default(),
        }
    }

    /// Without a match, prefer the chosen option if available. Otherwise start on the first available
    /// option, or the first row if none can be chosen. Only an empty list has no starting point.
    fn start(&self) -> Option<FocusHandle> {
        let available = |entry: &&SelectOption| entry.unavailable.is_none();
        let chosen = self
            .choices
            .chosen
            .as_ref()
            .and_then(|chosen| self.choices.entry(chosen))
            .filter(available);
        let entry = chosen
            .or_else(|| self.choices.entries.iter().find(available))
            .or_else(|| self.choices.entries.first());
        entry
            .and_then(|entry| self.handles.get(&entry.value))
            .map(|handle| handle.clone().tab_stop(true))
    }

    /// Match what the user sees, including escaped host text (R-3K9DF). The underlying value
    /// still keys the handle, and only an explicit pick sends it to the owner.
    fn match_letter(
        &mut self,
        letter: &str,
        current: Option<usize>,
        cx: &App,
    ) -> Option<FocusHandle> {
        let names: Vec<_> = self
            .choices
            .entries
            .iter()
            .map(|entry| {
                entry
                    .unavailable
                    .is_none()
                    .then(|| entry.label.accessible_text())
            })
            .collect();
        let index = self
            .typeahead
            .advance(letter, crate::ticker::wall_now(cx), current, &names)?;
        let entry = &self.choices.entries[index];
        self.handles
            .get(&entry.value)
            .map(|handle| handle.clone().tab_stop(true))
    }

    /// Cycle relative to the current highlight, which the pointer or arrows may have moved
    /// since the last character. A miss leaves that highlight alone.
    fn type_ahead(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(letter) = typeahead_char(&event.keystroke) else {
            return;
        };
        cx.stop_propagation();
        if event.is_held {
            return;
        }
        let current = self.choices.entries.iter().position(|entry| {
            self.handles
                .get(&entry.value)
                .is_some_and(|handle| handle.is_focused(window))
        });
        if let Some(target) = self.match_letter(letter, current, cx) {
            focus::jump_to_menu_item(&target, window, cx);
        }
    }
}

impl Render for SelectList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The opening option has no position until the first layout. A page key can force that
        // layout before the deferred reveal runs, so both paths share one pending reveal.
        if let Some((start, generation)) = self.reveal_target.take() {
            focus::reveal_menu_start(start, generation, window, cx);
        }
        let list = cx.weak_entity();
        let Choices {
            id,
            label,
            entries,
            chosen,
            ..
        } = self.choices.clone();
        let items: Vec<MenuItem> = entries
            .into_iter()
            .map(|entry| {
                let handle = self
                    .handles
                    .entry(entry.value.clone())
                    .or_insert_with(|| cx.focus_handle())
                    .clone()
                    // An option that cannot be chosen is no stop for the arrow keys, as a native menu passed over it.
                    .tab_stop(entry.unavailable.is_none());
                let is_chosen = chosen.as_ref() == Some(&entry.value);
                let (list, value) = (list.clone(), entry.value.clone());
                let (words, sentence) = match entry.label {
                    Line::App(words) => (words, None),
                    Line::Sentence(sentence) => (sentence.accessible_name(), Some(sentence)),
                };
                MenuItem::choice(
                    format!("{id}-option-{}", entry.value),
                    words,
                    entry.help,
                    Role::MenuListOption,
                    is_chosen,
                )
                .disabled(entry.unavailable.is_some())
                .discards(entry.discards && !is_chosen)
                .when_some(sentence, |item, sentence| item.drawn_label(sentence))
                .when_some(entry.mark, |item, mark| item.mark(mark))
                .when_some(entry.unavailable, |item, reason| item.suffix(reason))
                .focus(&handle)
                .on_click(move |_, window, cx| choose(&list, &value, window, cx))
            })
            .collect();
        // Capped so the layer manager, which only shifts a popover, can keep all of it inside the content area (the
        // module docs). The items keep their full height: none is a scroll container, so the flex column does not
        // shrink them below their content.
        let scroll = self.scroll.clone();
        let panel = layers::panel(cx)
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "pageup" | "pagedown")
                    && !event.keystroke.modifiers.modified()
                    && scroll.max_offset().y > px(0.)
                {
                    focus::finish_menu_open(true, window, cx);
                    super::apply_scroll_key(event, &scroll, gpui::Axis::Vertical, window, cx);
                }
            })
            .on_key_down(cx.listener(Self::type_ahead))
            .id(ElementId::Name(format!("{id}-list").into()))
            .debug_selector(move || format!("{id}-list"))
            .role(Role::MenuListPopup)
            .aria_label(label)
            .max_h(crate::notices_bell::window_cap(window))
            .overflow_y_scroll()
            .children(items);
        focus::scroll_region(panel, &self.scroll)
    }
}

/// The user chose `value` in `list`: close the list, which returns focus to the closed control, then tell the owner,
/// skipping unchanged values unless the owner asked for every pick. An unavailable choice does neither.
fn choose(list: &WeakEntity<SelectList>, value: &SharedString, window: &mut Window, cx: &mut App) {
    let Some(list) = list.upgrade() else {
        return;
    };
    let (layer, choices) = {
        let list = list.read(cx);
        (list.layer, list.choices.clone())
    };
    if choices
        .entry(value)
        .is_none_or(|entry| entry.unavailable.is_some())
    {
        return;
    }
    if let Some(layer) = layer {
        layers::close(layer, window, cx);
    }
    if (choices.include_reselection || choices.chosen.as_ref() != Some(value))
        && let Some(on_choose) = &choices.on_choose
    {
        on_choose(value, window, cx);
    }
}

#[cfg(test)]
mod key_tests {
    use super::*;

    /// Typing opens with a prefix and the regular opening gestures start without one.
    /// Keep shortcuts, held keys and Enter out of both paths so the dialog can handle Enter.
    #[test]
    fn the_closed_control_opens_on_space_and_the_arrows_and_passes_enter_on() {
        let key = |chord: &'static str| Keystroke::parse(chord).unwrap().with_simulated_ime();
        for chord in ["space", "up", "down", "alt-down", "alt-up"] {
            assert_eq!(
                closed_key(&key(chord), false),
                ClosedKey::Open,
                "{chord} opens"
            );
        }
        for chord in [
            "enter",
            "escape",
            "ctrl-a->a",
            "alt-a->a",
            "cmd-a->a",
            "fn-a->a",
            "shift-space",
            "ctrl-down",
            "shift-down",
            "tab",
        ] {
            assert_eq!(
                closed_key(&key(chord), false),
                ClosedKey::PassOn,
                "{chord} goes on"
            );
        }
        assert_eq!(closed_key(&key("down"), true), ClosedKey::PassOn);
        assert_eq!(closed_key(&key("A"), false), ClosedKey::Typeahead("A"));
        assert_eq!(closed_key(&key("a"), true), ClosedKey::PassOn);
    }
}
