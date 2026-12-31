//! A remote session's localhost tunnels: what the Mac app offers for a loopback link, in a terminal or a directly
//! integrated agent's transcript, and how a Cmd-click opens one.
//!
//! R-EAST9 (in the Mac app, a remote session's loopback link offers Cmd-click to tunnel and open it, in a transcript,
//! or in a terminal unless its link choice leaves clicks to the program) and R-NM54E's tunnel warning. Ported from the
//! old app's `tunnels.rs` and `terminal-links.js` (`tunnelTarget`, `shouldTunnel`, the hint in `showLinkTarget`) at
//! reference commit `24bc0580`. Here's the TLDR of the mechanics:
//!
//! - **What the helm says.** [`Tunnels`] holds the session's tunnel snapshot, `GET /api/sessions/{id}/tunnels`: whether
//!   the session's host is remote (`available`), the host's name (shown only while the pushed registry does not list
//!   the host, so a rename shows at once, [`Tunnels::host`]), and the open listeners. It is not pushed state, so it
//!   is read with an ordinary GET (R-SHJD9): as a session on a remote host opens, so its pill
//!   lists its tunnels at once ([`Tunnels::stale`]); the first time the pointer rests on a loopback link on a Mac, for
//!   any other session ([`Tunnels::request`]), again on the next such hover after a read that failed with nothing to
//!   show ([`Tunnels::rearm`]); after each of this terminal's own tunnel commands; and whenever the shared consent
//!   changes, since withdrawing it closes every tunnel. An approval card's Tunnel and open creates tunnels from outside
//!   the terminal, and says so through [`opened_elsewhere`], which re-reads every view of that session at once and
//!   again [`ELSEWHERE_SETTLE`] later: the helm answers the card before it has opened the tunnel.
//! - **The offer.** On a Mac, a link whose host is the remote host's own loopback ([`loopback_link`]) shows a hint in
//!   the destination display beside the pointer, naming the port and host and saying that a plain click still opens it
//!   on this Mac ([`Tunnels::destination`]). Cmd alone opens it through a tunnel ([`is_open_gesture`]). Until the first
//!   successful read, neither click may open a loopback link. Sessions on the local host get no offer, since the
//!   helm answers `available: false` for them. The platform is a value ([`Platform`]) so the rule can be tested on
//!   Linux too.
//! - **Loopback links no tunnel can carry.** The helm tunnels only a strictly written address of limited length with a
//!   real port ([`tunnel_port`]), but the browser is more forgiving, so a program can link to `http:localhost:5173` and
//!   it would open on this Mac. Such a link waits for the same read and shows the same display, whose hint says that no
//!   tunnel is available, and Cmd-click is refused with an explanation (R-47Y29). It never falls back to opening here:
//!   the user asked for the remote host, and would get this Mac's server on that port instead.
//! - **Consent.** The first tunnel asks the security warning ([`consent_question`]); Allow saves the shared
//!   `tunnel_consent` preference, and only then is the tunnel opened. Whether to ask is read from the pushed
//!   preference at the click, so a consent given or withdrawn in Settings counts at once. The warning is a fallible
//!   centered question ([`ask_consent_about`], R-GYPW2, R-X70QV): it stays up with its answers frozen while the save
//!   is out, shows a refused save (the helm's words, or the store's busy line) inside itself with Allow armed again,
//!   and closes only once the save is stored. What follows a stored save (here the open) runs only if the warning was
//!   still up then: a warning that closed early, with the state that asked it or on a reset (R-PT006), opens nothing
//!   (R-CJBKS). A failure of the open itself still goes to the notice below (R-14Z7Z).
//! - **Opening.** `POST /api/sessions/{id}/tunnels/open` with the link as printed. The helm picks the local port, opens
//!   the browser at `127.0.0.1:<port>` itself with the rest of the URL kept, and reuses a tunnel already open for the
//!   same target. The GUI opens nothing. The command goes through the operation store on the session's tunnel key
//!   ([`OpKey::tunnels`]), so one tunnel action runs at a time per session, as in the old app.
//! - **The pill and its list.** With tunnels open, the session's top row shows a pill ([`pill`]): the one mapping
//!   (`:local → host:remote`, the host cut short before either port) or a count, the full mapping in its hover help and
//!   accessible name. It opens a list ([`TunnelList`]) with a close button per tunnel and Close all, which closes the
//!   tunnels shown when it was pressed, one after another, going on past failures and keeping the failed ones with their
//!   reasons. While the host is offline the helm keeps the listeners but they carry nothing (R-PSNSB), which the list
//!   says; the list and closing still work.
//! - **Failures** show in one notice ([`Tunnels::notice`], a line per failure), drawn under the top row, or inside the
//!   list while it is open, which would otherwise cover it. The last read's failure stays until a read succeeds; the
//!   last action's failures stay until the next open or close starts, and no read, failed or not, puts them away
//!   (R-14Z7Z). Dismiss clears both. A declined warning adds nothing and leaves an earlier failure up.
//! - **Across a session switch** (R-G4KWT). A recent direct view or a whole protected set (R-CZFGC) keeps the live
//!   state for any tabs made on return. Even when every view goes, [`SessionTunnels`] keeps the last action's
//!   failures and a weak handle on the session's live [`Tunnels`]. An open or close still in flight keeps that
//!   state alive until it answers, so returning meanwhile shows the same pending state and the answer lands in
//!   it ([`Tunnels::for_session`]). A UI session reset drops both the failures and the handle.
//! - **Settings' switch** asks the same warning through [`ask_consent`] and saves the same preference, and so does an
//!   approval card's Tunnel and open ([`ask_consent_about`]), whose warning goes with the card's request. All three
//!   openers share one question and one save; only what follows a stored save differs (the open, the card's answer, or
//!   nothing for Settings, whose switch follows the pushed consent).
//!
//! The list takes focus as it opens, on Close all. Tab and Shift-Tab walk its controls and go on out of it, which closes
//! it without moving focus back; Escape closes it and returns focus to where it was before the list opened (R-Z7T07,
//! R-DK175): to the pill if the pill held focus then, or if focus is on the pill as Escape is pressed.

use farhelm_grid_model::{loopback_port, tunnel_port, web_target};
use farhelm_helm_client::{ApiPath, Method};
use farhelm_input_mapping::Platform;
use farhelm_proto::ui_channel::{PREFERENCES_KEY, Preferences};
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use farhelm_proto::ui_channel::{HostView, SessionRow};
use gpui::{
    AnyElement, App, AppContext as _, BorrowAppContext as _, Context, Entity, FocusHandle,
    FontWeight, Global, InteractiveElement as _, IntoElement, Modifiers, ParentElement as _,
    Pixels, Render, Role, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity,
    Window, div, prelude::FluentBuilder as _, px, svg,
};
use serde::Deserialize;
use serde_json::json;

use crate::assets::{Icon, TERMINAL_FONT};
use crate::components::{Button, HoverHelp, IconButton, MenuItem, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{self, HostSentence, HostText};
use crate::hosts::identity;
use crate::layers::{self, Anchor, LayerId, Popover, Subject};
use crate::operations::{self, Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Question};
use crate::{session, theme, ticker};

/// What a second tunnel action says while the session's first is still in flight (the old app's words).
const BUSY: &str = "Another tunnel action is already in progress";

/// The notice's element id, and the bridge's selector for it.
pub(crate) const NOTICE_ID: &str = "terminal-tunnel-notice";

/// The id of the hint's sentence inside the destination display.
pub(crate) const HINT_ID: &str = "terminal-link-disclosure-tunnel";

/// The pill's element id, and the bridge's selector for it.
pub(crate) const PILL_ID: &str = "session-tunnel-pill";

/// The key of the anchor the list hangs from, beside the pill: an anchor's key must differ from its element's id.
const PILL_ANCHOR: &str = "session-tunnel-pill-anchor";

/// The list's element id, and the bridge's selector for it.
pub(crate) const LIST_ID: &str = "session-tunnel-list";

/// Close all's element id.
pub(crate) const CLOSE_ALL_ID: &str = "session-tunnel-close-all";

/// The prefix of each tunnel's close button id; the tunnel's id follows.
pub(crate) const CLOSE_ID_PREFIX: &str = "session-tunnel-close-";

/// The session's tunnels as `GET /api/sessions/{id}/tunnels` reports them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Snapshot {
    /// Whether the session's host is remote, so its loopback links are offered tunnels. The helm decides it from the
    /// host's kind, not its connectivity: an offline remote host still counts.
    pub(crate) available: bool,
    /// The helm's display name for the session's host when this listing was read. Host text. The hint, the pill, the
    /// list and the notice name the host by the pushed registry instead, which follows a rename at once, and fall back
    /// to this only while the registry does not list the session's host ([`Tunnels::host`]).
    pub(crate) host_name: String,
    /// The open listeners, in the helm's order (local port, then remote port).
    pub(crate) tunnels: Vec<Listener>,
}

