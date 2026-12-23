# When an agent ends with several prompts unanswered, all but the first are discarded silently

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

You send three prompts and the agent exits before any is answered. The app names the first. The other two are gone, and
after you restart the agent Up does not bring back any of the three.

## Details

Bucket: `highest`. The text of submitted prompts is lost with no copy. If the exemption for something the user can
recreate in a moment covers prompts, this is `high`. `TODO.md`, "Plan follow-ups", already asks to consider counting all
dropped prompts when a direct agent exits; keeping their text in the prompt history goes beyond that entry.
`prompt-ids/c4` recorded the same behavior. Older than the reviewed range. An independent check disagreed that it is
outside `highest`: any number of composed prompts can go, under a note that reads as if there were one.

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
