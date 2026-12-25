# The reconnect card never shows why the host refuses to open a session's terminal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the host's Farhelm service can no longer read the program that holds a session's terminal, it answers each attempt
with the reason, and says that it will not work until the service restarts. The app discards that explanation. The user
sees only that it will reconnect automatically when back online, as if the network were at fault, and Reconnect now
changes nothing.

## Details

Bucket: `other`. Nothing is lost and the retries are right; the message misdirects the user in a rare state.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The rules require retrying and fix the card's title but do not say the reason may be
withheld. The filter may match (a lost diagnostic in a rare state), but the state lasts until the host's service
restarts, so its exclusion for states that need a restart may apply. (crates/farhelm-helm-client/CONTRACT.md R-NVPBC;
CONTRACT/session-view.md R-48MNQ; review_feedback_queue/FILTER.md, "Rare, self-correcting glitches and imprecise
diagnostics")

Location: `crates/farhelm-helm-client/src/terminal.rs:880`.

`host_attach_refusal` (`crates/farhelm-supervisor/src/service/handlers.rs:1709-1726`) refuses such an attach as
Unavailable with one of two texts; the lasting one ends 'and will not be until the supervisor restarts'. The helm turns
it into a Detached notice with code `other` carrying that text, and sets `tab_unavailable` only for a shell tab
(`crates/farhelm-helm/src/terminal.rs`, `refused_attach_notice`). For the agent's own terminal the client therefore
takes the reattach arm, logs the reason at debug and ends the attempt as Dropped { attached: false }
(`terminal.rs:879-882`); `StreamState::Reconnecting` carries only the ladder status, so no caller can show the reason.
The card's words are fixed (`crates/gui/farhelm-gui/src/terminal/chrome.rs:55`, `RECONNECT_EXPLANATION`, and :214,
`reconnect_line`). A shell tab in the same state gets the reason in `StreamState::Detached` and waits for Reconnect, so
the client treats the same refusal two ways. The session is not marked `terminal_missing`
(`crates/farhelm-supervisor/src/service/core/CONTRACT.md`, R-NMG3V: an unreadable terminal keeps it clear), so no
recovery card replaces this one, and an unsettled session's Unknown status draws neither an ended glyph nor a live mark
on its row (`crates/gui/farhelm-gui/src/session_list/status.rs`, `EndedGlyph::of` and the live match). A directly
integrated agent's Unavailable refusals (its link's reason, R-ZE9PQ) are lost the same way.

In the protocol, the reason is already there at every hop, so showing it needs no protocol change. The supervisor's
refusal is an Error reply of kind Unavailable with the text as its message; the helm copies that text into
`TerminalServerMessage::Detached`.reason (`crates/farhelm-proto/src/terminal_socket.rs:42-52`, whose comment says 'The
reason is for display'); the client parses it. It is lost only between the client's detach arm and
`StreamState::Reconnecting`. What the message lacks for the agent's terminal is a flag telling a lasting refusal from a
passing one: code is `other` and `tab_unavailable` is false by rule (R-2VD3M,
`crates/farhelm-proto/src/gui_api/CONTRACT.md`), so an app could show the text but not decide from it.

Reach: reasons that will not pass are another protocol version, snapshot format or tag, or an unreadable launch record
(R-HVSQB), or another process on the host's socket.

Verify by following the refusal text through those files.

Fix: carry the last refusal reason in the reconnect status and show it on the card, keeping the retries, which do
recover once the service restarts. No test asserts what happens to the reason: the detach-code tests check only that the
stream reattaches.

For a directly integrated agent, nothing else in its view names the cause either (from reading the view, not observed).
For an ordinary terminal, and for the rest of the window, that was not checked.

Confidence: likely. The path the text takes is confirmed from source; unverified are how often a real install reaches a
lasting reason, and whether some other notice in the window names the cause.

Possible cover: R-NVPBC (`crates/farhelm-helm-client/CONTRACT.md`) requires reattaching after `other`, and R-48MNQ
(`CONTRACT/session-view.md`) fixes the card's title and forbids a red banner for 'recoverable drops'; neither says the
reason may be withheld.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this for directly integrated
agents (source analysis only).

For such an agent some refusals are final: its saved state was written by a newer Farhelm or can't be read, or the
process at its socket can't be used. The supervisor then stops trying
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, the `Ended::Unusable` arm of `run`, about lines 3700-3725) and
refuses each attach with 'the agent's host cannot be read (…)', leaving out the 'attach again shortly' that a passing
refusal gets (`unserved_link`, `runtime.rs:3535-3558`). The app still shows the 'Session unavailable' card with
'reconnecting' and promises to reconnect by itself, and the session's row shows no words for its unknown status. The
user checks the network and presses Reconnect now, and neither can help.