/// One open tunnel: the port on this Mac's `127.0.0.1` and the remote loopback port it reaches.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Listener {
    pub(crate) id: String,
    pub(crate) local_port: u16,
    pub(crate) remote_port: u16,
}

/// One session's live tunnel state as this app knows it: the last snapshot read, the last read's failure, and the list
/// and closing state. The last action's failures are not here but in [`SessionTunnels`], which outlives this state;
/// [`Tunnels::notice`] shows both. Made only through [`Tunnels::for_session`], so a session has one live state at a
/// time.
pub(crate) struct Tunnels {
    /// The session's served id.
    session: String,
    /// The last successful read. A missing snapshot leaves the host unknown even if the failure notice was dismissed.
    snapshot: Option<Snapshot>,
    /// Counts this terminal's own tunnel commands. A read sent before one of them answered is dropped, since it may
    /// predate what the command changed (the old app's revision rule).
    revision: u64,
    /// Why the last read failed, until a read succeeds or the notice is dismissed. It lives and goes with this state,
    /// not in [`SessionTunnels`]: a view that reuses the live state shows it as it stands (and sends no open-time read
    /// of its own, [`Tunnels::stale`]), while a view made after the state went starts without it and reads the listing
    /// as a new state does, at once for a remote session and otherwise on the first loopback hover.
    read_error: Option<HostText>,
    /// The shared consent as it was when the last read was sent: a read is due again once it changes
    /// ([`Tunnels::stale`]). `None` before any read; being set by every read, whatever sent it, it also marks the
    /// open-time read as sent, and no failure clears it.
    consent_read: Option<Option<bool>>,
    /// Whether closes are under way (one, or Close all's run), so the list draws its closing state.
    closing: bool,
    /// The pill's focus handle, kept across frames so the list can return focus to it.
    pill_focus: FocusHandle,
    /// The list's layer while it is open.
    list: Option<LayerId>,
    /// Whether a read was asked for by a hover ([`Tunnels::request`]) or by any [`Tunnels::refresh`]; cleared again
    /// by [`Tunnels::rearm`] after a read that failed with nothing to show, so the next hover may read. It gates
    /// hovers only: whether the open-time read went out is `consent_read`, which no failure clears.
    requested: bool,
    /// Whether the last read failed with no snapshot to show, so the next hover of a loopback link tries again.
    failed: bool,
    /// Re-reads the listing when a tunnel for this session was opened outside the terminal ([`opened_elsewhere`]).
    _elsewhere: Subscription,
    /// The second read after a tunnel opened elsewhere ([`ELSEWHERE_SETTLE`]); dropping it cancels the read.
    settle: Option<ticker::Deadline>,
}

/// What the app keeps of each session's tunnels apart from any view of them, by session key, so that switching to
/// another session and back loses neither a failure the user has not seen nor an action still waiting for its answer
/// (R-14Z7Z, R-97RYH).
///
/// The key is the session's key as the store files it, the full entry-bound reference (R-VQKYV), so two sessions that
/// share a bare id on different host entries keep separate failures (R-B37QE). The map lives in
/// [`session::PerSession`], so a reset drops it with the UI session it belonged to (R-PFA82, R-2N7QS), and a view made
/// after the reset starts with nothing.
#[derive(Default)]
struct SessionTunnels(session::PerSession<HashMap<String, Kept>>);

impl Global for SessionTunnels {}

/// One session's entry in [`SessionTunnels`].
struct Kept {
    /// The session's live tunnel state, which every view made for the session shares ([`Tunnels::for_session`]).
    /// Weak: views keep it alive while they show the session, and after they go only an open or close still in flight
    /// does, as its operation's callback holds it until the reply. A weak handle keeps R-CJBKS's rule intact: the
    /// tunnel warning closes with the view's state (`Subject::of`), and an Allow given before the switch opens nothing
    /// once that state is gone.
    live: WeakEntity<Tunnels>,
    /// Why the last tunnel action failed, a line per failure (Close all's failed tunnels each get one, and a refusal
    /// said while a close ran follows the close's lines, [`Tunnels::end_close`]), until dismissed or the next action
    /// starts. A read, successful or not, leaves these alone (R-14Z7Z). Kept here rather than in [`Tunnels`] because
    /// a reply that arrives after the last view went has nowhere else to stay until the user comes back.
    failures: Vec<Failure>,
}

/// One line of the last tunnel action's failures ([`Kept::failures`]), as [`Tunnels::notice`] draws it.
#[derive(Clone)]
enum Failure {
    /// Keep only the port from the clicked URL. Its path, query and credentials don't belong in a
    /// failure that can outlive the view. Like a close, an open uses the current host name at draw time.
    Open { port: u16, reason: HostSentence },
    /// A busy refusal has no answer from the host.
    Said(HostText),
    /// A tunnel that did not close, and why. Kept as the tunnel rather than as a written line, so the line names the
    /// host by its name when the notice is drawn ([`Tunnels::host`]): a host renamed while the notice shows is renamed
    /// in it too, as everywhere outside host details (R-SD8RV).
    Close {
        listener: Listener,
        reason: HostText,
    },
}

/// Run `change` on `session`'s entry in [`SessionTunnels`] for the current UI session, made with `live` as its live
/// tunnel state if the session has no entry yet (a state made before this UI session, or while the window was inert,
/// writing its first failure). An existing entry's live state is changed only by `change`, which
/// [`Tunnels::for_session`] alone does. Entries whose state is gone and that hold no failure are dropped first, so the
/// map holds only sessions with a view, work in flight or something left to show.
fn keep<R>(
    session: &str,
    live: WeakEntity<Tunnels>,
    cx: &mut App,
    change: impl FnOnce(&mut Kept) -> R,
) -> R {
    cx.update_default_global::<SessionTunnels, _>(|kept, cx| {
        let entries = kept.0.current(cx);
        entries.retain(|_, kept| kept.live.upgrade().is_some() || !kept.failures.is_empty());
        let entry = entries.entry(session.to_owned()).or_insert_with(|| Kept {
            live,
            failures: Vec::new(),
        });
        change(entry)
    })
}

/// The session a tunnel was last opened for outside the terminal: set by [`opened_elsewhere`], observed by every
/// [`Tunnels`]. One value: GPUI merges a global's notifications within one update, so two calls in one update would
/// refresh only the second session's views. Each call comes from its own answer's reply, so none share an update.
struct OpenedElsewhere(String);

/// How long after a tunnel opened elsewhere its session's views read their listing again. The helm answers an approval
/// card's Tunnel and open as soon as the waiting request has the answer, and only then does that request open the tunnel
/// (bind the listener, record it), so the read made on the answer can come too early to list it. The second read
/// catches it; the old app re-read on every change the helm announced, which no pushed collection carries here.
const ELSEWHERE_SETTLE: std::time::Duration = std::time::Duration::from_secs(1);

impl Global for OpenedElsewhere {}

/// A tunnel for `session` was opened outside the terminal (an approval card's Tunnel and open): every view of that
/// session re-reads its listing now and again [`ELSEWHERE_SETTLE`] later, so its pill shows the tunnel. The terminal's
/// own commands re-read by themselves.
pub(crate) fn opened_elsewhere(session: &str, cx: &mut App) {
    cx.set_global(OpenedElsewhere(session.to_owned()));
}

