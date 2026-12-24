# Opening an idle session in a pane of another size counts as the agent working

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

For agents without their own screen reader (Grok, OMP, Goose, Pi, Cursor, OpenCode, custom commands, plain shells and
most Antigravity terminal screens), looking at an idle session from a window of another size makes it look as if the
agent had started working. The row shows running for a few samples, moves to the front of its group, and its last-active
age becomes just now. After a quick look it can even turn unread.

## Details

Bucket: `other`. A misleading age, order and sometimes unread mark for agents without their own screen reader; nothing
is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-status-1/l8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-HSP22 accepts the briefly wrong running status, which is not the complaint. It does not
accept the wrong age, list position or unread mark, which last. R-H041Z and R-R1Z4Y describe change counting without
mentioning a resize.

Location: `crates/farhelm-supervisor/src/service/ticker.rs:600`.

Route: an attach always asks for the viewer's size (service/handlers.rs:2125-2128) and a window or sidebar resize sends
a new one (handlers.rs:2328). The host's resize record reaches the emulator (hosts/terminal.rs:4197-4200,
farhelm-terminal-emulator emulator.rs:224), which rewraps the visible rows; a full-screen program also redraws for the
new width. The sampler takes the visible text (ticker.rs, sample_terminals, terminal.screen_tail) and
ActivitySample::observe_screen compares it with the previous text alone, with no record of the size. Any difference sets
changed and clears the quiet streak, so generic_reading (agent_kind/screen_reader.rs:462) returns working. From an idle
prior reading that satisfies both Observation::starts_work and Observation::dates_activity. The pass then advances
last_work_started_at, and moves and publishes last_activity_at when the old stamp is at least a minute old. Kinds using
this reader: reader_for (screen_reader.rs), the GenericReader arm, plus AntigravityReader outside its trust menu. Claude
Code, Codex and Muse are affected only on screens their readers do not recognize.

Nothing changes when the size is the one already in force, or when a short plain screen neither wraps nor scrolls at the
new size.

Why it is wrong: R-4WQD3 (CONTRACT/session-status-row.md) defines last active as the last time the agent was seen
working, and says an idle agent's own redraws do not count. R-8TS0Q (CONTRACT/session-list.md) orders by the start of a
work burst. A redraw caused by the viewer is neither. The false running status itself falls under the accepted heuristic
(R-HSP22) and is not the complaint; the persisted age and list position are.

Unread: a user who opens such a session and leaves it before the next sample (about 2 seconds, longer with many live
sessions) can find it unread. Opening marks it seen at that moment. The mark on leaving is sent only for a row that
reads running (farhelm-gui session_list/selection.rs:323, leave_due), and this row still reads idle. The sample then
dates the resize later than the mark, and unseen (session_list/status.rs:340) compares exactly that. While the session
stays open, the mark is renewed as activity advances (R-G6GBH), so a longer look is not affected. R-8V78A says an idle
redraw does not make a seen session unseen. This also needs the previous activity stamp to be at least a minute old.

Verify: source only, not executed. A ticker test can let a generic session settle to idle, resize its terminal across a
line that wraps, sample again, and check the activity and work-start values. No existing test in ticker.rs or status.rs
covers a resize.

Fix: remember the terminal's size (or its resize count) with the comparison text. When it differs, take the new screen
as a fresh baseline for that sample: keep the reading and the quiet streak and report no change. The program may redraw
a sample later, so the first sample after a resize may need the same treatment.

Suggested bucket: other. Misleading age and order, no loss; bounded to agents without a dedicated reader. Confidence:
confirmed by source.

possible_cover: R-HSP22 accepts wrong status, not a wrong age or order. R-H041Z and R-R1Z4Y describe change counting
literally ('only when the screen actually changed') and could be read as covering this, but neither mentions a viewer's
resize or accepts it.
