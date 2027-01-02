//! The unavailable card: what the session pane shows while the open session's host cannot be reached, with the band
//! above it that keeps the session's last-known status and age.
//!
//! R-08DR0 governs the card's advice and R-WHJ9X the terminal beneath it.
//! Ported from the old app's `SessionUnavailableCard` and `.stale-metadata` (`session_view.rs`, `hosts.rs`'s
//! `stale_session_notice` and `app.css` at the reference commit). Here's the TLDR of the rules:
//!
//! - **When.** While the store holds the open session's row as stale: the helm marks every row of a host it is not
//!   connected to that way ([`shows_row`]). Stale beats interrupted: a host that cannot be asked anything cannot be
//!   restarted either, so an interrupted session there shows this card, never the interrupted one (`card.rs`).
//! - **Over the terminal it had, or over nothing.** The pane keeps the terminals it already shows when their session's
//!   host drops away, and makes the whole set inert
//!   ([`TerminalSet::set_inert`](crate::terminal::set::TerminalSet::set_inert)), tabs and strip included, which draws
//!   the veil this card stands on; the card draws none of its own over a terminal. A session opened while its host is
//!   away gets no terminals and no strip until the host answers, when the pane mounts them as for any other opening
//!   (`session_pane.rs`); meanwhile the card draws the terminal's ground and veil under itself, as the old overlay's
//!   scrim lay over the empty terminal area. The terminals' own notices are held back while the card shows, as the old
//!   stylesheet hid the terminal's banner and reconnect surface under it. The host's remedy takes priority.
//! - **What it says** ([`Notice`]): the heading names the cause in the session list's own words (`status::cause`), so
//!   the row and the card cannot disagree on it, except that after a failed deletion it says "delete failed", as Hosts
//!   does, where the row still says that the host is being deleted; under it the explanation, which is the host's
//!   remedy where waiting will not help and otherwise says what is known: that the host isn't responding and Farhelm
//!   keeps trying, that it isn't connected, that it is suspended or changing, or that it is being deleted; then the
//!   smaller diagnostics, the host's evidence line from the Hosts panel. For a failed sign-in the helm's known outcome
//!   precedes SSH's own error when available. The remedy and evidence come from the host's phase lines (`hosts::identity::phase`), so
//!   the card and the host's row say the same thing. A session's own environment is the exception while it is
//!   suspended, starting or being deleted: the card then uses the provider's words (`environment_ui`). After a failed
//!   deletion they send the reader to Hosts, where Retry is (R-4S0RT). If the provider confirms a machine is gone,
//!   only the band speaks of the session's last status. The card points to Delete in Hosts, even while the helm
//!   checks again. Its evidence can change without the connection phase changing. If SSH reaches the machine but
//!   Farhelm isn't running there, the card names the menu in Hosts that offers Update. Keep the card's advice
//!   during Update (R-08DR0), independently of the Hosts row (R-NH767).
//! - **It claims nothing about the session beyond its last status.** Nobody can ask the host whether the session still
//!   runs there, and the row may have been listed long after its session ended. So the card says that the session was
//!   running when last seen, or that it will continue, only where that last status was a live one
//!   ([`SessionStatus::is_live`]). An ended or unclassified session's card speaks of the host alone; the band above it
//!   has the status.
//! - **Focus.** The card is home while it shows, so focus never rests on a terminal that takes nothing: an inert
//!   terminal holds no focus (`AttachedTerminal::set_inert`), so when the host drops away while one of the open
//!   session's terminals holds focus, or a layer closes that would give focus back to one, the focus coordinator sends
//!   it home to the card; once the card goes, focus goes home to the terminal again. The old app left nothing focused
//!   under its card (the browser blurred the inert terminal); here the card holds focus, a recorded change. Focus
//!   elsewhere (a header button, a copy field in the details bar) stays where it is either way. The card is a keyboard
//!   scroll stop that Tab reaches, named "Session unavailable", so a remedy that runs past a short pane can be read
//!   without a pointer, as the old card's region was (`components::scroll_stop_on`, on a handle the pane keeps so it
//!   can be home before its first frame).
//! - **The band.** The details bar leaves a stale session's status and age out (`details.rs`); they are drawn here
//!   instead, between the top row's lines and the terminal area, the status as the list's mark grey and still, since a
//!   cached status is no evidence of anything live.
//!
//! - **Try now** retries an unreachable host from the session that needs it. The host owns both the request
//!   and the progress report. The session never keeps a private copy of the result.
//! - **A suspended or stopped host offers Resume** ([`Offer`]): "Resume", the filled primary button, on a session's own
//!   environment (`session_list::environment`), and "Resume host" on an ordinary host, the old card's, while the host
//!   is suspended or stopped. It sends the same Resume as the row's and the header's, with no question, on the
//!   session's key; a refusal shows on the card under the explanation rather than above it. A 504 at the helm's bound
//!   is not one: the card then follows the pushed phase ("is resuming").
//! - **A remedy in the host's menu leads to Hosts.** "Open Hosts" opens the panel at that host with its menu
//!   button focused ([`phase::fixed_in_hosts`], R-08DR0). The menu action itself stays in Hosts.
//! - **A changed identity on an SSH host leads to Host settings.** The remedy names its SSH destination, so "Open Host
//!   settings" stands under it and opens that host's settings there ([`phase::fixed_in_settings`], R-9BKQW). While the
//!   host asks an SSH question the card shows that question's words and button instead.
//! - **A suspended environment says so in its own words.** Its heading is "Session suspended" with the pause glyph in
//!   place of the spinner, its explanation the provider's (what is preserved and what still bills), and its
//!   diagnostics the recorded cause and time, with a failed resume's reason first ([`ProviderUi::suspended_detail`]). An
//!   environment that is starting again names that cause ("Session unavailable — starting environment") with the
//!   provider's starting words. A stopped container keeps the ordinary card: it is never called suspended.
//!
//! NOTE: Not ported: the old card's fixed, full-height layout for a short window. Here the card's region scrolls within
//! the area the terminal takes, which at the window's minimum height is still several hundred pixels tall.

