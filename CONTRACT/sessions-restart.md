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
  always preserves the conversation, except R-KFY26's missing Claude transcript (accepted tracking gaps: R-BPTZ2,
  R-J0AV3, R-GC9N8; evidence loss: R-XH7Z4).
- R-3XDE5: Restart is offered only when Farhelm knows the agent type, has captured the conversation and can resume it;
  otherwise Restart is unavailable, never a fresh start or another command (the one fresh start is R-KFY26's).
- R-KFY26: When the transcript file Claude reported does not exist once the old agent has stopped, there is nothing to
  preserve: Restart runs the session's start command (Restart with: the replacement launch's), and nothing tells the
  user; this is the only case in which Restart starts fresh. The check is skipped for a named restart and for a capture
  an older build stored as a bare ID (R-D91AD), and a start command that fails the pre-stop checks makes the Restart
  resume unchecked (R-3NW63).
- R-8NVQA: Restart is the only relaunch mechanism: the resume offered on an interrupted session is the same operation,
  and there is no fresh-restart variant.
- R-1B2H0: Bash and Zsh sessions have no conversation to resume: their Restart actions are unavailable, and Replace
  starts a fresh shell.
- R-2S4A6: Restart may carry changed launch settings (Restart with) but never changes the launch kind, agent type, host
  or working directory.
- R-2TAFE: Restart makes no promise that a second press is harmless.

**Asking before Restart**

- R-ZHVGQ: Restart asks for confirmation only when the agent's own status reads working (a blocked mark showing waiting
  does not count); an idle, waiting or unknown live agent is stopped and relaunched unasked (exceptions in detail).
- R-2AHS7: The supervisor applies the same working rule from its own reading at the moment of the restart, so an agent
  that began working after an unconfirmed click is refused, not stopped.
- R-9H18Q: Replace keeps its confirmation unless session confirmations are skipped; the marked bar's Restart/Replace
  replaces unasked only when it shows nothing that may still be running, or confirmations are skipped.

**The terminal across Restart**

- R-TK73X: Restart's new terminal starts with the old one's scrollback above a blank screen in default modes, trimmed
  oldest-first to the new terminal's limits (accepted gap in detail).
- R-KZ016: If the new terminal does not start, a failed start Farhelm confirms has ended keeps the previous terminal for
  another Restart; an unconfirmed one leaves the session with no terminal.
- R-8Y3CF: Restart starts with an empty terminal when the old scrollback cannot be read or copied, or when the old
  terminal is gone.
- R-YHMHC: Restart never paints a captured screen into the relaunched terminal: it is blank until the new agent draws,
  and the previous run's last visible frame is lost.
- R-RS0C3: Restart touches the agent terminal only; the session's open terminal tabs keep running until closed.
- R-N3XXK: After a Restart request has waited about two seconds, the sidebar row, session header and interrupted-session
  card share a spinner, the host and elapsed seconds until the reply.

**Interrupted sessions**

- R-DYVAN: An interrupted session stays Interrupted when the user opens it and declines resume.
- R-C5FE4: An interrupted session offers Restart when it can resume; Replace starts a fresh shell for an interrupted
  Bash or Zsh session; the user can also delete it.

**Conversation tracking and its accepted gaps**

- R-6HGQG: Conversation reports made while a host's supervisor is down wait on the host and are applied when it returns,
  so a later Restart uses the recorded conversation.
- R-BPTZ2: After a session or its conversation is replaced, Restart may resume the previous conversation within a brief
  window, and Farhelm may then keep following it (accepted).
- R-Q6EV7: A new conversation Farhelm never learns of, leaving it undiscoverable long term, is a defect.
- R-J0AV3: When tracking silently stops updating under a recorded conversation, resuming that conversation is an
  accepted consequence of the underlying bug, not a separate defect.
- R-GC9N8: A conversation learned just before an OS crash or power loss may be forgotten; Restart may then have nothing
  to resume or resume the one recorded before it (accepted).

**Conversation identity**

- R-3VMY2: For agents with conversation-identity integration, Restart resumes exactly the conversation captured for that
  session, even when sessions share a working directory (Claude exception in R-KFY26).
- R-4JAN2: Conversation-identity integration is required for Claude Code, Codex, Goose, Pi, Muse, Grok and Antigravity,
  subject to the accepted gaps in this part and the harness parts.
- R-H4XZZ: Farhelm identifies an agent's conversation only from the harness's own explicit, accepted report, never by
  scanning vendor state or inference.
