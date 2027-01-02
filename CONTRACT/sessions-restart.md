+++
kind = "spanning"
scope = "Restart resumes exactly the session's own conversation, identified only by explicit harness reports; when Restart asks, what it keeps and what it refuses; interrupted sessions; accepted tracking gaps; a valid Resume is never faked"
+++

# Restart and resume

This part is the promise that Restart preserves the session's conversation. It spans the GUI, the helm, the supervisor,
the agent hooks and the terminal hosts: any of them can break it. Restart with's launcher is in the sessions-lifecycle
part, Skip session confirmations in the destructive-consent part, and each harness's own capture details in its harness
part.

## Summary

**What Restart promises**

- R-75ND8: Restart relaunches the agent in the same working directory and resumes the session's own conversation; it
  always preserves the conversation, except R-KFY26's missing Claude transcript and R-X7AK4 (accepted tracking gaps:
  R-BPTZ2, R-J0AV3, R-GC9N8, R-AZTQ6, R-YA6QK, R-6HGQG, R-WB6GW, R-T7RS3, R-6BT3F, R-ESR6G's visible or hidden Claude
  `--settings` and R-Q6EV7's older launches with a bare `--` in Custom flags; evidence loss: R-XH7Z4).
- R-3XDE5: Restart is offered only when Farhelm knows the agent type, has captured the conversation and can resume it;
  otherwise Restart is unavailable, never a fresh start or another command (only R-KFY26 runs a fresh command, see also
  R-X7AK4 and R-Q6EV7's older launches). Codex (Farhelm) needs a confirmed root (R-S249S) and checks it again on Restart
  (R-93YG7).
- R-KFY26: When the session's Claude conversation has no recorded finished turn and its reported transcript file is
  missing after stop, Restart runs the start command, clears the capture (R-XV9Y4) and notifies, naming the dropped
  conversation — the only case Restart runs a fresh command (see R-X7AK4; named/plain-ID/pre-stop exceptions in detail).
- R-8NVQA: Restart is the only relaunch mechanism: the resume offered on an interrupted session is the same operation,
  and there is no fresh-restart variant.
- R-1B2H0: Bash and Zsh sessions have no conversation to resume: their Restart actions are unavailable, and Replace
  starts a fresh shell.
- R-2S4A6: Restart may carry changed launch settings (Restart with) but never changes the launch kind, agent type, host
  or working directory.
- R-2TAFE: Restart makes no promise that a second press is harmless.

**Asking before Restart**

- R-ZHVGQ: Restart asks before stopping work, including confirmed background work while Waiting (accepted Codex and
  Claude child-permission gap in detail). It needs no stop confirmation for an idle, merely waiting or unknown live
  agent. A recovered chat found working still needs consent. Resuming an active or unknown Codex (Farhelm) goal always
  needs separate consent (R-D5TWK). Help for Restart, Restart with and bulk Restart explains that Restart can stop
  background jobs even when the agent is idle or has exited, and leaves separate terminal tabs running. For Claude
  (Farhelm), warn in that help and existing confirmations that work may continue and incur charges. Require consent to
  enable it again (R-XAMK5).
- R-2AHS7: The supervisor rechecks the agent and its background work before stopping, including on a recovered chat
  (single check before conversation verification without a live runtime, detail). If work started after an unconfirmed
  click and is still in progress at that check, the supervisor refuses Restart. Check the goal separately (R-D5TWK).
- R-9H18Q: Replace asks unless session confirmations are skipped. The marked bar's Restart/Replace asks once before any
  replacement under the same rule. Even with Skip on, always ask for a replacement that would close open terminal tabs,
  replace a session with an unreliable last status or strand an unsent draft or recovery text (R-WP6AH, R-CR7XB).
  Identify the replacements and the losses in that question. Keep the exclusions in R-HEN3Y. An agent's Replace is
  answered on its approval card or by a host permission instead (R-RS4TZ).

**The terminal across Restart**

- R-TK73X: Restart's new terminal starts with the old one's scrollback above a blank screen in default modes, trimmed
  oldest-first to the new terminal's limits (accepted gap in detail); a directly integrated agent's Restart keeps the
  old transcript above a separator (tool calls it left unfinished shown cancelled), or replaces it with the agent's own
  replay of the conversation. When there's no conversation content to carry, as after a reboot, Antigravity (Farhelm)
  asks for that replay if available, unless retrying by resume after an interruption (refusal, empty replay and retry in
  detail). After either come the new run's warnings and those from earlier attempts that never got the agent ready in
  that conversation (lost host and clear exceptions in detail). Even without a transcript, Restart carries messages the
  agent didn't get or may not have got and warns about them (R-ACCKR).
- R-KZ016: If the new terminal does not start, a failed start Farhelm confirms has ended keeps the previous terminal for
  another Restart; an unconfirmed one leaves the session with no terminal; a directly integrated agent's next Restart
  still brings the old conversation back while the process holding it runs (exceptions in detail). If Restart stopped a
  running agent and the new one then definitely failed to start, the restored session shows that the user stopped it
  (R-ZKTPS). Otherwise it shows what it showed before or that the start is unconfirmed. When Farhelm knows that Restart
  stopped the old agent, the error message says so.
- R-8Y3CF: Restart starts with an empty terminal when the old scrollback cannot be read or copied, or when the old
  terminal is gone; a directly integrated agent's Restart is refused instead while its old conversation is still there
  but cannot be read (R-KZ016).
- R-YHMHC: Restart never paints a captured screen into the relaunched terminal: it is blank until the new agent draws,
  and the previous run's last visible frame is lost.
- R-RS0C3: Restart touches the agent terminal only; the session's open terminal tabs keep running until closed.
- R-N3XXK: After a Restart request has waited about two seconds, the sidebar row, session header and interrupted-session
  card share a spinner, the host and elapsed seconds until the reply. If a sent request's answer is lost or unusable
  before the helm's deadline, the session says the agent may already have restarted and to check when the host returns.
- R-S3ZQR: When Restart or Restart with… outlasts the 20-second host reply bound, the session shows a neutral waiting
  line pointing to the session list and Notifications. It clears when the restart settles, even if the session was live
  before and after (exceptions in R-FYHV7). Late failures and unconfirmed outcomes appear in Notifications.

**Interrupted sessions**

- R-DYVAN: An interrupted session stays Interrupted when the user opens it and declines resume.
- R-C5FE4: An interrupted session offers Restart when it can resume; Replace starts a fresh shell for an interrupted
  Bash or Zsh session; the user can also delete it.

**Conversation tracking and its accepted gaps**

- R-6HGQG: Conversation reports made while a host's supervisor is down wait on the host and are applied when it returns,
  so a later Restart uses the recorded conversation (accepted gap in detail: some reports whose session's terminal is
  gone).
- R-BPTZ2: After a session or its conversation is replaced, Restart may resume the previous conversation within a brief
  window, and Farhelm may then keep following it (accepted). For an agent in a terminal, an unnamed Restart refuses
  before stopping while Farhelm is still retrying a failed read of a waiting report within its bounded retry window. A
  change recorded while Restart runs can also make it refuse after the agent was stopped, sometimes with no Restart on
  offer afterwards (accepted, detail). Codex (Farhelm) and Claude (Farhelm) refuse a stale Restart across a committed
  clear. For other directly integrated agents, Restart can keep the matching conversation and transcript it selected if
  a clear completes after that decision. It still refuses a mismatch already visible at the decision, even across a
  later start that hasn't opened a conversation (detail). Prompts the clear still holds when the old run closes are kept
  as undelivered. Stopping a working agent still needs consent (R-2AHS7).
- R-Q6EV7: A new conversation Farhelm never learns of, leaving it undiscoverable long term, is a defect, except where an
  accepted gap names it (R-WB6GW, R-T7RS3, R-6HGQG's reports that can't be tied to their launch, R-6BT3F's OMP agents,
  R-AZTQ6's clock set back, R-YA6QK's unreported Grok `/new`, R-ESR6G's visible or hidden Claude `--settings` and older
  launches with a bare `--` in Custom flags, in detail).
- R-J0AV3: When tracking silently stops updating under a recorded conversation, resuming that conversation is an
  accepted consequence of the underlying bug, not a separate defect.
- R-GC9N8: A conversation learned just before an OS crash or power loss may be forgotten; Restart may then have nothing
  to resume or resume the one recorded before it (accepted).

**Conversation identity**

- R-3VMY2: For agents with conversation-identity integration, Restart resumes exactly the conversation captured for that
  session, even when sessions share a working directory (exceptions in R-KFY26, R-X7AK4 and R-Q6EV7's older launches).
- R-4JAN2: Conversation-identity integration is required for Claude Code, Codex, Goose, Pi, Muse, Grok, Antigravity
  (TUI) and the directly integrated harnesses (Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm)), subject to
  the accepted gaps in this part and the harness parts.
- R-H4XZZ: Farhelm identifies an agent's conversation only from the harness's own explicit, accepted report, never by
  scanning vendor state or inference. A directly integrated harness reports the conversation over its protocol. For
  Codex (Farhelm) only the persistent root in the opening reply counts. For Claude (Farhelm), neither Open nor the Clear
  result confirms a fresh conversation. Require a matching root report for a user submission (R-S249S).
- R-A01NM: Every identity report through an external hook or extension channel carries a closed vendor discriminator; a
  report for a session of another agent type is refused before vendor state is read. The discriminator routes; it does
  not prove.
- R-EV9NR: Report senders that predate the vendor discriminator fail closed rather than reporting untagged.
- R-8XGJP: A refused identity report changes nothing: no stored identity, no offer, no pending state.
- R-C7SQB: A conversation selector entered in New, Clone, Replace with or Restart with is a one-time start argument,
  never a captured identity.
- R-K9YVJ: For harnesses that report a named start through the ordinary path (detail), a named Restart with keeps the
  old capture until an accepted report replaces it, unless R-7ST9B clears it (accepted gap in detail).
- R-7ST9B: A named Restart with clears the old capture when conversation hooks are off for the agent or its reporter's
  extension cannot be prepared (abort rules in detail).
- R-XAP08: Cursor and OpenCode named starts do not gain a later plain Restart.
- R-JY2D3: Unreliable heuristics such as correlating vendor files with a launch are not supported; checking the exact
  file a report names is verification, not identification.
- R-S249S: A launch with no accepted report has no captured identity and refuses Restart, including after a fresh
  terminal Claude start clears capture (R-XV9Y4, Grok/Antigravity notes and R-1DHJ0 in detail). For Claude (Farhelm),
  suggest a new session to preserve history. Otherwise point to Restart with… where the launch is known to offer it,
  then to Replace / Replace with (R-2RVX3). Before showing a new Codex (Farhelm) root, including after `/clear`, durably
  withdraw any previous capture for that run. Keep Restart unavailable until Codex accepts or completes the first user
  turn or a cold read verifies the root. Confirmation cannot guarantee that Codex has flushed the record. Claude
  (Farhelm) withdraws capture before sending Clear. A fresh conversation needs a matching root report for a user
  submission before Restart.
- R-SMPC8: Identities stored by earlier versions remain usable under the same per-type Resume rules, whatever their
  source. Old Grok additionally requires proof that unified Grok can reopen that conversation using the unchanged stored
  command and permissions.

**Vendor-owned state**

- R-5JTFV: Conversation capture uses the agent's record directories read-only.
- R-AHMF8: Farhelm changes an agent's configuration only for the opt-in Claude trust edit, the opt-in Grok and
  Antigravity hook files, the folder or git repository Grok itself saves when a launch passes a trust flag (R-NGR7Y),
  removing that entry when a managed checkout goes (R-7WKQ4), four automatic edits (R-BEPWX, R-DJAXT, R-3TB7V, R-XM628)
  and Codex's temporary Farhelm-named per-session profile files in `$CODEX_HOME`, which leave `$CODEX_HOME/config.toml`
  untouched and are unlinked best-effort on unwind, Restart and Delete (crash leftovers accepted); where Farhelm owns
  the agent's setup, such as a host it bootstraps with an agent configuration for the user, the limit does not apply.
- R-TMZS8: A hook passed on the command line for one launch is allowed because it writes nothing the vendor owns and
  cannot outlive its launch; vendor-owned state is the boundary. Codex's temporary Farhelm-named per-session profile
  file in `$CODEX_HOME` is an allowed exception: it leaves the user's own `config.toml` untouched and is unlinked
  best-effort on unwind, Restart and Delete (crash leftovers accepted, R-7NVTN).

**Checking agent files**

- R-YM7VK: Agent files on an execution host are trusted host state, read only when a decision needs what the report does
  not give: admission, confirming a pending conversation, or Restart's exact-target check.
- R-JCVYT: For Antigravity (TUI), report admission reads only the first record of the transcript the callback names.
- R-4D6R9: Capture passes, session lists and info, and replayed creates use the stored binding for an admitted Codex
  transcript or Grok conversation record set without reading the files. Restart checks for subsequent file changes.
  Farhelm never polls these files.
- R-816JY: At Restart's exact-target check a missing file or a different conversation withdraws Resume, and a read
  failure refuses that Restart and keeps Resume; none of these launches an agent (Claude's transcript excepted:
  R-8DKG3). See detail for notification and retry wording.
- R-8DKG3: Claude's transcript check applies only without a recorded finished turn (R-KFY26), only tests whether the
  file exists and never refuses or withdraws; a missing file makes Restart run the start command and notify (R-KFY26),
  and that fresh start clears the capture (R-XV9Y4); an unreadable one resumes as usual.

**Process layout**

- R-JJ44G: Claude, Muse, Codex, Grok, Antigravity and custom agents tolerate a resident Bash above the agent or wrapper;
  OMP loses capture in one such layout (accepted gap in detail).
- R-H03G0: Farhelm does not infer or repair a command's process layout.

**When Resume is withdrawn**

- R-XH7Z4: Once a session cannot resume its conversation any more, Farhelm need not keep every remaining capture field
  through a definitive failed restart or other recovery transition when keeping it would add meaningful complexity
  (accepted; bounded by R-0ASFV).
- R-0ASFV: The capture-evidence allowance of R-XH7Z4 never permits turning a valid Resume offer into a fresh launch, or
  silently substituting another conversation.
- R-NWSAY: Historical captures are never rewritten to look proven, and Resume is never silently turned into a fresh
  start (accepted exception: R-Q6EV7's older launches). Only R-KFY26's missing Claude transcript makes Farhelm run a
  fresh command. R-X7AK4 is visible.

## Rules

### R-75ND8: Restart preserves the conversation

R-3VMY2 says exactly which conversation that is. Restart always means the conversation is preserved. A Claude session
without a recorded finished turn whose reported transcript does not exist starts fresh and says so (R-KFY26). Grok Build
2.x itself can open a new conversation after a visible failure (R-X7AK4). The accepted tracking gaps under which Restart
may resume an earlier conversation or none are R-BPTZ2, R-J0AV3, R-GC9N8, R-AZTQ6, R-YA6QK, R-6HGQG, R-WB6GW, R-T7RS3,
R-6BT3F, R-ESR6G's Claude launches with hooks skipped or overridden by `--settings` and R-Q6EV7's older launches with a
bare `--` in Custom flags. R-XH7Z4 only lets capture evidence go once the session cannot resume, bounded by R-0ASFV.

Restart of Codex (Farhelm) can fail even after confirmation of the root. It never substitutes another conversation for
the one the supervisor checked (R-93YG7).

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_restart_runs_the_filled_resume_command,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_interrupted_hook_reported_session_resumes_its_conversation

### R-3XDE5: Restart is offered only when it can resume

Restart is offered for an agent launch of an agent type with conversation reporting, or a command launch that declared
such an agent type and opted into Resume. When Farhelm knows it cannot resume, Restart is unavailable rather than
starting fresh or running some other command; Replace or Replace with is how such a session starts over. A Restart that
silently loses the conversation is a bug, not a fallback, apart from the accepted cases R-BPTZ2, R-J0AV3, R-GC9N8,
R-AZTQ6, R-YA6QK, R-6HGQG, R-WB6GW, R-T7RS3 and R-6BT3F name, R-ESR6G's Claude launches with hooks skipped or overridden
by `--settings` and R-Q6EV7's older launches with a bare `--` in Custom flags. Only R-KFY26 runs a fresh command. Grok
Build 2.x may itself open a new conversation after a visible failure (R-X7AK4).

For Codex (Farhelm), knowing the root thread ID alone does not establish that Codex can reopen it (R-S249S). A later
failure to resume is visible. Never fall back to a fresh thread or a thread from before `/clear`. Recheck the capture,
the saved record and other live owners on the host (R-93YG7).

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::only_a_resume_offer_relaunches,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::the_restart_offer_reflects_exactly_what_could_honestly_be_run

### R-KFY26: A missing Claude transcript

This covers a conversation Claude never saved, as before its first prompt. A finished turn is recorded when Farhelm
admits Claude's `Stop` for the conversation the session is in, and lasts until Farhelm admits a report of another
conversation; older builds recorded none. With one, Restart resumes by ID whether or not Farhelm can see the file. If
Claude cannot find it, Claude says so and exits; Farhelm starts nothing else and keeps the ID. When Restart does run the
start command, a Restart with runs the replacement launch's, not the old one's. R-0ASFV limits only the evidence
allowance of R-XH7Z4, not this case.

Accepted gap: a conversation with real content still starts fresh, with the notification, when its file is missing and
no finished turn is recorded: its first turn was interrupted, the report was lost or refused, the session left the
conversation and came back, or an older build stored the capture, and no turn has finished since.

Exceptions: a named restart (a Restart with that names a conversation) and a capture stored as a plain ID (the cases are
R-D91AD's) skip the check. The start command is prepared before anything is stopped, through the same pre-stop checks as
the resume command (custom program expansion, a command launch's placeholder check, the executable-argv rule); one that
fails them only loses the fresh option, and the Restart resumes unchecked, with a warning in the supervisor log
(R-3NW63).

Why: Claude refuses to resume a conversation it never saved. A missing file alone does not show that: the folder may
have changed or a wrapper may hide the file.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_finished_turn_resumes_a_conversation_whose_file_is_missing,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::leaving_a_conversation_forgets_its_finished_turn,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::restart_with_starts_the_replacement_when_nothing_was_saved

### R-8NVQA: One relaunch mechanism

For a clean conversation the user uses Replace, or creates a new session in the same directory.

enforced_by: review

### R-1B2H0: Shell sessions have no Restart

enforced_by: review

### R-2S4A6: What Restart may and may not change

Restart with is in the sessions-lifecycle part. If a harness rejects a changed model or other setting while resuming,
that is an ordinary launch failure; the user restarts again with settings the harness accepts.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::restart_with_keeps_kind_and_type_and_needs_a_resume_command,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restart_with_refuses_a_launch_kind_change_without_changing_settings

### R-2TAFE: No idempotence promise

enforced_by: review

### R-ZHVGQ: When Restart asks

For Claude (Farhelm), explain in Restart help and existing confirmations (including marked sessions and agent requests)
that Claude may continue work and incur charges. If disabled, require explicit consent to enable it (R-XAMK5) before
dispatch.

The question about stopping work covers only the old run. A saved Codex (Farhelm) goal can start work on the new run
before the first message. Check and ask separately under R-D5TWK, including on the interrupted card and in Restart with.
Skip session confirmations never waives this question.

A working agent's Restart confirms, stops the agent, then relaunches. Running counts as working. So does a directly
integrated agent that reads Waiting while a subagent is running or a command continues past the end of a turn. A
question alone or a gap in the reports about those children does not establish work. A blocked mark that makes the
session read as waiting in the app never overrides the agent's own status. With Skip session confirmations on, the
Restart questions R-CR7XB lists are skipped (the destructive-consent part).

Use the existing help for Restart, the Restart with action and Restart/Replace for marked sessions (R-CH7N8). Explain
that Restart can stop jobs the agent started (R-6EZDQ), even jobs that outlived it (R-KSHJ6). Separate terminal tabs
keep running (R-RS0C3). This adds no confirmation.

Accepted gap: harnesses with weak activity detection may restart a busy agent unasked; that cost is accepted.

Accepted gap (temporarily accepted): in Codex (Farhelm) and Claude (Farhelm), when only a subagent awaits permission and
no other subagent or command from an earlier turn is running, the session reads Waiting without confirmed background
work. The main turn can still be working (or taking steering input in Codex) (R-N0Z5E, R-SCEC9). That work alone does
not prompt for confirmation on Stop, Restart or Suspend or prevent automatic suspension (Claude does not currently run
on suspendable hosts). Tracking the main turn independently across checks for confirmed and uncertain work is tracked as
a follow-up milestone in `efforts/direct-agent-experience.md`.

Why: a prompt shown on every live agent gets clicked through unread.

Before stopping a directly integrated agent that Farhelm lost track of, Restart reads the agent's live status and
refuses without consent if it finds work (R-2AHS7).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::only_a_working_agent_asks_and_a_skipped_question_consents_only_for_it,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::marked_claude_restart_warns_in_help_and_the_mixed_question,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::launch_and_restart_cards_explain_stored_workspace_trust,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_keeps_running_when_enabling_fails,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_checks_the_saved_choice_before_stopping,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::restart_asks_only_while_the_agent_works_and_sends_the_consent_it_was_given,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::restart_help_warns_about_jobs_even_for_idle_and_exited_agents,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::missing_terminal_opens_on_recovery_until_the_host_reports_one,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_keeps_the_job_warning_when_the_agent_idles_or_exits,
review

### R-2AHS7: The supervisor re-checks the working status

The supervisor applies R-ZHVGQ to its own reading. A session can start work without changing status, for example if a
subagent starts while the parent still waits for an answer. Without consent the supervisor refuses that restart. The
next attempt asks if work continues, unless session confirmations are skipped.

Consent to resume a goal never grants permission to stop work. A changed goal can also prevent the relaunch after the
old agent stops (R-D5TWK).

This refusal reconnects a directly integrated agent Farhelm lost track of, so the session shows as working. If Farhelm
cannot move the session to that launch, it stays unknown and the next Restart checks again.

Accepted gap: when Restart recovers a chat with no live runtime to accept client input, it checks the surviving agent
once before verifying the conversation. Work that starts after that reading can be stopped without another check
(R-BB0YW, R-BQ832).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_chat_without_work_restarts_unasked,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/farhelm-supervisor/src/service/core.rs::unconfirmed_restart_is_refused_only_while_the_agent_is_working,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_rechecks_background_work_at_close,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restarting_a_working_session_without_consent_is_refused_and_kills_nothing

### R-9H18Q: Replace and the marked bar

The marked bar's question names the replacements and explains that each starts fresh and loses the prior session and
output. Single and marked replacements identify any unsent drafts or recovery text (R-WP6AH) at risk in the same
question. R-4B1FS governs the batch, including the exceptions to Skip session confirmations.

An agent's approval card names unsent text this window holds for the session (R-WP6AH). Accepted gap: under a host
permission an agent's Replace asks nothing, as its Delete does. It can lose that text and, with `--stop-if-running`,
close open terminal tabs or replace a session whose last status is unreliable. Text typed after a card is answered can
be lost too.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::with_confirmations_skipped_replace_still_asks_about_an_unsent_draft,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_draft_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::one_question_covers_a_press_that_would_close_tabs,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::with_confirmations_skipped_replace_still_asks_about_open_tabs,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_lost_status_makes_replace_ask_but_not_restart,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_keeps_replace_out_of_the_batch_with_confirmations_on,
review

### R-TK73X: Restart carries the scrollback

The terminal is replaced by a new one for each run. What is carried over is the scrollback's text with color references,
styles and links, up to the new terminal's limits, the oldest lines left out first; the terminal then says that some
earlier output could not be recovered.

Accepted gap: the new terminal starts with its default palette, so a program's palette changes can leave its old lines
looking different after Restart.

A directly integrated agent has no terminal to replace. When its protocol can resume the conversation and the previous
run's transcript holds conversation content, that transcript stays and a subtle separator line marks where the new run
begins. A tool call the previous run left unfinished shows as cancelled above it, since the process that ran it is gone.
When the agent can only load the conversation, or a resume fails and it can load, its own replay replaces the carried
transcript, separator included, so nothing shows twice.

Antigravity (Farhelm) also asks for a replay first when the agent can load and there's no conversation content to carry
(R-A6JEC). The replay may be incomplete. On such a Restart Farhelm says once if the replay returned no earlier messages.
If the agent refuses the load but can resume, Farhelm tries to resume the same conversation. If Farhelm still knows the
previous attempt to load this conversation was interrupted, it tries resume first when available, so a load that hangs
can't keep the user out of the conversation. In either case, when the resumed conversation is ready, Farhelm warns that
it couldn't show any earlier messages. Once there's new conversation content to carry, restarting again can leave that
older gap in place.

A Restart that interrupts a replay carries the transcript the replay was replacing, not the partial replay, and then
shows the interrupted run's own warnings, below the new separator when there is a transcript to separate. The same holds
after a failed reload or an exit during one. Warnings carried into or given by a run that was continuing a conversation
stay below the newest separator, once each, until a Restart gets the agent ready in that conversation. With no history
to separate, the warnings stand alone. This covers a failed resume and setup that failed after a successful load. Once
`/clear` opens another conversation, the run's warnings stay with its transcript. A run with undelivered messages still
carries its warnings below the separator. A run whose host is gone hands on only what it says about its prompts and
whether its attempt to load the conversation was cut short (R-KTME5).

Codex (Farhelm) resumes without a replay. Keep this session's previous transcript above the separator even when Restart
with names another captured root. The new run resumes only the named conversation. Recovering from missing output during
a run is separate. Farhelm can repair gaps from a bounded read of that root's recent turns and items. Match them by ID,
keep live decisions and never resend a message or answer on the strength of history.

The new run's own warnings from before the replay, such as those naming messages the previous agent didn't get or may
not have got, those carried from a run that never got the agent ready, or input lost while Farhelm recovered the run,
show again after the replay, ahead of anything the new run then sends. A failed replay restores the old transcript with
the warnings issued during the replay. A previous run that left no transcript but had undelivered or possibly
undelivered messages carries those and their warnings, with no separator above them. The messages remain available under
Up independently of the transcript (R-ATSYP).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_after_the_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_the_surviving_host_never_saved,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_when_the_replacement_stops_answering,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_exit_replayed_for_restart_keeps_each_prompt_once,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::failed_continuations_keep_warnings_until_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_resume_keeps_its_warning_without_a_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_the_initial_setup_carries_warnings_after_failure,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restarts_carried_transcript_matches_what_it_resumes,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_resumes_with_session_resume_keeping_the_carried_transcript,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_after_reboot_keeps_the_viewers_model_and_effort,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::rejected_cold_load_resumes_once_and_warns_only_at_readiness,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_second_restart_resumes_after_an_interrupted_load,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_falls_back_to_session_load_when_resume_is_not_advertised,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_seed_holds_the_history_and_gives_the_emulator_back,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_closes_the_earlier_runs_open_tool_calls_and_drops_its_state_updates,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_restart_closes_the_earlier_runs_open_tool_calls,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_load_issues_the_restarts_warnings_again_after_its_replay,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_names_each_prompt_its_run_still_held,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_during_a_load_carries_the_history_set_aside

### R-KZ016: A failed new terminal

After a confirmed failure, Farhelm keeps the previous terminal or conversation. Its agent no longer runs, whether
Restart stopped it or it had already ended. A session left with no terminal starts an empty one at its next Restart.

After a directly integrated agent's failed Restart, the next one shows the old conversation while the process holding it
runs. If Farhelm can't read it, Restart is refused with nothing stopped, saying what to do, rather than start without
it. Exception: if Farhelm had caught up with the new agent and the process holding that agent has since ended, the next
Restart has no old transcript to carry (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-NKQG2).
See R-TK73X for Antigravity replay. Farhelm knows the process has ended only until it restarts on that host: after that,
the next Restart shows the old conversation, without what the new agent added
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::only_an_unconfirmed_launch_nothing_followed_reads_an_older_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_conversation_survives_restarts_that_fail,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_old_host_refuses_the_restart_and_delete_ends_it,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_that_hangs_up_refuses_the_restart_for_now,
test:crates/farhelm/tests/e2e/host_relaunches.rs::an_unusable_replacement_host_is_ended_and_the_restart_unwound, review

### R-8Y3CF: When Restart starts empty

If the old scrollback cannot be read or copied, Restart starts the new terminal empty and records a log entry. The old
terminal is gone when the process that kept it ended or the host rebooted. A directly integrated agent's Restart is
refused instead while its old conversation is still there but cannot be read (R-KZ016). A directly integrated agent's
transcript is lost with its host too (see R-TK73X for Antigravity replay).

Accepted gap: the scrollback is lost in those cases.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_old_host_refuses_the_restart_and_delete_ends_it,
review

### R-YHMHC: Restart never paints a captured screen

A full-screen program's final frame was never in scrollback to begin with; losing it is accepted. Farhelm must never
capture a terminal's screen and paint it back into a relaunched terminal ahead of the new process.

Why: a frame with no process behind it looks live, accepts typing, and is overwritten when the real program draws, which
is worse than blank.

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen

### R-RS0C3: Restart leaves terminal tabs alone

enforced_by:
test:crates/farhelm/tests/e2e/terminal_tabs.rs::restarting_the_agent_leaves_a_tab_attached_running_and_unswept,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_of_a_host_agent_keeps_its_host_tabs

### R-N3XXK: Restart progress and a lost answer

The display updates about once a second. If the answer to a sent Restart is lost or unusable before the helm's deadline,
the result on the source session survives switching sessions (R-FYHV7). Restart with… also shows it in the launcher or
its waiting notice (R-Q8HQG). A request never sent and a definite refusal keep their own explanations. An outstanding
request at the deadline follows R-S3ZQR.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::only_an_unconfirmed_restart_with_omits_the_error_lead,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::an_unconfirmed_restart_stays_on_its_source,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_restart_says_after_two_seconds_how_long_it_has_waited_and_then_its_refusal,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_restart_that_waited_two_seconds_turns_its_rows_spinner

### R-S3ZQR: Restart past the host reply bound

The waiting line follows R-FYHV7. A timeout the supervisor itself reports has ended the restart and stays a failure,
with "Restart error." in Restart with… (R-Q8HQG).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::only_the_helms_timeout_waits_for_a_late_restart,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_supervisor_timeout_keeps_restart_error,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_timed_out_restart_with_settles_its_row_before_the_launcher_returns

### R-DYVAN: Declining resume keeps a session Interrupted

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::opening_and_leaving_an_interrupted_session_asks_the_helm_for_nothing

### R-C5FE4: What an interrupted session offers

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_interrupted_session_opens_on_its_card_with_no_terminal,
review

### R-6HGQG: Reports wait while the supervisor is down

A report is, for example, a new session or a `/clear`. This is subject to the tracking limits R-BPTZ2, R-J0AV3 and
R-GC9N8 and to the harness parts' own limits.

Accepted gap: once a session's terminal is gone, a report that can't be tied to its launch is discarded. That is a
report of a session with no recorded terminal, such as one from the time of tmux (R-4XKDA), whether it was waiting or
comes later from an agent still running in an old tmux server (R-GYJQN); and a report whose recorded process chain was
cut short before the terminal's host (R-T2GB1). Restart can then only resume the conversation recorded before it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_report_waiting_across_a_reload_is_what_restart_resumes,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_report_made_while_no_supervisor_runs_is_applied_when_one_starts

### R-BPTZ2: A brief window after a replaced conversation

Neither Codex (Farhelm) nor Claude (Farhelm) may resume a root retired by a committed clear. Withdraw the old capture
before the new conversation appears (R-FWH6F, R-S249S). Restart can still race a clear. If the capture changes, refuse
the stale Restart even if the old agent has already stopped.

Replaced means by clicking, `/clear` in the agent, or similar. Farhelm then continues with the conversation Restart
resumed instead of the one the agent had switched to.

When a waiting conversation report is inside its bounded failed-read retry window (R-ARERC), an unnamed Restart asks the
user to try again shortly and stops nothing, since it might resume an earlier saved conversation. A report that waits
for another reason, with no time limit, does not prevent Restart. Naming a conversation in Restart with… also bypasses
this refusal.

For an agent in a terminal, Restart reads the recorded conversation before it stops the agent. If Farhelm records
another one before the relaunch, or changes what it recorded for the same one, except for the form in which a Claude
conversation is stored (R-8G7M0), Restart's last comparison stops the relaunch, after the agent has been stopped, and
the session keeps what was recorded last. A second Restart resumes that conversation if it can be resumed. If it cannot,
because the agent had not saved it yet, Restart is then unavailable (R-F9K19), except where Claude's runs the start
command (R-KFY26). Accepted: comparing once more just before the stop would only narrow the window.

For a directly integrated agent, the decision is the moment Restart reads the run's conversation and its transcript
together and compares that conversation with the one it would resume. For an ended run whose agent host is gone, Restart
compares the last conversation Farhelm saw the run name. A clear that opened a conversation but lost its agent host
before the host saved the switch doesn't count. Restart then resumes the recorded conversation if a capture remains. An
explicit Claude (Farhelm) Clear has already withdrawn it (R-S249S).

If by then the agent has switched to a conversation Farhelm has not recorded yet, that is a mismatch, and an unnamed
Restart refuses it. While the run can still record it, the refusal says to try again shortly. When Farhelm can't count
on recording it (an ended run whose agent host is gone, or a transcript read from the agent host of an earlier failed
Restart), the refusal names both the unsaved conversation and the saved one for Restart with…. If Farhelm cannot record
the unsaved ID, the refusal says so and names the saved one alone (the supervisor's direct-agent rules). Claude
(Farhelm) accepts neither ID from the user. When retrying cannot help, explain that the conversations differ, suggest a
new session and omit both IDs.

Farhelm remembers the last conversation it saw before the agent host went, even across repeated starts. An opening still
pending or one that failed leaves that mismatch check in place (R-BQ832). Naming a conversation in Restart with… asks
the agent to open it once (R-C7SQB). Neither that request nor starting the process tells Farhelm which conversation the
agent reached. A new conversation report takes precedence, even if it names the saved conversation (R-K9YVJ). Restarting
the supervisor on that machine loses the unsaved ID. After that, Restart resumes the saved one.

For other integrations, a clear that completes later, while Restart settles the session's earlier launches or as it
closes and stops the old run, does not undo the decision: an unnamed Restart resumes the conversation it selected with
that conversation's own transcript, a consistent pair, never one conversation under another's transcript. A prompt the
clear still holds as the old run closes is kept as one the agent did not get (R-ACCKR). A prompt the clear held that
sets the agent working before the old run closes needs consent to stop it (R-2AHS7). If the switch was recorded for the
session before Restart relaunches, Restart's last comparison with the recorded conversation stops the relaunch after the
old agent has been stopped. Otherwise the brief window above applies.

enforced_by: test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::an_unnamed_restart_waits_for_a_failed_report_read,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_named_restart_bypasses_a_failed_report_read,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::restart_resumes_once_the_read_retry_ends,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::an_untimed_report_wait_does_not_refuse_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_named_restarts_keep_the_last_observed_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_new_hosts_report_supersedes_the_previous_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_leaves_both_conversations_for_restart_with,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_capture_after_exit_makes_restart_safe,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_read_from_an_earlier_launch_refuses_an_unnamed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_lost_with_its_host_resumes_the_saved_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_in_another_conversation_refuses_only_an_unnamed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_racing_restart_changes_only_the_transcript_choice,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_keeps_a_prompt_a_clear_still_holds,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_when_a_clear_finishing_while_it_settles_sets_the_agent_working,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_turn_finished_while_the_old_agent_stops_is_resumed,
review

### R-Q6EV7: Never learning a conversation is a defect

This is separate from the brief window of R-BPTZ2. The session-tracking notifications (the notifications-notices part)
mitigate failures to learn a conversation. The accepted exceptions are a Grok conversation refused because the
computer's clock was set back (R-AZTQ6), Codex conversations started through MCP or recorded with an unknown source
(R-WB6GW), and a Codex session that never runs the hooks Farhelm's per-session profile carries (R-T7RS3): its trusted
project's own configuration overrides them, or Codex reads a home the profile did not go to (a structured launch's
wrapper that runs Codex with its own home in a container or sandbox, or a command launch — which is not probed — that
uses a home other than the login shell's `$CODEX_HOME` or `$HOME/.codex`, such as inline `CODEX_HOME=`, a `PATH` wrapper
that changes `CODEX_HOME`, or another program).

A command declared as Claude or a stored Claude agent launch saved before R-QTED7 reserved `--settings` can also run
without reporting a conversation (R-ESR6G). Farhelm skips the hooks if it sees the option, and an indirect `--settings`
can override them. In either case Restart can remain unavailable or resume a conversation captured before the agent
switched to another one. This gap is accepted.

An OMP agent found after an older supervisor database was restored is an accepted exception too: its reports are refused
until its next Restart (R-6BT3F), so Farhelm never learns a conversation it opens before then.

A Claude, Codex, Muse or OMP launch saved before Farhelm put its arguments ahead of a bare `--` in Custom flags
(R-DHX8N) is also an accepted exception, as are copies of the stored command. The agent reads the reporting arguments
and the conversation selector there as plain text. So Farhelm never learns a conversation such a launch starts, and
Restart doesn't resume one captured before Restart with saved the launch. An Antigravity (TUI) launch saved while
Farhelm still put its conversation selector after the `--` is an accepted exception to resuming too: its conversation
can be learned, but Restart doesn't resume it.

A report discarded because it can't be tied to its launch once the terminal is gone (R-6HGQG) is an accepted exception
as well. So is a conversation opened with `/new` in Grok Build 2.x that the user leaves or quits without a prompt in it
(R-YA6QK). Grok may never report it, and has nothing saved for it.

enforced_by: review

### R-J0AV3: Tracking that silently stops

Such tracking bugs are still to be avoided; having a recorded conversation does not mean Farhelm can detect every later
failure to update it.

enforced_by: review

### R-GC9N8: A crash can forget the newest conversation

Accepted (confirmed by the maintainer on 2026-11-04): the conversation is forgotten like other recent state.

enforced_by: review

### R-3VMY2: Restart resumes the session's own conversation

The supervisor captures which agent conversation belongs to each session, and Restart resumes exactly that conversation
(for example `claude --resume <conversation-id>`). The exceptions are R-KFY26, R-X7AK4 and R-Q6EV7's older launches with
a bare `--` in Custom flags. After a Linux host reboot its sessions show as Interrupted, and resuming one restores that
session's own conversation, not just the most recent one in its directory. Two Claude Code sessions in one directory,
both restarted, each resume their own conversation, and so do two Codex sessions.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_reported_identity_is_offered_for_resume,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_interrupted_session_resumes_its_conversation_in_a_fresh_terminal,
review

### R-4JAN2: Which harnesses must integrate

Integration means the level of R-3VMY2. A directly integrated harness integrates through its protocol: the conversation
it reports there is the captured identity (R-H4XZZ), and Restart resumes it through the protocol, not a command line.

enforced_by: review

### R-H4XZZ: Identity comes only from the harness's report

The report arrives through a hook, plugin, extension, or whatever reporting mechanism that harness needs. Every
integrated agent type identifies conversations only through accepted reports: a new conversation identity is created
only from an accepted report, and nothing else (no scan, no inference) produces one.

A directly integrated harness reports its conversation natively, as the session identifier its protocol returns when a
conversation is created, resumed or loaded. That identifier is the accepted report, except that a resume or load answer
naming another conversation than the one asked for is refused and fails the start
(`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC). Farhelm talks to the agent directly, so no hook or callback is
involved, and hook reports for such a session are refused.

For Codex (Farhelm) only the persistent root named in the opening reply identifies the conversation. A child thread or a
thread announcement cannot supply that identity. Confirmation for Restart is separate (R-S249S).

For Claude (Farhelm), neither Open nor the Clear command result confirms a fresh conversation. Require a matching root
report for a user submission (R-S249S).

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::an_unhooked_claude_session_cannot_be_restarted_after_input,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_resumes_with_session_resume_keeping_the_carried_transcript,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_opening_keeps_the_capture_and_records_none,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::unsafe_opening_never_publishes_a_root, review

### R-A01NM: The vendor discriminator

The discriminator names the adapter that produced the report: the injected hook command, the Goose helper, or a shipped
asset. A directly integrated harness's protocol report needs none: it arrives on the session's own agent connection.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_report_whose_vendor_disagrees_with_the_session_kind_is_rejected,
review

### R-EV9NR: Untagged senders fail closed

Their reports are refused.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_without_a_vendor_flag_fails_closed_at_parse

### R-8XGJP: A refused report changes nothing

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::an_unattributed_claude_report_is_refused_and_changes_nothing,
test:crates/farhelm-supervisor/src/service/core.rs::a_codex_report_without_an_owned_host_changes_nothing, review

### R-C7SQB: A selector is a one-time start argument

Identity comes only from the report the resulting launch makes.

enforced_by: test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_create_runs_once_and_reports_identity_without_changing_saved_launch

### R-K9YVJ: A named Restart with keeps the old capture until reported

The harnesses with an ordinary report path for a named start are Claude, terminal Codex, Grok, Pi, Muse, OMP and
Antigravity (TUI). Goose's named starts are in the harness-goose part. A directly integrated agent (Antigravity
(Farhelm)) keeps the old capture the same way: its named Restart with hands the named conversation to the new run's
protocol, which resumes or loads it (R-RG0ME), and the new run reports it there as soon as it opens it (R-H4XZZ).

Codex (Farhelm) requires a current capture even for the named target (R-93YG7). The new run must report that same root
before Farhelm can follow it. A selector alone never replaces the saved capture.

Accepted gap: terminal Codex, Muse and Antigravity (TUI) report at the first prompt, so a plain Restart before then
still enters the old conversation.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_restart_with_uses_the_requested_target_and_only_reports_capture_it,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_named_restart_with_resumes_the_named_conversation, review

### R-7ST9B: A named Restart with that cannot report clears the capture

The old capture is cleared in the relaunch, restored on a definitive pre-spawn abort, and left cleared on an ambiguous
failure. The hooks switch is `FARHELM_AGENT_HOOKS`. For Grok and Antigravity the switch controls setup at launch; either
agent can still report through hooks already on disk.

Why: no report can then replace the old capture.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_restart_clears_capture_when_hooks_silence_the_harness,
test:crates/farhelm-supervisor/src/service/core.rs::named_pi_restart_clears_capture_when_reporter_preparation_fails

### R-XAP08: Cursor and OpenCode named starts

They have no conversation reporting, so choosing a conversation for a named start does not gain them a later plain
Restart.

enforced_by: review

### R-JY2D3: No unreliable heuristics

Why: a wrong match resumes, and appends to, a conversation that is not the session's own.

enforced_by: review

### R-S249S: No captured identity means no Restart

That covers a launch whose harness cannot report, or whose report never arrived; no nearby record can supply a
substitute identity. When the missing report is the obstacle, the Grok and Antigravity (TUI) explanation follows that
launch's setup result. If an old Grok launch cannot be resumed with unified Grok, explain that incompatibility and point
to Replace with instead. The setup explanation directs a session without setup to the agent's Settings page and a new
start, gives the reason for a failed setup, or explains the normal timing while the agent is still running. Antigravity
(TUI) normally reports after the first prompt. Grok Build 2.x normally reports its ID at startup. Restart needs the
saved records too, normally after the first reply for a new conversation or on load for a saved one.

An agent launch with a stored resume command can still be restarted on a conversation the user names (R-0B625), so the
refusal names Restart with… before Replace, whatever the reason for the missing report (R-1DHJ0, R-C34JG). Command and
legacy launches and old Grok get no such pointer. The supervisor cannot see whether a custom agent's registration still
supports resumption, so its own refusal leaves the pointer out there.

The run a fresh terminal Claude Restart started (R-KFY26) is such a launch until its own report arrives, because the
fresh start clears the preceding run's capture (R-XV9Y4). A new run that never reports (its conversation hooks are off,
say) but saves turns therefore offers no Restart. Were the old capture kept, each later Restart would check the same
missing file and start fresh again, silently leaving the new run's turns behind.

A directly integrated agent whose protocol never reported a conversation is such a launch too: its Restart is refused
with that reason, and Replace starts it over.

Codex (Farhelm) can name a new thread before it has saved anything. Before publishing that conversation, the supervisor
must withdraw the prior Restart target on disk for the same launch generation. An older run cannot withdraw its
successor's capture. Reconnecting or rebooting after a published clear cannot bring back the old ID. The new thread
stays unconfirmed until Codex accepts or completes its first user turn or an independent cold metadata read verifies it.
Even then Codex gives no assurance that the write has reached disk (R-3XDE5).

For Claude (Farhelm), the ID Farhelm chooses for a new conversation is insufficient. Wait for Claude to acknowledge a
user submission on that root. An explicit Clear can reach Claude just before the supervisor disconnects, so durably
withdraw the capture before sending it. A matching refusal can restore the previous capture. A timeout cannot. After a
reset, wait for confirmation on the new root. Until then, suggest starting a new session to keep the history.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::an_unhooked_claude_session_cannot_be_restarted_after_input,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::adopt_during_setup_and_during_prompt,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::clear_refusal_restores_the_confirmed_target,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::late_clear_never_releases_waiters,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_restart_rechecks_the_conversation_at_close,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_stored_direct_agent_session_without_a_conversation_refuses_a_plain_restart,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests/codex.rs::format_eleven_codex_adopts_an_unfinished_opening,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconfirmed_root_withdraws_only_its_own_generations_capture,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_withdrawal_serializes_with_conversation_reports,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_claude_restart_starts_fresh_until_claude_saves_then_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::restart_hover_explains_grok_hook_setup_from_the_launch, review

### R-SMPC8: Stored identities stay usable

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::a_historical_identity_survives_restart_and_reaches_resume_argv,
test:crates/farhelm-supervisor/src/service/core.rs::old_grok_keeps_its_capture_but_refuses_every_restart,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_bare_id_from_an_older_build_resumes_unchecked

### R-5JTFV: Capture is read-only on vendor records

Farhelm never writes to them. Losing the chance to resume a deleted session in Farhelm (R-PAD9D) does not mean capture
removed the agent's record.

enforced_by: review

### R-AHMF8: The agent configuration Farhelm changes

Farhelm may change an agent's configuration for the opt-in Claude trust edit and the opt-in Grok and Antigravity hook
files. The Claude trust edit is independent of capture.

Grok saves the folder, or the git repository it is in, in its own trust file whenever a launch passes `--trust` or
`--trust-folder` (R-NGR7Y). Farhelm passes it with the Grok trust switch on, in a session's own sandbox or container
whatever the switch says (R-WCNA4), and when a plain Restart or a Replace that reuses the saved command repeats a launch
saved with it, even after the switch is off (R-JRBR8). Grok writes the entry, but the change is Farhelm's doing, so it
counts here. A `--trust` in the user's own Custom permission flags does the same. Farhelm itself only takes an entry out
again, when the managed checkout it was saved for goes (R-7WKQ4).

Four automatic edits are allowed too, none of them opt-in: on each host made from a recipe, Claude's missing first-run
setting (R-BEPWX); on disposable session hosts, Claude's missing home-directory trust entry (R-DJAXT); on upgrade, one
cleanup each of the legacy keys an earlier Farhelm delivery left in Claude's settings (R-3TB7V) and of Farhelm's old
endpoint entries in Codex's (R-XM628). Each only adds a missing entry or removes what Farhelm itself left behind, and
choices already in the file win.

Codex's temporary per-session profile files are allowed automatic writes as well (R-T7RS3): each is a Farhelm-named file
in `$CODEX_HOME` beside the user's `$CODEX_HOME/config.toml`, which stays untouched, and is unlinked best-effort when
its launch is unwound, restarted or deleted. A crash before that can leave one behind (accepted). For a structured
launch, the file goes into the home Codex reports when the launch asks it (R-T7RS3); asking runs Codex itself, which may
create its own state files in that home just as the session starting next does, and edits no configuration. For a
command launch declared as Codex, no probe runs and the file goes into the login shell's `$CODEX_HOME` (`$HOME/.codex`
when unset or empty, created `0700` if absent).

Where Farhelm owns the agent's setup, such as a host it bootstraps with an agent configuration for the user, this limit
does not apply: the configuration there is Farhelm's to write.

Why: outside a setup Farhelm owns, the agent's configuration is vendor-owned state, the boundary R-TMZS8 names.

enforced_by: review

### R-TMZS8: Per-launch hooks and the vendor-owned boundary

The vendor owns configuration files, conversation records and trust state. Trust state changes only where R-AHMF8 allows
it. The hook is not invisible in the absolute: the report it delivers is written to a file in Farhelm's own state
directory and from there lands in Farhelm's own database, and every run leaves a line in Farhelm's own hook log.
Vendor-owned state is the boundary R-5JTFV, R-AHMF8 and this rule protect.

Codex's per-session profile (R-T7RS3) is the exception: Codex's command-line overrides for hooks are deprecated, so its
hooks go into a Farhelm-named file in `$CODEX_HOME` until the launch is unwound, restarted or deleted. The user's own
`config.toml` stays untouched, and the file is unlinked best-effort on unwind, Restart and Delete; a crash can leave one
behind (accepted, R-7NVTN).

enforced_by: review

### R-YM7VK: When agent files are read

enforced_by: review

### R-JCVYT: Antigravity admission reads one record

Antigravity (Farhelm) reports through its protocol (R-H4XZZ), so it has no callback and no transcript to read.

enforced_by: review

### R-4D6R9: Admitted files are checked at Restart, not polled

Admission and pending confirmation are what verify the exact file. Arbitrary later file changes are noticed at Restart
rather than through defensive polling.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review

### R-816JY: Outcomes of Restart's exact-target check

A missing file withdraws Resume and records its notification then; a different conversation withdraws Resume silently;
an I/O read failure refuses that Restart with a retry message and preserves Resume. Claude's transcript is checked
differently (R-8DKG3).

enforced_by:
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review

### R-8DKG3: Claude's transcript check

The check itself withdraws nothing; the fresh start a missing file leads to clears the capture as it relaunches
(R-XV9Y4), so Restart then waits for the new run's report (R-S249S).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_transcript_that_is_not_a_file_still_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
review

### R-JJ44G: A resident Bash above the agent

A compound command or wrapper prefix can keep Bash resident above its agent or wrapper; the listed agents tolerate that
additional process, and capture still works.

Accepted gap: OMP refuses an unclassified intermediary when another resident wrapper sits below it, so such a command
can run without capturing a conversation and leave Restart unavailable.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_two_level_resident_wrapper_captures_and_resumes_claude,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_two_level_resident_wrapper_captures_and_resumes_muse, review

### R-H03G0: No layout repair

Farhelm does not do it to make capture work.

enforced_by: review

### R-XH7Z4: Evidence after resumability is withdrawn

Conversation resume is a core feature while Farhelm can safely identify the session's conversation. A later retry may
have less capture evidence when preserving it would add meaningful complexity. The maintainer confirmed this allowance,
and R-0ASFV bounds it.

enforced_by: review

### R-0ASFV: A valid Resume is never faked

This bounds the allowance of R-XH7Z4 only. R-KFY26's fresh start on a missing Claude transcript is its own rule, not a
use of this allowance.

enforced_by: review

### R-NWSAY: Resume is never faked, and history never looks proven

A historical capture's ownership version is never upgraded to look proven. R-KFY26's missing Claude transcript is
outside this rule: without a recorded finished turn and without the reported file, Farhelm knows of no Resume to turn
into anything, so Restart starts fresh and tells the user, and that is the only case in which Farhelm runs a fresh
command. R-X7AK4 is visible. R-Q6EV7's older launches with a bare `--` in Custom flags are an accepted exception:
Farhelm runs their resume command, but the agent reads the conversation selector as plain text and doesn't resume.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::codex_pin_migration_preserves_old_capture_without_backfill,
test:crates/farhelm-supervisor/src/service/core.rs::a_historical_codex_row_without_provenance_offers_no_resume_after_reload,
review
