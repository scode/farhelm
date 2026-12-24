# Retracting lacks before_clear tracking, so viewer's own /clear can restore a pre-clear prompt into the new editor

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

If you press Escape to take back a queued prompt, immediately run `/clear` before confirmation arrives, and the
connection drops before confirmation, reconnecting to the fresh conversation can put that pre-`/clear` prompt back into
the empty editor as if it had never been sent — even if it already ran before `/clear` wiped the transcript.

## Details

Bucket: `high` (raised from `other` 2026-12-23; see the last section). From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### run_slash marks in_flight.before_clear but not self.retracting

Reviewer record `gui-direct-agent-view/f4` (finding, log line 9) and `gui-direct-agent-tests/f6` (finding, log line 10);
location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:1925-1943,3412-3414`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:3408-3414`, dispatching Farhelm's `/clear` marks every `InFlight`
prompt with `before_clear = true` so that if a reconnect finds an empty fresh conversation, `settle_cut_off` (lines
2015-2024) names it as uncertain instead of putting it back into the editor (`R-A70GF`). However, `struct Retracting`
(`view.rs:638-645`) has no `before_clear` field and `run_slash` never marks `self.retracting`.

If the user presses Escape to retract held prompt `P` (`self.retracting = Some(...)`), then runs `/clear` (which also
empties the editor at `view.rs:3428`) before confirmation arrives, and on the supervisor `P` had already been dispatched
and completed before `/clear` opened a fresh empty conversation and detached the viewer, then on reattach the fresh
snapshot has `earlier_omitted == false`, `held == []`, and `prompts() == []`. `settle_stale` (`view.rs:1926-1961`) sees
`!held && !shown`, classifies `P` as `never_sent`, and puts `P` back into the new conversation's empty editor with
`UNSENT_TEXT` (inviting Enter to run it again).

The accepted gap in `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:125-127`) and `R-DBDAA`
(`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:93-95`) explicitly scopes itself to "A `/clear` from another
viewer during the gap", not this viewer's own dispatched `/clear`. There is also no test in
`crates/gui/farhelm-gui/src/direct_agent/tests.rs` covering Escape retraction followed by `/clear` and reconnect.

How to verify: inspect `view.rs:638-645, 1925-1961, 3408-3428`, or in a GUI test queue prompt `P`, press Escape,
dispatch `/clear`, reconnect with a fresh empty snapshot (`earlier_omitted: false`, `held: []`, `transcript: []`), and
observe `P` restored into the empty editor under `UNSENT_TEXT`.

Fix: add `before_clear: bool` to `Retracting`, set it to `true` in `run_slash` when `clear` is dispatched
(`view.rs:3412-3414`), treat `retracting.before_clear` as `maybe_sent` (named, never restored into the editor) in
`settle_stale()`, and add a regression test in `direct_agent/tests.rs`.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-view/f4` (finding), group `gui-direct-agent-view`, findings log line 9
- `gui-direct-agent-tests/f6` (finding, duplicate), group `gui-direct-agent-tests`, findings log line 10

### Extended by the trailing review through e734645f

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only; line numbers are at `e734645f07093eba5de0e895f525f62ace42e65b`.

Reviewer record `gui-prompts/l3`: still present. `run_slash` (`direct_agent/view.rs:4805-4811`) marks only `in_flight`,
`Retracting` (`view.rs:1030-1043`) still has no such field, and `settle_stale` (`view.rs:2937-2949`) takes the
never-sent arm. Looking prompts up by ID (c7807bec1, #6028) did not close it, because the new conversation's snapshot is
whole and lacks the ID.

Moved from `other` to `high`. The app says that a prompt the agent already ran was not received, and Enter runs it a
second time, the same consequence as `trailing-cutoff-prompt-note-claims-not-received.md`. The narrow timing is not a
reason for a lower bucket. It takes the user's own Enter, so it is not `highest`.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f8`, `gui-direct-view-2/f2`, `gui-direct-tests-1/f7`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`. Source and contract analysis only; line
numbers are at that commit.

Still present: `run_slash` (`direct_agent/view.rs:5120-5127`) and `settle_stale` (`view.rs:3239-3280`). Three reviewers
recorded it. New points:

- The fix above is too blunt. The same sequence usually has a good outcome: the supervisor did take the prompt back, and
  its confirmation was still withheld when the new conversation was published. `sync_viewers`
  (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:3524-3539`) then discards the waiting events and makes the
  viewer attach again, so putting the prompt back is right. Treating every such take-back as possibly sent would keep
  those prompts out of the editor too.
- The app can't tell the two cases apart, since the confirmation went with the discarded events and the new transcript
  shows neither. An alternative is to keep the put-back but use the uncertain wording when a `/clear` followed the
  Escape, so that the user knows the prompt may have run. Another is to extend the accepted gap to the user's own
  `/clear`, with this reason. Test both outcomes.
- The bad case needs the output delayed for the prompt's whole turn while input still arrives, because the host opens a
  new conversation only with no turn, permission request or unanswered request outstanding (`acp.rs:2882-2901`). That
  premise is likely, not shown.
