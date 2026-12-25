# A shell tab stays dead after its host has recovered it, though its message says Farhelm keeps trying

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm on a busy host restarts, for example for an update, and one shell tab's terminal does not answer in time. The
user has that tab open and sees a red line: "Detached: this terminal's host could not be adopted yet (…); the supervisor
keeps trying, and an attach can work once it has". They wait, because the text says that Farhelm keeps trying. Seconds
later the host has the tab back, but the tab in the window stays dead until they press Reconnect. The agent's own
terminal in the same state comes back by itself.

## Details

Confidence: confirmed from source for the message and the stop, not run. That nothing else in the window attaches the
tab again was checked only in the terminal and session pane code. Suggested bucket: `other`. It is uncommon, and one
click recovers it.

`host_attach_refusal` (`crates/farhelm-supervisor/src/service/handlers.rs:1732-1749`) words two refusals, one for a
reason that may pass and one for a reason that will not. Both are `Unavailable`. The helm sets `tab_unavailable` for any
`Unavailable` answer to a shell tab (`crates/farhelm-helm/src/terminal.rs:347-365`), `detach_stops` ends the stream for
it (`crates/farhelm-helm-client/src/terminal.rs:604-611`), and the band shows the reason with Reconnect
(`crates/gui/farhelm-gui/src/terminal/chrome.rs:173-177`). The host retries a passing reason by itself (R-WQRM7).

The words mislead as well. "Host" there means the process that holds the terminal, and a user reads it as the machine,
which is connected.

To verify: refuse a tab's attach as `Unavailable` once and accept the next one. The stream makes no second attempt.

Fix: let a passing refusal of a tab keep retrying at the slow cadence while the reason shows, and stop only for a reason
that will not pass. The helm's notice needs to tell the two apart for that, since today it carries one flag for both.

Possible cover: R-2VD3M (`crates/farhelm-proto/src/gui_api/CONTRACT.md`) and R-NVPBC say that a tab refused as
`Unavailable` waits for Reconnect. They give no reason and do not distinguish the passing case. R-F6GJV says that a
terminal which loses its connection recovers by itself. The queue item `reconnect-card-hides-host-refusal-reason.md` is
about the agent's terminal, which keeps retrying even when the reason won't pass.

This came from the whole-product user-experience review, by source reading only.
