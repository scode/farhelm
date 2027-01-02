//! Input on the tab between New terminal and the first live attachment (R-8E0C9).
//!
//! Keep complete input messages. Only the supervisor knows which terminal modes the shell has set by
//! the time it reads them. A clipboard read takes its place in the list at the press, so an Enter
//! behind it can never run the command without its pasted argument.

use super::*;
use crate::actions;
use crate::terminal::attached::{
    KeyRoute, TerminalComposition, TerminalInputHandler, TerminalInputTarget,
};
use crate::terminal::attachments::Paste;
use crate::terminal::disclosure::MessagePresses;
use farhelm_input_mapping::pasted_text;
use farhelm_proto::grid::{GridInput, modifiers};
use gpui::{ClipboardItem, ElementInputHandler, ExternalPaths, KeyDownEvent, Task};
use std::cell::OnceCell;

/// Keep well within a shell's initial line buffer, before it has set up line editing.
/// This is an estimate, since a key's encoding depends on the program.
const LIMIT: usize = 1000;

fn cost(input: &GridInput) -> usize {
    match input {
        GridInput::Text { data } | GridInput::Paste { data, .. } => data.len(),
        GridInput::Key { key, mods, .. }
            if mods & !modifiers::SHIFT == 0 && key.chars().count() == 1 =>
        {
            key.len()
        }
        _ => 8,
    }
}

/// Only a pending opening owns one of these queues. Never print its contents, even in diagnostics.
#[derive(Default)]
pub(super) struct Input {
    groups: Vec<Option<Vec<GridInput>>>,
    bytes: usize,
    paste: Option<Task<()>>,
    pub(super) composition: TerminalComposition,
    presses: MessagePresses,
    handler: OnceCell<Entity<TerminalInputHandler<Target>>>,
    handed_to: Rc<OnceCell<WeakEntity<AttachedTerminal>>>,
}

impl Input {
    /// Keep the last painted handler alive as the platform can during a tab change.
    #[cfg(test)]
    pub(super) fn late_commit(&self) -> impl FnOnce(&mut Window, &mut App) + use<> {
        let handler = self.handler.get().expect("painted opening").clone();
        move |window, cx| {
            handler.update(cx, |handler, cx| {
                gpui::EntityInputHandler::replace_text_in_range(handler, None, "late", window, cx);
            });
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    pub(super) fn pending_paste(&self) -> bool {
        self.groups.iter().any(Option::is_none)
    }

    /// Only committed input and clipboard reads follow the tab into the background. A handler
    /// the platform still has from this frame must never follow it back.
    pub(super) fn leave(&mut self) {
        self.composition = TerminalComposition::default();
        self.handler.take();
        self.handed_to = Rc::default();
    }

    /// Send once, in the same update that takes the placeholder away. Only the selected opening
    /// can have a composition to finish or a frame still taking keys.
    pub(super) fn deliver(self, term: &Entity<AttachedTerminal>, shown: bool, cx: &mut App) {
        let Some(groups) = self.groups.into_iter().collect::<Option<Vec<_>>>() else {
            return;
        };
        term.update(cx, |terminal, cx| {
            if shown {
                terminal.composition = self.composition;
                let _ = self.handed_to.set(term.downgrade());
            }
            terminal.send_early(groups.into_iter().flatten().collect(), cx);
        });
    }

    /// Refusing any part invalidates the command. The caller handles that as a discard.
    fn append(&mut self, group: Vec<GridInput>) -> bool {
        if group.is_empty() {
            return true;
        }
        self.bytes += group.iter().map(cost).sum::<usize>();
        if self.bytes > LIMIT {
            return false;
        }
        self.groups.push(Some(group));
        true
    }

    /// Reads finish in press order. A failed read is silent only when there's no other input
    /// that could now do something different.
    fn fill(&mut self, item: Result<Option<&ClipboardItem>, ()>, as_file: bool) -> bool {
        let Some(i) = self.groups.iter().position(Option::is_none) else {
            return true;
        };
        let paste = match item {
            Ok(Some(item)) => attachments::classify(item),
            Ok(None) => Paste::Nothing,
            Err(()) if self.groups.len() == 1 => Paste::Nothing,
            Err(()) => return false,
        };
        match paste {
            Paste::Nothing => {
                self.groups.remove(i);
            }
            Paste::Text(text)
                if !as_file && !text.contains(['\r', '\n']) && text.len() <= LIMIT - self.bytes =>
            {
                self.bytes += text.len();
                self.groups[i] = Some(pasted_text(&text));
            }
            _ => return false,
        }
        true
    }
}

/// A handler targets one showing of one opening. GPUI can still dispatch to the last painted
/// frame after the set has chosen the new tab. Only delivery supplies a forwarding address.
#[derive(Clone)]
struct Target {
    set: WeakEntity<TerminalSet>,
    handed_to: Rc<OnceCell<WeakEntity<AttachedTerminal>>>,
}

impl Target {
    fn current<'a>(&self, set: &'a TerminalSet) -> Option<&'a Opening> {
        set.opening.as_ref().filter(|o| {
            Rc::ptr_eq(&o.input.handed_to, &self.handed_to)
                && o.progress == OpeningProgress::Pending
                && !set.inert
                && !set.parked
        })
    }