use farhelm_helm_client::Collections;
use farhelm_proto::ui_channel::{
    Availability, Collection, HostStateView, HostView, RetryProbe, SessionRow,
};
use farhelm_proto::{LifecycleDirection, SessionStatus};
use gpui::{
    AnyElement, App, Div, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, Role, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};

use super::details::{self, Status};
use crate::assets::Icon;
use crate::components::{self, Button, HoverHelp, Ring, Tier, spinner_icon};
use crate::direct_agent::view::{self, Delivery, UnavailableMessage};
use crate::environment_ui::ProviderUi;
use crate::host_text::{HostSentence, HostText, Line};
use crate::hosts::{
    self,
    identity::{self, phase},
};
use crate::local_time::Zone;
use crate::operations::Work;
use crate::prompt::ActionFrame;
use crate::session;
use crate::session_list::age::Age;
use crate::session_list::availability::{self, SessionAction, SessionAvailability};
use crate::session_list::environment::{self, Environment};
use crate::session_list::status::{self, HostLookup};
use crate::session_list::{menu, outcome};
use crate::theme::{self, Palette, metrics};
use crate::{focus, layers, local_state};

/// The card's keyboard stop, the region over the terminal area, by which tests and the bridge find it.
pub(crate) const CARD_ID: &str = "session-unavailable";
/// The card itself, inside the stop's scrolling region.
pub(crate) const INNER_CARD_ID: &str = "session-unavailable-card";
/// The heading's id.
pub(crate) const HEADING_ID: &str = "session-unavailable-heading";
/// The explanation's id.
pub(crate) const EXPLANATION_ID: &str = "session-unavailable-explanation";
/// The diagnostics line's id.
pub(crate) const DETAIL_ID: &str = "session-unavailable-detail";
/// The band's id, and its parts'.
pub(crate) const BAND_ID: &str = "session-stale-band";
pub(crate) const BAND_STATUS_ID: &str = "session-stale-status";
pub(crate) const BAND_AGE_ID: &str = "session-stale-age";

/// `.session-unavailable-overlay`'s `padding: 20px`.
const PAD: f32 = 20.;
/// `.session-unavailable-card`'s `max-width: 42rem`.
const MAX_WIDTH: f32 = 672.;
/// `.session-unavailable-card`'s padding, vertical then horizontal.
const CARD_PAD: (f32, f32) = (14., 20.);
/// `.session-unavailable-heading`: its gap, text size and spinner.
const HEADING_GAP: f32 = 10.;
const HEADING_SIZE: f32 = 15.;
const SPINNER: f32 = 16.;
/// `.session-unavailable-explanation`'s and `-detail`'s `margin-top`, and the detail's smaller text.
const EXPLANATION_GAP: f32 = 9.;
const DETAIL_GAP: f32 = 7.;
const DETAIL_SIZE: f32 = 11.5;
/// `.stale-metadata`: its gap, and its padding at the sides and below (none above).
const BAND_GAP: f32 = 8.;
const BAND_PAD: (f32, f32) = (10., 6.);

// ---- When the card shows --------------------------------------------------------------------------------------------

/// Whether `row` takes the unavailable card: the helm cannot reach its host (see the module docs, "When").
pub(crate) fn shows_row(row: &SessionRow) -> bool {
    row.stale
}

/// [`shows_row`] for the row the current UI session's store holds under `key`; `false` while it holds none.
pub(crate) fn shows(key: &str, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .is_some_and(shows_row)
    })
}

// ---- What the card says ---------------------------------------------------------------------------------------------

/// The card's words for one stale session: the cause its heading names, the explanation under it and the smaller
/// diagnostics line, if any, plus the actions that follow from the remedy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// The session list's cause, as its row names it (`status::cause`), e.g. "Connecting to host", or the card's
    /// own for a failed deletion ("Delete failed") and for a session's environment ("Suspended", "Starting environment",
    /// the old card's).
    pub(crate) cause: &'static str,
    pub(crate) explanation: HostSentence,
    pub(crate) detail: Option<HostSentence>,
    indicator: Indicator,
    /// The Resume the card offers, if any (see the module docs).
    pub(crate) resume: Option<Offer>,
    /// The host whose settings fix the cause, when the card offers to open them (see the module docs).
    pub(crate) host_settings: Option<i64>,
    /// The host whose menu offers the action named in the explanation.
    pub(crate) open_hosts: Option<i64>,
}

/// Drawing and the pane's animation subscription must agree. A missing machine or stopped
/// supervisor has no progress to show, even though the helm keeps checking in the background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Indicator {
    Spinner,
    Pause,
    Missing,
}

