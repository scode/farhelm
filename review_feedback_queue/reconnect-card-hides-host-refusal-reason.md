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