Showing the refusal's text on the card, as `plans/queue/hosts-reconnect-with-reasons.md` plans, leaves two things. The
text names a cause but no way out. Stop, Restart and Delete already word one for the same states: 'update Farhelm on
this host to use it, or delete the session' (`stopped_direct_refusal`,
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:682-742`). And beside a final reason the card would go on
promising an automatic reconnect. The refusal could carry the same remedy, and the promise could be left out when the
reason is final; that second part needs a flag, as the paragraph on the protocol above says.

A passing refusal that the user can fix, a socket folder with unsafe permissions, loses its reason the same way
(`socket_dir_reason`, `runtime.rs`, about line 3643). Showing the text is enough there.

Confidence: confirmed from source for what is shown once the state is reached; how often users reach it is not known.
This is about the promise and the missing remedy, and does not change the suggested bucket, `other`.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds three things that the recorded
outcome and its plan (`plans/queue/hosts-reconnect-with-reasons.md`, PR 6) leave open.

First, a terminal that was already attached loses its reason in the same way. The client logs the reason of any detach
that doesn't stop it and drops it (`crates/farhelm-helm-client/src/terminal.rs:880-883`), while the plan carries a
reason only "when the attempt never attached". One such reason matters to someone who was typing: the supervisor says
that the connection to the terminal ended before it confirmed the input, "so some of it may be lost"
(`crates/farhelm-supervisor/src/service/grid_stream.rs`, about line 1300). The user never sees that, and the reconnected
terminal gives no hint that a line may be missing.

Second, the card's own words stay false for lasting reasons. It says "It will reconnect automatically once the
connection is back" (`crates/gui/farhelm-gui/src/terminal/chrome.rs:52-56`) and "it will reconnect automatically when
back online" (about line 230), while the host is connected and other sessions on it work. The supervisor distinguishes
reasons that can pass from those that won't until it restarts (`may_pass`,
`crates/farhelm-supervisor/src/hosts/terminal.rs:633`; `host_attach_refusal`,
`crates/farhelm-supervisor/src/service/handlers.rs:1732`). An extra line below a promise that contradicts it leaves the
user to pick. The heading and the explanation should change when the host refused, and stop promising when the reason is
lasting.

Third, the user isn't told the way out. In this state the session's row keeps its old status and Stop and Restart are
refused, while Delete with no tabs open can work (R-NNGTQ). One cause that passes needs the user to act: changed
permissions on Farhelm's private folder of terminals. The refusal names the folder and the mode it needs, and the attach
is retried, so showing that text is enough to fix it. R-YP71A asks a message like this to say what can help.

A directly integrated agent's chat has the same gap (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, about
lines 3533-3556). The wording of the reasons themselves needs work before they are shown and is a separate finding of
the same review, about messages for a terminal that can't be read. R-48MNQ describes this card for a dropped stream
between the window and its helm, which this isn't.

Confidence: confirmed from source, not reproduced. Suggested bucket: `high`, against the recorded `other`. The causes
are uncommon, but the user is left with a session that looks broken for good, false information and a hidden warning
about lost typing.

Seven reviewers reported this defect independently. The session's row shows neither a status nor a reason in this state
(`crates/farhelm-supervisor/src/service/status.rs:334`; `crates/gui/farhelm-gui/src/session_list/status.rs:416-419`), so
the card is the only place where a user can learn what is wrong before trying an action. An unreachable host has a card
of its own, so this one shows only while the helm can reach the host.

The host's sentences say "this terminal's host could not be adopted yet" and "this terminal's host cannot be read".
There, "host" means the small process that holds the terminal, and a user reads it as their machine. Those words are
recorded in `shell-tab-band-misdescribes-lost-terminal.md`.
