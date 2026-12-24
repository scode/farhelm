# Opening a tunneled link holds every later command until macOS finishes launching the browser

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a Cmd-click opens a tunnel, the helm does not answer until macOS says the browser launch finished. Renames,
launches, settings saves, tab opens and tunnel closes sent meanwhile all wait. If the launch stays blocked past 30
seconds, the app treats the helm as lost and resets the window.

## Details

Bucket: `other`. The usual effect is a short delay of queued commands. The window reset needs an unusually slow browser
launch, which was not observed, and loses no stored data.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No rule or queue item accepts or records it. `R-FECK4` and `R-JC44E` promise the bound
that is missing.

Location: `crates/farhelm-helm/src/tunnels.rs:469`

open_from binds the listener, then awaits spawn_blocking(opener) with no time limit before replying
(tunnels.rs:469-473). The desktop passes webbrowser::open as the opener (crates/farhelm-desktop/src/lib.rs:712-714). In
the locked webbrowser 1.2.4 the macOS path deliberately uses the deprecated synchronous NSWorkspace launch, which
returns once the app is launched or fails. The GUI sends Work::TunnelOpen on Lane::Ordered
(crates/gui/farhelm-gui/src/operations.rs:273), and the helm starts an ordered command only after the previous one
replied (R-17MA0). The client's watchdog breaks the channel when an ordered command is unanswered for 30 s
(crates/farhelm-helm-client/src/channel.rs, serve()). The break ends in the generic lost-connection notice, although the
helm is healthy. The helm's own test revocation_closes_while_native_opener_is_blocked says the OS opener 'may be blocked
outside our control', so the case was considered for consent revocation but not for the command lane.

Rules: no rule accepts this. R-FECK4 says an ordered command waits only for preceding ordered commands' bounded replies,
and this reply has no bound. R-JC44E lists the only commands allowed the accepted form and says every other command
bounds its host wait; tunnel open is not listed, and its wait on the OS is unbounded. R-17MA0 orders the lane but relies
on those bounds. A bound on the opener wait, or replying after the listener is published, would fix it.

The agent-link path (browser.rs open_url, approvals) awaits the same opener, but on the agent request rather than on the
window's ordered lane.

Confidence: likely. The unbounded wait, the lane and the 30 s watchdog are confirmed from source. The premise not
observed is how long the synchronous macOS launch can block (cold browser start, a first-launch system prompt, a hung
launch service).

Possible cover: none. A separate finding of the same review has host planning holding this lane, with a different cause
and fix.