/// A card's Resume: the host it resumes, and the provider's words when that host is the session's own environment
/// (`None` for an ordinary host, whose button reads "Resume host").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Offer {
    pub(crate) host: i64,
    pub(crate) environment: Option<ProviderUi>,
    /// Stopped rather than suspended, so Resume starts it again ([`Offer::help`]).
    pub(crate) stopped: bool,
}

impl Offer {
    /// The button's hover help: what Resume does to the host or environment. Processes continue only after a
    /// suspension; a stopped container starts again without them. An ordinary host's words say nothing of this session,
    /// which may have ended.
    pub(crate) fn help(self) -> &'static str {
        match self.environment {
            Some(ui) => ui.resume_help(self.stopped),
            None if self.stopped => "Start this host again",
            None => "Resume this host and continue its running processes",
        }
    }
}

/// The id of the card's Open Host settings button.
pub(crate) const HOST_SETTINGS_ID: &str = "session-unavailable-host-settings";

pub(crate) const OPEN_HOSTS_ID: &str = "session-unavailable-open-hosts";

/// The id of the card's Resume button.
pub(crate) const RESUME_ID: &str = "session-unavailable-resume";

/// The id of the line under the explanation that shows a refused Resume.
pub(crate) const RESUME_FAILURE_ID: &str = "session-unavailable-resume-failure";

impl Notice {
    /// A failed host refresh replaces the whole diagnosis here. Hosts keeps last-read
    /// rows, but the session card needs a current host before it can offer a menu.
    pub(crate) fn of(row: &SessionRow, collections: &Collections, zone: Zone) -> Notice {
        let failure = match collections
            .meta(Collection::Hosts)
            .map(|meta| &meta.availability)
        {
            Some(Availability::Unavailable { error }) => Some(error.as_str()),
            Some(Availability::Available) | None => None,
        };
        // A blank registry name needs the generic fallback on an ordinary host.
        // An environment's recipe still names it even when the row has no name.
        let explanation_host = environment::host_sentence(EXPLANATION_ID, row, Some(collections))
            .filter(|_| {
                !row.host_name.trim().is_empty() || Environment::of(row, collections).is_some()
            });
        notice_with_labels(
            explanation_host.as_ref(),
            identity::row_host_name(row, Some(collections)).as_ref(),
            &row.info.status,
            HostLookup::of(collections, row.host),
            failure,
            identity::duplicate_holder(collections, row.host),
            zone,
        )
    }

    /// Whether the card contributes to the pane's shared spinner this frame.
    pub(super) fn spins(&self) -> bool {
        self.indicator == Indicator::Spinner
    }

    /// The cause continues the sentence. Lower only its initial so names like Farhelm keep their capitalization.
    pub(crate) fn heading(&self) -> String {
        if self.indicator == Indicator::Pause {
            return "Session suspended".to_owned();
        }
        let mut cause = self.cause.to_owned();
        if let Some(first) = cause.get_mut(..1) {
            first.make_ascii_lowercase();
        }
        format!("Session unavailable — {cause}")
    }
}

/// Tests and goldens without a session row supply one name for both lines.
/// Use [`Notice::of`] to exercise environment naming from the registry.
#[cfg(test)]
pub(crate) fn notice<'a>(
    host_name: Option<&HostText>,
    last: &SessionStatus,
    lookup: HostLookup<'_>,
    failure: Option<&str>,
    holder: impl Fn(&str) -> Option<&'a HostView>,
    zone: Zone,
) -> Notice {
    let explanation_host = host_name
        .filter(|name| !name.raw().trim().is_empty())
        .map(|name| HostSentence::new(EXPLANATION_ID).host(name));
    notice_with_labels(
        explanation_host.as_ref(),
        host_name,
        last,
        lookup,
        failure,
        holder,
        zone,
    )
}