/// Whether a click with `modifiers` held, on `platform`, is the tunnel gesture: Cmd and no other modifier, on a Mac
/// (R-EAST9). Anything else on a remote loopback link opens it on this Mac, as [`Tunnels::destination`]'s hint says a
/// plain click does; Cmd with Shift, Control, Option or fn has other meanings or none.
///
/// It says nothing about whether the link was offered a tunnel, or whether its display was in view at the press:
/// [`Destination::admit_route`] decides those, for every surface.
pub(crate) fn is_open_gesture(modifiers: Modifiers, platform: Platform) -> bool {
    platform == Platform::Mac
        && modifiers.platform
        && !modifiers.control
        && !modifiers.alt
        && !modifiers.shift
        && !modifiers.function
}

/// The port of a link that opens on the loopback of whatever machine follows it, judged by where the link parses to
/// ([`loopback_port`]) rather than by how it is written; `None` for every other link, and for one a click never opens.
/// `plain` is [`web_target`]'s: whether the link is printed text, or a program's hyperlink, which may be written in ways
/// a printed address may not.
pub(crate) fn loopback_link(uri: &str, plain: bool) -> Option<u16> {
    web_target(uri, plain).as_ref().and_then(loopback_port)
}

/// What the session's tunnels tell a terminal or transcript about a web link. Only `Remote` adds words to the
/// disclosure, but the absence of those words alone never authorizes a direct open.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Destination {
    /// An ordinary link, including a loopback address the helm confirmed is local.
    Direct,
    /// A loopback address on a Mac, before the first successful read.
    Unknown,
    /// A remote host's own loopback. The user must see `hint`, which names the host and port, before either click can
    /// open the link.
    Remote {
        hint: HostSentence,
        /// Whether the helm can open the link through a tunnel ([`tunnel_port`]). When it can't, Cmd-click is refused.
        tunnelable: bool,
    },
}

/// Where an admitted click on a web link goes ([`Destination::admit_route`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// Open the parsed address in this Mac's browser.
    Browser,
    /// Hand the link as printed to [`Tunnels::open`].
    Tunnel,
}

/// The refusal of a Cmd-click on a remote loopback link no tunnel can carry. The refused link stays held back until the
/// pointer hovers it again, so the words say how to get to the click that does open it.
pub(crate) const NO_TUNNEL: &str = "Can't open this link through a tunnel. To open it on this Mac instead, move the \
                                    pointer away, hover again and click without ⌘.";

/// The refusal of a click on a web link that no longer leads where it did at an earlier moment of the same gesture: the
/// press of that click, or the first click of a double-click.
pub(crate) const DESTINATION_CHANGED: &str =
    "The link destination changed. Move the pointer away and hover again.";

impl Destination {
    /// Cmd alone asks for a tunnel only where locality makes the distinction. Keep that choice even if no
    /// tunnel can carry the link, so admission can refuse it without falling back to this Mac's browser.
    pub(crate) fn click_route(&self, modifiers: Modifiers, platform: Platform) -> Route {
        if matches!(self, Self::Remote { .. }) && is_open_gesture(modifiers, platform) {
            Route::Tunnel
        } else {
            Route::Browser
        }
    }

    /// The line to add to the hover. A program hyperlink can already have a panel while the read is outstanding.
    pub(crate) fn hint(self) -> Option<HostSentence> {
        match self {
            Self::Remote { hint, .. } => Some(hint),
            Self::Direct | Self::Unknown => None,
        }
    }

    /// Translate a terminal click into a route. `self` and `visibility` are what the press saw,
    /// `current` what is true at the release: a reply after mouse down can invalidate a click, never supply the
    /// disclosure it lacked at the press.
    pub(crate) fn admit(
        &self,
        current: Self,
        visibility: Result<(), super::disclosure::Hidden>,
        modifiers: Modifiers,
        platform: Platform,
    ) -> Result<Route, &'static str> {
        self.admit_route(current, visibility, self.click_route(modifiers, platform))
    }

    /// Check the route the user chose against both the disclosure and the live destination. An explicit
    /// tunnel request stays a tunnel request even if the offer disappears before activation.
    /// Terminals and chat transcripts share this decision so neither can send a Cmd-click
    /// on a remote loopback link to this Mac's browser (R-47Y29).
    pub(crate) fn admit_route(
        &self,
        current: Self,
        visibility: Result<(), super::disclosure::Hidden>,
        route: Route,
    ) -> Result<Route, &'static str> {
        if *self == Self::Unknown {
            return Err(
                "Farhelm couldn't tell whether the session is on this Mac. Move the pointer away and hover again.",
            );
        }
        if *self != current {
            return Err(DESTINATION_CHANGED);
        }
        visibility.map_err(super::disclosure::Hidden::link_words)?;
        match (route, self) {
            (Route::Browser, _)
            | (
                Route::Tunnel,
                Self::Remote {
                    tunnelable: true, ..
                },
            ) => Ok(route),
            (Route::Tunnel, _) => Err(NO_TUNNEL),
        }
    }
}

/// Keep the session's tunnel read in step with the pointer, for a surface whose loopback links' hover depends on it (a
/// terminal's or a direct agent's transcript's tunnel hint): the first time the pointer rests on a loopback link
/// (`loopback`) on a Mac, ask for the tunnels, which is when the hover first depends on them ([`Tunnels::request`]);
/// once it rests on none, re-arm a read that failed, so the next such hover tries again ([`Tunnels::rearm`]) rather
/// than every frame of this one. Either goes out after this frame, since the caller is drawing. Off a Mac nothing is
/// read: no hint is drawn there.
pub(crate) fn follow_loopback_hover(
    tunnels: &Entity<Tunnels>,
    loopback: bool,
    platform: Platform,
    cx: &mut App,
) {
    if platform != Platform::Mac {
        return;
    }
    let tunnels = tunnels.clone();
    if loopback && tunnels.read(cx).unrequested() {
        cx.defer(move |cx| tunnels.update(cx, |tunnels, cx| tunnels.request(cx)));
    } else if !loopback && tunnels.read(cx).retry_wanted() {
        cx.defer(move |cx| tunnels.update(cx, |tunnels, _| tunnels.rearm()));
    }
}

impl Tunnels {
    /// The tunnel state for a view of the session filed under `key`: the session's live state when there is one
    /// (another view of it, or an open or close still in flight after its views went), otherwise a new one, not read
    /// yet, which becomes the live one. Either way its notice shows the failures kept for the session
    /// ([`SessionTunnels`]). Every view of a session gets its tunnels here, so a session has one live state at a time.
    pub(crate) fn for_session(key: &str, cx: &mut App) -> Entity<Self> {
        let live = cx
            .try_global::<SessionTunnels>()
            .and_then(|kept| kept.0.read(cx))
            .and_then(|entries| entries.get(key))
            .and_then(|kept| kept.live.upgrade());
        if let Some(live) = live {
            return live;
        }
        let tunnels = cx.new(|cx| Self::new(key.to_owned(), cx));
        let live = tunnels.downgrade();
        keep(key, live.clone(), cx, |kept| kept.live = live);
        tunnels
    }

    /// The tunnels of `session`, not read yet. Private: only [`Tunnels::for_session`] makes one, so it is registered as
    /// the session's live state and no second state for the session can write over the first's entry.
    fn new(session: String, cx: &mut Context<Self>) -> Self {
        let elsewhere = cx.observe_global::<OpenedElsewhere>(|tunnels: &mut Self, cx| {
            if cx.global::<OpenedElsewhere>().0 == tunnels.session {
                tunnels.refresh(cx);
                let again = cx.weak_entity();
                tunnels.settle = Some(ticker::after(ELSEWHERE_SETTLE, cx, move |cx| {
                    let _ = again.update(cx, |tunnels, cx| tunnels.refresh(cx));
                }));
            }
        });
        Tunnels {
            session,
            snapshot: None,
            revision: 0,
            read_error: None,
            consent_read: None,
            closing: false,
            pill_focus: cx.focus_handle().tab_stop(true),
            list: None,
            requested: false,
            failed: false,
            _elsewhere: elsewhere,
            settle: None,
        }
    }

    /// Whether the listing should be read now, as the store observer asks on every change of the pushed state: a
    /// session on a remote host (`remote`, by the pushed host registry) once, so its pill lists its tunnels as the view
    /// opens; and any listing read before, again, once the shared consent differs from what it was when that read was
    /// sent (withdrawing it closes every tunnel). A read still in flight counts as read, so a consent change during it
    /// sends another. Any read sent, failed or not and whatever sent it, counts as the open-time one: a failure waits
    /// for the next hover of a loopback link ([`Tunnels::rearm`]) rather than going out again on every pushed change.
    pub(crate) fn stale(&self, remote: bool, cx: &App) -> bool {
        match self.consent_read {
            None => remote,
            Some(read) => read != pushed_consent(cx),
        }
    }