    /// Never route a late handler to whatever happens to be selected now.
    fn live(&self, cx: &App) -> Option<Entity<AttachedTerminal>> {
        let term = self.handed_to.get()?.upgrade()?;
        let set = self.set.upgrade()?.read(cx);
        (!set.parked
            && !set.inert
            && set.shown() == Some(&term)
            && term.read(cx).ready_for_input(cx))
        .then_some(term)
    }

    /// Check the operation count at admission as well as on notifications. A key can get here
    /// before the observer runs, or after a Stop that had nothing to discard at the time.
    fn hold(
        &self,
        cx: &mut App,
        f: impl FnOnce(&mut Input, Mark, &mut Context<TerminalSet>) -> bool,
    ) {
        let _ = self.set.update(cx, |set, cx| {
            let Some(o) = self.current(set) else { return };
            let mark = o.mark;
            // A key can just scroll or begin a composition. Only report a discard if
            // this update actually tried to queue something or input was already waiting.
            let allowed = set.can_hold(o, cx);
            let Some(o) = &mut set.opening else { return };
            let empty = o.input.is_empty();
            if !f(&mut o.input, mark, cx) || (!allowed && !o.input.is_empty()) {
                set.discard_opening(mark, cx);
            } else if empty && !o.input.is_empty() {
                // The first key or paste reservation changes what Dismiss and × can erase.
                cx.notify();
            }
        });
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        if let Some(term) = self.live(cx) {
            term.update(cx, |t, cx| t.key(event, window, cx));
            return;
        }
        self.hold(cx, |input, _, cx| {
            match input.composition.key(event) {
                KeyRoute::TextInput => return true,
                KeyRoute::Send(key) => {
                    cx.stop_propagation();
                    return input.append(vec![key]);
                }
                KeyRoute::Page(_) | KeyRoute::Nothing => cx.stop_propagation(),
            }
            true
        });
    }

    fn paste(&self, as_file: bool, cx: &mut App) {
        if let Some(term) = self.live(cx) {
            term.update(cx, |t, cx| t.start_paste(as_file, cx));
            return;
        }
        self.hold(cx, |input, mark, cx| {
            let read = cx.read_from_clipboard_payload_async();
            let earlier = input.paste.take();
            input.groups.push(None);
            input.paste = Some(cx.spawn(async move |owner, cx| {
                if let Some(earlier) = earlier {
                    earlier.await;
                }
                let result = read.await;
                let _ = owner.update(cx, |set, cx| {
                    set.finish_paste(
                        mark,
                        result.as_ref().map(Option::as_ref).map_err(|_| ()),
                        as_file,
                        cx,
                    )
                });
            }));
            true
        });
    }
}