/// The card's own explanation uses the name the reader saw in the session list for an
/// environment. Several machines can share a recipe, so the evidence line identifies
/// the particular machine. A remedy supplied by the helm keeps its own wording.
fn notice_with_labels<'a>(
    explanation_host: Option<&HostSentence>,
    detail_host: Option<&HostText>,
    last: &SessionStatus,
    lookup: HostLookup<'_>,
    failure: Option<&str>,
    holder: impl Fn(&str) -> Option<&'a HostView>,
    zone: Zone,
) -> Notice {
    let cause = match lookup {
        // The row's cause says that the host is being deleted, which the explanation of a failed deletion would
        // contradict right below it. The heading takes the words Hosts has for that phase, "Delete failed".
        HostLookup::Known(host)
            if matches!(host.state, HostStateView::Deleting { failure: Some(_) }) =>
        {
            phase::words(&host.state)
        }
        _ => status::cause(lookup),
    };
    let live = last.is_live();
    let named = |line: HostSentence, inside: bool| match explanation_host {
        Some(name) => line.line(&Line::Sentence(name.clone())),
        None => line.text(if inside {
            "this session's host"
        } else {
            "This session's host"
        }),
    };
    let explanation = HostSentence::new(EXPLANATION_ID);
    let detail = HostSentence::new(DETAIL_ID);
    // The card's evidence line after the host's name. A lifecycle request names the provider as Hosts does.
    let named_detail = || match detail_host.filter(|name| !name.raw().trim().is_empty()) {
        Some(name) => detail.clone().host(name),
        None => detail.clone().text("This session's host"),
    };
    let evidence_line = || named_detail().text(": ");
    let evidence = |host: &HostView| {
        // Use the card text when available. The full diagnostic can name the destination behind an alias (R-SD8RV).
        if host.state == HostStateView::SignInNeeded {
            let Some(message) = host
                .connection_failure
                .as_ref()
                .and_then(|f| f.sign_in.as_deref())
            else {
                return phase::host_evidence(evidence_line(), host, &holder, zone);
            };
            let line = match crate::sign_in::outcome_words(host) {
                Some(words) => evidence_line().text(words).text(" "),
                None => evidence_line(),
            };
            return line.host_lines(&HostText::from_host(message));
        }
        phase::evidence(evidence_line(), &host.state, &holder, zone)
    };
    let mut indicator = Indicator::Spinner;
    let (advice, open_hosts) = match lookup {
        HostLookup::Known(host) => {
            let advice = phase::remedy(explanation.clone(), host, &holder);
            let target = phase::fixed_in_hosts(host, advice.as_ref()).then_some(host.id);
            (advice, target)
        }
        HostLookup::Pending | HostLookup::Failed | HostLookup::Absent => (None, None),
    };
    let (explanation, detail) = match lookup {
        HostLookup::Pending => (named(explanation.text("Checking "), true).text("…"), None),
        HostLookup::Failed => (
            explanation.text("Couldn't refresh host status."),
            failure.map(|error| detail.host(&HostText::from_host(error))),
        ),
        HostLookup::Absent => (
            explanation.text(
                "This host was removed from your list of hosts. Add it again to reconnect.",
            ),
            Some(named_detail()),
        ),
        HostLookup::Known(host) => match &host.state {
            // The host answers again and the helm's listing is about to catch up.
            HostStateView::Connected { .. } => {
                (explanation.text("Refreshing this session's state."), None)
            }
            // A standalone host needs its name here. A session's own environment has its own heading
            // and explanation below, but uses the same evidence about the suspension as Hosts.
            HostStateView::Suspended { .. } => (
                named(explanation, false).text(if live {
                    " is suspended. This session will continue when it resumes."
                } else {
                    " is suspended."
                }),
                Some(phase::host_evidence(
                    if host.is_session_owned { detail } else { evidence_line() },
                    host,
                    &holder,
                    zone,
                )),
            ),
            HostStateView::Stopped { .. } => {
                (phase::host_evidence(explanation, host, &holder, zone), None)
            }
            HostStateView::EnvironmentChanging { direction, .. } => (
                named(explanation, false).text(match direction {
                    LifecycleDirection::Suspending if live => {
                        " is suspending. This session will continue when it resumes."
                    }
                    LifecycleDirection::Suspending => " is suspending.",
                    LifecycleDirection::Resuming => {
                        " is resuming. Farhelm will reconnect when it's ready."
                    }
                }),
                Some(phase::host_evidence(evidence_line(), host, &holder, zone)),
            ),
            HostStateView::Deleting { failure: None } => (
                named(explanation, false)
                    .text(" is being deleted, so this session is unavailable."),
                Some(evidence(host)),
            ),
            // Waiting won't start a supervisor. The app starts its own on open (R-08DR0).
            HostStateView::Unreachable { .. } if phase::supervisor_stopped(&host.state) => {
                indicator = Indicator::Missing;
                let advice = if phase::local_supervisor_stopped(&host.state) {
                    phase::LOCAL_REMEDY
                } else {
                    "Farhelm isn't running on this host. Choose Update from its menu in Hosts to start it."
                };
                (explanation.text(advice), Some(evidence(host)))
            }
            HostStateView::Connecting { .. } | HostStateView::Unreachable { .. } => (
                advice.unwrap_or_else(|| {
                    named(explanation, false).text(if live {
                        " isn't responding. This session was running when last seen. Farhelm keeps trying to reconnect."
                    } else {
                        " isn't responding. Farhelm keeps trying to reconnect."
                    })
                }),
                Some(evidence(host)),
            ),
            // These have advice, with rare exceptions (this computer reporting a sandbox's ID, a version mismatch
            // without a remedy). The host does answer there, so the card says only that it isn't connected, and the
            // evidence line why.
            HostStateView::SignInNeeded
            | HostStateView::VersionSkew { .. }
            | HostStateView::IdentityMismatch { .. }
            | HostStateView::OwnedElsewhere { .. }
            | HostStateView::IdentityUnverified { .. }
            | HostStateView::Duplicate { .. }
            | HostStateView::Retired { .. }
            | HostStateView::Deleting { failure: Some(_) } => (
                advice.unwrap_or_else(|| named(explanation, false).text(" isn't connected.")),
                Some(evidence(host)),
            ),
        },
    };
    let notice = Notice {
        cause,
        explanation,
        detail,
        indicator,
        open_hosts,
        resume: None,
        host_settings: match lookup {
            HostLookup::Known(host) if phase::fixed_in_settings(host) => Some(host.id),
            HostLookup::Known(_)
            | HostLookup::Pending
            | HostLookup::Failed
            | HostLookup::Absent => None,
        },
    };
    match lookup {
        HostLookup::Known(host) => environment_notice(notice, host),
        HostLookup::Pending | HostLookup::Failed | HostLookup::Absent => notice,
    }
}