    /// Read now, as [`Tunnels::stale`] asked.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.requested = true;
        self.read(cx);
    }

    /// Whether a failed read waits for the pointer to leave the loopback link before it may be sent again.
    pub(crate) fn retry_wanted(&self) -> bool {
        self.failed
    }

    /// Let the next hover of a loopback link read again, after a read failed with nothing to show. Only a hover: the
    /// open-time read stays sent, so a failure is not tried again on every pushed change.
    pub(crate) fn rearm(&mut self) {
        if std::mem::take(&mut self.failed) {
            self.requested = false;
        }
    }

    /// Whether a hover of a loopback link should send a read: none was asked for yet, or the last one failed and
    /// was re-armed.
    pub(crate) fn unrequested(&self) -> bool {
        !self.requested
    }

    /// Send a read, unless one was already asked for: a loopback link is under the pointer and the offer depends on it.
    pub(crate) fn request(&mut self, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.requested, true) {
            self.read(cx);
        }
    }

    /// Put the read failure first. Keep each host name and reason in its own host part so that
    /// right-to-left text in either one can't rearrange the ports or the words around it (R-N9C6S).
    pub(crate) fn notice(&self, cx: &App) -> Vec<HostSentence> {
        let mut lines = Vec::new();
        // A read failure can appear above an existing action failure. Keep each
        // line's identity stable when that happens, including for batched closes.
        if let Some(error) = &self.read_error {
            lines.push(HostSentence::new("terminal-tunnel-read").host(error));
        }
        for failure in self.failures(cx) {
            lines.push(match failure {
                Failure::Said(words) => HostSentence::new("terminal-tunnel-busy").host(words),
                Failure::Open { port, reason } => {
                    // A kept failure can return before either the registry or a listing names the host.
                    let host = self.host(cx);
                    HostSentence::new("terminal-tunnel-open")
                        .text(format!("Couldn't open port {port}"))
                        .when(!host.raw().is_empty(), |line| line.text(" on ").host(&host))
                        .text(": ")
                        .line(&reason.clone().into())
                }
                Failure::Close { listener, reason } => {
                    HostSentence::new(format!("terminal-tunnel-close-error-{}", listener.id))
                        .text(format!(":{} → ", listener.local_port))
                        .host(&self.host(cx))
                        .text(format!(":{}: ", listener.remote_port))
                        .host(reason)
                }
            });
        }
        lines
    }

    /// Put the notice away, both kinds.
    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) {
        let read = self.read_error.take().is_some();
        let actions = !self.failures(cx).is_empty();
        if actions {
            self.set_failures(Vec::new(), cx);
        } else if read {
            cx.notify();
        }
    }

    /// The last action's failures, as kept for the session ([`Kept::failures`]).
    fn failures<'a>(&self, cx: &'a App) -> &'a [Failure] {
        cx.try_global::<SessionTunnels>()
            .and_then(|kept| kept.0.read(cx))
            .and_then(|entries| entries.get(&self.session))
            .map_or(&[], |kept| kept.failures.as_slice())
    }

    /// Replace the last action's failures with `failures`, kept for the session so a view made after this one goes
    /// still shows them, and redraw this state's views.
    fn set_failures(&mut self, failures: Vec<Failure>, cx: &mut Context<Self>) {
        let live = cx.weak_entity();
        keep(&self.session, live, cx, |kept| kept.failures = failures);
        cx.notify();
    }

    /// Replace the last action's failure with one line.
    fn say(&mut self, line: HostText, cx: &mut Context<Self>) {
        self.set_failures(vec![Failure::Said(line)], cx);
    }

    /// Read the session's snapshot. A failed read shows in the notice; the snapshot already held stays.
    fn read(&mut self, cx: &mut Context<Self>) {
        // Recorded before the path is built, so even a read that cannot be sent counts as tried ([`Tunnels::stale`]).
        self.consent_read = Some(pushed_consent(cx));
        let Ok(path) = ApiPath::api(&["sessions", &self.session, "tunnels"]) else {
            return;
        };
        let revision = self.revision;
        let tunnels = cx.weak_entity();
        operations::read::<Snapshot>(
            path,
            "GET /api/sessions/[session]/tunnels",
            cx,
            move |answer, cx| {
                let _ = tunnels.update(cx, |tunnels, cx| {
                    if tunnels.revision != revision {
                        return;
                    }
                    match answer {
                        Ok(snapshot) => {
                            tunnels.snapshot = Some(snapshot);
                            tunnels.read_error = None;
                            tunnels.failed = false;
                        }
                        Err(reason) => {
                            tunnels.read_error = Some(reason);
                            tunnels.failed = tunnels.snapshot.is_none();
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    /// The same decision drives the hover and both clicks on a terminal or transcript link (R-EAST9, R-47Y29). A Mac
    /// needs the helm's answer only for loopback links ([`loopback_link`], which takes the same `uri` and `plain`), and
    /// for all of them, whether or not a tunnel could carry the link: it decides whether opening here is right at all.
    /// A local session gets an explicit negative answer, so it can open those directly. The hint names the host as the
    /// pushed registry does now ([`Tunnels::host`]), so a display drawn after a rename names the new name, and one drawn
    /// before it is drawn again with it: the display compares its hint with this answer each frame.
    pub(crate) fn destination(
        &self,
        uri: &str,
        plain: bool,
        platform: Platform,
        cx: &App,
    ) -> Destination {
        if platform != Platform::Mac {
            return Destination::Direct;
        }
        let Some(port) = loopback_link(uri, plain) else {
            return Destination::Direct;
        };
        let Some(snapshot) = &self.snapshot else {
            return Destination::Unknown;
        };
        if !snapshot.available {
            return Destination::Direct;
        }
        // The helm reads the raw link again and is stricter than the browser, so this asks about the link as written.
        let tunnelable = tunnel_port(uri).is_some();
        let hint = HostSentence::new(HINT_ID)
            .text(format!("This is port {port} on "))
            .host(&self.host(cx))
            .text(if tunnelable {
                ", not on this Mac. ⌘-click to open it through a tunnel. A plain click opens it on this Mac."
            } else {
                ", not on this Mac. Farhelm can't open this link through a tunnel, so ⌘-click won't open it. A plain \
                 click opens it on this Mac."
            });
        Destination::Remote { hint, tunnelable }
    }

    /// Open `url` through a tunnel, as a Cmd-click on its link or a transcript label's Tunnel and open asks: after the
    /// security warning when consent has not been given, otherwise at once. `mark` is the click's, so a warning never
    /// opens after the user moved on. Only called for a link [`Tunnels::destination`] offered a tunnel for, so the helm
    /// already confirmed a remote host.
    ///
    /// The warning is [`ask_consent_about`]'s: a refused consent save shows inside it, not in this state's notice, and
    /// the open is sent only once the save is stored with the warning still up and this state still alive. Until then
    /// nothing has started, so an earlier action's failures stay in the notice: cancelling must not put away a message
    /// the user has not dismissed.
    pub(crate) fn open(
        &mut self,
        url: String,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if consented(cx) {
            self.send_open(url, cx);
            return;
        }
        let tunnels = cx.weak_entity();
        // The warning is about the session's tunnel state: it closes, unanswered, once that state goes, which is when
        // the session's views go unless an open or close still in flight keeps it a while longer. A consent save does
        // not keep it: the save runs on without it, and its success then opens nothing (R-CJBKS).
        let subject = Subject::of(&cx.entity());
        ask_consent_about(Some(subject), mark, window, cx, move |cx| {
            let _ = tunnels.update(cx, |tunnels, cx| tunnels.send_open(url, cx));
        });
    }

    /// Send the open command for `url` on the session's tunnel key; a refusal goes to the notice, a success re-reads.
    /// This is where an open starts, so this is where the last action's failures go (R-G4KWT).
    fn send_open(&mut self, url: String, cx: &mut Context<Self>) {
        let Some(port) = tunnel_port(&url) else {
            return self.say(HostText::from_host(NO_TUNNEL), cx);
        };
        self.set_failures(Vec::new(), cx);
        let Ok(path) = ApiPath::api(&["sessions", &self.session, "tunnels", "open"]) else {
            return;
        };
        let command = Command::new(
            Work::TunnelOpen,
            Method::Post,
            path,
            Some(json!({ "url": url })),
            "POST /api/sessions/[session]/tunnels/open",
        );
        let key = OpKey::tunnels(&self.session);
        self.start(&key, command, port, cx);
    }

    /// Carry the port with this open so that a refusal arriving after a session switch still identifies it.
    /// A command that cannot start because another tunnel action is in flight says so.
    fn start(&mut self, key: &OpKey, command: Command, port: u16, cx: &mut Context<Self>) {
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        self.revision += 1;
        // A strong handle: the command is the session's, not the view's, and the user may choose another session
        // before the helm answers, which drops every view of this one. Holding the state until the reply means a view
        // made for the session meanwhile shares it ([`Tunnels::for_session`]) and a refusal still reaches the kept
        // failures. The operation store owns this handle until the reply arrives or the UI session retires.
        let tunnels = cx.entity();
        let started = operations.update(cx, |operations, cx| {
            operations.start(key, command, cx, move |settled, cx| {
                let outcome = settled.outcome.clone();
                tunnels.update(cx, |tunnels, cx| tunnels.settled(port, outcome, cx));
            })
        });
        match started {
            Ok(()) => {}
            Err(NotStarted::Busy(_)) => self.say(HostText::from_host(BUSY), cx),
            Err(not_started) => tracing::debug!(?not_started, "a tunnel command was not sent"),
        }
    }

    /// Reread the listing after an open, even on refusal. That read leaves the failure up.
    fn settled(&mut self, port: u16, outcome: Outcome, cx: &mut Context<Self>) {
        if let Outcome::Refused(refusal) = outcome {
            self.set_failures(
                vec![Failure::Open {
                    port,
                    reason: match refusal.duplicate_identity {
                        Some(dup) => {
                            host_text::duplicate_identity_sentence("tunnel-open-reason", &dup)
                        }
                        None => HostSentence::new("tunnel-open-reason").host(&refusal.words),
                    },
                }],
                cx,
            );
        }
        self.revision += 1;
        self.read(cx);
        cx.notify();
    }

    // ---- Closing ---------------------------------------------------------------------------------------------------

    /// Close `listeners`, in order, one at a time on the session's tunnel key: each that closes leaves the listing at
    /// once, each that fails stays and gets a line in the notice naming it and the helm's reason, and the listing is
    /// read again once the last has answered (the old app's Close all, which one close is a run of one of). Nothing
    /// starts while closes are already under way.
    fn close(&mut self, listeners: Vec<Listener>, cx: &mut Context<Self>) {
        if self.closing || listeners.is_empty() {
            return;
        }
        self.closing = true;
        self.set_failures(Vec::new(), cx);
        self.close_next(listeners.into(), Vec::new(), cx);
    }

    /// Close the first of `queue`, then go on with the rest; `failures` holds the lines of those that failed so far.
    fn close_next(
        &mut self,
        mut queue: VecDeque<Listener>,
        mut failures: Vec<Failure>,
        cx: &mut Context<Self>,
    ) {
        let Some(listener) = queue.pop_front() else {
            self.closing = false;
            self.end_close(failures, cx);
            self.revision += 1;
            self.read(cx);
            return;
        };
        let line = |reason: &str| Failure::Close {
            listener: listener.clone(),
            reason: HostText::from_host(reason),
        };
        let Some(operations) = session::current_operations(cx) else {
            failures.push(line("not connected to the helm"));
            return self.close_next(queue, failures, cx);
        };
        let Ok(path) = ApiPath::api(&["sessions", &self.session, "tunnels", &listener.id]) else {
            return self.close_next(queue, failures, cx);
        };
        let command = Command::new(
            Work::TunnelClose,
            Method::Delete,
            path,
            None,
            "DELETE /api/sessions/[session]/tunnels/[tunnel]",
        );
        self.revision += 1;
        let key = OpKey::tunnels(&self.session);
        // The batch belongs to the session after its views leave the pane, as an open does ([`Tunnels::start`]): a
        // strong handle, which the operation store owns until the reply arrives or the connection retires.
        let tunnels = cx.entity();
        let closing = listener.clone();
        let started = operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, move |settled, cx| {
                let outcome = settled.outcome.clone();
                tunnels.update(cx, |tunnels, cx| {
                    match outcome {
                        Outcome::Refused(refusal) => failures.push(Failure::Close {
                            listener: closing.clone(),
                            reason: refusal.words,
                        }),
                        Outcome::Done(_) | Outcome::Accepted(_) => tunnels.forget(&closing.id, cx),
                    }
                    tunnels.close_next(queue, failures, cx);
                });
            })
        });
        if let Err(not_started) = started {
            // The run stops here: the key is busy (an open sent from a hover between two closes) or the store was
            // retired, so the rest would fail the same way. Earlier failures went with the callback that never runs;
            // the read after a reset shows what is left.
            let reason = match not_started {
                NotStarted::Busy(_) => BUSY,
                NotStarted::Retired | NotStarted::Path(_) => "not connected to the helm",
            };
            self.closing = false;
            self.end_close(vec![line(reason)], cx);
        }
    }

    /// End a close run with `batch`, the run's own failure lines, keeping any failure said while it ran.
    ///
    /// [`Tunnels::close`] cleared the kept failures as the run started, and the run collects its own lines apart from
    /// them, so whatever is kept now was said during the run and not dismissed: a Cmd-click refused as busy (no gesture
    /// checks for a close under way), also one sent once its warning's consent was stored. Replacing them with the
    /// run's lines would put that refusal away, before it was ever drawn if the run ended before the next paint, though
    /// nothing newer started (R-14Z7Z, R-97RYH). So the run's lines come first, as the run started before anything it
    /// overlapped, and the kept ones after them; all stay until dismissed or the next open or close starts.
    fn end_close(&mut self, mut batch: Vec<Failure>, cx: &mut Context<Self>) {
        batch.extend(self.failures(cx).iter().cloned());
        self.set_failures(batch, cx);
    }

    /// Drop tunnel `id` from the listing, as its close succeeded, ahead of the read that confirms it, and redraw: its
    /// row leaves the list at once.
    fn forget(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(snapshot) = &mut self.snapshot {
            snapshot.tunnels.retain(|listener| listener.id != id);
        }
        cx.notify();
    }

    /// The open listeners, when the listing has been read; empty otherwise.
    fn listeners(&self) -> &[Listener] {
        self.snapshot
            .as_ref()
            .map_or(&[], |snapshot| snapshot.tunnels.as_slice())
    }

    /// The session's host's name as host text, for the hint, the pill, the list and the notice: the pushed registry's
    /// name for it now ([`session_host_name`]), so a rename shows at once in every view that draws it (R-SD8RV); the
    /// name the last listing carried while the registry does not list the session's host; empty before any listing.
    ///
    /// Read from the store each time rather than kept (R-H800G). Drawing is what needs it, and a view that reads the
    /// store while it draws is redrawn when the store changes (R-NY4Y2), so a rename needs no observer of its own
    /// here.
    fn host(&self, cx: &App) -> HostText {
        session_host_name(&self.session, cx).unwrap_or_else(|| {
            HostText::from_host(
                self.snapshot
                    .as_ref()
                    .map_or("", |snapshot| snapshot.host_name.as_str()),
            )
        })
    }

    // ---- The list ------------------------------------------------------------------------------------------------

    /// The pill was pressed: open the list below it, or close it if it is open.
    fn toggle_list(&mut self, anchor: Anchor, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.list.filter(|list| layers::is_open(*list, window, cx)) {
            layers::close(open, window, cx);
            self.list = None;
            cx.notify();
            return;
        }
        let mark = Mark::take(cx);
        let start = cx.focus_handle().tab_stop(true);
        let tunnels = cx.weak_entity();
        let view = cx.new(|_| TunnelList {
            tunnels,
            start: start.clone(),
        });
        self.list = layers::open_popover(
            Popover::menu(view, cx.focus_handle(), anchor, start)
                // Naming the pill gives the list its place in the page's Tab order, right after the pill. Escape
                // still returns focus to where it was before the list opened (R-Z7T07): the pill only if it held focus
                // then, or holds it now, after a Shift+Tab out of the list.
                .returns_to(focus::ReturnTo::Control(self.pill_focus.clone()))
                // R-Z7T07: "Tab moves through its controls, and leaving the list closes it without reclaiming focus",
                // where a menu would hold Tab.
                .tab_through(),
            &mark,
            window,
            cx,
        );
        cx.notify();
    }
}

/// Whether the helm's shared preference says the user accepted the tunnel warning. Only `true` counts; unset is not
/// consent. Read from the pushed preferences at the moment of the click (an approval card's Tunnel and open reads it
/// too).
pub(crate) fn consented(cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .is_some_and(|preferences| preferences.tunnel_consent == Some(true))
    })
}

/// The shared consent as pushed: `Some(true)` only once the warning was accepted, `None` while unset.
fn pushed_consent(cx: &App) -> Option<bool> {
    session::current_store(cx).and_then(|store| {
        store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .and_then(|preferences| preferences.tunnel_consent)
    })
}

/// Whether `session`'s host is remote by the pushed state: the session's row names its host, and the registry says it
/// is not the helm's own machine. False while either is not known.
pub(crate) fn session_is_remote(session: &str, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        let collections = store.read(cx).collections();
        collections
            .get::<SessionRow>(session)
            .and_then(|row| collections.get::<HostView>(&HostView::key(row.host)))
            .is_some_and(|host| !host.is_local())
    })
}

