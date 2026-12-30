//! A menu's command: an icon, a label and a one-line description, drawn as the old stylesheet's `.menu-item` inside a
//! session row's menu.
//!
//! Ported from the old app's `list/row.rs` (each command's `button` with `MenuActionIcon` and `MenuItemCopy`) and the
//! stylesheet's `.session-row-menu-item`, `.menu-item`, `.menu-icon`, `.menu-copy`, `.menu-description` and
//! `.menu-danger` rules at the reference commit. Here's the TLDR of how it behaves:
//!
//! - **The highlight tracks focus.** Inside a menu, focus paints the accent fill, and the pointer moves focus onto the
//!   item it moves over ([`focus::highlight`]), so the pointer and the arrow keys share one highlight (R-9GM3R:
//!   "A dropdown or context menu has one highlight"). There is no separate hover fill: a resting pointer
//!   would otherwise leave a second fill behind after an arrow-key move, which the old sheet suppressed for the same
//!   reason. The one exception is an expanded submenu trigger, which keeps the accent fill while its submenu is open
//!   so the user sees which item the submenu belongs to. Only actual focus draws the keyboard ring or receives a key.
//! - **A danger item stays a command.** Its label and icon rest in `--danger`, and once highlighted it takes the same
//!   accent fill and inverse text as every other item: the wording, the icon and its group say it is destructive.
//! - **Disabled is still focusable.** The old menus marked a busy item `aria-disabled` rather than disabling it,
//!   because a browser cannot focus a disabled control and a menu whose only item went busy under the user's focus
//!   would have nowhere for its keys to go. This item does the same: drawn at half opacity with no fill, still a tab
//!   stop, and activation does nothing. While the keyboard has put focus on it, it draws the focus ring as any other
//!   item does (R-QA2VK), or a keyboard user would lose their place among several unavailable commands. The ring is an
//!   accent one at full strength, since there is no accent fill for it to stand on and the item itself is dimmed.
//!   An item held back for now can say why in its name too ([`MenuItem::accessible_name`]).
//! - **Help.** Its tooltip sits beside the menu panel when there is room, keeping the other choices visible. R-4J7VJ
//!   lets an item that shows a description go without hover text; the component layer has no form of [`HoverHelp`] that
//!   stands for a visible description yet, so every item carries a tooltip too.
//! - **Its accessible description** is everything the item says besides its name: the visible description or suffix,
//!   and the help where it adds something ([`spoken_description`]), or the help alone on an item whose help says the
//!   same as its line, only more fully ([`MenuItem::help_covers_line`]). The help can hold what is shown nowhere else,
//!   such as why a command is unavailable or what choosing it resets, and a tooltip in the app's own words is not
//!   exposed to assistive technology (R-R6TZG).
//! - **Shortcut hints.** A shortcut for the same command appears beside the label, at the far edge where a submenu
//!   trigger would put its arrow. The item also exposes the chord to assistive technology.
//!
//! Activation follows [`super::Button`]: a click, or Enter or Space while the item has focus (never a held key), and
//! the focus coordinator's click rule for whether a press moves focus.
//!
//! A choice in a select's list is the same item made with [`MenuItem::choice`]: a tick in the icon's place on the
//! chosen one and an empty slot of the same size on the others, as the platform's pop-up menu marked the chosen
//! option, and its label kept to one line and cut with an ellipsis, since the list is exactly as wide as its control
//! ([`crate::layers::Anchor::matching_width`]) and a native menu never wrapped an option. An unavailable choice says
//! why after its label ([`MenuItem::suffix`]), as the old app's disabled `<option>`s did (" · " and the reason), and
//! may carry a mark of its own after the tick's slot ([`MenuItem::mark`]), as a select's marked option does. A choice
//! that is a button in a group rather than an option in a list reports itself pressed instead of selected
//! ([`MenuItem::reported_pressed`]).
//!
//! A command that is one of a set of choices in force (the session list's orders, a `menuitemradio` in the old app)
//! says whether it is the one in force with [`MenuItem::checked`]: it keeps its icon and its description, reports
//! itself checked or not, and the checked one draws " ✓" after its label, as the old sheet's
//! `.sort-menu-item[aria-checked="true"] .menu-label::after` did. That differs from a choice on purpose: a select's
//! list marks the chosen option in the icon's place and reports it selected, while a menu's radio items keep their
//! icons and are reported checked.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Edges, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Transformation,
    Window, div, prelude::FluentBuilder as _, px, radians, svg,
};

