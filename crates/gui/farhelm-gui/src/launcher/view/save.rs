//! The launcher's side of Save as template (`CONTRACT/templates.md`): the footer's button, opening the inline panel
//! on what the draft holds, closing it, and what a save does to the launcher. The panel itself, and what it saves, are
//! the templates area's (`crate::templates::save_panel`, `crate::templates::save`).
//!
//! While the panel is open it holds Launch and template application. While it saves, it also
//! holds Cancel, Close and Escape.

use std::rc::Rc;

use farhelm_proto::split_wrapper_prefix;
use gpui::{
    App, AppContext as _, Context, Div, InteractiveElement as _, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{Launcher, host_name_with_phase, on_launcher};
use crate::components::{Button, HoverHelp, Role};
use crate::environment_ui::launch_target_label;
use crate::focus::Mark;
use crate::host_text::HostSentence;
use crate::launcher::draft::{Mode, Tab};
use crate::launcher::request::capitalized;
use crate::layers;
use crate::templates::save::Candidate;
use crate::templates::save_panel::SavePanel;
use crate::theme::{self, metrics};

/// Why the panel does not open while a picked template waits for the model catalog.
const WAIT_FOR_MODELS_TO_SAVE: &str = "Wait for the model list to load before saving a template";

impl Launcher {
    /// Whether Save as template's save is in flight, when Cancel, Close and Escape hold still.
    pub(super) fn template_saving(&self, cx: &App) -> bool {
        self.save_panel
            .as_ref()
            .is_some_and(|panel| panel.read(cx).saving())
    }

    /// Save as template: open the inline panel on what the draft holds now, with focus in its name field (R-MRGZF). Not
    /// while the panel is open, a folder read is pending or an answer's setting is being saved. A draft whose Agent
    /// tab holds a retired container choice or a wrapper prefix that does not parse cannot be saved as it stands, and
    /// the launcher says why on a plain line instead, as the old one did. It says so too while a picked template still
    /// waits for the model list: the panel would capture the draft without it, and the template could not apply under
    /// the open panel (R-4VP47, R-B589R).
    fn open_save_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.save_panel.is_some() || self.answer_saving(cx) || self.browse_pending() {
            return;
        }
        if !self.waiting_batches.is_empty() {
            self.save_refusal = Some(WAIT_FOR_MODELS_TO_SAVE.into());
            self.pressed = false;
            cx.notify();
            return;
        }
        let mark = Mark::take(cx);
        if self.draft.tab == Tab::Agent {
            let refusal = if self.draft.agent.container.is_some() {
                Some(farhelm_proto::RETIRED_CONTAINER_REASON.to_owned())
            } else if self.draft.agent.wrapper.is_empty() {
                None
            } else {
                split_wrapper_prefix(&self.draft.agent.wrapper)
                    .err()
                    .map(|reason| capitalized(&reason))
            };
            if refusal.is_some() {
                self.save_refusal = refusal;
                self.pressed = false;
                cx.notify();
                return;
            }
        }
        let hosts = self.hosts(cx);
        let candidate = Candidate::from_draft(&self.draft, &hosts);
        let host_label = match &self.draft.target {
            Some(target) => Some(launch_target_label(target, &hosts).into()),
            None => self.chosen_host(cx).map(host_name_with_phase),
        }
        .map(|label| label.append_to(HostSentence::new("save-template-value-host")));
        let (cancel, saved) = (cx.weak_entity(), cx.weak_entity());
        let panel = cx.new(|cx| {
            SavePanel::new(
                candidate,
                host_label,
                self.catalog.clone(),
                Rc::new(move |window, cx| {
                    let _ = cancel.update(cx, |launcher, cx| launcher.close_save_panel(window, cx));
                }),
                Rc::new(move |name, moved_on, window, cx| {
                    let _ = saved.update(cx, |launcher, cx| {
                        launcher.template_saved(&name, moved_on, window, cx)
                    });
                }),
                window,
                cx,
            )
        });
        let name = panel.read(cx).name_focus(cx);
        self.save_panel = Some(panel);
        self.save_refusal = None;
        self.pressed = false;
        crate::focus::focus_in_layer(&name, &mark, window, cx);
        cx.notify();
    }

    /// The model list has settled, so its wait no longer keeps the panel closed. An applied template clears the line
    /// with every other edit; this is for a waiting template that was then refused.
    pub(super) fn save_wait_over(&mut self) {
        if self.save_refusal.as_deref() == Some(WAIT_FOR_MODELS_TO_SAVE) {
            self.save_refusal = None;
        }
    }

    /// Close the panel without saving (its Cancel, or Escape), and put focus back where the launcher starts it, as the
    /// old panel returned to the composer's search. Not while it saves.
    pub(super) fn close_save_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.template_saving(cx) {
            return;
        }
        if self.save_panel.take().is_some() {
            // A withdrawn row's warning still applies after Cancel. Only the panel's own reason expires.
            if self.search_box.refusal.as_ref().is_some_and(|reason| {
                reason.shown_text() == super::search::TEMPLATE_SAVE_PANEL_OPEN
            }) {
                self.search_box.refusal = None;
            }
            // A press begun while the panel held both setup writes cannot become consent
            // on release, even when the draft still has no launchable destination.
            if let Some(inline) = self.hook_inline(cx) {
                inline.wait_for_frame(cx);
            }
            let start = self.start_focus(cx);
            crate::focus::focus_in_layer(&start, &Mark::take(cx), window, cx);
            cx.notify();
        }
    }

    /// The panel saved the template `name`: the launcher closes, its draft discarded with any edit made while the save
    /// was out, and Templates opens with the new template in its editor (R-THAAP: "Successful saving closes the
    /// launcher and opens the new template in the Templates editor"), unless the user moved on while it was saved
    /// (`moved_on`). Then the completion opens no dialog (R-V4P1S: "Once the user has moved on, a later result moves no
    /// focus, opens no dialog"); closing the launcher, its own subject, is the one thing it still does, and the
    /// template shows in the Templates list. The old launcher opened Templates either way (recorded in the parity
    /// file).
    fn template_saved(
        &mut self,
        name: &str,
        moved_on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.save_panel = None;
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
        // The store's flag is the moved-on gate; the mark only lets the dialog open now.
        if !moved_on {
            crate::templates::open_at(name, &Mark::take(cx), window, cx);
        }
    }

    /// Whether Save as template's panel is open, when the template shortcuts and the sequence prefix change nothing in
    /// this launcher (`crate::templates::dispatch`, `crate::templates::armed`).
    pub(crate) fn save_panel_open(&self) -> bool {
        self.save_panel.is_some()
    }

    /// The open Save as template panel, for tests that look at its own fields.
    #[cfg(test)]
    pub(crate) fn save_panel_for_tests(&self) -> Option<gpui::Entity<SavePanel>> {
        self.save_panel.clone()
    }

    /// Enter saves from the name field, often a whole viewport above the Save button. Keep both
    /// outcomes of the press in the same place below the footer, whichever end of the panel is visible.
    pub(super) fn save_feedback_line(
        panel: &SavePanel,
        palette: &theme::Palette,
    ) -> Option<Stateful<Div>> {
        if panel.saving() {
            return Some(
                super::choices::status_line("save-template-saving", "Saving…", palette)
                    .text_color(theme::color(palette.fg_1)),
            );
        }
        panel.error().map(|error| {
            div()
                .id("save-template-error")
                .debug_selector(|| "save-template-error".into())
                .role(Role::Alert)
                .aria_label(error.accessible_name())
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn_bright))
                .child(error.clone())
        })
    }

    /// Why Save as template did not open, for the notices region: a plain line in the warning ink, not a refused
    /// launch.
    pub(super) fn save_refusal_line(&self, palette: &theme::Palette) -> Option<Stateful<Div>> {
        self.save_refusal.clone().map(|reason| {
            div()
                .id("launcher-save-template-refusal")
                .debug_selector(|| "launcher-save-template-refusal".into())
                .role(Role::Alert)
                .aria_label(SharedString::from(reason.clone()))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn_bright))
                .child(reason)
        })
    }

    /// The footer's Save as template button, after Reset choices and before the main action (R-A646P: "Cancel comes
    /// first, then quiet Reset choices and Save as template where offered", and the main action last). Replace with
    /// does not offer it, and neither does a launch on a host a disposable environment owns (R-MRGZF): that host's
    /// identity names the environment, not a place a template can send a later launch. A new environment does offer it,
    /// since a template can make another one from the same recipe and place. Busy while its panel is open, as the old
    /// button was disabled then, and during an answer's write or an explicit folder read (`holding`).
    pub(super) fn save_template_button(
        &self,
        holding: bool,
        cx: &mut Context<Self>,
    ) -> Option<Button> {
        let environment_host = self
            .chosen_host(cx)
            .is_some_and(|host| host.is_session_owned);
        if matches!(self.draft.mode, Mode::ReplaceWith { .. }) || environment_host {
            return None;
        }
        Some(
            Button::new(
                "launcher-save-template",
                "Save as template",
                HoverHelp::tooltip("Save these settings as a reusable template"),
                Role::Button,
            )
            .focus(&self.save_template_focus)
            .busy(holding || self.save_panel.is_some())
            .on_click(on_launcher(cx.weak_entity(), Launcher::open_save_panel)),
        )
    }
}
