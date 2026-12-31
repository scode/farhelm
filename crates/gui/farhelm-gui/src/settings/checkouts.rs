//! Settings → Checkouts: the explicitly saved default checkout folder and post-clone command (each a
//! [`super::CheckoutField`] of its own), the ready-checkout switch and a cache clear per host.
//!
//! `CONTRACT/checkouts.md` (R-QRFJF, the Checkouts section). Ported from the old Settings dialog's Checkouts section
//! and its `CheckoutSpareSettings` (`checkout_spare.rs`) at reference commit `24bc0580`, with its words, its folder
//! note and its documentation link. The fields are views of their own ([`super::checkout_field`]). The cache card
//! follows the pushed hosts. Drawing it or searching for it sends no requests.
//!
//! The switch is helm configuration behind `/api/checkout-spare`, which the helm does not push, so it is a
//! [`Configured`] switch like Agent trust's, sharing their state, read, save, press guard and failure line
//! ([`super::configured`]):
//! the section reads it once, when it is first shown in an opening, and the switch is unavailable rather than shown off
//! until that read answers ("The read must succeed before the switch becomes editable", the old component's rule). A
//! flip saves at once through the operation store under [`crate::operations::OpKey::preferences`], shared with every
//! Settings save for the reason [`super::agent_trust`] gives. While it is in flight the switch shows the value being
//! saved; a done save becomes the value the section holds, and a refusal shows the value read before, with the helm's
//! reason under the switch. Nothing is retried or read back.

use farhelm_helm_client::{ApiPath, Lane, Method, PathError};
use farhelm_proto::CheckoutCacheClearResult;
use farhelm_proto::ui_channel::{Availability, Collection, HostStateView, HostView};
use gpui::{
    App, Context, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity,
    Window, div, px,
};

use super::choices::{self, GROUP_GAP};
use super::configured::{self, Configured};
use super::{Refused, SettingsDialog, card};
use crate::components::{Button, HoverHelp, Tier};
use crate::host_text::{HostSentence, HostText, Line, duplicate_identity_sentence};
use crate::hosts::identity;
use crate::operations::{self, Command};
use crate::prompt::ActionFrame;
use crate::theme::{self, metrics};
use crate::{focus, layers, session};

/// The default folder field's note, the old Settings dialog's.
pub(super) const FOLDER_NOTE: &str = "Used by hosts without their own folder, which you set in a host's settings. \
                                      ~ means each host's home folder. A missing folder is created on first use. \
                                      Changes affect new checkouts only. Save an empty field to clear the default.";

/// The switch's element id, which tests and the test bridge find it by.
pub(super) const SPARE_ID: &str = "settings-checkout-spare";
pub(super) const SPARE_LABEL: &str = "Keep a checkout ready for faster launches";
pub(super) const SPARE_TOOLTIP: &str = "Keep a cached copy of each repository per host so the next managed checkout \
                                       starts faster";
/// Its failure line's.
pub(super) const SPARE_ERROR_ID: &str = "settings-checkout-spare-error";
/// The documentation link's.
pub(super) const SPARE_DOCS_ID: &str = "settings-checkout-spare-docs";

/// The page the old help linked to for how a prepared checkout differs from a fresh clone.
const SPARE_DOCS: &str = "https://farhelm.io/docs/using/start-a-session/#prepared-checkouts";

/// The switch controls only one of the two copies that take up disk space (R-A4C2C).
/// Keep this short enough that a refused save's error fits below the switch at minimum height (R-FCTN5).
pub(super) const SPARE_HELP: &str = "Uses disk space for one extra checkout per repository and host in \
    .farhelm-spares under the checkout folder. Farhelm prepares it in your login shell without credential prompts. \
    Git hooks and filters run early, and unchanged files keep older timestamps. Turning this off asks connected \
    hosts to discard ready checkouts now. For busy repositories or offline hosts, this waits until the next \
    checkout of that repository. Even when off, clones use a shared cache in repo-cache under the host's state \
    folder. Both copies expire after 30 days unused. Clear both per host below.";