/// `session`'s host's display name by the pushed state ([`identity::display_name`]): the session's row names its host
/// entry by the registry's id for it, and the registry names that entry, so a rename or a new alias shows as soon as
/// the helm pushes it. Never looked up by a name (R-G048R). `None` while the session or its host is not listed.
///
/// `session` is the session's key as the store files it, the full entry-bound reference (R-VQKYV), as for
/// [`session_is_remote`].
pub(crate) fn session_host_name(session: &str, cx: &App) -> Option<HostText> {
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let row = collections.get::<SessionRow>(session)?;
    collections
        .get::<HostView>(&HostView::key(row.host))
        .map(identity::display_name)
}

/// Save the shared consent (`PUT /api/preferences`, `tunnel_consent: true`) on the preferences key, and tell `done`
/// whether it was stored. `done` is called exactly once on every path, with a "Not saved:" reason when nothing was
/// stored: the helm's refusal, another preferences save still in flight, or a save that could not be sent at all (no
/// UI session, a store a reset retired, a request that does not build). The warning waiting on it is fallible, and an
/// attempt nothing settles would leave it frozen until its subject goes or a reset closes it. A reset normally closes
/// the warning before any of the unsent cases can be reached, and settling an attempt whose question is gone does
/// nothing, so reporting them costs nothing and does not rest on that order.
///
/// The save is the operation store's, not the warning's: it runs to its reply even if the warning that asked it has
/// closed meanwhile, and the preferences key stays claimed until then (R-CJBKS).
fn save_consent(cx: &mut App, done: impl FnOnce(Result<(), HostText>, &mut App) + 'static) {
    let Some(operations) = session::current_operations(cx) else {
        done(Err(not_saved(None)), cx);
        return;
    };
    let command = match crate::settings::preference_command(json!({ "tunnel_consent": true })) {
        Ok(command) => command,
        // The route is a constant, so this is a bug report.
        Err(error) => {
            tracing::debug!(?error, "tunnel consent save not built");
            done(Err(not_saved(Some(&NotStarted::Path(error)))), cx);
            return;
        }
    };
    // The completion is handed over to whichever of the two paths runs: the reply, or the refusal to start.
    let done = std::rc::Rc::new(std::cell::RefCell::new(Some(done)));
    let on_reply = done.clone();
    let started = operations.update(cx, |operations, cx| {
        operations.start(&OpKey::preferences(), command, cx, move |settled, cx| {
            let result = match &settled.outcome {
                Outcome::Refused(refusal) => Err(refusal.words.clone()),
                Outcome::Done(_) | Outcome::Accepted(_) => Ok(()),
            };
            if let Some(done) = on_reply.borrow_mut().take() {
                done(result, cx);
            }
        })
    });
    // Another preferences save in flight (an earlier Allow, or a Settings change), a retired store or an unbuildable
    // path: each is said rather than nothing.
    if let Err(not_started) = started {
        tracing::debug!(?not_started, "tunnel consent was not saved");
        if let Some(done) = done.borrow_mut().take() {
            done(Err(not_saved(Some(&not_started))), cx);
        }
    }
}

