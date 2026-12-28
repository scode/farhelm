//! Tunnels to your side on an ordinary SSH host (R-35CEX).
//!
//! The list is one draft. Ports are editable and the wire has no row IDs, so merging a push into a partial
//! edit could silently pair one remote port with another service. A single keystroke therefore holds the whole
//! list until Save or Discard. The recipe editor shares the inputs and validation, but has no say in when this
//! draft follows pushes, which installation it belongs to, or what a save acknowledges.

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::recipes::{TUNNELS_CAP, Tunnel, TunnelField};
use farhelm_proto::ui_channel::{HostView, SaveHostTunnels};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _, Subscription,
    Window, div, px,
};

use crate::components::tunnel::{Location, TunnelDraft, TunnelRow, parse_tunnels};
use crate::components::{Button, HoverHelp, Tier, unavailable_name};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::{LAUNCH_IN_FLIGHT, launch_in_flight};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::ActionFrame;
use crate::session;
use crate::settings::{Refused, card};
use crate::store::HelmStore;
use crate::theme::{self, metrics};

const SAVE: &str = "host-tunnels-save";
const WARNING: &str = "While this host is connected, any program on it can reach these services through its 127.0.0.1 ports. This includes programs run by other users on a shared host.";
const INTRO: &str = "Map a TCP port on this host to a service reachable from this machine. These tunnels are separate from localhost links opened from remote sessions.";
const EFFECT: &str = "If this host is connected, saving changes reconnects it without stopping running sessions. If it is offline, the new tunnels take effect the next time it connects.";

/// One opening of Host settings. The dialog keeps this view even when a different page is showing.
pub(super) struct HostTunnelsSection {
    host: i64,
    expected_identity: Option<String>,
    /// Latched even if the original installation returns. The user may have edited a different host's list.
    identity_changed: bool,
    rows: Vec<TunnelRow>,
    /// Never reuse a removed row's input or button identity.
    next_key: u64,
    touched: bool,
    saving: bool,
    saved: bool,
    error: Option<HostText>,
    /// The index belongs to the draft that failed validation. Any edit (including Remove)
    /// or reload clears it along with the message before a row can take another's place.
    invalid: Option<(usize, TunnelField)>,
    frame: ActionFrame<Vec<TunnelDraft>, (bool, bool)>,
    window: AnyWindowHandle,
    _pushes: Subscription,
}

