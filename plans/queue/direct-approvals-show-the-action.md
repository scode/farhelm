# Approvals and settings in the Farhelm interface match what the agent asked

When an agent in the Farhelm interface asks for permission, you see the whole action and every answer, or the request is
cancelled and Farhelm says why. A session also runs with the conversation, model, effort and mode you chose, or tells
you that it doesn't.

## Goal

- A permission request, answer or reply that arrives damaged no longer leaves the session waiting without a way out.
  Farhelm warns, and Interrupt then ends the turn. A start or `/clear` that waited for the damaged reply stops waiting.
- When an agent reports a running step again without its details, a later question about that step still shows the
  command or change reported before. If Farhelm doesn't know the action, the request is cancelled with a warning.
- A permission request with an answer too long to show whole, or with more than 64 answers, is cancelled with a warning.
  No answer is cut or left out.
- A permission question that was waiting while Farhelm was updated from a version that could misread, shorten or lose
  part of a request can only be refused, and a warning says why. A later question about a step that was running then is
  cancelled with a warning, until the agent reports the whole step again.
- After a launch, Restart or `/clear` that sets the model, the effort you chose is sent too, unless the agent's answer
  to the model change shows that it is already set.
- When the agent accepts a permission mode change without saying which mode is active, a warning says so.
- A Restart or named start fails with an explanation when the agent opens another conversation or names an unusable one.
  A conversation recorded earlier stays, and Restart can still continue it.
- A start fails with an explanation when the agent answers with a protocol version other than 1.
- When the agent ends or its session fails, no step still says that it is running.
- A banner or log line from a login shell or wrapper doesn't fail a start, even when it begins with `{`, unless it opens
  like a protocol message (`{"id": 1},`, say).

## Outcomes

- `trailing-broken-line-permission-request-unanswered.md` (`fix spec+code`, PR 6): send a damaged line that isn't
  clearly a notification through the same recovery as an over-long one, and say so in the rules. Repairing half an emoji
  before parsing is allowed instead or as well. Rules: R-2G0T3, R-GB1W8.
- `repeated-tool-start-blanks-approval-action.md` (`fix spec+code`, PR 5): build a repeated start on what was kept for
  the call, or on nothing when nothing was kept, as an update does. Keep the empty base for a new call only. Rule:
  R-2G0T3.
- `trailing-config-update-clears-deferred-effort-unknown.md` (`fix code`, PR 3): mark the waiting effort uncertain
  whenever a model step is sent, and keep it so until the model's own answer lists the settings. Fix with the next one.
- `trailing-clear-bare-model-skips-effort.md` (`fix spec+code`, PR 3): do the same during `/clear`: after the model,
  send the effort unless the model's answer lists the settings. Rule: R-A6JEC.
- `trailing-load-resume-skip-session-result.md` (`fix code`, PR 2): read resume and load replies with the reader that
  new conversations use.
- `restart-adopts-different-conversation-silently.md` (`fix code`, PR 2): fail the Restart, as when the conversation
  cannot be continued, if the reply names another conversation. A reply that names none stays acceptable.
- `agent-protocol-version-not-checked.md` (`fix code`, PR 2): read the answered version and fail the start with a clear
  message when it is not 1.
- `trailing-acp-bare-mode-reply-omits-warning.md` (`fix code`, PR 3): show the existing "didn't confirm which mode is
  active" warning for a bare success too.
- `between-turns-call-runs-after-agent-end.md` (`fix code`, PR 1): when the agent ends, cancel running calls whether or
  not a turn is open, with one test. The same fix covers the next one.
- `tool-between-turns-stays-running-after-exit.md` (`fix code`, PR 1): report every running call as cancelled when the
  agent ends or the run fails, whether or not a turn is open.
- `permission-choices-cut-or-left-out.md` (`fix code`, PR 4): cancel a request with more than 64 options or an over-long
  label, with a warning, as for an action that does not fit. Keeping labels up to the app's larger limit is the
  alternative.
- `trailing-upgraded-checkpoint-keeps-misread-approval-details.md` (`fix code`, PR 7): withhold Allow on every
  permission request carried over from a saved format older than the fix, with the existing "may be outdated" warning.
  Honest waiting requests lose Allow once too.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer

All on 2026-12-24.

- "Every question and card shows the whole action and what it leads to, or says what it can't show. Where Farhelm no
  longer knows what was reported, it withdraws the request and says so."
- Farhelm "does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection". For the damaged line this means the over-long line's recovery.
- "Restart resumes a conversation it once saw. If it has to start fresh, it says so and names the conversation it
  dropped." The one reason to decide otherwise: "if certain rare cases here require extreme complexity".
- "Refuse an agent that speaks another protocol version, and refuse a Restart that lands in another conversation". This
  reverses the 2026-12-21 decision for these two.
- "Whatever was dropped or refused is reported where you acted, or in the notifications if you have moved on."
- "A message is tied to what it is about and goes away with it."
- The upgraded-request fix is one of the 13 rare cases to fix, at the cost of Allow on honest waiting requests, once.
- "Distrust them too": what an older version saved about steps that are still running counts no more than what it saved
  about waiting requests. A request about such a step is cancelled with a warning until the agent reports the whole step
  again.
- "Take Allow away once": a request saved by formats 7 or 8 also loses Allow, once, because those builds could shorten
  or lose part of it, and could carry on what a still older build misread. This needs a saved format 9, about 80 more
  lines. It extends the criterion of `trailing-upgraded-checkpoint-keeps-misread-approval-details.md`, which reaches
  only waiting requests from formats "older than the fix", and its estimate of about 40 lines no longer holds.
- The wording of the rule changes marked "approved" under "Must change" is approved as it stands there.
- The plan gets no highlight in the release notes. Its PRs still add their changelog fragments.

### By the planner

- **Recover from a damaged line, and don't repair it.** Recovery is needed for every other kind of damage anyway. A
  repaired half emoji would show a stand-in character in an approval, which is not exactly what the agent asked.
- **Recover from every damaged line that could be a protocol message, and from no other.** The outcome asks for the
  recovery for "a damaged line that isn't clearly a notification". A login shell's or wrapper's
  `{ welcome to the build host` is not a damaged message. The recovery would fail every start on that host, which works
  today and which `a_loss_outside_any_conversation_guards_nothing` protects. So a line that starts with `{` and doesn't
  parse counts as a damaged message when a member name of a JSON-RPC message (`jsonrpc`, `id`, `method`, `params`,
  `result`, `error`) can be read at its start, or when its first member name is itself damaged. Any other keeps today's
  treatment. Every ACP message starts with one of those names, so this leaves out no damaged message whose first two
  bytes are intact. Skipping the recovery until the agent has answered `initialize` was the alternative; it would leave
  a start hanging on a damaged first answer. The chosen rule's cost: a stray line that isn't JSON but opens with such a
  name, say `{"id": 1},` from a list printed over several lines, still counts as lost output and can fail a start.