use super::{Handler, HoverHelp, key_chip};
use crate::assets::Icon;
use crate::focus;
use crate::host_text::{HostSentence, Line};
use crate::layers;
use crate::theme::{self, metrics};

/// `.menu-item`'s padding, vertical then horizontal.
const PAD: (f32, f32) = (6., 7.);
/// `.menu-item`'s horizontal margin inside its panel: the fill is inset rather than full bleed.
const INSET: f32 = 4.;
/// `.menu-item`'s `line-height: 1.4` at the 12-pixel control size.
const LINE_HEIGHT: f32 = 16.8;
/// `.menu-description`'s size.
const DESCRIPTION_SIZE: f32 = 11.;

/// One command in a menu. See the module docs.
#[derive(Clone, IntoElement)]
pub struct MenuItem {
    id: SharedString,
    /// `None` for a choice that is not the chosen one: an empty slot as wide as an icon, so labels line up.
    icon: Option<Icon>,
    /// A choice's own mark, drawn after the icon's slot ([`MenuItem::mark`]).
    mark: Option<Icon>,
    label: SharedString,
    /// The accessible name, when it is not the label ([`MenuItem::accessible_name`]).
    accessible_name: Option<SharedString>,
    /// The label drawn part by part, when it holds a host's value ([`MenuItem::drawn_label`]).
    drawn_label: Option<HostSentence>,
    description: Option<Line>,
    /// Words drawn after the label on its line ([`MenuItem::suffix`]).
    suffix: Option<Line>,
    shortcut: Option<&'static str>,
    /// Whether this is a choice ([`MenuItem::choice`]), and then whether it is the chosen one.
    chosen: Option<bool>,
    /// Whether a choice reports itself pressed rather than selected ([`MenuItem::reported_pressed`]).
    chosen_pressed: bool,
    /// Whether this command is one of a set of choices in force ([`MenuItem::checked`]), and then whether it is the
    /// one in force.
    checked: Option<bool>,
    submenu: Option<SubmenuTrigger>,
    help: HoverHelp,
    /// Whether the help is the fuller form of the visible line ([`MenuItem::help_covers_line`]).
    help_covers_line: bool,
    role: Role,
    danger: bool,
    discards: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    on_click: Option<Handler>,
}

/// What a user picks a command by: which command it is, its name and the line under it. A menu that redraws while it is
/// open compares these to tell whether its commands are still the ones the user was aiming at.
///
/// The description counts because an unavailable command gives its reason there, and a reason that wraps to another
/// number of lines moves every command below it. Availability itself is left out: dimming a command moves nothing, and
/// a press on it does nothing. So is the hover help, which is drawn outside the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MenuFace {
    id: SharedString,
    label: SharedString,
    description: Option<Line>,
}

/// Pointer entry shows the child menu. Keyboard activation also enters it.
#[derive(Clone)]
struct SubmenuTrigger {
    expanded: bool,
    enter: Handler,
    hover: Handler,
}

impl MenuItem {
    /// A menu command. `id` must be stable and unique among its siblings (it keys the item's element state, and the
    /// test bridge finds the item by it); `label` is its visible text and accessible name; `role` is what assistive
    /// technology and the test bridge see, [`Role::MenuItem`] inside a menu.
    pub fn new(
        id: impl Into<SharedString>,
        icon: Icon,
        label: impl Into<SharedString>,
        help: HoverHelp,
        role: Role,
    ) -> Self {
        MenuItem {
            id: id.into(),
            icon: Some(icon),
            mark: None,
            label: label.into(),
            accessible_name: None,
            drawn_label: None,
            description: None,
            suffix: None,
            shortcut: None,
            chosen: None,
            chosen_pressed: false,
            checked: None,
            submenu: None,
            help: help.beside_menu(),
            help_covers_line: false,
            role,
            danger: false,
            discards: false,
            disabled: false,
            focus: None,
            on_click: None,
        }
    }