fn spare_path() -> Result<ApiPath, PathError> {
    ApiPath::api(&["checkout-spare"])
}

/// `PUT /api/checkout-spare` with `{enabled}`.
pub(super) fn spare_command(enabled: bool) -> Result<Command, PathError> {
    configured::enabled_command(spare_path(), enabled)
}

/// Read the switch's choice ([`configured::read_enabled`]).
pub(super) fn read_spare(
    cx: &mut App,
    on_read: impl FnOnce(Result<bool, HostText>, &mut App) + 'static,
) {
    configured::read_enabled(spare_path(), cx, on_read);
}

/// The switch with its help, the documentation link, its failure line and the line saying why a press sent nothing
/// (`refused`, [`choices::busy_line`]). `on_toggle` is what a toggle does.
///
/// The docs link has its own line so it can be focused independently of the switch and its summary.
pub(super) fn spare(
    spare: &Configured,
    focus: &gpui::FocusHandle,
    refused: &Refused,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let switch = spare
        .consent_switch(SPARE_ID, SPARE_LABEL, SPARE_TOOLTIP, on_toggle, window, cx)
        .focus(focus);
    let link = Button::new(
        SPARE_DOCS_ID,
        "How cached checkouts differ from a fresh clone ↗",
        HoverHelp::tooltip("Open docs on how cached checkouts differ from a fresh clone"),
        Role::Link,
    )
    .tier(Tier::Link)
    .on_click(|_, _, cx| cx.open_url(SPARE_DOCS));
    let failure = configured::failure(
        SPARE_ERROR_ID,
        format!("Could not load or save “{SPARE_LABEL}”: "),
        spare,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(GROUP_GAP))
        .min_w_0()
        .child(super::card::switch_group(SPARE_ID, switch, SPARE_HELP, cx))
        // In a row of its own, so the link is as wide as its words rather than stretched across the column.
        .child(div().flex().child(link))
        .children(failure)
        .children(choices::busy_line(refused, SPARE_ID, cx))
}

// ---- Cached repositories ---------------------------------------------------------------------------------------

pub(super) const CACHE_ID: &str = "checkout-cache";
pub(super) const CACHE_LABEL: &str = "Cached repositories";
pub(super) const CACHE_NOTE: &str =
    "Free up space on a host without touching your sessions or Trash.";
pub(super) const CLEAR_LABEL: &str = "Clear cache";
pub(super) const CLEAR_HELP: &str = "Remove shared repository caches and unused ready checkouts. \
    Busy repositories are skipped. The next checkout may take longer.";

/// Keep each host's pending clear and last result for this opening of Settings (R-8X47Y, R-4ARKZ).
/// An approval over Settings can remove the host before it answers. Keep the display name from the
/// press so even then we can say whose request failed (R-0GZCQ).
pub(super) struct CacheClear {
    name: HostText,
    state: ClearState,
}

enum ClearState {
    Clearing,
    Finished { line: Line, failed: bool },
}

impl ClearState {
    /// The host can become unavailable after the press. Keep the helm's raw ID
    /// separate from its plain refusal so a visible space survives the round trip.
    fn answered(
        host: i64,
        answer: Result<Option<serde_json::Value>, operations::SendFailure>,
        shown: &str,
    ) -> Self {
        if let Err(failure) = &answer
            && let Some(duplicate) = &failure.duplicate_identity
        {
            let id = SharedString::from(format!("checkout-cache-result-{host}"));
            return Self::Finished {
                line: duplicate_identity_sentence(id, duplicate)
                    .prepend_text("Clear cache — ")
                    .into(),
                failed: true,
            };
        }
        Self::finished(
            host,
            operations::decode(answer.map_err(|failure| failure.words), shown),
        )
    }