- R-A01NM: Every identity report carries a closed vendor discriminator; a report for a session of another agent type is
  refused before vendor state is read. The discriminator routes; it does not prove.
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
- R-S249S: A launch with no accepted report has no captured identity and cannot be restarted: Restart says why, and
  Replace starts the session over; whether a capture kept from the run before a fresh Claude start (R-XV9Y4) makes an
  unreported new run restartable is undecided (open question).
- R-SMPC8: Identities stored by earlier versions remain usable under the same per-type Resume rules, whatever their
  source.

**Vendor-owned state**

- R-5JTFV: Conversation capture uses the agent's record directories read-only.
- R-AHMF8: Farhelm changes an agent's configuration only for the opt-in Claude trust edit and the opt-in Grok and
  Antigravity hook files; whether the recipe-host and upgrade edits of Claude's and Codex's settings (R-BEPWX, R-DJAXT,
  R-3TB7V, R-XM628) are exceptions is undecided (open question).
- R-TMZS8: A hook passed on the command line for one launch is allowed because it writes nothing the vendor owns and
  cannot outlive its launch; vendor-owned state is the boundary.

**Checking agent files**

- R-YM7VK: Agent files on an execution host are trusted host state, read only when a decision needs what the report does
  not give: admission, confirming a pending conversation, or Restart's exact-target check.
- R-JCVYT: For Antigravity, report admission reads only the first record of the transcript the callback names.
- R-4D6R9: Capture passes, session lists and info, and replayed creates use an admitted Codex transcript's or Grok
  record pair's stored binding without reading the files; later file changes are noticed at Restart, not by polling.
- R-816JY: At Restart's exact-target check a missing file or a different conversation withdraws Resume, and a read
  failure refuses that Restart and keeps Resume; none of these launches an agent (Claude's transcript excepted:
  R-8DKG3).
- R-8DKG3: Claude's transcript check only tests whether the file exists and never refuses, withdraws or notifies; a
  missing file makes Restart run the start command (R-KFY26) and an unreadable one resumes as usual.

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
  start; R-KFY26's missing Claude transcript is the only case in which Restart starts fresh.

## Rules

### R-75ND8: Restart preserves the conversation

R-3VMY2 says exactly which conversation that is. Restart always means the conversation is preserved. The one exception
is a Claude session whose reported transcript does not exist, which has nothing to resume and starts fresh (R-KFY26).
The accepted tracking gaps under which Restart may resume an earlier conversation or none are R-BPTZ2, R-J0AV3 and
R-GC9N8; R-XH7Z4 only lets capture evidence go once the session cannot resume, bounded by R-0ASFV.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_restart_runs_the_filled_resume_command,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_interrupted_hook_reported_session_resumes_its_conversation

### R-3XDE5: Restart is offered only when it can resume

Restart is offered for an agent launch of an agent type with conversation reporting, or a command launch that declared
such an agent type and opted into Resume. When Farhelm knows it cannot resume, Restart is unavailable rather than
starting fresh or running some other command; Replace or Replace with is how such a session starts over. A Restart that
silently loses the conversation is a bug, not a fallback. The only case in which Restart starts fresh is R-KFY26's.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::only_a_resume_offer_relaunches,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::the_restart_offer_reflects_exactly_what_could_honestly_be_run

### R-KFY26: A missing Claude transcript

This covers Claude never having saved the conversation it reported (as before its first prompt) and a file missing after
real turns alike: Restart runs the start command instead of failing to resume. R-0ASFV limits only the evidence
allowance of R-XH7Z4, not this case.