    /// One choice of a select's list (see the module docs): ticked when `chosen`, with an empty slot in the icon's
    /// place otherwise, its label on one line cut with an ellipsis, and reported selected or not. The arguments are
    /// [`MenuItem::new`]'s; `role` is [`Role::MenuListOption`] in a select's list.
    pub fn choice(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        help: HoverHelp,
        role: Role,
        chosen: bool,
    ) -> Self {
        let mut item = MenuItem::new(id, Icon::Check, label, help, role);
        item.icon = chosen.then_some(Icon::Check);
        item.chosen = Some(chosen);
        item
    }

    /// A choice ([`MenuItem::choice`]) drawn the same, reported pressed or not instead of selected: for a choice made a
    /// button ([`Role::Button`]) in a group of them, where selected is no state assistive technology announces, as it
    /// is on an option in a select's list. The terminal strip's all-tabs list is one: its rows sit beside close
    /// buttons, which a menu or a list box could not hold, so they are buttons, as the strip's own tabs are, and the
    /// shown tab's row reports pressed, as its tab does.
    pub(crate) fn reported_pressed(mut self) -> Self {
        self.chosen_pressed = true;
        self
    }

    /// The command is one of a set of choices in force (a menu's radio items, [`Role::MenuItemRadio`]), and `checked`
    /// says whether it is the one in force now: reported checked or not to assistive technology, and, when checked,
    /// " ✓" drawn after the label (see the module docs). The icon and the description stay; the accessible name stays
    /// the label alone, without the tick, as the old item's name did. Give an item a check or a [`MenuItem::suffix`],
    /// not both: a suffix takes the tick's place after the label.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Words drawn after the label on the same line, after a middle dot: why an unavailable choice cannot be chosen
    /// ("Podman · Needs setup"), as the old app's disabled options read. They are in the item's accessible description
    /// too, so a screen reader hears the reason; give an item a suffix or a [`MenuItem::description`], not both.
    pub fn suffix(mut self, suffix: impl Into<Line>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Draw `sentence` as the label instead of the plain words: for a choice named by a host's value, which a plain
    /// string would let reorder the words after it. The label given to [`MenuItem::choice`] stays the accessible name,
    /// so it must be this sentence's own [`HostSentence::accessible_name`].
    pub(crate) fn drawn_label(mut self, sentence: HostSentence) -> Self {
        self.drawn_label = Some(sentence);
        self
    }

    /// The accessible name, when the visible label alone would leave something out, as [`super::Button`]'s: a command
    /// held back for now is named with the reason, which is also its hover help. The name must therefore hold what the
    /// help says: the accessible description is then the visible line alone, or the user would hear the reason twice
    /// and, on an item whose help covers its line, never what the command does. The drawn label stays,
    /// and so does the part a menu compares to tell its commands apart ([`MenuFace`]), so naming an item differently
    /// while the menu is open neither moves it nor closes the menu.
    pub(crate) fn accessible_name(mut self, name: impl Into<SharedString>) -> Self {
        self.accessible_name = Some(name.into());
        self
    }

    /// Show `help` instead of the help the item was made with.
    pub(crate) fn help(mut self, help: HoverHelp) -> Self {
        self.help = help.beside_menu();
        self
    }

    /// The visible label.
    pub(crate) fn label(&self) -> &str {
        &self.label
    }

    /// Draw `mark` between the icon's slot and the label, in the icon's ink: a select's option that carries a mark of
    /// its own ([`super::SelectOption::mark`]), whose tick keeps the icon's slot. Decoration only, named by nothing.
    pub fn mark(mut self, mark: Icon) -> Self {
        self.mark = Some(mark);
        self
    }

    /// The line under the label that says what the command does ("Removes the session and its state").
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(Line::App(description.into()));
        self
    }

    /// The visible line says over again what the hover help says, so a screen reader gets the help alone rather than
    /// the same thing twice in other words. Whoever writes the two texts has to say so: comparing words cannot tell two
    /// wordings of one fact from two facts. Leave it off where the user would miss what the line says, such as the
    /// identity Adopt accepts, or that Resume starts an environment that is stopped. What is drawn does not change.
    pub(crate) fn help_covers_line(mut self) -> Self {
        self.help_covers_line = true;
        self
    }