    /// A sweep can remove some copies and fail on others. Report both, and keep the host's reason escaped even
    /// when it came from an otherwise successful HTTP reply.
    fn finished(host: i64, result: Result<CheckoutCacheClearResult, HostText>) -> Self {
        let line = HostSentence::new(SharedString::from(format!("checkout-cache-result-{host}")));
        let (line, failed) = match result {
            Err(reason) => (line.text("Clear cache — ").host(&reason), true),
            Ok(report) => {
                let repositories = if report.cleared_repos == 1 {
                    "repository"
                } else {
                    "repositories"
                };
                let mut line = line.text(format!(
                    "Cleared {} {repositories}. Skipped {} in use.",
                    report.cleared_repos, report.skipped_busy
                ));
                if report.failures > 0 {
                    line = line.text(format!(" {} failed", report.failures));
                    if let Some(reason) = report.first_error {
                        line = line.text(" — ").host(&HostText::from_host(reason));
                    }
                }
                (line, report.failures > 0)
            }
        };
        Self::Finished {
            line: line.into(),
            failed,
        }
    }
}

impl SettingsDialog {
    /// A host push can remove or disable a focused Clear cache. The reply to a clear can also disable
    /// it if the host disconnected meanwhile. Let the coordinator recover to search in either case so
    /// the next Space or Enter can't clear a neighboring host (R-RW94D). A surviving button keeps focus.
    pub(super) fn cache_focus_recovery(&self, cx: &mut App) {
        if self.shown != super::Section::Checkouts || self.search.active() {
            return;
        }
        let Some(layer) = self.layer else {
            return;
        };
        let target = self.search.focus_handle(cx);
        let now = focus::Mark::take(cx);
        let _ = self.window.update(cx, |_, window, cx| {
            if layers::top_layer(window, cx) == Some(layer) {
                focus::recover_in_layer_to(&target, &now, window, cx);
            } else {
                layers::return_instead_to(layer, &target, window, cx);
            }
        });
    }

    /// A pending clear matters for import and a finishing closing save even if its host no longer has a row.
    pub(super) fn cache_clear_active(&self) -> bool {
        self.cache_clears
            .values()
            .any(|clear| matches!(clear.state, ClearState::Clearing))
    }

    /// Each host can answer independently of ordered saves and of other hosts. Only the opening that sent the
    /// request can show its answer. Use a weak dialog handle for the reply (R-S6GA7).
    fn clear_cache(&mut self, host: i64, name: HostText, cx: &mut Context<Self>) {
        const SHOWN: &str = "POST /api/hosts/[host]/checkout-cache/clear";
        if self
            .cache_clears
            .get(&host)
            .is_some_and(|clear| matches!(clear.state, ClearState::Clearing))
        {
            return;
        }
        let dialog = cx.weak_entity();
        let state = match ApiPath::api(&["hosts", &host.to_string(), "checkout-cache", "clear"]) {
            Err(error) => ClearState::finished(host, Err(HostText::from_host(error.to_string()))),
            Ok(path) => {
                let sent = operations::send_judged_in_lane(
                    Lane::Unordered,
                    Method::Post,
                    path,
                    None,
                    SHOWN,
                    cx,
                    move |answer, cx| {
                        let _ = dialog.update(cx, |dialog, cx| {
                            if let Some(clear) = dialog.cache_clears.get_mut(&host) {
                                clear.state = ClearState::answered(host, answer, SHOWN);
                                dialog.cache_focus_recovery(cx);
                                cx.notify();
                            }
                        });
                    },
                );
                if !sent {
                    // The UI session, including this dialog, has gone away.
                    return;
                }
                ClearState::Clearing
            }
        };
        self.cache_clears.insert(host, CacheClear { name, state });
        cx.notify();
    }