/// A missing machine gets the same advice regardless of who owns it. Otherwise ownership decides which
/// unavailable notice to show, including which offers Resume and what
/// the card says while the environment is suspended, starting or being deleted. A stale cached row can still be
/// visible during deletion, so its card must describe that phase, including a deletion that failed: its Retry is in
/// Hosts (R-4S0RT). Keep the same Open Hosts target when substituting the provider's explanation.
fn environment_notice(mut notice: Notice, host: &HostView) -> Notice {
    // The host menu removes both standalone and session-owned machines. Keep the
    // evidence line, including the last failure, even when the remedy changes.
    if let Some(ui) = phase::missing_environment(host) {
        return Notice {
            explanation: HostSentence::new(EXPLANATION_ID).text(ui.missing_advice()),
            open_hosts: Some(host.id),
            indicator: Indicator::Missing,
            ..notice
        };
    }
    let environment = Environment::of_host(host).map(|environment| environment.ui);
    notice.resume = crate::hosts::offers::resumable(&host.state).then_some(Offer {
        host: host.id,
        environment,
        stopped: matches!(host.state, HostStateView::Stopped { .. }),
    });
    let Some(ui) = environment else {
        return notice;
    };
    match &host.state {
        HostStateView::Suspended { .. } => Notice {
            cause: "Suspended",
            explanation: HostSentence::new(EXPLANATION_ID).text(ui.suspended_explanation()),
            indicator: Indicator::Pause,
            ..notice
        },
        HostStateView::EnvironmentChanging { starting: true, .. } => Notice {
            cause: "Starting host",
            explanation: HostSentence::new(EXPLANATION_ID).text(ui.starting_help()),
            ..notice
        },
        HostStateView::Deleting { failure: None } => Notice {
            explanation: HostSentence::new(EXPLANATION_ID)
                .text(ui.session_deleting_help(false))
                .text("."),
            ..notice
        },
        HostStateView::Deleting { failure: Some(_) } => Notice {
            explanation: HostSentence::new(EXPLANATION_ID).text(ui.session_deleting_help(true)),
            ..notice
        },
        _ => notice,
    }
}

// ---- Drawing the card -----------------------------------------------------------------------------------------------

/// What the card draws: its notice, the focus handle its stop tracks (home while it shows), the scroll state of its
/// region, both kept by the pane, and the spinner's step.
pub(crate) struct Drawn<'a> {
    /// The session the card is for, whose key its Resume is sent on.
    pub(crate) key: &'a str,
    pub(crate) notice: Notice,
    pub(crate) focus: &'a FocusHandle,
    pub(crate) scroll: &'a ScrollHandle,
    pub(crate) step: u8,
    /// Whether no terminal is drawn under the card (a session opened while its host was away), so the card draws the
    /// old area's terminal ground and veil itself; over a terminal, the inert terminal draws its own veil.
    pub(crate) alone: bool,
}

