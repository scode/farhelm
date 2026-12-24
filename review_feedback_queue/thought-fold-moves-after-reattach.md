# After a reconnect, an opened thought's fold choice lands on a different thought

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You open one of the agent's thoughts. After the connection drops and comes back, that thought can be closed while
another one you never touched is open. It happens when the host refused something you sent while the agent was thinking,
or when the history is too long to be sent whole.

## Details

Bucket: `other`. A thought is folded or open against the user's choice; one click undoes it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-transcript-1/f1`, `gui-direct-transcript-2/f2`,
`gui-direct-transcript-3/f3`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-W4Y0S accepts fold choices moving only in R-5B6V2's cases after lost output, which
concern tool call IDs. For thoughts it says the opposite.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1055`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

A thought has no ID. Its fold key is its turn plus its ordinal among that turn's thoughts (transcript.rs:195, assigned
at 1055-1064). Any pushed item ends a run of ThoughtDelta events. PromptRefused pushes an Item::Notice (1262-1265), and
a refusal of any other input arrives as a live Notice(Warning)
(crates/farhelm-supervisor/src/service/direct_stream.rs:95-107). Both split the thought and give every later thought of
the turn an ordinal one higher. Neither is in the history: the supervisor's transcript drops PromptRefused
(crates/farhelm-supervisor/src/direct_agent/transcript.rs:785-795), the codec refuses a snapshot that holds one, and the
DirectSender writes the refusal to that viewer alone. The snapshot of the next attach therefore joins the halves, and
thought n+1 gets the key thought n had. folds, the full-body choice and by_identity all use that key.

Example: live, thought A (0), refusal, rest of A (1), a command, thought B (2, opened by the user), a command, thought C
(3). After a reattach: A (0), B (1), C (2). B is closed and C is open.

Route in shipped code: (a) the runtime refuses every prompt and setting change with NOT_READING_INPUT while the agent's
output is deferred or its write-ahead record has no room, which is when the agent is not reading its input and the
messages waiting for it fill their bound (step_room, runtime.rs:913; the refusal says 'the agent is not reading its
input') (crates/farhelm-supervisor/src/direct_agent/runtime.rs:1495-1501); (b) an answer that arrives after the request
ended is refused with 'no longer waiting' (acp.rs:4882); (c) the queue limits (16 prompts, 128 KiB) apply only while a
request waits, a cancel is pending or the agent starts, because Antigravity (Farhelm) otherwise takes a prompt at once
(takes_prompt_now, acp.rs:3388; R-7SXR6). In (a) the output held back continues once the agent reads again, so the
thought resumes after the refusal; after a cancel the agent can also still be thinking.

Why wrong: R-W4Y0S (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md) says manual folds 'survive updates and
reattachment' and keys a thought by 'its ordinal within that turn', which assumes that a rebuild gives the same
ordinals. The tests that use PromptRefused have only tool calls around it.

Second route: no refusal is needed. rebuild keeps folds but starts the per-turn counters empty (744-761). If the next
snapshot no longer holds the running turn's TurnStarted, its retained thoughts are keyed by no turn, and then self.turn
is set from the snapshot, so the turn's next live thought is numbered 0 again (1051-1064, 1300-1302) and takes the
choice made on that turn's first thought. R-W4Y0S keeps cut thoughts apart from a real turn's, but says nothing of the
live ones after them. The fix below does not settle this route: the count has to survive the rebuild for the turn that
is still running.

Verify: a model test that applies TurnStarted, a thought, PromptRefused, more of the thought, a tool call, another
thought, opens the last one, then applies a snapshot of the same events without the refusal.

Fix: place a live-only notice without ending the thought or reply that is still arriving. That also settles replies
split by the same refusals.

Confidence: confirmed from source, not executed.

Possible cover: none known. R-W4Y0S lists exceptions only for lost output, which does not cover this.

Two more routes need a history longer than a snapshot holds (1 MiB or 4096 events) and no refusal:

- Two snapshots cut inside a turn at different places. The thoughts there are keyed by no turn and an ordinal counted
  from the cut, so a choice made after the first attach goes to another thought after the second.
- Loaded history. A `session/load` replay has thoughts (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4124`) but no
  `TurnStarted` (R-6A50T), so all of them are turnless, and any later cut that removes one shifts the rest.

`Transcript::rebuild` carries `folds` over whole (`transcript.rs:748`) and starts the counters empty (`:761`).
`Transcript::open` (`:1719-1727`) and the full-body choice (`FoldKey::Full`, `:1793`, read at `:2516`) use the key
alone. The work-group store avoids this: `identity()` (`:584`) refuses turnless thoughts because 'its ordinal counts
from wherever the history was cut'. `prune_thought_counts` states the same intent for a trim.
`a_thought_cut_from_its_turn_never_takes_a_real_turns_key` makes no fold choice and has no refusal, so it catches none
of the routes.

To verify the routes without a refusal: apply `TurnStarted(7)` and a thought, toggle it, apply a snapshot holding one
reply with turn 7 running and earlier rows omitted, then a `ThoughtDelta`; `open()` is true for it. Or apply a snapshot
of thought A, a reply and thought B with no `TurnStarted`, toggle A, then apply a snapshot of thought B alone; B is
open.

The refusal route and the cut-history routes need separate fixes. For the cut ones, drop on rebuild the `folds` entries
(also inside `Full`) for thoughts of no turn, and those of a running turn whose `TurnStarted` the snapshot does not
hold. Choices keyed by the place or start of the thought's text would settle all routes.