    /// Hosts are listed in the registry's order. When a refresh failed, the old rows may name hosts no longer
    /// registered, so offer no action on that list.
    pub(super) fn cached_repositories(&self, cx: &Context<Self>) -> Div {
        let mut card = super::editing::measured_group(&self.cache_bounds)
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                card::heading(CACHE_LABEL, None, None, cx)
                    .id(CACHE_ID)
                    .role(Role::Heading)
                    .aria_label(CACHE_LABEL),
            )
            .child(card::help("checkout-cache-help", CACHE_NOTE, cx));
        let store = session::current_store(cx);
        let registry = store.as_ref().and_then(|store| {
            let hosts = store.read(cx).collections();
            Some((hosts, &hosts.meta(Collection::Hosts)?.availability))
        });
        // Current hosts keep the registry order. Any clear left over gets a status without a button
        // below those rows, in stable host ID order. A failed read can't tell us a host was removed.
        let mut remaining: std::collections::BTreeMap<_, _> = self.cache_clears.iter().collect();
        let mut rows = Vec::new();
        let missing = match registry {
            Some((hosts, Availability::Available)) => {
                for host in hosts.ordered::<HostView>() {
                    if !host.is_session_owned {
                        remaining.remove(&host.id);
                        rows.push(self.cache_row(
                            host.id,
                            identity::display_name(host),
                            Ok(host),
                            cx,
                        ));
                    }
                }
                "Host removed"
            }
            Some((_, Availability::Unavailable { error })) => {
                card = card.child(choices::host_failure_line(
                    "checkout-cache-error",
                    HostSentence::new("checkout-cache-error-words")
                        .host(&HostText::from_host(error.as_str())),
                    cx,
                ));
                "Host list unavailable"
            }
            None => {
                card = card.child(card::help("checkout-cache-loading", "Loading hosts…", cx));
                "Loading hosts…"
            }
        };
        for (&id, clear) in remaining {
            rows.push(self.cache_row(id, clear.name.clone(), Err(missing), cx));
        }
        if rows.is_empty() {
            card
        } else {
            card.child(card::rows(rows, cx))
        }
    }

    /// Use the same phase as Hosts so a deleted sandbox never promises another connection.
    /// A listed host keeps its button busy through a disconnect. When there is no current host entry,
    /// `host` carries the reason instead and the row shows the pending clear or its result without a button.
    fn cache_row(
        &self,
        id: i64,
        name: HostText,
        host: Result<&HostView, &'static str>,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let connected =
            host.is_ok_and(|view| matches!(view.state, HostStateView::Connected { .. }));
        let state = self.cache_clears.get(&id).map(|clear| &clear.state);
        let busy = matches!(state, Some(ClearState::Clearing));
        let palette = theme::palette(cx);
        let mut status =
            HostSentence::new(SharedString::from(format!("checkout-cache-words-{id}")));
        if !connected {
            status = status.text(match host {
                Ok(view) => identity::phase::host_words(view),
                Err(reason) => reason,
            });
            if state.is_some() {
                status = status.text(" · ");
            }
        }
        let (status, failed) = match state {
            None => (status, false),
            Some(ClearState::Clearing) => (status.text("Clearing…"), false),
            Some(ClearState::Finished { line, failed }) => (status.line(line), *failed),
        };
        let button = host.is_ok().then(|| ClearButton {
            dialog: cx.weak_entity(),
            host: id,
            name: name.clone(),
            busy,
            connected,
        });
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div().min_w_0().text_size(metrics::TEXT_MD).child(
                    HostSentence::new(SharedString::from(format!("checkout-cache-name-{id}")))
                        .host(&name),
                ),
            )
            .children(button);
        div()
            .id(SharedString::from(format!("checkout-cache-row-{id}")))
            .w_full()
            .flex_none()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(4.))
            .child(row)
            .children((!connected || state.is_some()).then(|| {
                // The accessibility tree can expose a status apart from its row. Several hosts can
                // answer at once, so include the host there even though it is already drawn above.
                let label = HostSentence::new("checkout-cache-status-label")
                    .host(&name)
                    .text(" · ")
                    .line(&status.clone().into());
                card::help_style(cx)
                    .id(SharedString::from(format!("checkout-cache-status-{id}")))
                    .role(Role::Status)
                    .aria_label(label.accessible_name())
                    .text_color(theme::color(if failed {
                        palette.danger
                    } else {
                        palette.fg_1
                    }))
                    .child(status.named_by_parent())
            }))
    }
}

