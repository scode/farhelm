# When an agent ends with prompts unanswered, their text is lost

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

You send three prompts and the agent exits before any is answered. The app names the first and says that two more were
lost. After you restart the agent, Up does not bring back any of the three.

## Details

Bucket: `highest`. The text of submitted prompts is lost with no copy. If the exemption for something the user can
recreate in a moment covers prompts, this is `high`. The maintainer wants the text kept on the host, so that Up brings
it back after a Restart, and not in the chat view
(`product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`). `TODO.md` has an entry for that work,
"Keep prompts an Antigravity (Farhelm) agent never got, on the host". `prompt-ids/c4` recorded the same behavior. Older
than the reviewed range. An independent check disagreed that it is outside `highest`: any number of composed prompts can
go.

Narrowed 2026-12-23: the note now says how many prompts were lost with the one it names. What remains is that their text
is gone. The records below are from before that.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-prompts/l7`

When an agent ends with several prompts unanswered, the note names the first and the others' text is discarded: not
counted, not in the prompt history

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:3092` (findings log line 31).

Commit: e763e7331 introduced the discard, before the range. c7807bec105be6b3f62bed156fc139d31ce97c67 kept it and added
the contract's exception for the note.

Details, answering prompt-ids question 2: naming only the first is stated by rule. R-A70GF
(crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md) says 'the note names the first one that never went' and that the
note accounts for each returned prompt 'except when their own run closes, where the note names only the first'. Staying
out of the prompt history is not stated in the rule; 'dropped, not handed back' only rules out the editor. The behaviour
is described in code docs alone (Unsent: 'a dropped one never went to the history'). No reason is given in either place,
and I found none in the spec history by search. drop_unsendable (view.rs, the function around 3096) takes the restore or
the first in-flight prompt for Unsent::Dropped, then runs in_flight.clear() with no push to self.cleared. bind_run does
the opposite for a replaced run: every prompt goes to cleared and is counted. The first prompt is kept only as the
note's text, cut to two lines on screen. Fix: push all of them to cleared and count the rest, or have R-A70GF state and
justify the loss.

Suggested bucket: highest, uncertain. The route is established in source and a submitted prompt's text is lost with no
copy in the app. A prompt can be long, so it is not clearly 'something the user can recreate in a moment, such as
unsaved form input'. If the maintainer reads that exemption as covering prompts, it is high. Confidence: confirmed by
source; not executed.

possible_cover: R-A70GF for the note naming only the first; none for the history.

proposed_drop: none. The coordinator may treat it as outside the range because the discard predates it.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f5`, `gui-direct-view-3/f5`, `gui-direct-tests-1/f9`,
`gui-direct-tests-2/f2`, `gui-direct-tests-4/f2`, `gui-direct-tests-6/f2`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`. Source and contract analysis only; line
numbers are at that commit.

Still present, now at `direct_agent/view.rs:3398-3421`. Six reviewers recorded it. New points:

- The outage makes the window long. After a dropped link, `settle_stale` puts prompts the snapshot does not show back
  into `in_flight` when the run is closed (`view.rs:3258-3264`), for `drop_unsendable` to discard. Without a dropped
  link the window is one round trip.
- A take-back that surely never went loses its text here, while one that may have gone is kept in the prompt history
  (`settle_stale`, `view.rs:3239-3280`). The text safest to offer again is the one thrown away. Routing the second kind
  through `drop_unsendable`, one of the fixes suggested in `trailing-closed-run-cutoff-retraction-maybe-sent.md`, would
  lose that text too unless this is fixed with it.
- The new note replaces a standing one without joining its `in_history()` count, unlike `put_back` and `bind_run`, and a
  waiting put-back's own count is dropped.
- `Unsent::Dropped` does not count the attached files that were lost.
- The view survives a Restart in the same pane (`tests.rs:27648` and `:9035-9045` rely on it), so entries in the prompt
  history would be reachable then.

Tests that pin the loss and need changing with `R-A70GF`: `the_agent_ending_drops_the_queue_and_counts_the_lost_prompts`
(`tests.rs`, renamed since), `the_count_of_lost_prompts_leaves_out_one_in_the_prompt_history` (added since),
`a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts` (`:27790`), the exited case of
`a_cut_off_retraction_that_may_have_gone_is_named_not_put_back` (`:1992`) and
`a_new_dropped_prompt_warning_takes_precedence_over_the_history_count` (`:3953`).
