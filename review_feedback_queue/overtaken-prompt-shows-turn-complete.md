# A prompt overtaken by a newer one is marked Turn complete although the agent has not finished it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Send two prompts to Antigravity (Farhelm) in quick succession, or type some while the session starts. Under every prompt
but the last the transcript says "Turn complete", with a time of 0 or a few seconds and no answer. The agent has only
just received that prompt.

## Details

Bucket: `other`. A misleading line; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-transcript-1/f10`, `gui-direct-transcript-2/f3`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: Possible cover: R-S4ME6 ends the open turn "as finished (`end_turn`)" and R-P2FZ3 gives
such a turn "a quiet `Turn complete`". Together they produce the row, but neither mentions or accepts it for a prompt
the agent still works on.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1955`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

send_prompt ends the open turn as EndTurn when a newer prompt goes
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3315-3328). The model gets TurnStarted, TurnFinished and then the
second prompt. work() lists a normal end with neither work nor reply as an empty end (transcript/work.rs, TurnFinished
arm), and lay_out adds the row (transcript.rs:1955-1959, empty_end at 3131-3137). The stream does not say that a prompt
cut the turn short, so the view cannot tell it from an answer that was empty. The event is in the history, so a reattach
shows the row again.

Route in shipped code: Antigravity (Farhelm) takes a prompt during a turn (R-7SXR6), so two sends in a row are enough,
as long as no thought, call or text arrives between them. spec-lore/HISTORY.md (2026-12-10) says the agent then handled
'both requests [...] in one continued run'.

Why wrong: two rules meet here. R-S4ME6 has the open turn end 'as finished (end_turn)', and R-F20D9 gives 'a normal end'
with nothing to show 'a quiet Turn complete'. The row exists to tell the user that a turn is over with nothing to show;
here it tells them that about a prompt the agent still works on. Neither rule mentions the combination.

Verify: TurnStarted 1, TurnFinished 1 (EndTurn), UserPrompt, TurnStarted 2; read rows().

Fix: draw no empty-end row when the next item is a prompt that carried on the work, or let the finish say that a prompt
superseded the turn (a stream change).

Confidence: confirmed from source, not executed.

Possible cover: R-S4ME6 and R-F20D9 taken literally produce the row; neither accepts it for a superseded turn or gives a
reason.

Another route does not depend on how fast the agent reacts. Prompts typed while the session starts, or while a
permission request waits, are sent by `send_queued` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3403` on) in one
loop, each ending the turn before it with the same `now_ms`. Every prompt but the last then gets `Turn complete · 0s`
(`duration()` gives 0 for equal times, `transcript.rs:3243`).

`send_prompt` calls `end_turn(StopReason::EndTurn, TurnEnd::Superseded, now_ms)` (`acp.rs:3324-3327`), which emits an
ordinary `TurnFinished` (`:3454-3460`). R-P2FZ3 leaves the row out where 'what is missing may be what it did'. Here the
answer to the overtaken prompt comes later under the next turn, and the driver ignores the agent's own answer to the old
request (R-S4ME6). The reason R-7SXR6 and R-S4ME6 give for ending the turn as finished is that the session shows no Idle
in between and sounds no cue; neither speaks of this row.

`only_a_turn_with_neither_work_nor_reply_ends_empty` (`transcript/work.rs:788`) and
`turn_boundaries_only_draw_an_empty_or_an_exceptional_end` (`transcript.rs:3554`) use a turn with nothing after its end,
so no test has an empty turn overtaken by a prompt. The model can't tell this from a real empty end followed by a queued
prompt, so the supervisor has to mark the overtaken turn. The alternative is to state in R-P2FZ3 that the row is wanted
there. How long Antigravity takes before its first update, and so how often two quick sends show this, is unknown.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds a second form of this, for an
overtaken prompt whose work had already begun. The user sends a request, and a few seconds later a second one that adds
to it. The work done so far is then headed `Worked for 12s`, exactly as after a finished answer, although no answer to
the first request is there and none may come under it. With a command still going on, the row also says `1 unfinished`.

The cause is the same: `send_prompt` ends the open turn as an ordinary end
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:3409-3412`), and the app isn't told that a newer prompt took over.
`work()` (`crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:301-326`) gives the turn's only group the finished
turn's time, which replaces its counts, and `label` (89-92) words it `Worked for`.

Leaving out the `Turn complete` line when a prompt follows does not change this heading. Fix: when a prompt directly
follows a turn that has work and no reply, keep the counts on the heading, or let the host say that the turn was
overtaken. Confidence: confirmed from source. The code is unchanged on main at `f3cacd97a`, and nothing was run.
