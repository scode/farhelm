# Closed-run maybe_sent cut-off retraction renders open-run Named note and is overwritten by drop_unsendable

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

If you press Escape to take back a queued prompt, the connection drops, and on reconnect the agent has already exited
with a truncated transcript, or the prompt was saved before prompts had IDs, Farhelm names the prompt in the note for an
open session ("Connection dropped before confirmation") rather than as dropped by the ended one — or silently overwrites
that note if another prompt was also in flight.

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Narrowed 2026-12-23: the app now looks a prompt up by its ID, so an earlier prompt with the same text no longer leads
here. What remains is a snapshot with earlier rows trimmed, and a prompt saved without an ID.

Narrowed again 2026-12-23: a note no longer asks to attach files again while no editor is drawn, so the attachment half
of point 1 below is gone. What remains: a closed run names such a prompt as unconfirmed rather than as dropped, a second
cut-off prompt overwrites that note, and with an earlier note up the prompt is only counted.

### DirectAgentView::settle_stale falls through to open-run Unsent::Named on closed maybe_sent retractions

Reviewer record `gui-direct-agent-view/f2` (finding, log line 2) and `gui-direct-agent-tests/f4` (finding, log line 4);
location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:1945-1976`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Both `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:122-125`: "is otherwise named, or, when the run is
closed, named as dropped") and `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:90-93`: "Any other is
named and kept in the prompt history, never put back, since Enter would run it twice; a closed run names it as dropped")
specify that a closed run names a cut-off retraction as dropped.

In `DirectAgentView::settle_stale` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1925-1977`), however, the
`if self.closed().is_some()` branch (lines 1945-1951) handles only `never_sent`; `maybe_sent` (when `earlier_omitted()`
is true or the prompt has no ID) falls through unconditionally to lines 1962-1976 even on a closed run:

1. When `unknown` is empty and `self.restore` is `None`, lines 1962-1973 push the prompt to `self.cleared` (unreachable
   because a closed surface has no editor) and set
   `self.unsent = Some(Unsent::Named { why: HandedBack::CutOff, text, more: More::default(), files: attachments.len() })`
   instead of `Unsent::Dropped`. If the retracted prompt had attachments, `named_text` (`view.rs:479-481, 501-521`)
   renders `"Connection dropped before confirmation (attach its N files again): ..."` on an editorless closed session.
2. When `unknown` is non-empty, line 1951 appends `unknown` to `self.in_flight`, line 1968 sets `self.unsent` to
   `Unsent::Named` for `maybe_sent`, and then `drop_unsendable()` at the end of `deliver()` (`view.rs:1610, 2087-2105`)
   overwrites `self.unsent` with `Unsent::Dropped(closed, unknown[0])`, silently losing `maybe_sent` from the note.

Test gap (`gui-direct-agent-tests/f4`): in `a_cut_off_retraction_that_may_have_gone_is_named_not_put_back`
(`crates/gui/farhelm-gui/src/direct_agent/tests.rs:1685-1727`), the `exited: true` case (`tests.rs:1695-1702`) uses a
snapshot with `earlier_omitted: false` and no prompt in the transcript, exercising only `never_sent`; no test in
`tests.rs` exercises `earlier_omitted: true` for a cut-off retraction on either an open or closed run.

How to verify: inspect `view.rs:1925-1977, 2087-2105` and `tests.rs:1685-1727`; or test a pending retraction with
attachments that reconnects to an `Exited`/`Failed`/`SessionLost` snapshot with `earlier_omitted: true` (both alone and
alongside another cut-off in-flight prompt).

Fix: handle `maybe_sent` on closed runs explicitly in `settle_stale()` — either routing it through `Unsent::Dropped`
(matching `R-A70GF`/`R-DBDAA` verbatim) or a closed-safe unconfirmed note that never tells the user to attach files
again, never pushes to `self.cleared`, and is not overwritten by `drop_unsendable()` — and add tests for
`earlier_omitted: true` and closed `maybe_sent` with attachments.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-view/f2` (finding), group `gui-direct-agent-view`, findings log line 2
- `gui-direct-agent-tests/f4` (finding, duplicate), group `gui-direct-agent-tests`, findings log line 4

### Extended by the trailing review through e734645f

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only; line numbers are at `e734645f07093eba5de0e895f525f62ace42e65b`.

Reviewer record `gui-prompts/l2`: still present, now at `direct_agent/view.rs:2967`, and c7807bec1 (#6028) added an
outcome. The branch now calls `name_in_history` (`view.rs:2980-2993`). When a note about an earlier returned prompt is
still up (`Others`, `Named`, `Restored` or `Replaced`), that note only raises its count. Before, the branch always
replaced the note with one naming this prompt. The history can't be opened on an ended agent, so the user is not shown
which prompt was lost. Its text is kept in `cleared`.

`a_cut_off_retraction_that_may_have_gone_is_named_not_put_back` covers a closed run only with the whole transcript shown
and no earlier note. Test a closed run with a cut snapshot, with and without an earlier note.

The bucket stays `other`: the text is a prompt the user withdrew, and the app still holds it.