    /// Advertise the app shortcut for this direct command. The caller supplies the platform label and checks that
    /// the shortcut operates on the same target with the same effect. Submenu triggers reserve this space for an arrow.
    pub(crate) fn shortcut(mut self, shortcut: &'static str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// [`MenuItem::description`] for a line that names a host value: the Templates dialog's number-key menu says which
    /// template holds a key ("my-codex (moves here)"), and a template's name is host-supplied text. The sentence is
    /// drawn through the host-text element, and the item's accessible description has its text with each host value
    /// escaped, as for hover help that names one.
    pub fn description_sentence(mut self, description: HostSentence) -> Self {
        self.description = Some(Line::Sentence(description));
        self
    }

    /// A neutral-looking choice can still erase writing. Keep its appearance
    /// and ordinary arrow navigation independent from approval return.
    pub(crate) fn discards(mut self, discards: bool) -> Self {
        self.discards = discards;
        self
    }

    /// Draw it as a destructive command: label and icon in `--danger` while it is not highlighted.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// An unavailable command: dimmed, never filled, and activation does nothing. It stays focusable (see the module
    /// docs).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What activating the command does.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Use `handle` as the item's focus handle, so the menu that owns it can start focus there. Without it the item
    /// keeps its own handle in its element state.
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// The part of the item the user picks it by ([`MenuFace`]).
    pub(crate) fn face(&self) -> MenuFace {
        MenuFace {
            id: self.id.clone(),
            label: self.label.clone(),
            description: self.description.clone(),
        }
    }

    /// Use independent entry points for hover and keys. The click handler still follows the usual press rules.
    pub(super) fn submenu_trigger(
        mut self,
        expanded: bool,
        enter: Handler,
        hover: Handler,
    ) -> Self {
        self.submenu = Some(SubmenuTrigger {
            expanded,
            enter,
            hover,
        });
        self
    }
}

/// An item's accessible description: `line`, its visible description or suffix, and `help`, its hover help, without
/// saying anything twice. All three are spoken text, so a host's value in them is already escaped (R-07RYQ). An item
/// whose help covers its line ([`MenuItem::help_covers_line`]) passes no line.
///
/// Much of the help repeats the label or the description, so what adds nothing is dropped: the label at the start of
/// the help ([`without_label`]), and whichever of the two is made of sentences the other has too, compared without
/// regard to case and the final period. Two texts that merely overlap both stay, as two sentences.
fn spoken_description(label: &str, line: Option<&str>, help: &str) -> SharedString {
    // Sentences end with their paragraph, or at a stop with space after it, so "v1.2" and "example.com" are no ends.
    let sentences = |text: &str| -> Vec<String> {
        text.split("\n\n")
            .flat_map(|paragraph| {
                paragraph.split_inclusive(char::is_whitespace).fold(
                    vec![String::new()],
                    |mut found, word| {
                        if let Some(last) = found.last_mut() {
                            last.push_str(word);
                        }
                        if word.trim_end() != word && word.trim_end().ends_with(['.', '!', '?']) {
                            found.push(String::new());
                        }
                        found
                    },
                )
            })
            .map(|sentence| sentence.trim().trim_end_matches('.').to_lowercase())
            .filter(|sentence| !sentence.is_empty())
            .collect()
    };
    let help = without_label(label, help);
    let Some(line) = line else {
        return help.into();
    };
    let (lined, helped) = (sentences(line), sentences(&help));
    let has_all = |whole: &[String], part: &[String]| part.iter().all(|one| whole.contains(one));
    if has_all(&lined, &helped) {
        line.to_owned().into()
    } else if has_all(&helped, &lined) {
        help.into()
    } else if line.ends_with(['.', '!', '?', '…']) {
        format!("{line} {help}").into()
    } else {
        format!("{line}. {help}").into()
    }
}

/// `help` without the item's own label at its start, whatever its case: a screen reader has just read the label as the
/// name. Help that is only the label becomes empty. Otherwise the label goes only where a colon, a middle dot or a
/// paragraph break sets it apart, the forms the app's help uses ("Rename: give this session a new title", a recipe's
/// choice repeated in full), and never as the first words of a sentence. What followed a colon then starts the
/// description, so it gets a capital letter. A label's closing "…" need not be in the help ("Replace with…" and
/// "Replace with: edit the settings").
fn without_label(label: &str, help: &str) -> String {
    let named = label.strip_suffix('…').unwrap_or(label);
    let Some((start, rest)) = help.split_at_checked(named.len()) else {
        return help.to_owned();
    };
    if start.to_lowercase() != named.to_lowercase() {
        return help.to_owned();
    }
    let rest = rest.strip_prefix('…').unwrap_or(rest);
    if matches!(rest, "" | ".") {
        return String::new();
    }
    if let Some(clause) = rest.strip_prefix(": ") {
        return super::capitalize_validation(clause.to_owned());
    }
    [" · ", "\n\n"]
        .iter()
        .find_map(|apart| rest.strip_prefix(apart))
        .unwrap_or(help)
        .to_owned()
}

impl RenderOnce for MenuItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = theme::palette(cx);
        let focus = self.focus.clone().unwrap_or_else(|| {
            focus::control_handle(
                ElementId::Name(format!("{}-focus", self.id).into()),
                window,
                cx,
            )
        });
        let enabled = !self.disabled;
        let expanded = self.submenu.as_ref().map(|trigger| trigger.expanded);
        let focused = enabled && focus.is_focused(window);
        let lit = focused || (enabled && expanded == Some(true));
        // Asked of focus alone: an unavailable item that has it shows the ring too.
        let ring = focus::shows_ring(&focus, window, cx);
        let (ink, icon_ink, description_ink) = if lit {
            (palette.on_fill, palette.on_fill, palette.on_accent_dim)
        } else if self.danger {
            (palette.danger, palette.danger, palette.fg_1)
        } else {
            (palette.fg_0, palette.fg_1, palette.fg_1)
        };
        let handler = self.on_click.clone().filter(|_| enabled);
        let submenu = self.submenu.filter(|_| enabled);
        let submenu_handler = submenu.as_ref().map(|trigger| trigger.enter.clone());
        let hover_handler = submenu.map(|trigger| trigger.hover);
        let key_handler = submenu_handler.clone().or_else(|| {
            let command = handler.clone()?;
            let activate: Handler = Rc::new(move |event, window, cx| {
                if focus::menu_highlight_shown(window, cx) {
                    command(event, window, cx);
                }
            });
            Some(activate)
        });
        // The trigger moves focus on activation. A press on an open one must leave focus in the child.
        let on_press = if enabled && expanded.is_some() {
            focus::OnPress::KeepControl
        } else {
            focus::OnPress::Control
        };
        let highlight = focus.clone();