- **The agent's unfinished last line is not a damaged message.** An agent that ends halfway through a line has lost
  nothing that its exit doesn't settle, and the recovery would show an ordinary exit during a `/clear` as an error
  (R-N0Z5E).
- **Cancel a label over the 1 KiB kept today, instead of raising the limit.** No agent is known to come near it, and
  raising it would change what every list of answers may take up.
- **An agent that names no protocol version still starts.** The decision is about one that speaks another version. A
  version that isn't the number 1, text included, is refused.
- **A named start is refused like a Restart when the agent opens another conversation.** R-A6JEC already says that
  neither opens a different one in its place, and both use the same code.
- **When a resume names another conversation, fail at once, without trying load.** The agent has just opened the wrong
  one, so a second attempt would rest on a guess.
- **Warn about every bare mode answer, without an exception for the mode already shown.** The outcome names none, and
  the mode shown can be the last one the agent confirmed rather than the one it runs in. A second bare answer to the
  same switch therefore warns again.
- **Close steps left open by a failed resume whose load then fails as well.** The outcome asks for "every running call",
  and the driver has already forgotten these when the load fails.
- **"Older than the fix" in the outcome means saved formats 1 to 6.** This concerns the two misreading fixes the outcome
  names (`4533e73dd`, `d2c39c26e`), which precede format 7 (`c6388d65a`). The release candidate v0.48.0-rc.11 has them
  and still writes format 6. Its requests are treated like the rest, since the state cannot tell them apart. The
  maintainer's answer above adds formats 7 and 8.
- **Build the fix for older saved requests here, not in `chat-answers-match-the-screen.md`.** The outcome says that it
  "fits in PR 6" of that plan. That plan is already queued and settled, and its PR 6 keeps Allow where no loss shows, so
  this plan extends it afterwards.
- **A repeated start fills what it leaves out from what was kept, in the chat as well.** Otherwise the step's row goes
  blank and a request that repeats the kept details no longer refills it (R-2G0T3).

## Implementation outline

Except for one helper shared in PR 1, all code is in `crates/farhelm-supervisor/src/direct_agent/`, mostly `acp.rs`,
with driver tests in `acp/tests.rs`. No message or desktop code changes, and only PR 7 changes the saved format. Line
counts include tests.

**PR 1, steps left running.**

- `on_end` cancels running calls only through `end_turn`, and `fail` never does. Call `cancel_running_calls` in `on_end`
  after the open turn is settled, and in `fail`.
- NOTE: a `session/load` that fails puts the carried transcript back, which holds none of the replayed calls. When
  `out.rehydrate` is `Some(Rehydrate::Failed)` after `abandon_load`, clear `state.calls` without reporting endings
  (R-A6JEC; `a_failed_resumes_requests_are_withdrawn_at_its_load_and_a_failed_start_reports_no_endings` stays green).