impl HostTunnelsSection {
    /// Bind the draft and its identity to the same registry entry, including before first contact.
    pub(super) fn new(
        view: &HostView,
        store: &Entity<HelmStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let pushes = cx.observe_in(store, window, |section, store, window, cx| {
            let Some(view) = store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(section.host))
            else {
                return;
            };
            section.identity_changed |= view.identity != section.expected_identity;
            if !section.touched && !section.saving {
                let stored = view.outbound_tunnels.clone().unwrap_or_default();
                section.reload(&stored, window, cx);
            }
            // Even a push that can't move the draft can change whether the draft differs from storage.
            cx.notify();
        });
        let mut section = Self {
            host: view.id,
            expected_identity: view.identity.clone(),
            identity_changed: false,
            rows: Vec::new(),
            next_key: 1,
            touched: false,
            saving: false,
            saved: false,
            error: None,
            invalid: None,
            frame: ActionFrame::default(),
            window: window.window_handle(),
            _pushes: pushes,
        };
        section.reload(
            view.outbound_tunnels.as_deref().unwrap_or_default(),
            window,
            cx,
        );
        section
    }

    /// Tests check focus on the actual input before typing. Kit gives every single-line field the same id.
    #[cfg(test)]
    pub(super) fn input(
        &self,
        index: usize,
        field: TunnelField,
    ) -> &crate::components::TextInputState {
        self.rows[index].field(field)
    }

    /// Compare live input text, including invalid and incomplete fields, before applying a footer action.
    pub(super) fn draft(&self, cx: &App) -> Vec<TunnelDraft> {
        self.rows.iter().map(|row| row.draft(cx)).collect()
    }

    /// A press may precede the store observer. Recheck the current installation directly at dispatch.
    fn listed<'a>(&self, cx: &'a App) -> Option<&'a HostView> {
        session::current_store(cx)?
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(self.host))
    }

    /// A touched list put back exactly as stored needs no close question.
    pub(super) fn unsaved(&self, cx: &App) -> bool {
        self.touched
            && self.listed(cx).is_some_and(|view| {
                self.rows.iter().map(|row| row.draft(cx)).ne(view
                    .outbound_tunnels
                    .iter()
                    .flatten()
                    .map(TunnelDraft::from))
            })
    }

    /// A push can make the draft clean before the reply releases the close hold.
    pub(super) fn saving(&self) -> bool {
        self.saving
    }

    /// Keep the dot and busy Save until the reply, even across a page switch.
    pub(super) fn edited(&self, cx: &App) -> bool {
        self.saving || self.unsaved(cx)
    }

    /// Leave controls alone on unrelated pushes, including their caret and focus.
    fn reload(&mut self, stored: &[Tunnel], window: &mut Window, cx: &mut Context<Self>) {
        self.touched = false;
        self.error = None;
        self.invalid = None;
        if self
            .rows
            .iter()
            .map(|row| row.draft(cx))
            .ne(stored.iter().map(TunnelDraft::from))
        {
            self.rows.clear();
            for tunnel in stored {
                self.append(&TunnelDraft::from(tunnel), window, cx);
            }
        }
    }

    /// Loading a row must not count as an edit. Only the Add button and subsequent input changes mark it touched.
    fn append(&mut self, draft: &TunnelDraft, window: &mut Window, cx: &mut Context<Self>) {
        self.rows.push(TunnelRow::new(
            self.next_key,
            Location::Host,
            draft,
            window,
            cx,
            Self::changed,
        ));
        self.next_key += 1;
    }

    /// An earlier result no longer describes the inputs after the first edit.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.touched = true;
        self.saved = false;
        self.error = None;
        self.invalid = None;
        cx.notify();
    }

    /// A stale Remove press cannot delete another row that moved into the same position.
    pub(super) fn remove(&mut self, key: u64, cx: &mut Context<Self>) {
        if !self.saving
            && let Some(index) = self.rows.iter().position(|row| row.key == key)
        {
            self.rows.remove(index);
            self.changed(cx);
        }
    }

    /// The footer belongs to the dialog. Check its page again on press, before the next draw has had a chance
    /// to retire these handlers. Both actions cover only the complete draft shown in the presented frame.
    pub(super) fn footer_answers(
        &mut self,
        shown: bool,
        still_shown: impl Fn(&App) -> bool + Clone + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Vec<Button>> {
        if !shown || !self.edited(cx) {
            self.frame.clear();
            return None;
        }
        let busy = self.saving || self.identity_changed;
        // A refusal after an identity change brings Discard back while Save
        // stays disabled. Wait for the user to see that new button too.
        let action = self
            .frame
            .capture(self.draft(cx), (!self.saving, busy), window);
        let mut answers = Vec::new();
        if !self.saving {
            let (weak, action, still_shown) =
                (cx.weak_entity(), action.clone(), still_shown.clone());
            answers.push(
                Button::new(
                    "host-tunnels-discard",
                    "Discard",
                    HoverHelp::tooltip("Restore this host's saved tunnels"),
                    Role::Button,
                )
                .discards(true)
                .tier(Tier::Ghost)
                .on_click(move |_, window, cx| {
                    let Some(draft) = action.shown().filter(|_| still_shown(cx)) else {
                        return;
                    };
                    let _ = weak.update(cx, |section, cx| {
                        if !section.saving
                            && section.draft(cx) == *draft
                            && let Some(view) = section.listed(cx).cloned()
                        {
                            section.reload(
                                view.outbound_tunnels.as_deref().unwrap_or_default(),
                                window,
                                cx,
                            );
                            cx.notify();
                        }
                    });
                }),
            );
        }
        let weak = cx.weak_entity();
        answers.push(
            Button::new(
                SAVE,
                if self.saving { "Saving…" } else { "Save" },
                HoverHelp::tooltip("Save these tunnels and reconnect the host if connected"),
                Role::Button,
            )
            .accessible_name("Save")
            .tier(Tier::Primary)
            .busy(busy)
            .on_click(move |_, window, cx| {
                let Some(draft) = action.shown().filter(|_| still_shown(cx)) else {
                    return;
                };
                let _ = weak.update(cx, |section, cx| section.save(draft, window, cx));
            }),
        );
        Some(answers)
    }

    /// Only a local field error on the displayed draft moves focus. Once a save goes to
    /// the helm the user can switch pages while waiting. A refusal there stays on this page.
    /// Saving can reconnect this host, so it observes the same one-sided launch exclusion as Destination.
    fn save(&mut self, draft: &[TunnelDraft], window: &mut Window, cx: &mut Context<Self>) {
        if self.saving
            || self.identity_changed
            || !self.unsaved(cx)
            || self.draft(cx) != draft
            || !self.listed(cx).is_some_and(|view| {
                view.identity == self.expected_identity && view.outbound_tunnels.is_some()
            })
        {
            return;
        }
        let tunnels = match parse_tunnels(draft) {
            Err(reason) => {
                self.error = Some(HostText::from_host(reason.message));
                self.invalid = reason.target;
                if let Some((index, field)) = self.invalid
                    && let Some(row) = self.rows.get(index)
                {
                    let input = row.field(field);
                    // The pinned error takes space from the scrolling form.
                    let target = input.focus_handle(cx);
                    focus::focus_in_layer(
                        focus::LayerTarget::AfterLayout(&target),
                        &Mark::take(cx),
                        window,
                        cx,
                    );
                }
                cx.notify();
                return;
            }
            Ok(_) if launch_in_flight(cx) => {
                self.error = Some(HostText::from_host(format!("Tunnels: {LAUNCH_IN_FLIGHT}")));
                cx.notify();
                return;
            }
            Ok(list) => list,
        };
        let key = HostView::key(self.host);
        let Ok(path) = ApiPath::api(&["hosts", &key, "tunnels"]) else {
            return;
        };
        let command = Command::new(
            Work::Save,
            Method::Put,
            path,
            serde_json::to_value(SaveHostTunnels {
                expected_identity: self.expected_identity.clone(),
                tunnels,
            })
            .ok(),
            "PUT /api/hosts/[host]/tunnels",
        );
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let (section, window) = (cx.weak_entity(), self.window);
        let started = operations.update(cx, |operations, cx| {
            operations.start(&OpKey::host(&key), command, cx, move |settled, cx| {
                let outcome = settled.outcome.clone();
                let _ = window.update(cx, |_, window, cx| {
                    let _ = section.update(cx, |section, cx| section.settled(outcome, window, cx));
                });
            })
        });
        match started {
            Ok(()) => {
                self.error = None;
                self.set_saving(true, cx);
            }
            Err(NotStarted::Busy(_)) => self.error = Some(HostText::from_host(Refused::WORDS)),
            Err(error) => tracing::debug!(?error, "host tunnels not saved"),
        }
        cx.notify();
    }

    /// Pin the posted list until the helm answers. The focused Save stays in the tab order.
    fn set_saving(&mut self, saving: bool, cx: &mut Context<Self>) {
        self.saving = saving;
        for input in self.rows.iter().flat_map(TunnelRow::inputs) {
            input.set_read_only(saving, cx);
        }
    }

    /// Done confirms storage only. A refusal keeps the full draft, and neither outcome lifts an identity freeze.
    fn settled(&mut self, outcome: Outcome, window: &mut Window, cx: &mut Context<Self>) {
        self.set_saving(false, cx);
        match outcome {
            Outcome::Done(body) => {
                // The store push precedes Done (R-6XCCZ), even if the reply itself can't be decoded.
                let reply = body.and_then(|body| serde_json::from_value::<HostView>(body).ok());
                if let Some(view) = reply.or_else(|| self.listed(cx).cloned()) {
                    self.identity_changed |= view.identity != self.expected_identity;
                    self.reload(
                        view.outbound_tunnels.as_deref().unwrap_or_default(),
                        window,
                        cx,
                    );
                }
                self.saved = true;
            }
            Outcome::Refused(reason) => self.error = Some(reason.words),
            Outcome::Accepted(_) => {}
        }
        cx.notify();
    }

    /// The pinned result stays visible even below a long list. First contact may race either outcome, so the
    /// instruction to reopen stands on its own. It says why the page froze only for a first contact: nothing else on
    /// the page would tell the user that the host has just come online, and calling that a new identity would be a false
    /// alarm.
    pub(super) fn outcome_lines(&self, cx: &App) -> Vec<AnyElement> {
        let palette = theme::palette(cx);
        let mut lines = Vec::new();
        if let Some(error) = &self.error {
            let sentence = HostSentence::new("host-tunnels-error-text").host(error);
            lines.push(
                div()
                    .id("host-tunnels-error")
                    .role(Role::Alert)
                    .aria_label(sentence.accessible_name())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.danger))
                    .child(sentence)
                    .into_any_element(),
            );
        }
        if self.saved {
            let words = "Tunnels saved. Check Hosts for tunnel status.";
            lines.push(
                div()
                    .id("host-tunnels-saved")
                    .role(Role::Status)
                    .aria_label(words)
                    .child(super::help(words, palette))
                    .into_any_element(),
            );
        }
        if self.identity_changed {
            let words = if self.expected_identity.is_some() {
                "Reopen Host settings to configure tunnels for the new host identity.".to_owned()
            } else {
                format!(
                    "{} Reopen Host settings to configure its tunnels.",
                    super::FIRST_CONTACT
                )
            };
            lines.push(
                div()
                    .id("host-tunnels-reopen")
                    .role(Role::Alert)
                    .aria_label(words.clone())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.danger))
                    .child(words)
                    .into_any_element(),
            );
        }
        lines
    }
}