        // A choice keeps its label (and any suffix) to one line, cut with an ellipsis: the list is as wide as its
        // control, and a pop-up menu never wrapped an option.
        let label = self
            .drawn_label
            .map_or_else(|| Line::App(self.label.clone()), Line::Sentence);
        let words = match (&self.suffix, self.checked) {
            (Some(suffix), _) => label.followed_by(&" · ".into()).followed_by(suffix),
            (None, Some(true)) => label.followed_by(&" ✓".into()),
            (None, _) => label,
        }
        .label_element(ElementId::Name(format!("{}-label", self.id).into()));
        let line = div()
            .min_w_0()
            .when(self.chosen.is_some(), |line| line.truncate());
        let line = if let Some(keys) = self.shortcut {
            line.flex()
                .items_center()
                .gap(px(6.))
                .child(div().flex_1().min_w_0().child(words))
                .child(key_chip(keys, description_ink, palette))
        } else {
            line.child(words)
        };
        let copy = div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .min_w_0()
            .when(self.chosen.is_some() || self.shortcut.is_some(), |copy| {
                copy.flex_1()
            })
            .child(line)
            .children(self.description.clone().map(|description| {
                div()
                    .text_size(px(DESCRIPTION_SIZE))
                    .text_color(theme::color(description_ink))
                    .child(description)
            }));
        let line = self.description.as_ref().or(self.suffix.as_ref());
        let described = if self.accessible_name.is_some() {
            // The name already says what the help does.
            line.map(Line::accessible_text).unwrap_or_default()
        } else {
            let line = line.filter(|_| !self.help_covers_line);
            let line = line.map(Line::accessible_text);
            spoken_description(&self.label, line.as_deref(), &self.help.description())
        };
        let item = div()
            .id(ElementId::Name(self.id.clone()))
            .relative()
            // Tests find a control by its id; this records nothing outside test builds.
            .debug_selector(|| self.id.to_string())
            .role(self.role)
            .aria_label(self.accessible_name.unwrap_or_else(|| self.label.clone()))
            .aria_disabled(self.disabled)
            .when_some(self.shortcut, |item, keys| item.aria_keyshortcuts(keys))
            .flex()
            .flex_row()
            .items_start()
            .gap(px(8.))
            .mx(px(INSET))
            .py(px(PAD.0))
            .px(px(PAD.1))
            .rounded(metrics::RADIUS_SM)
            .text_size(metrics::TEXT_SM)
            .line_height(px(LINE_HEIGHT))
            .text_color(theme::color(ink))
            .when(lit, |item| item.bg(theme::color(palette.accent_fill)))
            .when(enabled, |item| item.cursor_pointer())
            .when(!enabled, |item| item.opacity(0.5))
            .child(match self.icon {
                Some(icon) => svg()
                    .path(icon.path())
                    .size(px(14.))
                    .flex_none()
                    .mt(px(1.))
                    .text_color(theme::color(icon_ink))
                    .into_any_element(),
                None => div().size(px(14.)).flex_none().into_any_element(),
            })
            .when_some(self.mark, |item, mark| {
                let id = format!("{}-mark", self.id);
                item.child(
                    svg()
                        .path(mark.path())
                        .size(px(14.))
                        .flex_none()
                        .mt(px(1.))
                        .debug_selector(move || id)
                        .text_color(theme::color(icon_ink)),
                )
            })
            .child(copy)
            .when_some(expanded, |item, expanded| {
                item.aria_expanded(expanded).child(div().flex_1()).child(
                    svg()
                        .path(Icon::ChevronDown.path())
                        .size(px(12.))
                        .flex_none()
                        .mt(px(2.))
                        .text_color(theme::color(icon_ink))
                        .with_transformation(Transformation::rotate(radians(
                            -std::f32::consts::FRAC_PI_2,
                        ))),
                )
            })
            .when_some(self.chosen, |item, chosen| {
                if self.chosen_pressed {
                    item.aria_toggled(if chosen {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                } else {
                    item.aria_selected(chosen)
                }
            })
            .when_some(self.checked, |item, checked| {
                item.aria_toggled(if checked {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
            .when(!described.is_empty(), |item| {
                item.aria_description(described)
            });
        let ring_id = format!("{}-ring", self.id);
        let ring = ring.then(|| {
            // `outline: 2px solid var(--on-fill); outline-offset: -3px`: inside the fill, since an accent ring would
            // vanish against the accent fill. Drawn on the wrapper around the item, whose margin the insets make up
            // for, because an unavailable item is at half opacity, which would dim a ring inside it.
            let side = px(INSET + 1.);
            let insets = Edges {
                top: px(1.),
                right: side,
                bottom: px(1.),
                left: side,
            };
            let ink = if lit { palette.on_fill } else { palette.accent };
            super::focus_ring(insets, ink)
                .rounded(metrics::RADIUS_SM)
                .debug_selector(move || ring_id)
        });
        // The help is already in the description composed above, so here it is the tooltip alone.
        let help = self.help.unavailable(self.disabled);
        let item = super::with_hover_help(item, &self.id, &help, false, Some(&focus), window, cx);
        let item = focus::track_button(
            item,
            &focus,
            on_press,
            focus::ButtonFocus {
                danger: self.danger,
                discards: self.discards,
                always_tab: false,
            },
        );
        let item = super::activate_on_click(
            super::activate_on_enter_or_space(item, key_handler),
            handler,
        );
        // Act on a pointer move. GPUI can also report hover on a redraw after a mouse-down switches input modality.
        // That would reopen a submenu dismissed by Escape before the click meant to enter it reaches mouse-up.
        div()
            .id(ElementId::Name(format!("{}-highlight", self.id).into()))
            .relative()
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "right"
                    && !event.keystroke.modifiers.modified()
                    && !event.is_held
                    && let Some(open) = &submenu_handler
                {
                    cx.stop_propagation();
                    // Right enters the submenu directly, bypassing the panel's Enter and Space check.
                    if !focus::menu_choice_clipped(false, window, cx) {
                        open(&ClickEvent::default(), window, cx);
                    }
                }
            })
            .on_mouse_move(move |event, window, cx| {
                if event.pressed_button.is_none()
                    && !cx.has_active_drag()
                    && layers::prepare_menu_hover(&highlight, window, cx)
                {
                    focus::highlight(&highlight, window, cx);
                    if let Some(open) = &hover_handler {
                        open(&ClickEvent::default(), window, cx);
                    }
                }
            })
            .child(item)
            .children(ring)
    }
}

#[cfg(test)]
mod tests {
    use super::spoken_description;

    /// Why this matters: hover help is the only place some menu commands say why they are unavailable or what they
    /// reset, and a screen reader reads none of it unless it is in the description (R-R6TZG). Read out in full beside a
    /// description that says the same, it doubles what the user has to sit through at every command.
    ///
    /// Specified: help alone is the description, unless it only repeats the label; a label set apart at the start of
    /// the help is left out, its closing "…" or not, and what followed a colon gets a capital letter; a label that
    /// begins a sentence stays; of a line and a help where one has all of the other's sentences, whatever their case
    /// and final period, only the longer is said; otherwise the line is said and then the help, as two sentences, also
    /// where the two share words but no whole sentence.
    #[test]
    fn the_spoken_description_adds_help_that_says_something_else() {
        for (label, line, help, spoken) in [
            ("Suspend", None, "Try again later.", "Try again later."),
            ("Rename", None, "rename.", ""),
            (
                "Rename",
                Some("Change the title"),
                "Rename",
                "Change the title",
            ),
            ("Retry", Some("Try again"), "try again.", "Try again"),
            (
                "Re-run",
                None,
                "Re-run: try this host's failed update again",
                "Try this host's failed update again",
            ),
            (
                "Replace with…",
                Some("Edit settings"),
                "Replace with: edit the settings, then swap",
                "Edit settings. Edit the settings, then swap",
            ),
            ("Replace with…", None, "Replace with…", ""),
            (
                "Rename",
                Some("Give this session a new title"),
                "Rename: give this session a new title",
                "Give this session a new title",
            ),
            (
                "Rust · 4 CPUs",
                Some("Build it first"),
                "Rust · 4 CPUs · Build it first\n\nRun in this recipe",
                "Build it first\n\nRun in this recipe",
            ),
            (
                "Rust · 4 CPUs",
                None,
                "Rust · 4 CPUs\n\nRun in this recipe",
                "Run in this recipe",
            ),
            (
                "Stop",
                Some("Ends the agent"),
                "Stop the agent and keep its files",
                "Ends the agent. Stop the agent and keep its files",
            ),
            (
                "Remove",
                Some("Stops it"),
                "Stops it. Its files stay.",
                "Stops it. Its files stay.",
            ),
            (
                "Remove",
                Some("Stops it. Its files stay."),
                "Its files stay",
                "Stops it. Its files stay.",
            ),
            (
                "Adopt",
                Some("Accept identity new-id"),
                "Accept this host's new ID. This resets its permissions to ask.",
                "Accept identity new-id. Accept this host's new ID. This resets its permissions to ask.",
            ),
            (
                "⌘1",
                Some("This template"),
                "Assign ⌘1 to this template",
                "This template. Assign ⌘1 to this template",
            ),
            ("Go", Some("Runs v1.2"), "Runs v1", "Runs v1.2. Runs v1"),
            (
                "Go",
                Some("Working…"),
                "Wait for it",
                "Working… Wait for it",
            ),
        ] {
            assert_eq!(
                spoken_description(label, line, help),
                spoken,
                "{label}: {line:?}, {help}"
            );
        }
    }
}