- One case is out of the driver's reach. A call reported while a `session/resume` is out is forgotten without an ending
  when the load follows (`withdraw_before_load`), and its start sits in the transcript that is set aside. If the load
  fails too, that transcript comes back with the step running. So `runtime.rs` closes the calls still open in it when it
  handles `Rehydrate::Failed`, cancelled and without a time. `tidy_carried` in
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs` already does this for Restart: move only its closing
  half to a shared helper, since it also drops metadata and plans. Correct the comment in `runtime.rs` that a failed
  load "puts back exactly what was there".
- Tests: a call started after the turn's answer is reported cancelled, without a time, when the agent ends, when it
  breaks the protocol (`SessionEnd::ProtocolBroken`) and when a Guarded `/clear` fails in setup; an agent that ends
  during a load reports no endings for replayed calls; a call started during a resume whose load then fails reads
  cancelled in the transcript that comes back (a runtime test).
- Not built: neutral wording in the desktop for a step without an ending. The supervisor now always sends one.

**PR 2, wrong openings.**

- `on_response` uses `session_result` instead of `parse` for `Call::LoadSession` and `Call::ResumeSession`.
- `opened` keeps its checks for unusable IDs first. Then, when the plan names a conversation and the answer names a
  different one (compared byte for byte), it sets `Rehydrate::Done` back to `Failed` and calls `cannot_continue`, saying
  that the agent opened the other conversation instead and that Farhelm sent it nothing. The three refusals there share
  one small helper for the `Rehydrate` step. `state.session_id` is not yet set, so nothing is captured.
- `cannot_continue` always says "so none was opened", which is false here. Reword its fixed part so that it is true for
  every caller: "Restart never continues in another conversation, so the session did not start", and the same for a
  named start. Keep the conversation asked for, that Replace starts the session over, and that the initial prompt was
  not sent.
- The `Call::Initialize` arm reads `protocolVersion` from the raw result before `parse`, so another unreadable field
  can't hide it. Present, not null and not 1 means `fail`, naming the agent's version (`clamp_label`) and the supported
  one, saying that no prompt was sent and that another version of the agent or of Farhelm is needed. Nothing is opened.
  Compare with `ACP_PROTOCOL_VERSION`.
- Tests: an unreadable `configOptions` beside an empty, control-character or over-long ID fails a resume and a load;
  beside the requested ID it opens. Another usable ID fails Restart and a named start, by resume and by load, sends no
  prompt or setting, reports nothing for capture and gives a load's carried transcript back. An earlier capture stays,
  with Restart offered on it; a named create that captured nothing offers none (R-S249S). Assert the error text for a
  Restart and for a named start. `{}` and the requested ID still open. Versions 2 and `"1"` fail and send no opening; 1
  and none open (many existing tests answer without one).
- Uncertain: an ID that isn't text (a number, say) still reads as naming none, as in the reader for new conversations.

**PR 3, setting answers.**

- `unknown` on a waiting effort is read only when the effort's turn comes, which after a model is at the end of
  `on_response`'s `SetConfig` arm. So mark it there: when a startup setting other than the mode was answered without a
  settings list (a bare success or an error), set `unknown` on a `Carried::Effort` step at the front of `state.startup`,
  before `next_startup_step`. An answer that lists the settings has already cleared it through
  `reported_config_options`.
- That covers a launch, a Restart and `/clear`, and a report that arrives before the model's answer no longer matters.
  Remove the marking in the `Carried::Model` arm of `next_startup_step`. The outcomes describe marking when the model is
  sent; the agent receives the same messages either way.
- In the same arm, `None if is_mode` for the user's own change adds `missing_mode_warning`. The arm for `Call::SetMode`
  stays: a request saved by an older build is confirmed by any success (R-3CZP5). `requested_mode` is already `None` for
  a superseded change, which stays silent.
- Tests: extend `a_launch_effort_is_chosen_after_its_model` with a Guarded launch whose mode answer lists the settings,
  and with a `config_option_update` between the model request and its bare answer. Add a `/clear` whose opening reports
  another model and the same effort, with a bare model answer: the effort is sent before the session is ready. An answer
  that lists the effort still sends nothing more. Extend `bare_user_mode_replies_do_not_guess_other_switches` with the
  warning for the last change, a switch to a mode that doesn't ask and a switch back to the mode still shown, and with
  none for the superseded change.

**PR 4, cut answers.**

- `on_request`'s refusal chain also cancels when there are more than `MAX_KEPT_LIST` options or a name is longer than
  `MAX_KEPT_LABEL`, each with its own words in `cancel_permission`. The two `.take(MAX_KEPT_LIST)` calls go, so the ID
  and kind check sees every option.
- Tests: 65 options and a label of 1025 bytes are answered cancelled with a warning; 64 options and 1024 bytes are held
  whole. `pending_permission_requests_have_a_byte_budget` stays as it is.

**PR 5, repeated starts.**

- `start_tool` passes a clone of the call's kept action to `note_report` when `running_call` found one (`None` when
  nothing is kept), and `CallAction::default()` only for a new call. `CallAction::merged` already does the rest.
- For a repeated start, the `ToolCallStarted` event takes a title, paths or content the message leaves out from the kept
  action, through the same `clamp_label`, `fit_locations` and `fit_body`. When nothing was kept, the row empties as
  today, and a request about the step is cancelled anyway.
- Correct the comments on `start_tool` and `note_report`.
- Tests: after a repeat giving only a title, only an ID, or nothing but content, a request that leaves the rest out
  shows what was known. After a dropped message or unshowable content, a sparse repeat leaves the action unknown and the
  request is cancelled, while a repeat giving title, locations and content makes it known. A request that started the
  call with a diff, then the agent's own start with a title alone, still shows the diff to a second request. The row
  keeps its details over a sparse repeat, and a later request repeating them leaves it whole. Extend
  `after_a_dropped_notification_a_call_needs_its_whole_action_again`.

**PR 6, damaged messages.**

- Give `DirectAgentDriver::on_line` the `unsent` kinds that `on_dropped` gets, optional: `None` marks the unfinished
  last line. `Core::on_stdout_line` computes them with `unsent_through` from the line's start, which `on_stdout` already
  has (each piece completes at most one line). The recovery needs them: a `/clear` must not give up on a request the
  agent has not seen. `on_stream_closed`, the other caller, passes `None`.
- Let the walk in `is_notification_head` also say whether the line could be a protocol message: it read one of the six
  member names, or the text after `{` opens a quoted name and none could be read. `on_dropped` keeps its own test
  unchanged.
- In `on_line`'s `Err` arm, for a line starting with `{`: a damaged message with `unsent` given goes to `on_dropped`,
  which picks the recovery and runs `on_gap`; anything else gets `lose_kept_actions` and today's notice.
- A damaged message that isn't a notification always gets its warning, "ignored a damaged message from the agent",
  outside the limit of three stray-line notices and never quoted. `on_gap` itself says nothing about a permission
  request it withdraws between turns. An over-long line already warns every time.
- No admission check changes: both are single driver steps within `STEP_BOUND`.
- Correct the comments on that arm, `is_notification_head`, `on_dropped`, `on_gap`, `lose_kept_actions` and
  `ToolStateLoss`.
- New tests. After more stray lines than are noticed, a damaged request with no turn open, while another request waits,
  still gives a warning. Each of the next has a lone surrogate: a permission request in a turn makes the turn uncertain,
  and one cancel ends it; a prompt's answer does the same; a setting's answer retires the change with a warning, and
  `/clear` works; an answer to `initialize` and one to the opening fail the start; a `/clear`'s ends the clear unless
  its request was still unsent (a runtime test). A line cut before its payload, one whose payload comes first and one
  whose first name is damaged count as lost output. While `initialize` is out, `{`, `{ welcome` and
  `{"level":"info","msg":` don't fail the start. In a Guarded `/clear` that has opened, an unfinished `{"jsonrpc"` line,
  stdout closing and the exit read as Exited (a runtime test).
- One existing test changes: `an_unreadable_form_is_not_quoted` (`acp/tests/questions.rs`). Its damaged form request,
  plain and after a space, now also makes the turn uncertain and adds the lost-output warning. Assert that no event
  repeats its words, and correct its comment. The case inside a list stays stray output. The test helpers that call
  `on_line` pass the new argument.
- These stay green unchanged: `a_loss_outside_any_conversation_guards_nothing`,
  `an_unreadable_message_leaves_everything_else_alone`, `an_unreadable_message_engages_the_lost_tool_guard`,
  `output_that_is_not_json_keeps_requests_working`, `a_loss_while_a_clear_runs_guards_only_the_old_conversation`,
  `a_loss_while_a_conversation_opens_or_is_set_up_guards_its_first_turn` and
  `only_a_heads_notification_envelope_rules_out_lost_output`. Their damaged lines are notifications or stray output.
- Uncertain: no shipped agent has been seen writing such a line as a request or answer. Farhelm sends no reply to a
  damaged request, since it cannot read it safely. A request whose ID comes after its payload still reads as a
  notification, as for over-long lines (R-2G0T3).
- The changelog fragment names a wrapper as the source of stray lines, not the login shell, whose startup output goes to
  stderr (R-HRGEV).

**PR 7, requests from older saved states.**

- `chat-answers-match-the-screen.md`, PR 6, tells the driver on restore that an older state lost output, or may have. It
  does not tell it the format, and a format 6 state without a loss gives no signal. So have `decode` keep the format on
  `Restored` and pass it through `restore_driver` to `AcpDriver::restore`, beside that plan's signal.
- In `on_restored`, one loop over the waiting requests covers every format before the one this PR adds (9, unless `main`
  already uses it; see "Dependencies"): take the details and warn with `DETAILS_OUTDATED` if there were any; if there
  were none, warn with `DETAILS_NOT_SAVED` for formats 1 and 2 only, since a later state without details was explained
  when it was first adopted. The lost-output branch then keeps only `lose_tool_state`. The state saved next has no
  details left, so nothing is said twice.
- NOTE: only the requests go further than that plan. Reporting running calls cancelled and starting the lost-output
  guard stay limited to a real or possible loss, so requests about other calls proceed.
- Also set `action` to `None` on the running calls of formats 3 to 8, without `lose_kept_actions`, which would start the
  guard. Their steps stay shown as running under their IDs, and `on_request` already cancels a request about such a call
  until the agent reports it whole.
- Add a format 9 with format 8's fields, so that this build's own requests keep Allow: the constant, the writer and the
  reader in `checkpoint.rs`, the checks there and in `acp.rs` that name format 8 as the newest, and golden files of its
  own, each with its `[[owns]]` entry in the module's manifest (about 80 of the lines). It is in this PR, after PRs 4
  and 5, so that no build writes format 9 without those fixes.
- `DETAILS_OUTDATED` blames lost output, which is untrue here. Replace it with one sentence true of every case, for
  example "an earlier version of Farhelm saved a waiting permission request whose details may be incomplete or outdated,
  so Farhelm no longer shows them". `refusal_only_notice` completes it.
- Tests: formats 3 to 8 with a certain turn restore the waiting request refusal-only with one warning, and restoring the
  state saved after that adds none; format 9 keeps Allow, with its details. A request about a call that was running
  there is cancelled until the agent reports the call whole, and one about a new call is held.
  `an_older_certain_turn_keeps_its_tool_calls` keeps its running call and changes for the request. Its comment says that
  this "would refuse approvals across each upgrade for nothing", a cost the maintainer has now accepted, so rewrite it
  and rename the test. R-2G0T3 and R-AE47K cite it in `enforced_by`: replace the name there. Saved `.blob` goldens are
  never edited. The expected `.view.json` files of formats 3 to 8 change by hand where they show the request, with the
  reason in the module manifest, as format 1's did.
- Three more tests that rules cite expect what this PR ends:
  - `an_exact_fit_pair_survives_format_four_adoption` needs requests with details. Build its two requests in a format 9
    state, keep its size checks and both adoptions, correct its comment and rename it
    `an_exact_fit_pair_survives_adoption`.
  - `adopts_golden_after_gap`, which the format 7 and 8 adoption tests call, expects the waiting request to keep both
    options. For those formats it now expects the title, the refusing option alone and one warning about the dropped
    details; the request about an unseen call is still cancelled. Format 9 gets an `after-gap` golden of its own, whose
    request keeps its details and both options. Correct the comment on `format_seven_golden_checkpoints_are_adopted`.
  - `an_older_uncertain_turn_counts_as_lost_output` checks how the replaced `DETAILS_OUTDATED` begins: update that text
    and its comment.
- Correct the comments in `acp.rs` that name formats 3 to 6 as the only ones whose requests lose their details (on
  `PermissionWait`'s details, `on_restored` and the notice).
- The changelog fragment says that a question waiting during the update can only be refused, once, and that a question
  about a step running then is cancelled until the agent reports the whole step again.

## PR stack

| # | Bookmark                  | Findings                                                                                                                                                 | Size | Rule files edited                                                                        |
| - | ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ---------------------------------------------------------------------------------------- |
| 1 | `01-end-running-steps`    | `between-turns-call-runs-after-agent-end.md`, `tool-between-turns-stays-running-after-exit.md`                                                           | 75   | `crates/farhelm-proto/src/direct_agent/CONTRACT.md`                                      |
| 2 | `02-refuse-wrong-opening` | `trailing-load-resume-skip-session-result.md`, `restart-adopts-different-conversation-silently.md`, `agent-protocol-version-not-checked.md`              | 120  | `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `CONTRACT/sessions-restart.md` |
| 3 | `03-setting-answers`      | `trailing-config-update-clears-deferred-effort-unknown.md`, `trailing-clear-bare-model-skips-effort.md`, `trailing-acp-bare-mode-reply-omits-warning.md` | 105  | `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`                                 |
| 4 | `04-refuse-cut-answers`   | `permission-choices-cut-or-left-out.md`                                                                                                                  | 40   | same                                                                                     |
| 5 | `05-repeated-start`       | `repeated-tool-start-blanks-approval-action.md`                                                                                                          | 60   | same                                                                                     |
| 6 | `06-damaged-message`      | `trailing-broken-line-permission-request-unanswered.md`                                                                                                  | 110  | same                                                                                     |
| 7 | `07-older-saved-requests` | `trailing-upgraded-checkpoint-keeps-misread-approval-details.md`                                                                                         | 160  | same                                                                                     |

PR 3 keeps the two effort findings together because the outcomes say so; the mode warning changes the same code. PRs 4
to 7 change an approval rule, so each stands alone. All are `fix`.

## Dependencies

- `chat-answers-match-the-screen.md`: only PR 7 here needs it. That plan's PR 6 changes which restored requests lose
  their details, in the same branch of `on_restored` and the same sentence of R-2G0T3, and rewords the same warning. It
  does not pass on the saved format, so PR 7 adds that. Its PR 3 adds one line to `on_gap`, which PR 6 here also runs;
  that alone would be only a merge matter.
- `direct-agent-codex.md` (held) also adds a saved format, called 9 "or next sequential number on `main`". Neither plan
  needs the other. PR 7's number is the first one that `main` does not use when it is built, and again at its landing
  rebase. If that is not 9, every 9 in PR 7 and its rule texts becomes the new number N, the distrusted formats "3 to 8"
  and "3–8" end at N−1, and "It has format 8's fields" and "Format 8 is still read" name the format before N. The other
  ranges in R-AE47K are extended from what `main` says then. A format written by any build without PRs 4 to 6 is always
  among the distrusted ones. This keeps the approved meaning, so it is not a block.

No dependency on `failed-restart-keeps-conversation.md` (it changes the session side of a failed Restart, not the
driver) or on `direct-history-survives-restart` (only text in the same files). The planned
`permission-after-turn-hides-reported-action.md` (`tests-direct-agent`) also edits R-2G0T3 and is better built after
this plan.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/direct-approvals-show-the-action`: after claiming the plan, find its directory with
`cargo xtask records path plan/direct-approvals-show-the-action`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/direct-approvals-show-the-action/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-direct-approvals-show-the-action-watchdog.json` in the parent directory of the executing checkout, never
in the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-N40W8 (`CONTRACT/direct-agents.md`): a request shows the exact, untruncated action and options.
- R-0GZCQ, R-EF0DR (`CONTRACT/global.md`): failures are shown with what to do; unsupported configurations are refused
  clearly.
- R-YC4WY, R-QHC43 (`CONTRACT/direct-agents.md`): a withdrawn form says so and shows nothing entered; what `/clear`
  discards and reports.
- R-3VMY2, R-75ND8, R-3XDE5 (`CONTRACT/sessions-restart.md`, as are the next three): Restart resumes exactly the
  captured conversation, or is refused.
- R-0ASFV, R-NWSAY: never put another or a fresh conversation in its place.
- R-C7SQB, R-S249S: a typed conversation ID is never a capture, and without a capture there is no Restart.
- R-K9YVJ, R-TK73X: a named Restart keeps the old capture until the new run reports one; the carried transcript survives
  a refused Restart.
- R-RG0ME, R-K2W85, R-F9K19, R-8J5JV (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): a named conversation is
  a one-time argument; only an agent that can continue nothing withdraws the offer of Restart.
- R-5519D, R-4EKRW, R-W79B6, R-7J8AC (`CONTRACT/durability-and-upgrades.md`): an update never interrupts the agent, and
  state lost on purpose is the maintainer's decision.
- R-A2BX8 (`SHARED/running-sessions.md`): every older saved state stays readable.
- R-3CZP5 (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, as are the rules down to R-S4ME6 unless another
  file is named): Guarded and the YOLO mark; Guarded's own checks don't change.
- R-BWGME: what a `/clear` does when output is lost, and that an unsent request is still awaited.
- R-N0Z5E, R-ZE9PQ: a failed start stays failed; an agent that ends during a `/clear` is an ordinary exit; an uncertain
  turn is shown as such.
- R-8SQ2T, R-650Q4, R-ACCKR: a closed stdout is an error only after five seconds; input is saved before it is sent;
  prompts that can't be sent are dropped with a warning each.
- R-HADPJ, with R-FTVTY, R-K32D7 and R-BQ832 in the module's `INTERNALS.md`: unreadable states are left alone; frozen
  fields stay; a refused opening is not captured, and Restart keeps its target.
- R-AE47K, its unchanged parts: every format stays readable, golden blobs are never regenerated, adopted calls keep
  their IDs.
- R-2G0T3, its unchanged parts: the size bounds count each request on restore and re-checkpoint, and a call started
  after a loss can be asked about and allowed.
- R-GB1W8, its unchanged parts: stray output is noticed a few times, and a reply with neither a result nor an error
  answers nothing.
- R-KMFRF, R-QNCX4 (the module's `INTERNALS.md`): adoption reads on from the checkpoint, and checkpoints are taken in
  state order.
- R-FW5K0: a damaged line that may hold a form is not quoted in a warning.
- R-PS4ZX: one step's messages stay within the bound.
- R-HCKBW: a cancel and a second cancel behave as today.
- R-S4ME6: a prompt sent during a turn leaves running calls running.
- R-5B6V2, R-6A50T, R-77XBE, R-7KWMV, R-3WY57, R-0STE1, R-0HQSX (the stream and its viewers): a repeated start keeps its
  call's ID; a request without details takes only a refusal; the stream's bounds; no time for an unobserved finish;
  phases and the ended session's transcript.
- R-X38P6, R-HRGEV: a wrapper may print to the agent's stdout.
- R-VVYHG, R-ATSYP, R-RRTQ6 (`CONTRACT/direct-agents.md`): lost output is shown; the prompt queue and its keys stay as
  they are; running agents are adopted without a restart.
- R-8XGJP (`CONTRACT/sessions-restart.md`): a refused opening changes no stored conversation, offer or pending state.
- R-JE2Q9, R-CGZ9J (`CONTRACT/harness-antigravity.md`), R-EKYNT (`CONTRACT/session-creation.md`): a named start opens
  the conversation it names, without a check beforehand that it exists; Waiting lasts as long as a request or form does.
- R-FZ8NX (`CONTRACT/durability-and-upgrades.md`), R-SNEXS (`SHARED/running-sessions.md`), R-7ZG3F, R-D5JYH
  (`crates/agent-host/CONTRACT.md`): compatibility of saved data is decided per feature; state the supervisor keeps for
  itself follows its own adoption rules; the agent host keeps the saved state as an opaque blob, and its protocol does
  not change.
- R-F20D9 (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): how a cancelled or unfinished step is drawn.
- R-K9N6P, R-48XTJ (root `INTERNALS.md`, as are the next): only documented protocol; no branch on one agent in shared
  code.
- R-SMCM7, R-F64VS, R-4DGJ9: history records what the maintainer decided and which earlier choice it replaces.

### Must change

Rule files are `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` unless named. Each edit adds the PR's new tests
to the rule's `enforced_by` and a dated `HISTORY.md` entry naming the triage outcome:

- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` for that file's rules,
  `spec-lore/crates/farhelm-proto/HISTORY.md` for R-MG4R6, `spec-lore/HISTORY.md` for R-H4XZZ.
- PR 2's entries say that the 2026-12-24 decision reverses the one of 2026-12-21 for these two cases.
- PR 6's entry says that a damaged message that isn't a notification now counts as lost output, as an over-long one
  does, and that this replaces the treatment confirmed on 2026-12-22 and recorded on 2026-12-23, which cost only the
  running calls' kept details. It also narrows the exemption for a `session/load` replay agreed on 2026-12-23
  (`product-council/decisions/2026-12-23-damaged-message-approval-leftovers.md`): a damaged notification there still has
  no effect beyond the notice, but any other damaged message fails the start, as an over-long one does.
- PR 7's entry says that a waiting request adopted from formats 3 to 8 now loses its details whether or not a loss
  shows. That replaces the choice of 2026-12-22 for formats 3 to 6, and the one in `chat-answers-match-the-screen.md`,
  PR 6, that a session showing no loss keeps Allow. The maintainer accepted on 2026-12-24 that honest requests lose
  Allow once. For formats 7 and 8 it records the maintainer's answer of 2026-12-24, "Take Allow away once", and for
  running calls "Distrust them too".

The edits follow. "Approved" means that the maintainer approved the wording on 2026-12-24; carry it over word for word.

- **R-MG4R6**, `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (PR 1). Follows from the outcomes.
  - Current: "A tool cancelled solely because the turn ended, a load replay finished, or output was lost has no observed
    finish, even when that happens live."
  - Proposed: "A tool cancelled solely because the turn ended, the agent ended, its protocol session failed or was lost,
    a load replay finished, or output was lost has no observed finish, even when that happens live. The agent's end and
    a failed or lost session cancel every running tool, with or without an open turn. A tool reported only by a
    `session/load` replay that is taken back (R-A6JEC) leaves with the replay and gets no finish."
- **R-A6JEC** (PR 3), the mode warning. Follows from the outcome.
  - Current, summary: "Warn when any setting answer, the user's own included, reports another value or omits the
    requested choice."
  - Proposed, summary: "Warn when any setting answer, the user's own included, reports another value or omits the
    requested choice, or, for the user's own mode change, does not say which mode is active."
  - Current: "is a warning saying what the agent reports, and the session keeps what it reported."
  - Proposed, added after it: "A bare success to the user's own permission mode change made with
    `session/set_config_option` is a warning too, saying that the agent did not confirm the mode. R-3CZP5 says when such
    a switch still counts as made, and that a `session/set_mode` request saved by an earlier supervisor is confirmed by
    any success."
- **R-A6JEC** (PR 2). Follows from the outcomes. Approved.
  - Current, summary: "unusable or >128 B opening IDs fail;"
  - Proposed, summary: "unusable or >128 B opening IDs, a resume or load answered with another conversation, and a
    protocol version other than 1 fail;"
  - Current: "When neither is advertised, or the one tried last fails, the conversation cannot be continued."
  - Proposed, added after it: "Nor can it when the answer to either names another conversation: the start fails at once,
    with no `session/load` tried after such an answer to `session/resume`. The error names both conversations. Farhelm
    sends the other one nothing and never reports it for capture, so an earlier capture stays and Restart stays offered
    on it. An answer that names none continues the one asked for."
  - No current rule on the version. Proposed, before "An agent that answers the opening": "An agent that answers
    `initialize` with a protocol version other than 1 fails the start before a conversation is opened. The error names
    both versions, says that no prompt was sent and says what to do. An earlier capture stays and Restart stays offered
    on it, since an update of the agent or of Farhelm can settle it. An agent that names no version is taken to speak
    version 1."
- **R-H4XZZ**, `CONTRACT/sessions-restart.md` (PR 2). Follows from the outcome. Approved. The summary stays.
  - Current: "That identifier is the accepted report: Farhelm talks to the agent directly, so no hook or callback is
    involved, and hook reports for such a session are refused."
  - Proposed: "That identifier is the accepted report, except that a resume or load answer naming another conversation
    than the one asked for is refused and fails the start (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC).
    Farhelm talks to the agent directly, so no hook or callback is involved, and hook reports for such a session are
    refused."
- **R-A6JEC** (PR 3), the effort. Follows from the outcomes.
  - Current: "a value is sent although it looks current only while the agent has not yet reported the new conversation's
    options."
  - Proposed: "a value is sent although it looks current only while the agent has not yet reported the new
    conversation's options, or, for an effort behind a model just sent, until the model's own answer reports them."
  - Current: "Effort is sent although it looks current until that answer reports the options;"
  - Proposed: "Effort is sent although it looks current until that answer reports the options, whatever the agent
    reports before it;"
- **R-2G0T3** (PR 4). An approval rule made stricter; follows from the outcome, which gives the behavior. Approved.
  - Current: "more than 512 paths or parts, more than the bounds above,"
  - Proposed: "more than 512 paths or parts, more than 64 options, an option whose wording is over 1 KiB, more than the
    bounds above,"
- **R-2G0T3** (PR 5). An approval rule made stricter; the outcome names the rule and gives the behavior. Approved.
  - Current: "the driver does not know the call's own title then, so it cannot tell whether the request's title hides
    it."
  - Proposed, added after it: "A `tool_call` for a call still running is such an update: a field it leaves out stays as
    last reported, and when the action was not kept, only one giving the title, paths and body makes it known again.
    Only a new call's start takes a field it leaves out as empty."
- **R-2G0T3** (PR 6). The outcome names the rule and gives the behavior: more is withdrawn, nothing more can be
  approved. Approved.
  - Current, summary: "a stdout line dropped past 4 MiB counts as a gap unless it starts as a notification,"
  - Proposed, summary: "a stdout line dropped past 4 MiB, or a damaged protocol message other than stdout's unfinished
    last line, counts as a gap unless it starts as a notification,"
  - Current, summary: "a notification dropped past 4 MiB, a broken JSON line or a tool message without a readable call
    ID"
  - Proposed, summary: "a notification dropped past 4 MiB or damaged, another broken JSON line or a tool message without
    a readable call ID"
  - Current: "In a live conversation, two more messages have the effect of a notification dropped past 4 MiB, since the
    driver cannot tie them to a call: a line that starts as a JSON object but does not parse, and a tool message without
    a readable call ID. After them no running call's action is kept,"
  - Proposed: "A line that starts as a JSON object but does not parse is a damaged protocol message when one of the
    member names readable at its start is a JSON-RPC message's (`jsonrpc`, `id`, `method`, `params`, `result` or
    `error`), or when it opens with a quoted member name that cannot be read. It is handled as a line dropped past 4 MiB
    is: as a gap, unless its first bytes show a notification. When it counts as a gap, the transcript always says that a
    message was ignored, however many stray lines were noticed before (R-GB1W8). A banner or log line that starts with a
    brace and shows neither is not a damaged message, so it never fails a start. A stray line that does open with one of
    those names cannot be told from a damaged message, so it counts as one and can fail a start. The unfinished last
    line when stdout closes is not a damaged message either: the agent's exit, or the closed-output error (R-8SQ2T),
    settles what still waits. In a live conversation, three more messages have the effect of a notification dropped past
    4 MiB, since the driver cannot tie them to a call: a damaged notification, any other line that starts as a JSON
    object but does not parse, and a tool message without a readable call ID. After one of them no running call's action
    is kept,"
- **R-GB1W8** (PR 6). The outcome names the rule. Approved.
  - Current, summary: "though a broken JSON line can make later permission requests be cancelled (R-2G0T3; detail)."
  - Proposed, summary: "though a broken JSON line can count as lost output, which is always noticed, or make later
    permission requests be cancelled (R-2G0T3; detail)."
  - Current: "except that a line that starts as a JSON object but does not parse can also make later permission requests
    be cancelled, as can a tool message without a readable call ID, which is noticed once per kind (R-2G0T3)."
  - Proposed: "except that a damaged protocol message is handled as an overlong line is, as lost output that is always
    noticed unless it starts as a notification, and that a damaged notification, another line that starts as a JSON
    object but does not parse, or a tool message without a readable call ID, which is noticed once per kind, can make
    later permission requests be cancelled (R-2G0T3)."
- **R-2G0T3** (PR 7). The outcome and the maintainer's answer give the behavior. Approved.
  - Current, as `chat-answers-match-the-screen.md` leaves it: "or from a format 3 to 6 one whose open turn is marked
    uncertain or whose current run lost output, or may have, whose details are dropped, R-AE47K"
  - Proposed: "or from a format 3 to 8 one, whose details are dropped because an older build may have misread, shortened
    or lost them, R-AE47K"
- **R-AE47K** (PR 7). The outcome and the maintainer's two answers give the behavior. Approved.
  - Current: no rule on misread details.
  - Proposed, after the paragraph on adopting formats 1–6: "Builds that wrote formats 3–8 could misread, shorten or lose
    what a request or tool call message said, and the state cannot tell. Adopting one drops the details of every waiting
    permission request, which can then only be refused, with a warning (R-2G0T3). It also drops the kept action of every
    running call. Unless a loss retired it, the call keeps running under its ID, and a request about it is cancelled
    until the agent gives the call's whole action again (R-2G0T3)."
  - Current: "Format 8 is what this build writes."
  - Proposed: "Format 9 is what this build writes. It has format 8's fields; the number tells its requests apart from
    those of earlier builds. Format 8 is still read and adopted."
- **R-AE47K** (PR 7), the format numbers that follow from it. Routine.
  - "Under format 8 the waiting questions" becomes "Under formats 8–9 the waiting questions". The ranges "formats 7–8",
    "formats 6–8", "Formats 5–8" and "formats 3–8" (for `open_tools`) end at 9. "Formats 1–7" for the question fields
    stays.
  - `enforced_by` gains format 9's golden tests, for decoding and for adoption by a real runtime.
- **R-2G0T3** (PR 7), `enforced_by`. Routine: `an_exact_fit_pair_survives_format_four_adoption` becomes
  `an_exact_fit_pair_survives_adoption`, and the runtime adoption test for format 9 is added, since it shows that a
  request about a call started after a loss keeps its details and Allow across a restart.

### Concerns

- R-3BX7G (supervisor wire): no. Events and inputs keep their shape and the protocol version stays.
- R-6D400 (terminal and agent host wire): yes, for adoption only. PR 7 changes how older saved formats are adopted and
  writes a format 9. No frame changes. Contracts: R-AE47K, `crates/agent-host/CONTRACT.md`,
  `crates/terminal-host/SPEC.md`, `SHARED/running-sessions.md`.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no store, schema or default changes. The agent host's saved state is under R-QMPWJ.
- R-QMPWJ (running sessions): yes. Agents running across the update are adopted without a restart, and their waiting
  requests can only be refused when an older format holds them (R-AE47K, R-HADPJ). An older supervisor cannot read a
  format 9 state and leaves the agent alone (R-HADPJ).
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no default changes. The saved format becomes 9, which an older supervisor
  refuses. An older supervisor could already save a request without details (R-2G0T3).
- What survives a restart, or what a running session needs after an update: yes, as under R-QMPWJ.
- Installer or updater layout, Mac bundle, release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no. Over its protocol, an agent can get more
  requests answered cancelled, and an effort setting it already has.
- Outbound connection, credential flow, trust decision or destructive action: yes, approvals (R-N40W8, R-2G0T3). Each
  change only makes them stricter.
- A per-harness or per-provider branch outside the allowed places: no. The changes are in the shared ACP driver.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 776578).
>
> ### What is done
>
> This plan is about sessions in Farhelm's chat view, shown as Antigravity (Farhelm). Before, a permission request could
> show less than the agent was asking for, or leave the session waiting forever, and a session could run with another
> conversation, model, effort or mode than you chose without saying so. On 2026-12-24 you decided how each of the twelve
> problems behind this should be settled, and the plan follows those decisions. You now see the whole action and every
> answer, or the request is cancelled and Farhelm says why, and a session runs with what you chose or tells you that it
> doesn't.
>
> All of it is built, in seven draft pull requests: [#6247](https://github.com/scode/farhelm/pull/6247/changes),
> [#6249](https://github.com/scode/farhelm/pull/6249/changes),
> [#6250](https://github.com/scode/farhelm/pull/6250/changes),
> [#6251](https://github.com/scode/farhelm/pull/6251/changes),
> [#6270](https://github.com/scode/farhelm/pull/6270/changes),
> [#6272](https://github.com/scode/farhelm/pull/6272/changes) and
> [#6276](https://github.com/scode/farhelm/pull/6276/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is written.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has reviewed the wording of these
> new messages. All of them appear in the conversation of an Antigravity (Farhelm) session. Words in square brackets
> vary.
>
> - Warning, when a message from the agent can't be read: "ignored a damaged message from the agent".
> - Warning, when a request has more than 64 answers: "the agent asked for permission with more choices than Farhelm
>   shows; the request was cancelled".
> - Warning, when an answer is too long to show whole: "the agent asked for permission with a choice whose wording is
>   longer than Farhelm shows; the request was cancelled".
> - Warning after an update, about a request that was already waiting: "an earlier version of Farhelm saved a waiting
>   permission request whose details may be incomplete or outdated, so Farhelm no longer shows them, and the request can
>   only be refused". If the request offers no way to refuse, "; the request offers no choice that refuses, so any
>   answer cancels it" replaces ", and the request can only be refused".
> - Error, when a Restart lands in another conversation: "Restart could not continue conversation [ID]: the agent opened
>   conversation [other ID] instead, and Farhelm sent it nothing. Restart never continues in another conversation, so
>   the session did not start; Replace starts the session over". The part about the other conversation is new, and the
>   sentence after it changed.
> - Error, when a start that names a conversation lands in another one: "Could not continue conversation [ID]: the agent
>   opened conversation [other ID] instead, and Farhelm sent it nothing. A start that names a conversation never
>   continues in another one, so the session did not start; Replace starts the session over". If a first prompt was
>   typed, it adds "and the initial prompt was not sent" after "did not start". The same parts are new or changed.
> - Error, when the agent speaks another protocol version: "the agent answered with protocol version [version], but
>   Farhelm supports only version 1, so the session did not start and no prompt was sent; it needs another version of
>   the agent or of Farhelm". When a conversation was asked for, it says "conversation [ID] was not opened" instead of
>   "the session did not start".
>
> One older warning now also appears in more cases, unchanged: "The agent accepted the request for mode [mode] but
> didn't confirm which mode is active."
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** An earlier
>    plan that stopped for the same reason was settled this way, on the machine of the agent that lands the plans. The
>    next agent to take this plan applies the findings and delivers. This needs nothing from you as long as that machine
>    is still signed in. Otherwise it costs you one sign-in to Antigravity, on that machine or on the one this plan ran
>    on.
> 2. **Accept the wording as it is above, for this plan only.** The next agent delivers without the review, and the
>    report says so. The risk is limited to clumsy wording in a few rare messages, which can be changed later.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable,
> because these fixes stop approvals that show less than the agent asked, and shouldn't wait long for wording.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`c57765ec..1fea7061`, #6247 to #6276). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- All eight findings are in Farhelm's messages for sessions it runs directly. Before you take a finding's wording, check
  in the code how the sentence is put together and shown:
  - Some of these texts are fragments that Farhelm places inside a longer sentence (a reason after a colon, a phrase
    after "the agent asked for permission"). A fragment stays lowercase and without a period. A text that stands alone
    may be a full sentence. Check that it still reads well both in the transcript and in the session's error line, and
    that it matches the messages next to it.
  - Finding 5 (an agent that speaks another protocol version): the advice has to be true for an agent that is newer and
    for one that is older than Farhelm supports.
  - Finding 8 (a permission request saved by an earlier version): take the wording only if it is true that any choice
    cancels the request and none approves it. The other message that shares the same ending must also stay grammatical.
- Wording only. What a permission request shows, which answers it offers and what each answer does must not change.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:319` — Antigravity (Farhelm) session transcript
   warning notice (`DAMAGED_MESSAGE`, emitted when a damaged JSON-RPC message arrives from the agent)
   - **Before**: `"ignored a damaged message from the agent"`
   - **After**: `"Farhelm ignored an unreadable message from the agent."`
   - **Why**: Lowercase, subjectless standalone warning fragment (Rule 4; compare capitalized sentences in
     `acp.rs:2468,3352,4366,5680`), and "unreadable" is plainer than "damaged" for a malformed protocol line while
     preserving that a message was ignored (`spec: R-2G0T3`).

2. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:2124-2126` — Antigravity (Farhelm) session
   transcript error notice and session list row (`Error — ...`) when Restart fails to continue a conversation
   (`cannot_continue`, `plan.restart == true`)
   - **Before**:
     `"Restart could not continue conversation {conversation}: {why}. Restart never continues in another conversation, so the session did not start; Replace starts the session over"`
   - **After**:
     `"Restart could not continue conversation {conversation}: {why}. Restart never switches to another conversation, so the session did not start. Replace starts the session over."`
   - **Why**: Stilted phrasing ("continues in another conversation") and semicolon-chained recovery clause (Rule 3);
     keeps the existing `Replace` action and `Replace starts the session over` wording (`spec: R-A6JEC`).

3. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:2137-2139` — Antigravity (Farhelm) session
   transcript error notice and session list row (`Error — ...`) when starting a session with a specified conversation ID
   fails to continue it (`cannot_continue`, `plan.restart == false`)
   - **Before**:
     `"Could not continue conversation {conversation}: {why}. A start that names a conversation never continues in another one, so the session did not start{prompt}; Replace starts the session over"`
   - **After**:
     `"Could not continue conversation {conversation}: {why}. Farhelm never switches to a different conversation when you ask for a specific one, so the session did not start{prompt}. Replace starts the session over."`
   - **Why**: Internal/spec jargon ("A start that names a conversation"), stilted phrasing ("continues in another one"),
     and semicolon-chained recovery clause (Rules 1 and 3; `spec: R-A6JEC`).

4. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:2294` — Antigravity (Farhelm) session transcript
   error notice and session list row (reason interpolated as `{why}` in `cannot_continue` when the agent opens a
   different conversation)
   - **Before**: `"the agent opened conversation {} instead, and Farhelm sent it nothing"`
   - **After**: `"the agent opened conversation {} instead, and Farhelm didn't send anything to it"`
   - **Why**: Stiff, awkward phrasing ("sent it nothing") instead of plainspoken English (Rule 3).

5. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3660-3668` — Antigravity (Farhelm) session
   transcript error notice and session list row (`Error — ...`) when the agent answers `initialize` with an unsupported
   protocol version
   - **Before**:
     `"the agent answered with protocol version {}, but Farhelm supports only version {ACP_PROTOCOL_VERSION}, so {outcome} and no prompt was sent; it needs another version of the agent or of Farhelm"`
     (with `{outcome}`: `"the session did not start"` or `"conversation {} was not opened"`)
   - **After**:
     `"The agent reported protocol version {}, but Farhelm only supports version {ACP_PROTOCOL_VERSION}. {outcome} and no prompt was sent. Update Farhelm or use a compatible version of the agent."`
     (with `{outcome}`: `"The session did not start"` or `"Conversation {} was not opened"`)
   - **Why**: Lowercase standalone error, semicolon-chained run-on, ambiguous pronoun ("it needs..."), and passive
     requirement instead of an actionable next step that covers both newer and older agents (Rules 3 and 4;
     `spec: R-A6JEC`).

6. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:4085` — Antigravity (Farhelm) session transcript
   warning notice (composed inside `cancel_permission`:
   `"the agent asked for permission {refusal}; the request was cancelled"`)
   - **Before**: `"with more choices than Farhelm shows"`
   - **After**: `"with more choices than Farhelm can show"`
   - **Why**: Unnatural habitual present tense ("than Farhelm shows") reads as a preference rather than a display limit;
     neighbouring `acp.rs:4172` uses "cannot show" (Rule 3; `spec: R-2G0T3`).

7. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:4099` — Antigravity (Farhelm) session transcript
   warning notice (composed inside `cancel_permission`:
   `"the agent asked for permission {refusal}; the request was cancelled"`)
   - **Before**: `"with a choice whose wording is longer than Farhelm shows"`
   - **After**: `"with a choice too long for Farhelm to show"`
   - **Why**: Wordy, stilted phrasing ("whose wording is longer than Farhelm shows") instead of plain English matching
     neighbouring `acp.rs:4091` and `4172` (Rule 3; `spec: R-2G0T3`).

8. **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:6200-6215` — Antigravity (Farhelm) session
   transcript warning notice when restoring a waiting permission request saved by an earlier version of Farhelm
   (`DETAILS_OUTDATED` and `refusal_only_notice`; note `DETAILS_NOT_SAVED` at `acp.rs:6192` shares `refusal_only_notice`
   and should also capitalize its opening `"An earlier version..."` if `refusal_only_notice` starts a new sentence)
   - **Before**:
     - `DETAILS_OUTDATED`:
       `"an earlier version of Farhelm saved a waiting permission request whose details may be incomplete or outdated, so Farhelm no longer shows them"`
     - `refusal_only_notice`: `"{why}, and the request can only be refused"` /
       `"{why}; the request offers no choice that refuses, so any answer cancels it"`
   - **After**:
     - `DETAILS_OUTDATED`:
       `"An earlier version of Farhelm saved a waiting permission request whose details may be incomplete or outdated, so Farhelm hid them"`
     - `refusal_only_notice`: `"{why}. You can only refuse this request."` /
       `"{why}. It has no option to refuse, so choosing any option cancels it instead of approving it."`
   - **Why**: "no longer shows them" sounds like a removed feature rather than hiding this request's untrusted saved
     details; lowercase run-on/semicolon-chained clauses and stiff phrasing ("offers no choice that refuses");
     explicitly reassuring users in the no-refusal case that choosing an approval-labeled option cancels rather than
     approves prevents confusion on the ask bar (Rules 3, 4, and 6; `spec: R-2G0T3`).