/// Why a consent save was not sent, after a save's lead-in, in the words Settings' custom agent editor gives the same
/// cases; a busy key gets the store's shared reason, as every save the store refuses as busy words it (R-NFHE1). `None`
/// is no UI session at all.
fn not_saved(not_started: Option<&NotStarted>) -> HostText {
    let reason = match not_started {
        Some(NotStarted::Busy(_)) => NotStarted::BUSY_REASON,
        Some(NotStarted::Retired) => "connection reset. Try again.",
        Some(NotStarted::Path(_)) => "couldn't send the request.",
        None => "Farhelm is disconnected from the helm. Try again after it reconnects.",
    };
    HostText::from_host(format!("Not saved: {reason}"))
}

/// Settings' way into the tunnel warning, for its switch (R-Z0J91: tunnels stay off "until they accept the warning"):
/// ask the warning now, unless the user moved on since `mark`; its Allow saves the shared consent, and a refusal shows
/// inside the warning ([`ask_consent_about`]). Nothing follows a stored save here: the helm pushes the stored consent
/// before it answers (R-6XCCZ), and the switch follows the push. Cancel, Escape and closing the question save nothing.
/// Focus returns to what held it when the question opened (the switch). Turning tunnels off needs no warning and is
/// Settings' own save.
pub(crate) fn ask_consent(mark: &Mark, window: &mut Window, cx: &mut App) -> Option<LayerId> {
    ask_consent_about(None, mark, window, cx, |_| {})
}

/// The tunnel warning every opener asks (a Cmd-click through [`Tunnels::open`], Settings through [`ask_consent`], an
/// approval card's Tunnel and open), as one fallible centered question (R-GYPW2, R-VMEW7, R-X70QV): Allow saves the
/// shared consent ([`save_consent`]) and keeps the warning up, every answer frozen, until the save answers. A refusal,
/// the helm's or the store's busy line while another preferences save is out, shows inside the warning and arms its
/// answers again, so Allow can be pressed again; nothing retries by itself (R-9VCZC). A stored save closes the warning
/// and then runs `stored`, the opener's follow-up, at most once.
///
/// `subject`, when given, closes the warning when it goes (a card's request, the Cmd-click's tunnel state), as the old
/// app retired a card's warning when its card vanished, so an Allow can never save consent for a request that no
/// longer waits. A reset closes it too. Either close may come while the save is out: the save still runs to its
/// answer, under the preferences key while the UI session lasts (R-CJBKS), but `stored` does not run, even when that
/// answer is a success, since the user's Allow was for a warning that is gone (R-PT006). That is checked here, on the
/// warning's own layer, rather than left to each follow-up's own source check.
///
/// Focus starts on Cancel (R-4PAGG). A warning opened from a card follows the safe return rules
/// in R-EN4P4 when the previous control could lose work. The box is drawn above the
/// approval cards (R-4PRNS), so the card that asked cannot cover it.
pub(crate) fn ask_consent_about(
    subject: Option<Subject>,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
    stored: impl FnOnce(&mut App) + 'static,
) -> Option<LayerId> {
    // Both are shared with every Allow, as a refused save's retry runs the answer's action again with a new attempt:
    // the warning's layer, known once it opens, and the follow-up, taken by the one save that succeeds.
    let layer: Rc<Cell<Option<LayerId>>> = Rc::default();
    let stored = Rc::new(Cell::new(Some(stored)));
    let asked = Rc::clone(&layer);
    let warning = prompt::ask_fallible(
        consent_question(),
        subject,
        mark,
        move |(), attempt, window, cx| {
            let (layer, stored, handle) = (
                Rc::clone(&asked),
                Rc::clone(&stored),
                window.window_handle(),
            );
            save_consent(cx, move |saved, cx| match saved {
                Ok(()) => {
                    // Asked before the attempt settles, since its success closes the warning: still up here means it
                    // is this answer that closes it.
                    let up = layer.get().is_some_and(|layer| {
                        handle
                            .update(cx, |_, window, cx| layers::is_open(layer, window, cx))
                            .unwrap_or(false)
                    });
                    attempt.succeeded(cx);
                    if up && let Some(stored) = stored.take() {
                        stored(cx);
                    }
                }
                Err(reason) => attempt.failed(refusal_line(&reason), cx),
            });
        },
        window,
        cx,
    );
    if let Some(warning) = warning {
        layer.set(Some(warning));
        layers::above_approval_region(warning, window, cx);
    }
    warning
}

