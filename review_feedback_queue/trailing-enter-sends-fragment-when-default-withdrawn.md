# Enter on a command withdrawn just before the press sends the typed fragment

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

With the slash menu showing one of the agent's commands highlighted, the agent can withdraw it just before the user
presses Enter. If no other command matches, Farhelm sends the unfinished text in the editor (for example /a), attached
files included, although the screen still showed a command highlighted. If another command takes its place, the same
press is refused with 'Choose again'.

## Details

Bucket: `other`. Triage should also settle what `R-51AQN` means for the first press.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `slash-menu/f1` (findings log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:4871`. Source and contract analysis only.

Commit: ad5dee771263c503e45df4e69713be868a83506a (guards this only after an earlier refusal; the first-press gap is
older, and e7e12d4026dabe191f4163489293768b7dfb6896 carried it into the shared helper).

Details: DirectAgentView::submit calls hold_unseen_default. With no selected live row that helper (view.rs:4871-4876)
returns only Slash::moved_default_unanswered(draft, None), which needs Slash::moved_default already set by an earlier
refusal (slash.rs:1615-1624). On the first Enter it is None, so the key is not held even if the latest shown frame for
this draft drew a row highlighted (Slash::presented_rows(draft).highlighted is Some). submit then takes its None arm:
slash.highlighted is None so open_pick_gone is false, there is no lost pick or completion, slash::typed gives
Run::Prompt for a fragment such as /a, and send_prompt sends it with the chips. Row-to-row moves are compared with the
shown frame (moved_default_over); row-to-none is not.

Can it come back: send_prompt empties the editor and clears the chips. If the host queues the prompt, Escape in an empty
editor can retract it with text and attachments (R-ATSYP). If the host refuses it, or a reconnect cuts it off, it can be
handed back. If an idle agent takes it at once it cannot be recalled: Up brings back the text only, because the prompt
history holds no chips. The uploaded files stay on the host. So no user data is destroyed; the unintended send is what
cannot be undone.

R-51AQN's wording on the first press: unclear. It refuses 'A default that moved since that shown frame (the frame drew
another row highlighted, as when the agent replaces or reorders its commands or moves a value command's current choice
before the next frame is presented)', which presumes a new default. Its no-row sentence, 'If no row is left to
highlight, Enter reads the typed text only once such a frame shows the menu empty', refers back to a frame drawn after
the refusal, so it reads as the after-refusal case. 'Once the picked row is withdrawn nothing is highlighted, and Enter
reads the typed text as with the menu closed' is about a picked row. The first press is therefore not clearly promised
or accepted; the rule should say which.

Tests: a_refused_default_withdrawn_at_once_never_sends_the_fragment_before_a_shown_frame always establishes a refusal
first; a_menu_left_empty_by_the_agent_reads_the_draft_as_typed uses keys(), which shows the empty menu first. Neither
can catch this.

Verify by source: follow submit with moved_default None, a presented frame highlighting alpha over /a, and live entries
empty. Fix: in the no-row arm, when the shown frame for the draft highlighted a row, record MovedDefault with that row,
call refuse_pick_gone and return true; add a first-press test; state the case in R-51AQN. Conclusion is from source, not
observed in execution.

Suggested bucket: other. A sub-frame race sends an unintended prompt with files to the user's own agent; no loss of
user-owned work is established. Confidence: confirmed from source that the send happens; whether the rule forbids it is
ambiguous.

possible_cover: R-5NHH8 (sub-second early input accepted) and the R-51AQN sentences quoted above.

proposed_drop: none

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f6`, `gui-direct-tests-5/f1`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`. Source and contract analysis only; line
numbers are at that commit.

Still present, now at `direct_agent/view.rs:5253-5259`. Two reviewers recorded it independently. New points for triage:

- The guard's comment (`view.rs:5242-5245`) describes the case: "With no row left to highlight there is no default to
  act on, and Enter reads the draft as typed. After such a refusal that too waits for a frame drawn since and shown". So
  the author seems to have known it, but the comment gives no reason why the unseen withdrawal is acceptable.
- `R-XRNS6` (`CONTRACT/helm-connection.md`) is stronger possible cover than `R-5NHH8`: "A key or click may act before a
  frame shows an arriving background update", and a prompt is none of its exceptions. It gives no reason. Against it,
  `R-YT23K` says that guards the spec names explicitly still hold against early input, and `R-51AQN` names a guard for a
  default that moved since the shown frame.
- Tab does not share the gap. `complete_slash` returns before this guard when no live row is highlighted, and sends
  nothing.
- No built-in runs by mistake this way, because Farhelm's own rows never leave the list.