/// Removing a row above this one can put another host's button under the pointer. Like the per-host action in
/// Settings → Containers, require the button at its current position to have been shown before the press began.
#[derive(IntoElement)]
struct ClearButton {
    dialog: WeakEntity<SettingsDialog>,
    host: i64,
    name: HostText,
    busy: bool,
    connected: bool,
}

impl RenderOnce for ClearButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = SharedString::from(format!("checkout-cache-clear-{}", self.host));
        let frame = window.use_keyed_state((ElementId::from(id.clone()), "shown"), cx, |_, _| {
            ActionFrame::<i64, gpui::Bounds<gpui::Pixels>>::default()
        });
        let drawn = frame.clone();
        let label = HostSentence::new("clear-cache-label")
            .text("Clear cache on ")
            .host(&self.name);
        let button = Button::new(
            id,
            CLEAR_LABEL,
            HoverHelp::tooltip(CLEAR_HELP),
            Role::Button,
        )
        .accessible_name(label.accessible_name())
        .tier(Tier::Neutral)
        .busy(self.busy)
        .disabled(!self.connected && !self.busy)
        .on_click(move |_, _, cx| {
            let action = frame.read(cx).current();
            if let Some(host) = action.and_then(|action| action.shown_before_press(cx).copied()) {
                let _ = self.dialog.update(cx, |dialog, cx| {
                    dialog.clear_cache(host, self.name.clone(), cx)
                });
            }
        });
        div()
            .flex_none()
            .child(button)
            .on_children_prepainted(move |bounds, window, cx| {
                let clip = window.content_mask().bounds;
                drawn.update(cx, |frame, _| {
                    if self.connected
                        && !self.busy
                        && let Some(button) =
                            bounds.first().filter(|button| button.intersects(&clip))
                    {
                        frame.capture(self.host, button.intersect(&clip), window);
                    } else {
                        frame.clear();
                    }
                });
            })
    }
}

#[cfg(test)]
mod tests {
    use farhelm_helm_client::{Lane, Method, fake::FakeHelm};
    use farhelm_proto::ui_channel::{
        Availability, CollectionChanges, DuplicateIdentityRefusal, DuplicateIdentitySurface,
        HostView,
    };
    use gpui::{Role, TestAppContext, VisualTestContext};
    use serde_json::{Value, json};

    use crate::hosts::tests::{aliased, connected, connecting, host, hosts, made_from};
    use crate::settings::recipe_tests::pressable;
    use crate::settings::tests::{
        Field, available, click_section, drawn, fill, finish_a_closing_checkout_save, heading,
        label_of, open_rail_with_hosts, open_settings, push_hosts, reach, sent, show_checkouts,
        start_a_closing_checkout_save, text,
    };
    use crate::settings::{Section, transfer};
    use crate::test_support::{
        any_open, click, focus_in, focused_id, frame, keys, settle, show_next_frame,
    };

    const BUTTON: &str = "checkout-cache-clear-7";
    const STATUS: &str = "checkout-cache-status-7";

    /// Leave the clear unanswered. Every race below needs a real request in flight, independent of any
    /// outstanding save. Tab brings the button below the long switch help into view.
    fn start_clear(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
        reach(cx, BUTTON);
        show_next_frame(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(BUTTON));
        keys(cx, "space");
        let commands = sent(helm);
        assert_eq!(commands.len(), 1, "{commands:?}");
        let request = &commands[0];
        assert_eq!(request.lane, Lane::Unordered);
        assert_eq!(request.method, Method::Post);
        assert_eq!(request.path, "/api/hosts/7/checkout-cache/clear");
        assert_eq!(request.body, None);
        request.id
    }