/// The element id of a refused consent save's line inside the warning, which tests find it by.
pub(crate) const CONSENT_REFUSAL_ID: &str = "tunnel-consent-refused";

/// What the warning shows when its consent save is refused: `reason` as it came, the helm's words or the store's busy
/// line, with no words of the app's before them, as the old notice and Settings' switch showed it.
fn refusal_line(reason: &HostText) -> HostSentence {
    HostSentence::new(CONSENT_REFUSAL_ID).host(reason)
}

/// The security warning asked before the first tunnel opens: R-NM54E's
/// consequences in the old dialog's words. The old dialog's third paragraph, about links from other
/// `127.0.0.1` pages into the standalone helm, is left out: it was about the browser interface, which is gone. Focus
/// starts on Cancel, since Allow widens what a remote page can do on this Mac. Shift-Tab reaches the warning's
/// text so a keyboard user can scroll it even when the dialog can only show the first few lines.
pub(crate) fn consent_question() -> Question<()> {
    let allow = Answer::new(
        "Allow tunnels",
        HoverHelp::tooltip(
            "Allow tunnels from remote sessions. You can turn them off anytime in Settings.",
        ),
        Tier::Primary,
    );
    // A plain string paints the words but gives GPUI no accessibility node, so a sentence gives each paragraph its own
    // label. The summary comes first, above the scroll stop.
    let paragraph = |id: &'static str, words: &'static str| HostSentence::new(id).text(words);
    Question::new("Allow tunnels from remote sessions?", allow, ())
        .summary(paragraph(
            "tunnel-trust",
            "Tunneled pages run as local sites on this Mac",
        ))
        .line(paragraph(
            "tunnel-cookies",
            "A remote page opened through a tunnel runs at 127.0.0.1 on this Mac. It can read cookies set by other \
             services on 127.0.0.1, because browsers share cookies across ports.",
        ))
        .line(paragraph(
            "tunnel-local-access",
            "Your browser treats it as a local page, so its private-network checks do not apply. Any program on this \
             Mac can connect to an open tunnel.",
        ))
        .line(paragraph(
            "tunnel-revocation",
            "Allow this only for remote pages you trust. You can turn tunnels off in Settings, which closes every open \
             tunnel.",
        ))
        .scroll_stop("Tunnel risks")
        .starts_on_cancel()
        // R-K8WN2 lists the warning among the dialogs whose empty space keeps focus on the control in use, and a
        // fallible answer needs the rule (R-X70QV): a click there during the save leaves focus on the busy Allow.
        .keeps_focus_on_empty_click()
}

/// Every opener must expose the complete warning before the answers. A title and two working buttons alone let a
/// screen reader user grant consent without hearing what access it gives a remote page.
///
/// GPUI's test platform has no native accessibility adapter. The frame records the AccessKit fields from the same
/// elements in prepaint order. Count only nodes with both an id and a role, as GPUI does for the platform tree,
/// and only inside this dialog, since Settings or a card can still be on screen behind it.
#[cfg(test)]
pub(crate) fn assert_accessible_warning(cx: &mut gpui::VisualTestContext) {
    let nodes = crate::test_support::frame(cx);
    let Some(dialog) = nodes.iter().position(|node| {
        node.element_id.as_deref() == Some("prompt")
            && node.role == Some(Role::Dialog)
            && node.label.as_deref() == Some("Allow tunnels from remote sessions?")
    }) else {
        panic!("missing the named tunnel warning dialog");
    };
    let mut contents = nodes.iter().filter(|node| {
        node.element_id.is_some()
            && node.role.is_some()
            && std::iter::successors(node.parent, |&parent| nodes[parent].parent)
                .any(|ancestor| ancestor == dialog)
    });
    for (id, role, text) in [
        (
            "tunnel-trust",
            Role::Label,
            "Tunneled pages run as local sites on this Mac",
        ),
        ("prompt-body-stop", Role::Region, "Tunnel risks"),
        (
            "tunnel-cookies",
            Role::Label,
            "A remote page opened through a tunnel runs at 127.0.0.1 on this Mac. It can read cookies set by other \
             services on 127.0.0.1, because browsers share cookies across ports.",
        ),
        (
            "tunnel-local-access",
            Role::Label,
            "Your browser treats it as a local page, so its private-network checks do not apply. Any program on this \
             Mac can connect to an open tunnel.",
        ),
        (
            "tunnel-revocation",
            Role::Label,
            "Allow this only for remote pages you trust. You can turn tunnels off in Settings, which closes every open \
             tunnel.",
        ),
        ("prompt-cancel", Role::Button, "Cancel"),
        ("prompt-confirm", Role::Button, "Allow tunnels"),
    ] {
        let Some(node) = contents.next() else {
            panic!("missing {id} in the warning");
        };
        assert_eq!(node.element_id.as_deref(), Some(id), "reading order");
        assert_eq!(node.role, Some(role), "{id}");
        assert_eq!(node.label.as_deref(), Some(text), "{id}");
        if role == Role::Label {
            assert_eq!(node.value.as_deref(), Some(text), "{id}");
        }
    }
}

/// The notice, for the terminal to draw under the top row, while the list is closed. While the list is open the notice
/// is drawn inside it, under its heading, where the list would otherwise cover it (the old app's rule).
pub(crate) fn notice_line(
    tunnels: &Entity<Tunnels>,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let open = tunnels
        .read(cx)
        .list
        .is_some_and(|list| layers::is_open(list, window, cx));
    if open {
        return None;
    }
    notice_element(tunnels, HoverHelp::below, cx)
}

/// The notice of the last failures: a line per failure, then Dismiss. An alert, since it reports the failure of
/// something the user just did. The terminal banner and the tunnels panel place Dismiss help with their own controls.
fn notice_element(
    tunnels: &Entity<Tunnels>,
    place_help: fn(HoverHelp) -> HoverHelp,
    cx: &App,
) -> Option<AnyElement> {
    let sentences = tunnels.read(cx).notice(cx);
    if sentences.is_empty() {
        return None;
    }
    let name: Vec<String> = sentences
        .iter()
        .map(|sentence| sentence.accessible_name().to_string())
        .collect();
    let palette = theme::palette(cx);
    let weak = tunnels.downgrade();
    Some(
        div()
            .id(NOTICE_ID)
            .debug_selector(|| NOTICE_ID.into())
            .role(Role::Alert)
            .aria_label(name.join("\n"))
            // Nothing under the notice (the terminal's text, a link in it) takes a press or a hover through it.
            .occlude()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(10.))
            .px(px(10.))
            .py(px(8.))
            .bg(theme::color(palette.danger_bg_dim))
            .border_1()
            .border_l_3()
            .border_color(theme::color(palette.danger))
            .rounded(px(3.))
            .text_color(theme::color(palette.fg_0))
            .text_size(theme::metrics::TEXT_SM)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .children(sentences),
            )
            .child(
                Button::new(
                    "terminal-tunnel-notice-dismiss",
                    "Dismiss",
                    place_help(HoverHelp::tooltip("Dismiss this message")),
                    Role::Button,
                )
                .on_click(move |_, _, cx| {
                    let _ = weak.update(cx, |tunnels, cx| tunnels.dismiss(cx));
                }),
            )
            .into_any_element(),
    )
}

// ---- The pill -------------------------------------------------------------------------------------------------------

/// The pill's widest (`.session-tunnel-pill`'s `max-width: 280px`): past it the host's name is cut short.
const PILL_MAX_WIDTH: f32 = 280.;

/// The pill's narrowest while it shows a mapping (`min-width: 154px`), so both ports stay readable beside a cut host.
const PILL_MIN_WIDTH: f32 = 154.;

