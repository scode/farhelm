# A prompt the agent may have run is handed back as not received

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

The user sends a prompt and the connection drops at once (laptop sleep, network change). The agent gets the prompt and
works for a long time. On reconnect the history is too long to show in full, so the prompt's row is missing. The app
puts the prompt back in the editor and says 'Connection dropped before this prompt was received. It's back in the
editor.' That is false. A user who trusts it presses Enter and the agent does the work a second time.

## Details

Bucket: `high`. The app states something it cannot know, and trusting it runs the prompt twice. It would be `highest` if
a duplicate run is judged a loss of user-owned work. `R-A70GF` calls the hand-back an accepted gap but gives no reason,
and `R-6A50T` says such a prompt may have been delivered, so the two contracts disagree. The approved
`direct-agent-prompt-ids` plan report lists this outcome among what "you accepted"; what remains may only be the wording
and the contracts. Two reviewers recorded it independently.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `prompt-ids/f1`

After a reconnect whose snapshot leaves out older rows, a prompt the agent already got is put back in the editor under a
note stating it was not received, so Enter runs it twice

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:596` (findings log line 4).

Commit: the wording is from 6add9ae0f (#5669, before the range); c7807bec1 (#6028, in range) wrote the contract text it
now contradicts and rewrote the settling, and corrected the same claim for the Restart note only.

Details: settle_cut_off (view.rs, about line 2995) treats every cut-off prompt whose ID is not in the snapshot as
unknown and never looks at transcript.earlier_omitted(). settle_stale hands it back as HandedBack::CutOff, and the
Unsent::Restored arm (about line 8239) shows UNSENT_TEXT (line 596), a definite claim. The retraction path a few lines
earlier (line 2945) does check earlier_omitted() and refuses to put such a prompt in the editor because 'Enter would run
it twice'. The sibling notes say 'before confirmation' (UNSENT_NAMED_TEXT, handed_back_text). The proto contract
(crates/farhelm-proto/src/direct_agent/CONTRACT.md, R-6A50T) says a viewer never treats a prompt as delivered when its
ID is in neither place, but that 'In neither, it may still have been delivered: its row can have been trimmed'. The same
happens after another viewer's /clear. Verify by reading those lines; not executed. Fix: word the note as unconfirmed,
as the others are; optionally, when earlier_omitted is set, name the prompt instead of putting it in the editor, as for
a retraction.

Suggested bucket: high. The app makes a false statement that invites a duplicate run, but the user still has to press
Enter, and it needs a cut-off send plus a trimmed or cleared transcript. Would move to highest if a duplicate run is
judged loss of user-owned work. Confidence: confirmed from source, not observed running.

possible_cover: gui direct_agent R-A70GF, 'Accepted gap: a prompt delivered while the app was away, whose row was since
trimmed or wiped by another viewer's `/clear`, reads as unsent and is handed back like any other cut-off prompt'. It
accepts the hand-back but gives no reason, and does not address the note claiming non-receipt. The gui-prompts reviewer
may have recorded the same thing.

proposed_drop: none.

### Reviewer record `gui-prompts/l4`

A prompt missing after a reconnect is said not to have been received or sent, even when the app knows earlier rows are
missing and it may have run

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2997` (findings log line 18).

Commit: c7807bec105be6b3f62bed156fc139d31ce97c67 for the ID lookup, the accepted-gap text and REPLACED_UNSENT_TEXT
applied to prompts whose reason is a cut-off. The put-back wording UNSENT_TEXT is older.

Details: settle_cut_off (view.rs:2997-3021) treats has_prompt false as unknown and never reads
transcript.earlier_omitted(). settle_stale then puts the prompt in an empty editor under UNSENT_TEXT (constant ends at
view.rs:595), which states non-receipt as fact. The take-back branch beside it (2943-2949) does read earlier_omitted and
refuses to put such a prompt back, because Enter could run it twice. By case: trimmed row, same run: 'before this prompt
was received'. Wiped by another viewer's /clear: the same words. Own /clear: uncertainty note, correct. Beside a draft:
'Connection dropped before confirmation', correct. Another run, including a load replay: 'restarted before confirming',
correct. A cut-off prompt still waiting for a draw when a second reattach finds another run: bind_run sets waiting =
true (3051-3054), so 'The agent restarted, so this prompt wasn't sent', a stronger claim than the evidence. Closed run:
'ended before this prompt was sent'. R-6A50T, reworded by this commit, says a prompt in neither place 'may still have
been delivered'. has_prompt's own comment says false proves nothing. Fix: use unconfirmed words whenever has_prompt is
false, and at least when earlier_omitted is set; set waiting only when why is not CutOff.

Suggested bucket: high; uncertainty: a repeated prompt can repeat destructive agent work, but only after the user
presses Enter on a note that is wrong. Confidence: confirmed by source; not executed.

possible_cover: R-A70GF accepted gap.

proposed_drop: basis: R-A70GF accepts the outcome. Exact text: 'Accepted gap: a prompt delivered while the app was away,
whose row was since trimmed or wiped by another viewer's `/clear`, reads as unsent and is handed back like any other
cut-off prompt, or, on a closed run, dropped and named as unsent.' For the restart note: 'One already handed back that
is not in the editor yet is named first instead, as not sent'. Against dropping: the gap gives no reason for stating
non-receipt when the app knows rows are missing.