impl TerminalInputTarget for Target {
    fn composition<'a>(&self, cx: &'a App) -> Option<&'a TerminalComposition> {
        if let Some(term) = self.live(cx) {
            return Some(&term.read(cx).composition);
        }
        Some(
            &self
                .current(self.set.upgrade()?.read(cx))?
                .input
                .composition,
        )
    }
    fn mark_text(&self, text: &str, cx: &mut App) {
        if let Some(term) = self.live(cx) {
            term.update(cx, |t, _| t.mark_text(text));
            return;
        }
        let _ = self.set.update(cx, |set, _| {
            if self.current(set).is_some()
                && let Some(o) = &mut set.opening
            {
                o.input.composition.mark_text(text);
            }
        });
    }
    fn commit_text(&self, text: &str, cx: &mut App) {
        if let Some(term) = self.live(cx) {
            term.update(cx, |t, cx| t.commit_text(text, cx));
            return;
        }
        self.hold(cx, |input, _, _| {
            let group = input.composition.commit_text(text);
            input.append(group)
        });
    }
    fn paste_item(&self, item: &ClipboardItem, cx: &mut App) {
        if let Some(term) = self.live(cx) {
            term.update(cx, |t, cx| t.paste_item(item, cx));
            return;
        }
        self.hold(cx, |input, _, _| match attachments::classify(item) {
            Paste::Nothing => true,
            Paste::Text(text) if !text.contains(['\r', '\n']) && text.len() <= LIMIT => {
                input.append(pasted_text(&text))
            }
            _ => false,
        });
    }
}

impl TerminalSet {
    /// Clipboard tasks belong to the opening, not its current position in the strip.
    pub(super) fn finish_paste(
        &mut self,
        mark: Mark,
        item: Result<Option<&ClipboardItem>, ()>,
        as_file: bool,
        cx: &mut Context<Self>,
    ) {
        let shown = self.opening.as_ref().is_some_and(|o| o.mark == mark);
        let Some(o) = self
            .opening
            .iter()
            .chain(&self.hidden_openings)
            .find(|o| o.mark == mark && o.input.pending_paste())
        else {
            return;
        };
        let allowed = self.can_hold(o, cx);
        if !allowed
            || self
                .opening
                .iter_mut()
                .chain(&mut self.hidden_openings)
                .find(|o| o.mark == mark)
                .is_some_and(|o| !o.input.fill(item, as_file))
        {
            self.discard_opening(mark, cx);
        } else if !shown {
            self.hidden_openings
                .retain(|o| o.mark != mark || !o.input.is_empty());
            cx.notify();
        } else if self.opening.as_ref().is_some_and(|o| o.input.is_empty()) {
            // A clipboard read that returned nothing can make Dismiss and × safe again.
            cx.notify();
        }
    }

    /// Shortcut handling treats the waiting surface as a shell only for as long as it takes input.
    pub(crate) fn opening_is_focused(&self, window: &Window) -> bool {
        !self.parked
            && !self.inert
            && self.opening.as_ref().is_some_and(|o| {
                o.progress == OpeningProgress::Pending && o.focus.is_focused(window)
            })
    }

    /// Session shortcuts must also respect an input method started before the shell arrived.
    pub(crate) fn opening_is_composing(&self, window: &Window) -> bool {
        self.opening_is_focused(window)
            && self
                .opening
                .as_ref()
                .is_some_and(|o| o.input.composition.marked().is_some())
    }