/// The card for `drawn`, laid over the whole area the terminals take: the old `.session-unavailable-overlay` region,
/// which scrolls, with the card centered in it while it fits and at its top once it does not, so the heading and the
/// last line are both reachable. Visible to the crate for the screenshot goldens.
///
/// The card itself is the old `.session-unavailable-card`: on `--bg-2` with a one-pixel accent edge and the menu
/// shadow, at most 42rem wide, the heading in the accent beside the turning spinner, the explanation in the quiet ink
/// and the diagnostics quieter and smaller still. It names itself by its heading as a status, as the old card's
/// `role="status"` was read.
pub(crate) fn draw(drawn: Drawn, window: &mut Window, cx: &mut App) -> AnyElement {
    let Drawn {
        key,
        mut notice,
        focus,
        scroll,
        step,
        alone,
    } = drawn;
    let sign_in = session::current_store(cx).and_then(|store| {
        let collections = store.read(cx).collections();
        let row = collections.get::<SessionRow>(key)?;
        let host = collections.get::<HostView>(&HostView::key(row.host))?;
        let state = crate::sign_in::status(host, cx)?;
        notice.cause = state.words();
        if state == crate::sign_in::Status::Waiting {
            // The live question is actionable even while a previous ownership refusal remains the host's phase.
            notice.explanation = HostSentence::new(EXPLANATION_ID)
                .text("Answer the host’s SSH question to reconnect to this session.");
            notice.host_settings = None;
            notice.open_hosts = None;
        }
        Some(crate::sign_in::action(
            host,
            state,
            "session-unavailable-sign-in".to_owned(),
            false,
        ))
    });
    // A probe can establish that the environment is gone. That changes the
    // remedy and hides Try now, but the user still needs the result of the press.
    let last_attempt = session::current_store(cx).and_then(|store| {
        let collections = store.read(cx).collections();
        let row = collections.get::<SessionRow>(key)?;
        let host = collections.get::<HostView>(&HostView::key(row.host))?;
        host.retry_probe
    });
    if last_attempt == Some(RetryProbe::Failed) {
        notice.explanation = notice
            .explanation
            .text(" The last manual attempt couldn't connect.");
    }
    let retry = TryNow::of(key, cx).map(|offer| offer.button(window, cx));
    let palette = theme::palette(cx);
    let accent = theme::color(palette.accent);
    let heading = notice.heading();
    let glyph = match notice.indicator {
        Indicator::Pause => Some(
            gpui::svg()
                .path(Icon::Pause.path())
                .size(px(SPINNER))
                .flex_none()
                .text_color(accent)
                .into_any_element(),
        ),
        Indicator::Spinner => Some(spinner_icon(step, px(SPINNER), accent).into_any_element()),
        Indicator::Missing => None,
    };
    let resume = notice
        .resume
        .and_then(|offer| resume_button(key, offer, window, cx));
    let open_hosts = notice.open_hosts.map(|host| {
        let frame = window.use_keyed_state("session-unavailable-open-hosts-frame", cx, |_, _| {
            ActionFrame::<i64>::default()
        });
        let captured = frame.update(cx, |frame, _| frame.capture(host, (), window));
        Button::new(
            OPEN_HOSTS_ID,
            "Open Hosts",
            HoverHelp::tooltip("Show this host in Hosts"),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .compact()
        .help_below()
        .on_click(move |_, window, cx| {
            if let Some(&host) = captured.shown_before_press(cx) {
                crate::session_list::open_host(host, focus::Mark::take(cx), window, cx);
            }
        })
    });
    let host_settings = notice.host_settings.map(|host| {
        let opener = focus::control_handle(format!("{HOST_SETTINGS_ID}-focus"), window, cx);
        hosts::settings_button(
            HOST_SETTINGS_ID,
            host,
            &opener,
            hosts::settings_busy(host, cx),
        )
        .help_below()
        .focus(&opener)
    });
    // A refused Resume shows here, the card being where it was pressed; the header leaves it out meanwhile.
    let refused = outcome::current_line(key, cx)
        .filter(|failure| failure.work == Work::Resume && notice.resume.is_some())
        .map(|failure| {
            outcome::pane_outcome(
                key,
                "session-unavailable",
                RESUME_FAILURE_ID.into(),
                failure,
                None,
                cx,
            )
            .px(px(0.))
            .mt(px(DETAIL_GAP))
        });
    // A session opened offline has no surface to ask. The store key also works for a selected
    // session outside the list filter. Leave the host's remedy first even for a long draft.
    let messages = session::current_store(cx)
        .and_then(|store| {
            let row = store.read(cx).collections().get::<SessionRow>(key)?;
            Some(view::unavailable_messages(key, row, cx))
        })
        .unwrap_or_default();
    let mut number = 0;
    let card = div()
        .id(INNER_CARD_ID)
        .debug_selector(|| INNER_CARD_ID.into())
        .flex_none()
        .w_full()
        .max_w(px(MAX_WIDTH))
        .mx_auto()
        .my_auto()
        .py(px(CARD_PAD.0))
        .px(px(CARD_PAD.1))
        .bg(theme::color(palette.bg_2))
        .border_1()
        .border_color(accent)
        .rounded(metrics::RADIUS_MD)
        .shadow(layers::menu_shadow(palette))
        .role(Role::Status)
        .aria_label(SharedString::from(heading.clone()))
        .child(
            div()
                .id(HEADING_ID)
                .debug_selector(|| HEADING_ID.into())
                .role(Role::Heading)
                .aria_label(SharedString::from(heading.clone()))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(HEADING_GAP))
                .text_color(accent)
                .text_size(px(HEADING_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .children(glyph)
                .child(heading),
        )
        .child(
            div()
                .mt(px(EXPLANATION_GAP))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(notice.explanation),
        )
        .children(resume.map(|button| div().mt(px(EXPLANATION_GAP)).flex().child(button)))
        .children(retry.map(|button| {
            div()
                .mt(px(EXPLANATION_GAP))
                .flex()
                .capture_key_down(outcome::reveal_card_action)
                .child(button)
        }))
        .when(open_hosts.is_some() || host_settings.is_some(), |card| {
            card.child(
                div()
                    .mt(px(EXPLANATION_GAP))
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .capture_key_down(outcome::reveal_card_action)
                    .children(open_hosts)
                    .children(host_settings),
            )
        })
        .children(sign_in.map(|button| div().mt(px(EXPLANATION_GAP)).flex().child(button)))
        .children(refused)
        .children(notice.detail.map(|detail| {
            div()
                .mt(px(DETAIL_GAP))
                .text_size(px(DETAIL_SIZE))
                .text_color(theme::color(palette.fg_2))
                .child(detail)
        }))
        .children(messages.into_iter().map(|message| {
            // A returned message can occupy the draft slot. Its ID keeps
            // focus stable, while its delivery status determines the label.
            if !message.first && message.delivery != Delivery::Draft {
                number += 1;
            }
            local_message(key, number, message, palette)
        }));
    let scroller = div()
        .id("session-unavailable-scroller")
        .size_full()
        .overflow_y_scroll()
        .p(px(PAD))
        .flex()
        .flex_col()
        .child(card);
    // The stop fills the area: `focus_stop` makes the stop the positioned box its ring is drawn in, so the stop cannot
    // be the absolutely placed layer itself, and sits in one that is.
    let stop = div()
        .id(CARD_ID)
        .debug_selector(|| CARD_ID.into())
        .size_full()
        .child(focus::scroll_region(
            components::scroll_from_controls(scroller, scroll),
            scroll,
        ));
    // A two-pixel ring along the region's own edge, drawn inside it, as the old region's outline was.
    let ring = Ring {
        ink: None,
        inset_x: px(0.),
        inset_y: px(0.),
        radius: px(0.),
    };
    let stop = components::scroll_stop_on(
        stop,
        &SharedString::from(CARD_ID),
        focus,
        scroll,
        Role::Region,
        "Session unavailable".into(),
        ring,
        window,
        cx,
    );
    // Alone, the old empty `.terminal-panes` showed through the overlay's scrim: the terminal's ground under the veil,
    // which is the look the inert terminal gives when there is one.
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .when(alone, |layer| {
            layer.bg(theme::color(theme::TERMINAL.background)).child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(theme::color(palette.scrim)),
            )
        })
        .child(stop)
        .into_any_element()
}

/// Stable across progress updates so keyboard focus stays on the action.
pub(super) const TRY_NOW_ID: &str = "session-unavailable-try-now";

/// Pin the session, host and connection the card showed so a stale click
/// can't force a reconnect (R-AGKEP).
#[derive(PartialEq)]
struct TryNow {
    store: gpui::EntityId,
    key: String,
    host: i64,
    incarnation: u64,
    probe: Option<RetryProbe>,
    blocked: Option<&'static str>,
}

impl TryNow {
    /// Keep the more specific remedies first. A pending SSH question can arrive
    /// while the previous connection phase still reads Unreachable.
    fn of(key: &str, cx: &App) -> Option<Self> {
        let store = session::current_store(cx)?;
        let collections = store.read(cx).collections();
        let row = collections.get::<SessionRow>(key)?;
        let HostLookup::Known(host) = HostLookup::of(collections, row.host) else {
            return None;
        };
        if !shows_row(row)
            || !matches!(&host.state, HostStateView::Unreachable { .. })
            || phase::local_supervisor_stopped(&host.state)
            || phase::missing_environment(host).is_some()
            || crate::sign_in::status(host, cx).is_some()
        {
            return None;
        }
        let progress = collections.get(&HostView::key(host.id));
        let offers = hosts::offers::current_menu_offers(host, progress, cx);
        Some(Self {
            store: store.entity_id(),
            key: key.to_owned(),
            host: host.id,
            incarnation: host.incarnation,
            probe: host.retry_probe,
            blocked: offers.retry_blocked(host, cx),
        })
    }

    /// A slow dial outlives the command that started it. Busy keeps focus and
    /// swallows activation until the helm reports that the attempt ended.
    fn button(self, window: &mut Window, cx: &mut App) -> Button {
        let frame = window.use_keyed_state("session-unavailable-retry-frame", cx, |_, _| {
            ActionFrame::<Self>::default()
        });
        let label = if self.probe == Some(RetryProbe::Running) {
            "Trying now…"
        } else {
            "Try now"
        };
        let blocked = self.blocked;
        let captured = frame.update(cx, |frame, _| frame.capture(self, (), window));
        Button::new(
            TRY_NOW_ID,
            label,
            HoverHelp::tooltip(blocked.unwrap_or("Try connecting to this host now")),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .help_below()
        .busy(blocked.is_some())
        .when_some(blocked, |button, reason| {
            button.accessible_name(components::unavailable_name(label, reason))
        })
        .on_click(move |_, window, cx| {
            let Some(target) = captured.shown_before_press(cx) else {
                return;
            };
            if target.blocked.is_none()
                && local_state::selected(cx).as_deref() == Some(target.key.as_str())
                && Self::of(&target.key, cx).as_ref() == Some(target)
            {
                hosts::remedies::retry(target.host, false, focus::Mark::take(cx), window, cx);
            }
        })
    }
}

/// Keep a long message readable without pushing every later Copy out of reach. The number is
/// for the reader only. Focus and scrolling follow the message even when an earlier one settles.
/// Name the intended recipient when the current agent never owned the launch.
fn local_message(key: &str, number: usize, message: UnavailableMessage, palette: &Palette) -> Div {
    let id = format!(
        "offline-{}-{key}-{}-{}",
        key.len(),
        message.id.len(),
        message.id
    );
    let (name, copy) = if message.earlier {
        (
            "Your first message for an earlier agent".to_owned(),
            "Copy first message".to_owned(),
        )
    } else if message.first {
        (
            "Your first message".to_owned(),
            "Copy first message".to_owned(),
        )
    } else if message.delivery == Delivery::Draft {
        ("Unsent draft".to_owned(), "Copy draft".to_owned())
    } else {
        (
            format!("Message {number}"),
            format!("Copy message {number}"),
        )
    };
    let mut status = match message.delivery {
        Delivery::Draft => name,
        Delivery::NotSent => format!("{name} wasn't delivered."),
        Delivery::Uncertain => {
            format!("{name} may have been delivered. Check before sending it again.")
        }
    };
    if message.files > 0 && message.delivery == Delivery::Draft {
        status.push('.');
    }
    match message.files {
        0 => {}
        1 => status.push_str(" 1 attached file isn't available offline."),
        n => status.push_str(&format!(" {n} attached files aren't available offline.")),
    }
    let row = div()
        .w_full()
        .min_w_0()
        .mt(px(EXPLANATION_GAP))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_1))
        .child(HostSentence::new(SharedString::from(format!("{id}-status"))).text(status));
    if message.text.is_empty() {
        return row;
    }
    let body = view::draft_body(SharedString::from(format!("{id}-text")), &message.text);
    let hidden = view::needs_disclosure(&message.text);
    let region = components::ScrollBox::new(
        id.clone(),
        HostSentence::name_for_all("Message text", &[body.accessible_name()]),
        HoverHelp::tooltip(if hidden {
            "Hidden characters are spelled out here. Copy keeps the original text."
        } else {
            "Read the full text"
        }),
        Role::Region,
        body.named_by_parent(),
    )
    .max_height(px(96.));
    let button = components::copy_button(
        format!("{id}-copy"),
        copy,
        HoverHelp::tooltip(if hidden {
            "Copy the original text, including hidden characters"
        } else {
            "Copy the full text"
        }),
        message.text,
    )
    .compact()
    .help_below();
    row.child(div().mt(px(DETAIL_GAP)).child(region))
        .child(div().mt(px(DETAIL_GAP)).flex().child(button))
}