Exceptions: a named restart (a Restart with that names a conversation) and a capture an older build stored as a bare ID
skip the check (R-D91AD). The start command is prepared before anything is stopped, through the same pre-stop checks as
the resume command (custom program expansion, a command launch's placeholder check, the executable-argv rule); one that
fails them only loses the fresh option, and the Restart resumes unchecked, with a warning in the supervisor log
(R-3NW63).

Why: Farhelm cannot tell "never saved" from "removed later", and the conversation is gone either way.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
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

### R-ZHVGQ: Restart asks only about a working agent

A working agent's Restart confirms, stops the agent, then relaunches. The status is the agent's own status, which
lifecycle guards read: a blocked mark that makes a session read as waiting in the app does not make a working agent
idle. With Skip session confirmations on, the Restart questions R-CR7XB lists are skipped (the destructive-consent
part).

Accepted gap: harnesses with weak activity detection may restart a busy agent unasked; that cost is accepted.

Why: a prompt shown on every live agent gets clicked through unread.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/restart.rs::only_a_working_agent_asks_and_a_skipped_question_consents_only_for_it,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::restart_asks_only_while_the_agent_works_and_sends_the_consent_it_was_given,
review

### R-2AHS7: The supervisor re-checks the working status

The next attempt asks, unless session confirmations are skipped.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::unconfirmed_restart_is_refused_only_while_the_agent_is_working,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restarting_a_working_session_without_consent_is_refused_and_kills_nothing

### R-9H18Q: Replace and the marked bar

The marked bar is in the session-list part.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
review

### R-TK73X: Restart carries the scrollback

The terminal is replaced by a new one for each run. What is carried over is the scrollback's text with color references,
styles and links, up to the new terminal's limits, the oldest lines left out first; the terminal then says that some
earlier output could not be recovered.

Accepted gap: the new terminal starts with its default palette, so a program's palette changes can leave its old lines
looking different after Restart.

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_seed_holds_the_history_and_gives_the_emulator_back

### R-KZ016: A failed new terminal

The previous terminal is kept with its agent stopped. A session left with no terminal starts an empty one at its next
Restart.

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::an_unusable_replacement_host_is_ended_and_the_restart_unwound, review

### R-8Y3CF: When Restart starts empty

If the old scrollback cannot be read or copied, Restart starts the new terminal empty and records a log entry. The old
terminal is gone when the process that kept it ended or the host rebooted.

Accepted gap: the scrollback is lost in those cases.

enforced_by: review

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

### R-N3XXK: A slow Restart shows its wait

The display updates about once a second.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_restart_says_after_two_seconds_how_long_it_has_waited_and_then_its_refusal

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

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::a_report_made_while_no_supervisor_runs_is_applied_when_one_starts

### R-BPTZ2: A brief window after a replaced conversation

Replaced means by clicking, `/clear` in the agent, or similar. Farhelm then continues with the conversation Restart
resumed instead of the one the agent had switched to.

enforced_by: review

### R-Q6EV7: Never learning a conversation is a defect

This is separate from the brief window of R-BPTZ2. The session-tracking notifications (the session-status-row part)
mitigate failures to learn a conversation.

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
(for example `claude --resume <conversation-id>`). After a Linux host reboot its sessions show as Interrupted, and
resuming one restores that session's own conversation, not just the most recent one in its directory. Two Claude Code
sessions in one directory, both restarted, each resume their own conversation, and so do two Codex sessions.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_reported_identity_is_offered_for_resume,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_interrupted_session_resumes_its_conversation_in_a_fresh_terminal,
review

### R-4JAN2: Which harnesses must integrate

Integration means the level of R-3VMY2.

enforced_by: review

### R-H4XZZ: Identity comes only from the harness's report

The report arrives through a hook, plugin, extension, or whatever reporting mechanism that harness needs. Every
integrated agent type identifies conversations only through accepted reports: a new conversation identity is created
only from an accepted report, and nothing else (no scan, no inference) produces one.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::an_unhooked_claude_session_cannot_be_restarted_after_input,
review

### R-A01NM: The vendor discriminator

The discriminator names the adapter that produced the report: the injected hook command, the Goose helper, or a shipped
asset.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_report_whose_vendor_disagrees_with_the_session_kind_is_rejected,
review

### R-EV9NR: Untagged senders fail closed

Their reports are refused.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_without_a_vendor_flag_fails_closed_at_parse

### R-8XGJP: A refused report changes nothing

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::an_unattributed_claude_report_is_refused_and_changes_nothing,
test:crates/farhelm-supervisor/src/service/core.rs::a_codex_report_without_an_owned_pane_changes_nothing, review

### R-C7SQB: A selector is a one-time start argument

Identity comes only from the report the resulting launch makes.

enforced_by: test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_create_runs_once_and_reports_identity_without_changing_saved_launch

### R-K9YVJ: A named Restart with keeps the old capture until reported

The harnesses with an ordinary report path for a named start are Claude, Codex, Grok, Pi, Muse, OMP and Antigravity.
Goose's named starts are in the harness-goose part.

Accepted gap: Codex, Muse and Antigravity report at the first prompt, so a plain Restart before then still enters the
old conversation.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_restart_with_uses_the_requested_target_and_only_reports_capture_it,
review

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
substitute identity. For Grok and Antigravity the Restart explanation follows the reported setup result for that launch:
it directs a session without setup to the agent's Settings page and a new start, gives the reason for a failed setup, or
says that an installed hook normally reports after the first prompt while the agent is still running.

open-question: P0433.10 says a launch "whose harness cannot report, or whose report never arrived, has no captured
identity and cannot be restarted", and P0213.2 (R-3XDE5) offers Restart only when Farhelm "has captured its
conversation" and calls a Restart that silently loses the conversation a bug. I0446.6 (R-XV9Y4) keeps the old Claude
capture after a fresh start, so "the next Restart checks the same missing file and starts fresh again", because clearing
it "would leave Restart unavailable whenever the new run cannot report". They disagree when the run a fresh Restart
started never reports (its conversation hooks are off, say) but saves turns: the kept capture names the preceding run's
missing file, not the new run's conversation, so I0446.6 offers a Restart that starts fresh again and leaves those turns
behind, while P0433.10 offers none. P0213.3 (R-KFY26) starts fresh when "the transcript file its report named does not
exist" and does not say whether a report from the preceding run counts. Does a capture kept from the preceding run make
the new, unreported run restartable? This is not conflict C35 in `spec-lore/ledger/conflicts.jsonl`, which set the first
missing-transcript Restart against a valid Resume offer. The other side is R-XV9Y4 (see also R-3XDE5). Old precedence,
not a resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours P0433.10 and
P0213.2 over I0446.6 unless P0213.3's fresh start is read to cover the new run.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::an_unhooked_claude_session_cannot_be_restarted_after_input,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::restart_hover_explains_grok_hook_setup_from_the_launch, review

### R-SMPC8: Stored identities stay usable

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::a_historical_identity_survives_restart_and_reaches_resume_argv,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_bare_id_from_an_older_build_resumes_unchecked

### R-5JTFV: Capture is read-only on vendor records

Farhelm never writes to them.

enforced_by: review

### R-AHMF8: The agent configuration Farhelm changes

Common ground: the opt-in Claude trust edit and the opt-in Grok and Antigravity hook files are changes Farhelm may make
to an agent's configuration. The Claude trust edit is independent of capture.

open-question: P0433.12 says "Farhelm may change an agent's configuration only for the opt-in Claude trust edit and the
opt-in Grok and Antigravity hook files", in a paragraph about conversation capture that does not limit the sentence to
capture. P0059.5 (R-3TB7V) has the upgrade make "a one-time cleanup of the three legacy keys in
`~/.claude/settings.json`" when a previous Farhelm delivery stamped that file; P0059.6 (R-BEPWX) has Farhelm add "Claude
Code's missing first-run setting to its default `~/.claude.json` once on each host made from a recipe, in all three
credential modes"; P0059.7 (R-DJAXT) has setup seed "the missing home workspace trust entry" on disposable session
hosts; and P0060.4 (R-XM628) lets a stamp for an earlier Farhelm endpoint authorize "one cleanup of `model_provider`"
and `experimental_bearer_token` in Codex's settings. None of these is opt-in or on P0433.12's list, and today's code
makes all four (the tests those rules cite). Does P0433.12's "only" cover these delivery edits too, or only the capture
and launch paths its paragraph describes? The other side is R-3TB7V, R-BEPWX, R-DJAXT and R-XM628 (see also R-9MA1H,
which names the one-time cleanups). Under I0001.2 (now R-STXSN) the product spec governs observable behavior, but every
passage here is product spec, so the old precedence picks neither.

enforced_by: review

### R-TMZS8: Per-launch hooks and the vendor-owned boundary

The vendor owns configuration files, conversation records and trust state. The hook is not invisible in the absolute:
the report it delivers is written to a file in Farhelm's own state directory and from there lands in Farhelm's own
database, and every run leaves a line in Farhelm's own hook log. Vendor-owned state is the boundary R-5JTFV, R-AHMF8 and
this rule protect.

enforced_by: review

### R-YM7VK: When agent files are read

enforced_by: review

### R-JCVYT: Antigravity admission reads one record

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
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review

### R-8DKG3: Claude's transcript check

It posts no notification.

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

A historical capture's ownership version is never upgraded to look proven.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::codex_pin_migration_preserves_old_capture_without_backfill,
test:crates/farhelm-supervisor/src/service/core.rs::a_historical_codex_row_without_provenance_offers_no_resume_after_reload,
review