/// The pill's glyphs' side (`.session-tunnel-toggle svg`: 12 pixels).
const PILL_GLYPH: f32 = 12.;

/// The open-tunnels pill as [`pill`] builds it, with the narrowest it is built to shrink to. The top row's fit leaves
/// the pill that width beside the tab strip and takes it from here rather than measuring the pill, so one value sets
/// both the pill's style and the room the row keeps for it.
pub(crate) struct TunnelPill {
    pub(crate) element: AnyElement,
    /// The pill's minimum width: [`PILL_MIN_WIDTH`] while it shows one tunnel's mapping, and `None` for a count, which
    /// has no width to give up without cutting its words.
    pub(crate) shrink_floor: Option<Pixels>,
}

/// The pill for the session's open tunnels, for the top row's left region: `None` while there are none (R-SGXW9: "No
/// pill appears when no listeners remain"). One tunnel shows its mapping, the host cut short before either port;
/// several show their count. Its hover help and accessible name carry the mapping in full. Pressing it opens or closes
/// the list. A button, so its presses stay its own inside the Mac's title band.
pub(crate) fn pill(
    tunnels: &Entity<Tunnels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<TunnelPill> {
    let state = tunnels.read(cx);
    let listeners = state.listeners();
    if listeners.is_empty() {
        return None;
    }
    let shrink_floor = (listeners.len() == 1).then_some(px(PILL_MIN_WIDTH));
    let host = state.host(cx);
    let open = state
        .list
        .is_some_and(|list| layers::is_open(list, window, cx));
    let focus = state.pill_focus.clone();
    let palette = theme::palette(cx);
    let ink = theme::color(if open {
        palette.on_fill
    } else {
        palette.tunnel_fg
    });
    let glyph = |icon: Icon| {
        svg()
            .path(icon.path())
            .size(px(PILL_GLYPH))
            .flex_none()
            .text_color(ink)
    };
    let (label, help, text) = match listeners {
        [one] => {
            let sentence = HostSentence::new("session-tunnel-pill-help")
                .text(format!(
                    "Open tunnels from this Mac: :{} → ",
                    one.local_port
                ))
                .host(&host)
                .text(format!(":{}", one.remote_port));
            let mapping = div()
                .flex()
                .flex_row()
                .min_w_0()
                .child(div().flex_none().child(format!(":{} → ", one.local_port)))
                .child(
                    host_text::element(&host)
                        .min_w(px(2. * 7.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap(),
                )
                .child(div().flex_none().child(format!(":{}", one.remote_port)));
            (
                sentence.accessible_name(),
                HoverHelp::sentence(sentence),
                mapping.into_any_element(),
            )
        }
        several => {
            let words = format!("{} open tunnels from this Mac", several.len());
            let count = div()
                .whitespace_nowrap()
                .child(format!("{} tunnels", several.len()));
            (
                words.clone().into(),
                HoverHelp::tooltip(words),
                count.into_any_element(),
            )
        }
    };
    // An open or close in flight can keep the old list alive past its view. Its anchor belongs to the session whose
    // tunnels it shows.
    let anchor = Anchor::for_element(format!("{PILL_ANCHOR}-{}", state.session), window, cx);
    let toggled = anchor.clone();
    let owner = tunnels.downgrade();
    let content = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(3.))
        .min_w_0()
        .font_family(TERMINAL_FONT)
        .child(glyph(Icon::Tunnel))
        .child(text)
        .child(glyph(Icon::ChevronDown));
    let button = Button::new(PILL_ID, label, help.below(), Role::Button)
        .tier(Tier::Tunnel)
        .content(content)
        .expanded(open)
        .focus(&focus)
        .on_click(move |_, window, cx| {
            let anchor = toggled.clone();
            let _ = owner.update(cx, |tunnels, cx| tunnels.toggle_list(anchor, window, cx));
        });
    // It gives up width before the row's actions do (`flex: 0 1 auto`), down to the width that keeps a mapping's ports
    // readable, or to nothing for a count: the host's name is what gets cut short.
    let element = div()
        .relative()
        .flex_shrink(1.)
        .min_w_0()
        .max_w(px(PILL_MAX_WIDTH))
        .when_some(shrink_floor, |pill, floor| pill.min_w(floor))
        .child(button)
        .child(anchor.track())
        .into_any_element();
    Some(TunnelPill {
        element,
        shrink_floor,
    })
}

// ---- The list -------------------------------------------------------------------------------------------------------

/// The open-tunnels list below the pill (`.session-tunnel-panel`, a `.host-row-menu-panel`): its heading, a row per
/// tunnel with its mapping and a close button, and Close all. It reads the session's [`Tunnels`] as it draws, so a
/// close that succeeds takes its row away at once. While closes run, the close buttons and Close all do nothing and
/// Close all reads "Closing…".
pub(crate) struct TunnelList {
    tunnels: WeakEntity<Tunnels>,
    /// Close all's handle, where focus starts.
    start: FocusHandle,
}

/// The list's width (`width: 320px`), never wider than the window less 16 pixels.
const LIST_WIDTH: f32 = 320.;

impl Render for TunnelList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let Some(tunnels) = self.tunnels.upgrade() else {
            return div().into_any_element();
        };
        let state = tunnels.read(cx);
        let host = state.host(cx);
        let closing = state.closing;
        let listeners = state.listeners().to_vec();
        let heading = div()
            .px(px(11.))
            .pt(px(6.))
            .pb(px(8.))
            .mb(px(4.))
            .border_b_1()
            .border_color(theme::color(palette.border_dim))
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::color(palette.fg_0))
                    .child("Tunnels from this Mac"),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::color(palette.fg_1))
                    .child("Open tunnels pause while the host is offline and work again when it returns"),
            );
        let rows = listeners.iter().map(|listener| {
            let sentence = HostSentence::new(format!("session-tunnel-mapping-{}", listener.id))
                .text(format!(":{} → ", listener.local_port))
                .host(&host)
                .text(format!(":{}", listener.remote_port));
            let owner = self.tunnels.clone();
            let closed = listener.clone();
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .px(px(7.))
                .py(px(5.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_family(TERMINAL_FONT)
                        .text_size(px(11.))
                        .text_color(theme::color(palette.fg_0))
                        .child(sentence),
                )
                .child(
                    IconButton::new(
                        format!("{CLOSE_ID_PREFIX}{}", listener.id),
                        Icon::Close,
                        format!(
                            "Close tunnel from local port {} to remote port {}",
                            listener.local_port, listener.remote_port
                        ),
                        HoverHelp::tooltip("Close tunnel").beside_menu(),
                        Role::Button,
                    )
                    .busy(closing)
                    .on_click(move |_, _, cx| {
                        let closed = closed.clone();
                        let _ = owner.update(cx, |tunnels, cx| tunnels.close(vec![closed], cx));
                    }),
                )
        });
        let owner = self.tunnels.clone();
        let all = listeners.clone();
        let close_all = MenuItem::new(
            CLOSE_ALL_ID,
            Icon::Close,
            if closing { "Closing…" } else { "Close all" },
            HoverHelp::tooltip("Close all open tunnels").beside_menu(),
            // A button drawn as a menu command, as the old one was: the list is a group, not a menu.
            Role::Button,
        )
        .disabled(closing)
        .focus(&self.start)
        .on_click(move |_, _, cx| {
            let all = all.clone();
            let _ = owner.update(cx, |tunnels, cx| tunnels.close(all, cx));
        });
        layers::surface(cx)
            .id(LIST_ID)
            .debug_selector(|| LIST_ID.into())
            .role(Role::Group)
            .aria_label("Open tunnels from this Mac")
            .w(px(LIST_WIDTH).min(window.viewport_size().width - px(16.)))
            .max_h(window.viewport_size().height - px(88.))
            .overflow_y_scroll()
            .py(px(4.))
            .shadow(layers::menu_shadow(palette))
            .child(heading)
            .children(
                notice_element(&tunnels, HoverHelp::beside_menu, cx)
                    .map(|notice| div().mx(px(7.)).mb(px(4.)).child(notice)),
            )
            .children(rows)
            .child(
                div()
                    .h(px(1.))
                    .mx(px(10.))
                    .my(px(4.))
                    .bg(theme::color(palette.border_dim)),
            )
            .child(close_all)
            .into_any_element()
    }
}
