# Stop and opening or closing a terminal tab are answered before the session list has the change

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user closes a terminal tab or stops an agent, and Farhelm reports it done. The tab can still sit in the strip with a
working close button, or the row can go back to showing the agent running, until the list catches up. Pressing the tab's
close button again gets a red refusal for a close that worked. The spec says this gap does not exist.

## Details

Bucket: `other`. The stale state is short-lived and corrects itself, no wrong tab can be closed, and a second Stop does
no harm that was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-set-1/f4`, `gui-terminal-set-3/f3`, `gui-shell-1/f2`,
`gui-terminal-set-1/f3`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-C8Q6V` accepts that "Convenience state in the GUI (labels, marks, remembered folders
and selections, the order dialogs open in)" may lag. It does not cover this: a session's running state and tabs are not
in that list, the change is this window's own command, and the rule gives no reason. `R-E2H8W` promises the opposite for
a command's own effects.

Location: `crates/farhelm-helm/src/sessions.rs:5536`

R-86HKJ (crates/farhelm-helm/src/sessions/CONTRACT.md:261-266) covers 'every mutation whose result changes what the helm
has recorded' and gives the reason: 'a mutation that recorded nothing would leave the list contradicting the answer the
caller just got.' A session's tabs are part of the recorded session the list is served from (the window reads
row.info.tabs, terminal/set.rs follow_tabs). Yet the open_tab and close_tab handlers
(crates/farhelm-helm/src/sessions.rs, close_tab from 5536, open_tab just above it) return the host's answer and record
nothing. The rule's summary lists only create, restart, rename and delete, and neither its details nor
CONTRACT/terminal-tabs.md states an exception for tabs. The same gap breaks R-E2H8W (CONTRACT/helm-connection.md:29-30,
'every change a command causes is on screen when its answer arrives') and R-6XCCZ (ui_channel/CONTRACT.md), on which
R-898GY rests: the channel does flush before each reply (ui_channel.rs, finish_command, 1108-1131), but from those same
records. For a close the supervisor only owes a hint at that point (service/core/host_tabs.rs:1024-1027); the record
changes when the refresh it triggers finishes (200 ms hint spacing, 3 s retry after a failed refresh, 30 s backstop).

One visible effect is described below under "The closed tab's button". The window otherwise works around the gap:
TerminalSet keeps opened (set.rs:1144) and confirmed_closed (1071), and the comment on
tab_shortcuts_wrap_skip_a_confirmed_close_and_focus_the_destination (terminal/set/tests.rs) says 'A confirmed close can
precede its roster push'.

Tests: the_changes_a_command_causes_arrive_before_its_reply (ui_channel_tests.rs:606) uses a test route that changes
helm-held state directly, so it cannot catch this. R-86HKJ's two enforcing tests cover creates only.

How to verify: drive a tab close through the channel against a host whose next listing is delayed, and compare the order
of the reply and the sessions change.

Fix: update the recorded session's tabs before answering, as restart and rename store their result, or state the
exception in the rules.

Confidence: confirmed from source for the order of the reply and the listing. How long the gap lasts in practice was not
measured. Not executed.

How the list catches up: `finish_command` (`ui_channel.rs:1111-1130`) re-reads the sessions from the helm's cached host
snapshot (`aggregate.rs:384-423`), not from the host. The supervisor's hint is only counted by the helm's client; the
host's loop then starts a new listing request (`crates/farhelm-helm/src/manager.rs:6643-6672`), no sooner than
`SESSIONS_CHANGED_MIN_GAP` (200 ms, `crates/farhelm-proto/src/lib.rs:479`) after its last hinted one. Nothing makes the
reply wait for it, so the reply normally wins, by a round trip to the host or more. A failed refresh stretches the gap
to about 3 seconds and an undelivered hint to the 30-second poll (`manager/INTERNALS.md`, `R-7P9NS`).

### Stop has the same gap

`do_stop_session` (`crates/farhelm-helm/src/sessions.rs:3216-3244`) forwards the supervisor's answer, clears only the
blocked mark, and records nothing in the helm's view. The supervisor marks its hint immediately before it sends the
reply (`crates/farhelm-supervisor/src/service/handlers.rs`, `handle_stop_session`). The window relies on the promise:
`session_list/stop.rs:22` says "A plain success says nothing: the pushed list already shows the session stopped", and
`session_list/row.rs:415` draws "Stopping…" only while the request is in flight. So when the stop has finished, the row
can go back to showing the agent running, with its old tabs and a working Stop, until the next listing. An earlier
refresh that already saw the exit hides this; how often was not measured.

Other session commands checked from source do not have the gap: Rename and Restart record the returned session first
(`record_session`, `sessions.rs:3840-3855` and `3782-3791`), Delete forgets it first (`forget_deleted_session`), and
Pin, Mute and read marks are the helm's own data.

To verify: on a host with noticeable latency, Stop a session with a tab and watch the row between the end of "Stopping…"
and the next list push. A helm test could drive the DELETE of a tab through a fake supervisor that hints, replies and
delays its next listing; it would see the reply first.

### The closed tab's button

After a close succeeds, the settle closure in `close_tab` (`crates/gui/farhelm-gui/src/terminal/set.rs`) puts the id in
`confirmed_closed`, but the strip's close button takes its busy state from `closing()` alone (`set.rs:1957-1960`), and
the all-tabs list does the same (3151). The close chord, stepping between tabs and choosing a tab do consult
`confirmed_closed`, so only these two buttons miss it. Pressing one asks about a tab that is already closed, or with
confirmations skipped sends another close. The host no longer knows the tab, which maps to a 404, and
`TerminalSet::render` draws "Close tab: …" in red because the tab is still listed.
`tab_shortcuts_wrap_skip_a_confirmed_close_and_focus_the_destination` (`terminal/set/tests.rs:562`) sets up this state
but never presses the button.

Fix for this part, whichever way the ordering is settled: treat a confirmed-closed id as busy, or leave it out, in both
render paths. For the ordering, the alternatives are that the helm updates the cached row or waits for the refresh
within the reply's bound before it answers Stop and the tab commands, or that `R-E2H8W` and `R-6XCCZ` say which commands
they do not cover.