/// The card's Resume for `key`'s session, as `offer` says: "Resume" in the primary tier for its own environment, with
/// the provider's help, or "Resume host" for an ordinary host. The latter has no environment controls in the
/// header. Keep a frame for this button alone so either offer has to be shown before a press can resume the host.
fn resume_button(key: &str, offer: Offer, window: &mut Window, cx: &mut App) -> Option<Button> {
    let launcher_wait = menu::launcher_wait(cx);
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let row = collections.get::<SessionRow>(key)?;
    let target = menu::Actionable::drawn(key, row.clone(), cx)?;
    let resume = match offer.environment {
        Some(_) => SessionAvailability::of(key, row, collections, launcher_wait, cx)
            .get(SessionAction::Resume),
        None => availability::standalone_resume(key, row, collections, cx)?,
    };
    let frame = window.use_keyed_state("session-unavailable-resume-frame", cx, |_, _| {
        ActionFrame::<menu::Actionable, availability::Availability>::default()
    });
    let captured = frame.update(cx, |frame, _| {
        frame.capture_with(target, resume, menu::Actionable::same_presented, window)
    });
    let (label, tier) = match offer.environment {
        Some(_) => ("Resume", Tier::Primary),
        None => ("Resume host", Tier::Ghost),
    };
    Some(
        Button::new(
            RESUME_ID,
            label,
            HoverHelp::tooltip(resume.reason().unwrap_or(offer.help())),
            Role::Button,
        )
        .help_below()
        .icon(Icon::Play)
        .tier(tier)
        .compact()
        .disabled(!resume.is_available())
        .on_click(move |_, _, cx| {
            let Some(target) = captured.shown_before_press(cx) else {
                return;
            };
            if local_state::selected(cx).as_deref() != Some(target.key.as_str())
                || !shows(&target.key, cx)
            {
                return;
            }
            let allowed = match offer.environment {
                Some(_) => target.allows_action(SessionAction::Resume, cx),
                None => availability::allows_standalone_resume(target, cx),
            };
            if allowed {
                environment::resume(&target.key, offer.host, cx);
            }
        }),
    )
}