    /// Standalone sandbox caches stay listed while the host is unreachable.
    /// Only a current absence report removes the retry wording (R-JPHQX).
    #[gpui::test]
    fn a_missing_sandbox_cache_does_not_promise_a_retry(cx: &mut TestAppContext) {
        let mut view = made_from(7, "sandbox", "dev", false);
        view.state = farhelm_proto::ui_channel::HostStateView::Unreachable {
            cause: "unreachable".into(),
            last_error: "no connection".into(),
        };
        let environment = view.environment.as_mut().unwrap();
        environment.running_state = farhelm_proto::EnvironmentRunningState::NotRunning;
        environment.confirmed_missing = true;
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&view));
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        assert!(label_of(cx, STATUS).unwrap().ends_with("Unreachable"));
        view.environment.as_mut().unwrap().confirmed_missing = false;
        push_hosts(&mut helm, &[view], cx);
        assert!(
            label_of(cx, STATUS)
                .unwrap()
                .ends_with("Unreachable, retrying")
        );
    }

    /// Search can find the card before Checkouts ever opens. Searching must leave the host and the
    /// checkout settings alone, even with no hosts to list.
    #[gpui::test]
    fn clear_cache_search_needs_no_host_or_read(cx: &mut TestAppContext) {
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[]);
        open_settings(cx);
        click(cx, "settings-search-field");
        assert!(focus_in(cx, "settings-search-field"));
        cx.simulate_input("clear cache");
        settle(cx);
        assert!(drawn(cx, "settings-result-checkouts-checkout-cache"));
        assert_eq!(sent(&mut helm), []);
    }

    /// R-457RG. A busy control stays in the tab order but accepts no second press. Even a successful HTTP
    /// answer can report failures, so expose the host and all counts in the status and escape its reason
    /// without taking focus or replacing a newer edit.
    #[gpui::test]
    fn clear_cache_keeps_focus_and_exposes_partial_failure(cx: &mut TestAppContext) {
        let (mut helm, cx, _gear) = open_rail_with_hosts(
            cx,
            &[
                aliased(
                    host(7, "ssh", connected()),
                    "build-box",
                    "dev@remote.invalid",
                ),
                made_from(8, "hidden", "recipe", true),
                host(1, "local", connected()),
            ],
        );
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        assert!(label_of(cx, BUTTON).unwrap().contains("build-box"));
        assert!(!drawn(cx, "checkout-cache-clear-8"));
        let clear = start_clear(&mut helm, cx);
        assert_eq!(focused_id(cx).as_deref(), Some(BUTTON));
        let button = frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(BUTTON))
            .unwrap();
        assert!(button.flags.focusable && button.disabled && !button.flags.click);
        keys(cx, "space");
        assert_eq!(sent(&mut helm), []);
        assert_eq!(pressable(cx, "checkout-cache-clear-1"), Some(true));

        fill(cx, "checkout-folder", "~/draft");
        assert!(focus_in(cx, "checkout-folder"));
        assert_eq!(text(cx, Field::Folder), "~/draft");
        let report = json!({
            "cleared_repos": 1, "skipped_busy": 2, "failures": 3, "first_error": "bad\u{202e}name"
        });
        helm.reply(clear, 200, Some(report));
        settle(cx);
        assert!(focus_in(cx, "checkout-folder"));
        assert_eq!(text(cx, Field::Folder), "~/draft");
        assert_eq!(pressable(cx, BUTTON), Some(true));
        assert!(
            frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(STATUS)
                    && node.role == Some(Role::Status))
        );
        let line = label_of(cx, STATUS).unwrap();
        for part in [
            "build-box",
            "Cleared 1 repository.",
            "Skipped 2 in use.",
            "3 failed",
            "bad<U+202E>name",
        ] {
            assert!(line.contains(part), "{line}");
        }
    }

    /// Clear cache can race with a duplicate connection refusal. Its unordered reply
    /// must keep the raw ID and both names when the host disconnects during the request.
    #[gpui::test]
    fn clear_cache_keeps_a_duplicate_id_and_isolates_both_names(cx: &mut TestAppContext) {
        let mut view = aliased(host(7, "ssh", connected()), "אב", "dev@remote.invalid");
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&view));
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        let clear = start_clear(&mut helm, cx);
        view.state = farhelm_proto::ui_channel::HostStateView::Duplicate {
            twin: 8,
            identity: "prod 1".into(),
        };
        push_hosts(&mut helm, &[view], cx);
        assert!(label_of(cx, STATUS).unwrap().contains("Clearing"));
        helm.reply_duplicate(
            clear,
            409,
            vec![],
            Some(json!("Farhelm ID \"prod<U+0020>1\"")),
            DuplicateIdentityRefusal {
                identity: "prod 1".into(),
                holder_name: Some("גד\nbox".into()),
                surface: DuplicateIdentitySurface::HostAction {
                    host_name: "אב".into(),
                },
            },
        );
        settle(cx);
        let label = label_of(cx, STATUS).unwrap();
        assert!(label.contains("Clear cache — "), "{label}");
        assert!(label.contains("Hosts panel in the main window"), "{label}");
        let painted = crate::settings::tests::painted(cx);
        for value in ["אב", "prod<U+0020>1", "גד<U+000A>box"] {
            assert!(label.contains(value), "{label}");
            assert!(
                crate::host_text::tests::paints_isolated(&painted, value),
                "{painted}"
            );
        }
    }

    /// An import would discard the only place a refusal can appear. Switching pages leaves the clear
    /// pending, but an explicit close needn't wait. Its answer belongs to the old opening alone.
    #[gpui::test]
    fn clear_cache_refuses_import_but_allows_close(cx: &mut TestAppContext) {
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[host(7, "ssh", connected())]);
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, false);
        let clear = start_clear(&mut helm, cx);
        click_section(cx, Section::Transfer);
        click(cx, transfer::IMPORT_ID);
        settle(cx);
        assert!(
            label_of(cx, transfer::IMPORT_OUTCOME_ID)
                .unwrap()
                .contains("clearing a host's cache")
        );
        click_section(cx, Section::Checkouts);
        assert_eq!(sent(&mut helm), []);
        assert_eq!(pressable(cx, BUTTON), Some(false));
        assert!(label_of(cx, STATUS).unwrap().contains("Clearing"));
        click(cx, "settings-close");
        assert!(!any_open(cx));
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, false);
        assert_eq!(pressable(cx, BUTTON), Some(true));
        assert!(!drawn(cx, STATUS));
        helm.reply(clear, 502, Some(json!("late refusal")));
        settle(cx);
        assert!(!drawn(cx, STATUS));
        assert_eq!(pressable(cx, BUTTON), Some(true));
    }

    /// R-56SP9. A closing save predates this action. Finishing it must leave the later clear's failure visible.
    #[gpui::test]
    fn clear_cache_started_during_a_closing_save_keeps_settings_open(cx: &mut TestAppContext) {
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[host(7, "ssh", connected())]);
        open_settings(cx);
        let save = start_a_closing_checkout_save(&mut helm, cx);
        let clear = start_clear(&mut helm, cx);
        finish_a_closing_checkout_save(&mut helm, cx, save);
        assert!(any_open(cx));
        assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
        helm.reply(clear, 502, Some(json!("fixture refusal")));
        settle(cx);
        assert!(label_of(cx, STATUS).unwrap().contains("fixture refusal"));
    }

    /// Drop the row before delivering the refusal. The card must still identify the request, but a stale
    /// name must never authorize another clear. Neither the name nor the reason is trusted (R-07RYQ).
    fn refuse_without_row(cx: &mut TestAppContext, unavailable: bool) {
        let listed = [
            aliased(
                host(7, "ssh", connected()),
                "box\u{202e}one",
                "dev@remote.invalid",
            ),
            host(8, "ssh", connected()),
        ];
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &listed);
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        let clear = start_clear(&mut helm, cx);
        let mut changed = hosts(if unavailable { &listed } else { &listed[1..] });
        if unavailable {
            changed.meta.availability = Availability::Unavailable {
                error: "fixture registry refusal".into(),
            };
        }
        helm.push(CollectionChanges {
            collection: changed.collection,
            meta: changed.meta,
            upsert: changed.entries,
            remove: if unavailable {
                vec![]
            } else {
                vec![HostView::key(7)]
            },
        });
        settle(cx);
        assert!(!drawn(cx, BUTTON));
        assert!(focus_in(cx, "settings-search-field"));
        assert!(label_of(cx, STATUS).unwrap().contains("Clearing"));
        helm.reply(clear, 502, Some(json!("denied\u{202e}here")));
        settle(cx);
        let line = label_of(cx, STATUS).unwrap();
        let reason = if unavailable {
            "Host list unavailable"
        } else {
            "Host removed"
        };
        for part in ["box<U+202E>one", reason, "denied<U+202E>here"] {
            assert!(line.contains(part), "{line}");
        }
        assert!(!drawn(cx, BUTTON));
        assert!(!drawn(cx, "checkout-cache-status-8"));
        assert_eq!(drawn(cx, "checkout-cache-clear-8"), !unavailable);
        if unavailable {
            assert!(drawn(cx, "checkout-cache-error"));
            push_hosts(&mut helm, &listed, cx);
            assert_eq!(pressable(cx, BUTTON), Some(true));
            let restored = label_of(cx, STATUS).unwrap();
            assert!(restored.contains("denied<U+202E>here"), "{restored}");
            assert!(!restored.contains(reason), "{restored}");
        }
    }

    /// An approval can remove one host while Settings stays open. Its refusal belongs to that host
    /// even if another one now occupies the same position in the list (R-0GZCQ).
    #[gpui::test]
    fn a_clear_failure_outlives_its_host_row(cx: &mut TestAppContext) {
        refuse_without_row(cx, false);
    }

    /// A registry read failure leaves the old entries in the store. Show both failures, with no
    /// actions until a fresh listing restores the row carrying the clear's result.
    #[gpui::test]
    fn a_clear_failure_survives_an_unavailable_host_list(cx: &mut TestAppContext) {
        refuse_without_row(cx, true);
    }

    /// A dropped connection doesn't answer a clear. Keep focus until the answer disables the button.
    /// Recover to search when the button loses focus, so another host can't take the next press.
    #[gpui::test]
    fn clear_cache_focus_survives_host_changes(cx: &mut TestAppContext) {
        let online = host(7, "ssh", connected());
        let offline = host(7, "ssh", connecting(1, None));
        let neighbor = host(8, "ssh", connected());
        let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[online.clone(), neighbor.clone()]);
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        assert_eq!(pressable(cx, "checkout-cache-clear-8"), Some(true));
        let clear = start_clear(&mut helm, cx);
        push_hosts(&mut helm, &[offline.clone(), neighbor.clone()], cx);
        assert_eq!(focused_id(cx).as_deref(), Some(BUTTON));
        assert_eq!(pressable(cx, BUTTON), Some(false));
        assert!(label_of(cx, STATUS).unwrap().contains("Connecting"));
        helm.reply(
            clear,
            200,
            Some(
                json!({"cleared_repos": 4, "skipped_busy": 1, "failures": 0, "first_error": null}),
            ),
        );
        settle(cx);
        assert_eq!(available(cx, BUTTON), Some(false));
        assert!(focus_in(cx, "settings-search-field"));
        assert!(
            label_of(cx, STATUS)
                .unwrap()
                .contains("Cleared 4 repositories.")
        );

        push_hosts(&mut helm, &[online.clone(), neighbor.clone()], cx);
        reach(cx, BUTTON);
        push_hosts(&mut helm, &[offline, neighbor.clone()], cx);
        assert_eq!(available(cx, BUTTON), Some(false));
        assert!(focus_in(cx, "settings-search-field"));
        push_hosts(&mut helm, &[online, neighbor.clone()], cx);
        reach(cx, BUTTON);
        let remaining = hosts(&[neighbor]);
        helm.push(CollectionChanges {
            collection: remaining.collection,
            meta: remaining.meta,
            upsert: remaining.entries,
            remove: vec![HostView::key(7)],
        });
        settle(cx);
        assert!(!drawn(cx, BUTTON));
        assert_eq!(pressable(cx, "checkout-cache-clear-8"), Some(true));
        assert!(focus_in(cx, "settings-search-field"));
        assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    }
}