impl Render for HostTunnelsSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let warning = div()
            .id("host-tunnels-warning")
            .role(Role::Note)
            .aria_label(WARNING)
            .py(px(8.))
            .px(px(12.))
            .rounded(metrics::RADIUS_LG)
            .border_1()
            .border_color(theme::color(palette.warn_border))
            .bg(theme::color(palette.warn_bg_dim))
            .text_color(theme::color(palette.warn_bright))
            .text_size(metrics::TEXT_SM)
            .line_height(px(18.))
            .child(WARNING);
        let intro = div()
            .flex()
            .flex_col()
            .gap(px(super::GROUP_GAP))
            .child(super::help(INTRO, palette))
            .child(warning)
            .child(super::help(EFFECT, palette));
        // Deleting an earlier row shifts the indices. Match by the remote port, which is
        // unique in the stored list, so Remove on a later unchanged row stays safe.
        let stored: Vec<_> = self
            .listed(cx)
            .and_then(|view| view.outbound_tunnels.as_deref())
            .unwrap_or_default()
            .iter()
            .map(TunnelDraft::from)
            .collect();
        let rows = self.rows.iter().enumerate().map(|(i, row)| {
            let weak = cx.weak_entity();
            let key = row.key;
            let port: &str = &row.sandbox_port.text(cx);
            let saved = stored.iter().find(|mapping| mapping.sandbox_port == port);
            let invalid = self
                .invalid
                .filter(|(index, _)| *index == i)
                .map(|(_, field)| field);
            row.render(i, self.saving, saved, invalid, cx, move |_, _, cx| {
                let _ = weak.update(cx, |section, cx| section.remove(key, cx));
            })
            .into_any_element()
        });
        let weak = cx.weak_entity();
        let unavailable = add_unavailable(self.rows.len(), self.saving);
        let label = "+ Add tunnel";
        let add = Button::new(
            "host-tunnel-add",
            label,
            HoverHelp::tooltip(
                unavailable
                    .clone()
                    .unwrap_or_else(|| "Map a remote port on this host to a TCP service".into()),
            ),
            Role::Button,
        );
        let add = match unavailable {
            Some(reason) => add
                .disabled(true)
                .accessible_name(unavailable_name(label, &reason)),
            None => add,
        };
        let add = add.on_click(move |_, window, cx| {
            let _ = weak.update(cx, |section, cx| {
                if !section.saving && section.rows.len() < TUNNELS_CAP {
                    section.append(&TunnelDraft::default(), window, cx);
                    section.changed(cx);
                    // Only Add owns this move. A store push uses append too.
                    if let Some(row) = section.rows.last() {
                        let input = row.field(TunnelField::Listener).focus_handle(cx);
                        focus::focus_in_layer(&input, &Mark::take(cx), window, cx);
                    }
                }
            });
        });
        card::rows(
            std::iter::once(intro.into_any_element())
                .chain(rows)
                .chain([div().flex().child(add).into_any_element()]),
            cx,
        )
    }
}

/// At the limit, waiting for a pending save won't make room for another row.
fn add_unavailable(rows: usize, saving: bool) -> Option<String> {
    if rows >= TUNNELS_CAP {
        Some(format!(
            "Each host can have up to {TUNNELS_CAP} outbound tunnels."
        ))
    } else {
        saving.then(|| "Wait for the tunnel settings to finish saving.".into())
    }
}

/// Only recommend waiting when finishing the save can actually enable Add.
#[test]
fn add_explains_the_limit_even_during_a_save() {
    assert_eq!(add_unavailable(1, false), None);
    assert!(add_unavailable(1, true).unwrap().contains("saving"));
    for saving in [false, true] {
        assert!(
            add_unavailable(TUNNELS_CAP, saving)
                .unwrap()
                .contains("32 outbound tunnels")
        );
    }
}