/// Whether `key`'s card shows a refused Resume itself (see [`draw`]), so the lines above the terminal leave it out
/// rather than show it twice.
pub(crate) fn shows_resume_refusal(key: &str, cx: &App) -> bool {
    let offered = session::current_store(cx).is_some_and(|store| {
        let collections = store.read(cx).collections();
        collections
            .get::<SessionRow>(key)
            .filter(|row| shows_row(row))
            .is_some_and(|row| {
                Notice::of(row, collections, crate::local_time::zone(cx))
                    .resume
                    .is_some()
            })
    });
    offered && outcome::current_line(key, cx).is_some_and(|failure| failure.work == Work::Resume)
}

// ---- The band -------------------------------------------------------------------------------------------------------

/// What the band shows for a stale session: its last-known status as the details bar draws a status (a live mark, or
/// an ended status's words) and its age, each when there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Band {
    pub(crate) status: Option<Status>,
    pub(crate) age: Option<Age>,
}

impl Band {
    /// The band for a session the card shows, provided it has a status or an age. The viewer's clock supplies
    /// `now` ([`crate::session_list::age::seconds`]) and the age's stamp uses `zone`.
    /// The automatic read mark still applies while the host is unreachable (R-XJBGQ).
    pub(crate) fn of(
        row: &SessionRow,
        now: Option<i64>,
        zone: Zone,
        pending: Option<i64>,
    ) -> Option<Band> {
        let band = Band {
            status: Status::of(row, pending),
            age: details::activity_age(row, now, zone),
        };
        let something = band.status.is_some() || band.age.is_some();
        (shows_row(row) && something).then_some(band)
    }

    /// The band: the status, then the age, on the raised chrome between the top row's lines and the terminal area,
    /// each drawn by the details bar's own functions ([`details::badge`], [`details::age_part`]), so the band and the
    /// bar cannot draw a status or an age differently; a live mark as a stale row's, grey and still.
    pub(crate) fn draw(self, palette: &Palette) -> Stateful<Div> {
        div()
            .id(BAND_ID)
            .debug_selector(|| BAND_ID.into())
            .flex()
            .flex_row()
            .flex_none()
            // Centered, where the old band aligned its parts' baselines: the mark is a drawing with no baseline,
            // which would sit below the words.
            .items_center()
            .gap(px(BAND_GAP))
            .px(px(BAND_PAD.0))
            .pb(px(BAND_PAD.1))
            .bg(theme::color(palette.bg_1))
            .children(
                self.status
                    .map(|status| details::badge(status, BAND_STATUS_ID, true, 0, palette)),
            )
            .children(self.age.map(|age| details::age_part(age, BAND_AGE_ID)))
    }
}