    /// Keep focus on the same surface after failure. Focusing Dismiss could send a second line
    /// to the agent when the user meant the first Enter for the shell.
    pub(super) fn render_opening(
        &self,
        o: &Opening,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let waiting = o.id.is_some() && !o.listed;
        let pending = o.progress == OpeningProgress::Pending;
        let text = match o.progress {
            OpeningProgress::Failed => {
                "Couldn't open the terminal. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab."
            }
            OpeningProgress::Unconfirmed => {
                "The terminal may not have opened. If it did, it appears as a separate tab. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab."
            }
            OpeningProgress::Delayed => {
                "The host didn't confirm the new terminal in time to switch to it. If it opened or opens later, it appears as a separate tab. Check Notifications if opening it fails or can't be confirmed. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab."
            }
            OpeningProgress::Discarded => {
                "Your input couldn't be sent to the new terminal and was discarded. If the terminal is open or opens later, it appears as a separate tab where you can try again. Typing here has no effect. Dismiss this message or choose another tab."
            }
            OpeningProgress::Pending if waiting => {
                "Waiting for the terminal to appear. It may have closed already. What you type will be sent if it becomes ready."
            }
            OpeningProgress::Pending => {
                "Opening terminal… You can start typing. What you type is sent when it’s ready."
            }
        };
        let message = div()
            .id("terminal-opening")
            .debug_selector(|| "terminal-opening".into())
            .text_size(px(NOT_ATTACHED_TEXT_SIZE))
            .text_color(theme::color(theme::palette(cx).fg_dim))
            .role(Role::Status)
            .aria_label(text)
            .aria_value(text.to_owned())
            .child(text)
            .when(!pending, |m| {
                crate::host_text::announced(m, gpui::accesskit::Live::Polite)
            });
        let mark = o.mark;
        let set = cx.weak_entity();
        let input = div()
            .id("terminal-opening-input")
            .size_full()
            .absolute()
            .top_0()
            .left_0()
            .key_context(actions::TERMINAL_CONTEXT);
        let input = if pending && !self.inert {
            let target = Target {
                set: set.clone(),
                handed_to: o.input.handed_to.clone(),
            };
            let handler = o
                .input
                .handler
                .get_or_init(|| cx.new(|_| TerminalInputHandler::new(target.clone())))
                .clone();
            let focus = o.focus.clone();
            let keys = target.clone();
            let paste = target.clone();
            let upload = target.clone();
            input
                .role(Role::MultilineTextInput)
                .aria_label("Terminal")
                .on_key_down(move |event, window, cx| keys.key(event, window, cx))
                .on_action(move |_: &actions::Paste, _, cx| paste.paste(false, cx))
                .on_action(move |_: &actions::PasteViaFileUpload, _, cx| upload.paste(true, cx))
                .on_drop(move |paths: &ExternalPaths, _, cx| {
                    if !paths.paths().is_empty() {
                        target.hold(cx, |_, _, _| false)
                    }
                })
                .capture_any_mouse_down(|_, window, cx| actions::cancel_modifier_combo(window, cx))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, cx| {
                            window.handle_input(
                                &focus,
                                ElementInputHandler::new(bounds, handler),
                                cx,
                            );
                        },
                    )
                    .size_full(),
                )
        } else {
            input.role(Role::Group).aria_label("Terminal")
        };
        let voice = crate::voice::overlay::for_surface(cx.entity_id(), cx)
            .filter(|_| !self.inert)
            .map(|status| {
                crate::voice::overlay::indicator(
                    status,
                    &o.input.presses,
                    crate::voice::overlay::Placement::Terminal,
                    window,
                    cx,
                )
            });
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_start()
            .p(px(NOT_ATTACHED_PAD))
            .gap(px(8.))
            .child(message)
            .when(!self.inert, |body| {
                body.child(focus::track(input, &o.focus, focus::OnPress::Focus))
            })
            .when((waiting || !pending) && !self.inert, |body| {
                let discards = pending && !o.input.is_empty();
                body.child(
                    Button::new(
                        "terminal-opening-dismiss",
                        "Dismiss",
                        HoverHelp::tooltip(if discards {
                            "Discard your input and return to the previous tab"
                        } else {
                            "Return to the previous tab"
                        }),
                        Role::Button,
                    )
                    .focus(&o.dismiss)
                    .discards(discards)
                    .on_click(move |_, window, cx| {
                        let _ = set.update(cx, |set, cx| set.dismiss_opening(mark, window, cx));
                    }),
                )
            })
            .children(voice)
    }
}
