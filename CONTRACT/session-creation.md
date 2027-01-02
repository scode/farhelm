+++
kind = "area"
scope = "What a launch is and how it starts: agent/shell/command kinds, command launch through bash -c and placeholders, declared agent and {farhelm_args}, resume command composition, conversation selector, initial prompt, title rules, working directory, session environment contract and PATH, idempotent creation, launch-failure reporting"
+++

# Session creation

This part is what a launch is and what happens when a session is created: the launch kinds, how commands and resume
commands are composed and checked, the one-time conversation selector and initial prompt, titles, the working directory
and environment a session starts in, how a create happens once, and how a failed launch is reported. The launcher's
other controls are in the launcher parts, Restart's promises in the sessions-restart part, and the operations on an
existing session in the sessions-lifecycle part.

The spec also calls an agent type a harness, after the vendor program behind it.

## Summary

**What a launch is**

- R-DTKM4: A launch is what a session runs, as the user chose it in the launcher; the Agent tab starts a known agent
  type or a Bash or Zsh shell.
- R-QH23V: An agent launch carries that agent type's own choices, such as model and permissions.
- R-Z9SJZ: Custom permission flags replace Farhelm's permission flags and always count as YOLO.
- R-1R3C6: An optional wrapper prefix puts user-written Bash text before the composed command and keeps the selected
  launch type and its choices, a directly integrated agent's included, whose wrapper must not write to standard output.
- R-68T8R: A shell launch shares the Agent tab's launch path and may use a wrapper, but has no agent settings or resume
  command.
- R-M92Q2: A command launch is a command line the user writes with an assertion of whether it bypasses safety checks
  (YOLO); a custom agent declaration supplies that assertion.
- R-TG9PR: The optional agent type on a command launch accepts only agent programs, not shells and not directly
  integrated agent types.
- R-A5AER: Declaring an agent type on a command launch gives it status reading and conversation reporting, and Resume
  when the user also writes a resume command.
- R-RH97X: Built-in agent types select Farhelm's own status reading and conversation reporting; a command launch with no
  declared agent type gets generic treatment.
- R-PAZRA: Custom agent arguments, a directory placeholder in the wrapper, or a separately written resume command need a
  command launch, not an agent launch.
- R-6PA0Z: Wording that also applies to Bash or Zsh names the shell or uses a program-neutral term. For commands without
  a declared agent type, desktop Stop, Delete, Replace and Restart wording and the interrupted card name the command or
  use neutral terms and mention no conversation (scope and exceptions in detail).
- R-DMGBE: Farhelm composes and stores the run and resume commands at create and Restart with; plain Replace, agent
  replace without launch flags or a template, and agent clone copy them, while Clone, Replace with and any other agent
  replace compose anew.

**Titles**

- R-MB1V6: A session title is optional, generated when omitted, and renameable later.
- R-EGXWB: A title the user supplies is refused if it holds control characters; a generated title has them replaced with
  U+FFFD instead.
- R-34SJ0: A create's text (directory, commands, title and the rest of the launch) must fit in 64 KiB together; a
  rename's title alone has the same bound.
- R-H5ZXN: Renaming has no conflict detection: concurrent renames both succeed and the later write sticks.

**The conversation selector**

- R-8P0EV: New, Clone and Replace with offer an optional one-time conversation selector under More options for agent
  launches except Claude (Farhelm), which always starts fresh. An empty selector means a fresh start.
- R-QD59H: The selector's label is per harness (conversation id, session id or session file, list in detail). For Codex
  (Farhelm), explain that the conversation must be on this host in this folder and the user must stop any other session
  using it (R-93YG7).
- R-ZHT0B: Selecting a different agent type or a shell clears the conversation selector.
- R-TGTSF: The selector is never saved in templates, recent setups, defaults or the session's stored launch, so a later
  Clone starts fresh.
- R-EKYNT: Farhelm passes the selector literally as one argument without a shell, except for the quoted wrapper path and
  the explicit OpenCode model guard, which both preserve it as one literal argument. A directly integrated agent uses
  its protocol's session resume or load. Only Codex (Farhelm) checks that the conversation exists before opening it
  (R-93YG7).
- R-Q5V18: Selector values with a leading dash, reserved locator tokens, placeholders, spaces, quotes, backslashes,
  control or non-ASCII characters, or over 128 bytes (4096 for a session file), are refused. The refusal names the
  harness's identifier field (when the harness is known) and the rule that was broken: the length with its limit, a
  character that is not allowed (naming ASCII), or the other rule.
- R-2H1PS: A session-file selector may be absolute or relative to the session directory; a leading `~` is refused.
- R-ANCKG: A launch to a new managed checkout and any command launch refuse a conversation selector.
- R-CY72P: For OpenCode the selector says Farhelm will not capture the named conversation and a later Restart will be
  unavailable.

**The initial prompt**

- R-EJHF8: For supported agents the Agent tab offers a multiline Initial prompt box above More options that grows to a
  cap, then scrolls.
- R-W7G0Z: The box's label says it is sent once as the first message; its hover help says Restart, Clone and Replace do
  not send it again.
- R-BE9N5: Enter in the Initial prompt box inserts a line break and does not launch.
- R-0Z8G0: Goose, Pi, shells and command launches offer no Initial prompt box; a directly integrated agent offers one.
- R-VR614: The prompt draft survives recent-setup selection and tab switches, is not sent for a selection that does not
  support it, and is cleared by a Clone or Replace with prefill. Neither prefill uses the recovery copy (R-P62NG).
- R-C4JRZ: A template prompt holding a character that R-07RYQ spells out (so not the selector inside a real emoji) shows
  escaped and read-only until cleared; a prompt the user has typed or pasted into stays editable, with each such
  character spelled out. Plain newlines and tabs stay editable in both.
- R-KY4QV: The initial prompt travels with the create request; under an idempotency key its exact value is part of the
  retry identity.
- R-Y27QW: A supported agent receives the initial prompt in its start argv, after Farhelm's own arguments, without
  waiting for terminal readiness; a directly integrated agent receives it as its first protocol turn.
- R-P62NG: The initial prompt is not part of the stored launch, so Restart, Clone and Replace never repeat it; templates
  may supply one on every create. If the agent fails to start after acceptance, the desktop keeps the submitted text in
  memory for copying until quit or a UI session reset (R-KD04V), even without an editor or Resume. Distinguish known
  non-delivery from uncertainty. If creation is confirmed but the session is unidentified, offer Copy in the launcher
  (R-1ZYR9). In a fresh environment, only the first committed session gets `creation_seq` 1, never reused. Bind the
  message only to that session on an uncut list. Never resend this copy automatically.

**Command launches**

- R-J5W6K: A command launch runs its command line through non-login, non-interactive `bash -c`.
- R-4Z1DT: Start and resume commands are first checked with a literal shell-word splitter, which may refuse valid Bash
  source (accepted).
- R-9811D: Accepted command text reaches Bash unchanged except for placeholders, so tilde, variables, globs, pipes and
  the rest keep their Bash meaning.
- R-YQCPT: An edit reads each complete spelling of an invisible character such as `<U+200B>` as that character in the
  launcher's editable command fields, Custom permission flags, folder, session name, conversation selector, initial
  prompt and wrapper prefix, and in the template editor's text fields except a custom agent's effort (R-FFS9P).
  Untouched values keep literal codes as text. A loaded wrapper prefix with characters R-07RYQ spells out is escaped and
  read-only until cleared. Typing or pasting into an editable prefix keeps it editable. Clear forgets a prompt or prefix
  edit. A newly loaded value counts as untouched even when identical. In each editable field listed here, a paste and
  its visible spelling are one edit. Undo restores the field's entire pre-paste raw value and its edited or untouched
  state, even when the displayed spelling never changed, and keeps earlier edits undoable. Undoing the first edit
  restores the loaded value as untouched. Redo reapplies the edit. Delayed external Wayland pastes and rare non-paste
  edits that expose hidden characters can still reset Undo.
- R-14MQV: Each placeholder must be its own unquoted Bash word and a whole word of the literal split; violations are
  refused at save and again at spawn.
- R-9J7NV: Farhelm inserts each filled placeholder value as a single-quoted word, one word per argument for
  `{farhelm_args}`.
- R-GR9KH: A command may reference the session's working directory as `{cwd}`.
- R-TFMRJ: A command launch is YOLO if it declares a custom agent or the user asserts it bypasses safety checks; the
  assertion is believed and covers the resume command.
- R-Z3TQ4: Farhelm never reads a command line to decide whether it is YOLO, what agent it runs, or how to resume it.
- R-4Y697: A declared agent type requires `{farhelm_args}` exactly once as a whole argument; `{farhelm_args}` without a
  declared type is refused.
- R-SRHNS: Farhelm turns its agent integration on with launch arguments and sets reporter settings on the process, never
  in the command; Goose's reporter on resume, switched by the environment, is the one named exception.
- R-FZ2CQ: A declared agent type gives the session that type's status reading and conversation reporting, and allows
  opting into Resume.
- R-2XND9: Resume needs a resume command with `{conversation}` and `{farhelm_args}` each exactly once as whole
  arguments, otherwise run as written (Codex trust markers excepted); `{conversation}` in the start command is refused.
- R-G0SAA: A command launch without a declared agent type, or not opting into Resume, can never be restarted.
- R-GV6GH: On the command tab, search still offers agents, models and recent setups (taking one switches to the agent
  tab); folder, host and name keep the tab.

**Resume commands**

- R-Q5K2X: An agent launch's resume command is composed from its start command's choices plus a per-harness resume
  selector (list in detail); a directly integrated agent has none and resumes over its protocol.
- R-C1SZ9: A command launch opting into Resume supplies its own resume command, never derived from the start command;
  Farhelm fills its placeholders and runs the rest through `bash -c`.
- R-T396D: For Pi, OMP, Codex, Grok and Claude, `{conversation}` is the harness's verified resume selector, never
  Farhelm's internal locator (per harness in detail).
- R-BPK4S: A resume command never runs with `{conversation}` unfilled: without a captured conversation Restart is not
  offered, and the reason is shown.
- R-PGWQ6: Farhelm fills `{cwd}` on every launch and Restart wherever it is a whole argument (for a command launch, a
  whole word of the literal split).

**Starting the program**

- R-XSBCZ: Creation launches an interactive agent, shell or command (an official Claude Code session in one action, even
  in an existing `jj` workspace where Git reports detached HEAD); Bash or Zsh runs as plain `bash` or `zsh` from the
  session's PATH, not as a login shell.
- R-MKK54: Every launch has a working directory.
- R-VFWW4: Every launch starts in the session's working directory; one that cannot enter it fails naming the directory
  and never starts elsewhere.
- R-EVPRA: Agent launches enter the session directory after login-shell startup, overriding a startup-file `cd`, and
  supply a matching `PWD`.
- R-KFP3H: Terminal tabs enter the directory before their shell starts, so a `cd` in the shell's own startup files still
  applies.
- R-4YZGR: An agent launch without a wrapper and a legacy session keep direct exec. For an explicit OpenCode model the
  compiled program may be a fixed shell command that checks the target environment and execs OpenCode. It never
  interprets launch data as shell source.
- R-C35HY: Command and resume text, and a wrapper prefix with quoted composed arguments, are parsed by non-login,
  non-interactive Bash whatever the login shell (inheritance and accepted gaps in detail).

**The session environment**

- R-06JRG: A session process behaves as if the user had SSHed in and typed the command in their interactive shell (PATH,
  rc-file variables, locale). That test settles sourcing disputes apart from the deliberate exceptions in the detail,
  such as no forwarded SSH agent on a remote host. Claude (Farhelm) looks for npm and Claude Code outside the project.
- R-T38X6: A bare `claude` in a command launch works exactly as from the user's own shell; "command not found because a
  daemon launched it" is a bug.
- R-HV33S: The directory of the Farhelm binary that launched the session comes first on its PATH, so `farhelm` reaches
  that build; in the Mac version layout it holds the app's forwarder, which reaches the running version (accepted gap in
  detail).
- R-G7PC5: The session environment is evaluated at each launch: rc-file edits apply to the next launch or Restart, not
  to running sessions.
- R-H0FBP: Farhelm trusts the user's own local configuration.
- R-0Q0JE: On macOS and Linux the desktop reads its interactive login shell's PATH once at startup for tools the app,
  its helm and a local supervisor it starts run by name. Session shells keep the inherited starting PATH. If the lookup
  cannot run, returns no usable PATH or times out after 30 seconds, the app refuses to start, explains which happened
  and what to do, and gives the limit on timeout.
- R-ESR6G: Users own custom command flags, including clashes with Muse hooks (accepted). When expanding `{farhelm_args}`
  in declared Claude commands and older stored Claude agent launches, a literal `--settings` or `--settings=…` before
  the first `--` suppresses Farhelm's hook at spawn and triggers a session notification unless hooks are off or a
  capture exists. Only agent launches exclude the wrapper prefix from this check. Indirect clashes remain accepted.
- R-9MA1H: The user manages unusually large agent settings files; the one-time Claude and Codex settings cleanups read
  files of at most 1 MiB.

**Creating once**

- R-VQ08N: One intended create (a double-click, say) yields one session or a clear error, never two silently, except
  around a lost connection to the helm (R-DEQC2).
- R-DEQC2: Around a lost connection to the helm, a duplicate create is accepted.
- R-V9SA6: Deliberately creating several sessions with identical parameters is sanctioned and never suppressed as a
  duplicate.
- R-2DHS2: Idempotency keys from the command line and agents are a create's retry keys; the GUI sends none.
- R-J2SY6: A retry key lasts as long as the session it created, a retained error session included; a refusal that left
  no session is replayed for 24 hours.
- R-Z4PSC: Delete removes the session's retry record, including an unfinished create's record.
- R-TC9Y9: After Delete or a refusal's expiry, the same key is a fresh request that re-validates and, for an agent,
  needs approval again.

**When a launch fails**

- R-WN0VK: Precondition failures (nonexistent directory, unknown template, unreachable host or failed Claude (Farhelm)
  readiness check in an existing folder) fail the create with a visible error and no session. Check under the authorized
  launch wrapper. For a fresh managed checkout check in the verified allocation before cloning, including on recovery.
  On failure keep the session and checkout (R-T6ZVQ).
- R-158VX: A created session's launch failure shows on it: Error if the program handed to exec could not start, Exited
  if it started then ended; a directly integrated agent whose protocol session cannot be opened or kept shows Error,
  also after its process ends; a session kept after its create failed with no host left shows Error, even if its program
  had started (detail).
- R-0WZW2: A missing bare program makes the session Error naming the program; a wrapper that exits 127 makes it Exited,
  except that a Codex launch whose home probe goes unanswered is Error with Farhelm's explanation (R-158VX).
- R-Q8HQG: In the session launcher, every refused draft, helm or wake-preparation launch, every launch Farhelm drops
  while it waits for its checkout folder (R-QHP63), every launch that cannot go out once the setup setting is read
  (R-P8CTX), and every launch answer to the setup offer that cannot launch (exceptions in R-5BEXS), shows a bordered
  warning alert beside the action, starting "Not launched." (or "Restart error." in Restart mode) unless the session
  started or may still start (cases in detail); template-refused quick launches follow R-EZ7S8. The notice after the
  user moves on names the session when known, distinguishes a question or missing choices from a refusal or dropped
  launch, identifies a replacement that started, and leaves uncertain outcomes open. If Restart with… was sent but its
  answer was lost or unusable before the helm's deadline, both the alert and the notice say the agent may already have
  restarted and to check the session when the host returns. If cleanup fails after a lost or unusable answer to a new
  sandbox or container's create request, both show the complete warning under R-0NTQR.
- R-RY0KN: If New, Clone or a quick launch on an existing host fails or can't be confirmed after the 20-second host
  reply bound, the rail's Notifications bell names the host, intended session and reason, and tells a known failure from
  an unconfirmed outcome (R-W9SPS).
- R-EZ7S8: A quick launch whose templates or recent setups could not be read, or that was refused while applying a
  template, and opened New says why on one plain warning-colored line, as do errors that are not a refused launch; one
  dropped for its checkout folder gets the alert (R-Q8HQG).
- R-6F1W6: A host's folder refusal also marks the folder field and says so under it, naming the host, for as long as the
  form names that host, connection and folder.

## Rules

### R-DTKM4: A launch

R-GGZXH lists the built-in agent types. R-X0YPF covers custom registrations.

enforced_by: review

### R-QH23V: Agent launches carry their type's choices

enforced_by: review

### R-Z9SJZ: Custom permission flags

enforced_by: review

### R-1R3C6: Wrapper prefixes

A wrapper does not turn the launch into a command launch. A directly integrated agent keeps its wrapper too, and the
supervisor isolates the protocol on the agent's standard output, so the wrapper must not write there itself.

enforced_by: test:crates/farhelm-helm/src/launches.rs::wrapper_prefix_surrounds_every_agent_start_and_resume, review

### R-68T8R: Shell launches

enforced_by: review

### R-M92Q2: Command launches

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::the_command_tab_needs_a_command_and_a_yolo_answer, review

### R-TG9PR: Declared types are agents

A directly integrated agent type is refused (R-YHNGN): its integration is a protocol Farhelm cannot speak to an
arbitrary command line.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::command_launches_refuse_direct_agents, review

### R-A5AER: What declaring an agent type gives

R-FZ2CQ, R-2XND9 and the Restart rules hold the details.

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::restart_and_restart_with_use_their_command_resume_source,
review

### R-RH97X: Built-in and undeclared agent types

Beyond R-A5AER (declaring an agent type on a command launch gives it status reading and conversation reporting): a
built-in agent type selects Farhelm's own status reading and conversation reporting for that harness, and a command
launch with no declared agent type gets generic treatment.

enforced_by: review

### R-PAZRA: What needs a command launch

enforced_by: review

### R-6PA0Z: Shell-neutral wording

Such wording does not call a shell an agent or harness.

For a command launch with no declared agent type, the desktop app's own Stop, Delete, Replace and Restart wording on the
session row, its menu, the header and the interrupted card names the command or uses a program-neutral term. The same
applies to the card's account of what ended. None of these call the program an agent or mention a conversation. Approval
cards say "the main program" (R-C5WEG). Warnings worded for every session keep their words, including the
background-jobs sentence (R-A4QZ1) and Delete's override warnings when Farhelm can't verify what is running (R-HTBMC).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/stop.rs::stop_names_the_command_only_without_a_declaration,
test:crates/gui/farhelm-gui/src/session_list/delete.rs::delete_names_the_command_only_without_a_declaration,
test:crates/gui/farhelm-gui/src/session_list/replace.rs::replace_warns_about_a_conversation_only_for_a_declared_agent,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::command_restart_help_distinguishes_an_undeclared_command_from_opencode,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::command_menu_descriptions_follow_the_declaration,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::command_header_follows_the_declaration_through_delete,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::interrupted_command_card_follows_the_declaration,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program, review

### R-DMGBE: Composed commands are stored

The per-operation detail is in the sessions-lifecycle part.

enforced_by: review

### R-MB1V6: Titles

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::created_sessions_are_listed_with_a_derived_title,
test:crates/farhelm/tests/e2e/session_rename.rs::a_renamed_title_survives_a_supervisor_restart

### R-EGXWB: Control characters in titles

Control characters include escape sequences, newlines and tabs.

Why: a title is a single-line label; a generated title comes from a legitimate directory and the user did not choose it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_title_with_control_characters_is_rejected_before_anything_is_stored,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::spelled_out_whitespace_reaches_the_title_check,
test:crates/farhelm-supervisor/src/service/core.rs::a_title_derived_from_a_control_character_cwd_is_sanitized_not_refused

### R-34SJ0: The 64 KiB bound

The bound is the same for both verbs.

enforced_by: test:crates/farhelm/tests/e2e/session_rename.rs::an_oversized_title_is_refused_before_anything_changes,
test:crates/farhelm/tests/e2e/session_rename.rs::a_title_of_exactly_the_cap_is_accepted_end_to_end, review

### R-H5ZXN: Last rename wins

enforced_by: review

### R-8P0EV: The conversation selector

Claude (Farhelm) accepts a conversation only through Restart or Restart with, using the session's own capture (R-S249S).
It still accepts an initial prompt on a fresh start.

enforced_by: test:crates/farhelm-proto/src/launch.rs::claude_direct_has_its_own_launch_word,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::prompt_and_conversation_rows_follow_the_agents_capabilities

### R-QD59H: Selector labels

Claude, Antigravity (TUI), Antigravity (Farhelm), Codex, Codex (Farhelm), Grok and Muse label it **conversation id**,
Goose and OpenCode **session id**, Pi and OMP **session file**.

For Codex (Farhelm), explain the host and folder restriction and the need to stop any other session using the ID
(R-93YG7).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::restart_with_asks_for_what_the_agent_calls_its_conversation,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::reset_choices_help_names_the_field_it_clears, review

### R-ZHT0B: The selector clears on a type change

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_after_a_shell_switch_starts_a_fresh_conversation, review

### R-TGTSF: The selector is one-time

enforced_by: test:crates/farhelm-helm/src/launches.rs::named_start_uses_resume_argv_without_storing_the_selector,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_create_runs_once_and_reports_identity_without_changing_saved_launch

### R-EKYNT: Passed literally

For a directly integrated agent the selector never becomes an argument: the supervisor asks the agent to resume or load
that conversation over its protocol (R-JE2Q9, R-93YG7). Codex (Farhelm) requires a current capture and the same goal
check as Restart (R-D5TWK), including for Clone and Replace with.

enforced_by: test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_forwards_the_selected_model_and_named_start,
review

### R-Q5V18: Refused selector values

These are the conversation-id checks, except that a session file (R-2H1PS) has a path-sized length limit.

When the harness is known, the refusal calls the value a session ID for Goose and OpenCode, a session file path for Pi
and OMP, and a conversation ID for the rest, alike in Restart with, new sessions and the command line. A check that
cannot tell the harness, such as the relay's when an agent's create names no `--agent`, says "conversation ID or session
file path", and what a custom agent reports for its session is always a conversation ID.

enforced_by: test:crates/farhelm-proto/src/conversation.rs::session_files_have_a_path_sized_limit_and_ids_keep_theirs,
test:crates/farhelm-proto/src/conversation.rs::a_refused_selector_names_the_agents_field,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_named_conversation,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::restart_with_asks_for_what_the_agent_calls_its_conversation,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_hidden_character_in_a_conversation_is_visible_and_removable,
test:crates/farhelm-proto/src/conversation.rs::a_refused_selector_is_told_which_rule_it_broke,
test:crates/farhelm-helm/src/launches.rs::named_start_holds_ids_and_session_files_to_their_own_limits,
test:crates/farhelm-helm/src/launches.rs::named_start_refuses_flag_and_placeholder_inputs,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_conversation_id_spelled_like_a_placeholder_is_refused, review

### R-2H1PS: Session-file selectors

Pi and OMP take a session file.

Why: the value is passed literally, without a shell, so a leading `~` would not expand.

enforced_by: review

### R-ANCKG: Where the selector is refused

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_start_refuses_unsupported_destinations_and_commands,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_checkout_reveals_the_folded_conversation_it_refuses

### R-CY72P: No capture for OpenCode

enforced_by: review

### R-EJHF8: The Initial prompt box

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::prompt_and_conversation_rows_follow_the_agents_capabilities,
review

### R-W7G0Z: The box's wording

enforced_by: review

### R-BE9N5: Enter edits the prompt

enforced_by: review

### R-0Z8G0: Where there is no Initial prompt box

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::prompt_and_conversation_rows_follow_the_agents_capabilities

### R-VR614: The prompt draft

The submitted text kept for copying is separate from the editable draft (R-P62NG).

enforced_by: review

### R-C4JRZ: Hidden characters in an initial prompt

Only text that was loaded and not yet edited is locked. Another template that replaces an edited prompt loads a new
value, which is judged afresh. Pasted Windows line endings and lone carriage returns become plain line breaks (R-5W6NH),
so they never lock the prompt. How an edit reads a spelled-out character back is R-YQCPT.

enforced_by:
test:crates/gui/farhelm-gui/src/components/spelling.rs::hidden_selectors_round_trip_and_an_emoji_keeps_its_own,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_spelled_paste_is_one_edit_in_each_launcher_field,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::permission_undo_restores_the_prompt_and_wrapper_locks,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_message_the_user_pasted_into_stays_editable_and_launches_raw,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_templates_message_with_a_hidden_character_is_locked_also_over_an_edited_one,
review

### R-KY4QV: The prompt in the create request

This includes managed checkouts and named conversations where supported. The keyed creates are those the command line or
an agent sends; a retry with a different prompt is not the same request.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::initial_prompt_retry_keeps_request_identity_and_refuses_changed_pending_text

### R-Y27QW: The prompt in the start argv

With no initial prompt, the user types the first message into the agent's terminal. A directly integrated agent's
initial prompt is not an argument: the supervisor sends it as the session's first protocol turn (R-JE2Q9).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::initial_prompt_is_appended_after_expansion_only_for_its_create,
test:crates/farhelm-proto/src/launch.rs::initial_prompt_arguments_preserve_literal_text_for_each_harness

### R-P62NG: The prompt is not stored

Offer Copy on the failed session, including on its recovery card. A host record of a read settles delivery. Neither
creation nor an exit code proves the agent read the message. When the host cannot rule out delivery, tell the user to
check before sending it again. If the app cannot identify the created session, keep the original available through New
even after the user closes the returned launcher (R-1ZYR9).

For a launch into a new environment, the supervisor assigns creation sequence 1 to the first committed session. Deleting
it never frees that number for another session. A permitted agent can start a second session before the desktop reads
the list (R-F49YG). Timestamps can tie or go backwards. If the list is cut or lacks a unique row with `creation_seq` 1,
keep the copy in the launcher.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::an_accepted_launch_keeps_the_first_message_on_the_failure_card,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::a_failed_session_read_keeps_the_first_message,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::only_a_complete_read_record_releases_the_first_message,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_first_message_keeps_a_loss_reported_before_the_create_reply,
test:crates/farhelm-supervisor/src/service/core.rs::initial_prompt_is_appended_after_expansion_only_for_its_create,
test:crates/farhelm-helm/src/agent_launch.rs::initial_prompt_resolution_is_transient_and_explicit_flags_win

### R-J5W6K: bash -c

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::command_text_keeps_bash_expansion_and_statement_boundaries

### R-4Z1DT: The literal splitter

enforced_by: review

### R-9811D: Bash meaning is kept

`~`, variables, globs, newlines, comments, compound commands, pipes and redirection all have their Bash meaning.

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::command_text_keeps_bash_expansion_and_statement_boundaries

### R-YQCPT: Spelled-out invisible characters

This includes a spelling the user typed or pasted as text, and one that stood as text in a loaded value, from the moment
the user edits that field: a message that mentions `<U+200B>` then goes to the agent, or into the saved template, with
the character itself. A value nobody edited keeps such text as it is.

A prefix from a template, a remembered or recent setup or a previous session is a loaded value. For both the prefix and
the initial prompt (R-C4JRZ), replacing the value starts fresh even without Clear. Redrawing the same value leaves its
edit status alone.

A paste that spells out hidden characters takes one Undo even when the surrounding text affects the spelling. Undoing
the first edit restores any literal codes that stood in the loaded value, including those outside the replaced
selection. A delayed paste from another program on Wayland can still reset Undo. So can a rare edit that exposes a
hidden character without a paste, such as entering one through an input method or deleting part of an emoji.

enforced_by:
test:crates/gui/farhelm-gui/src/components/spelling.rs::hidden_selectors_round_trip_and_an_emoji_keeps_its_own,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::undo_distinguishes_a_literal_code_from_an_identically_spelled_edit,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_spelled_paste_distributes_lines_and_restores_all_selections,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::undo_restores_literal_codes_even_when_the_prompt_looks_identical,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_code_in_an_edited_message_is_read_as_its_character,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_agent_switch_shows_an_unsafe_remembered_prefix_escaped,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::restart_with_shows_an_unsafe_stored_wrapper_prefix_escaped,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_code_stored_as_text_becomes_its_character_only_when_its_field_is_edited,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_shows_its_copied_folder_and_name_escaped_and_editable,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_spells_out_the_hidden_characters_of_its_folder,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_spells_out_a_template_name_and_a_paste_but_launches_raw,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_hidden_character_in_a_conversation_is_visible_and_removable,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_typed_conversation_spelling_is_refused_before_launch,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_spells_out_the_hidden_characters_of_its_name,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::agent_launch_text_holding_invisible_characters_shows_escaped,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::copied_command_text_holding_invisible_characters_shows_escaped_and_editable,
review

### R-14MQV: Placeholder placement

A quoted placeholder, or one joined to other text where it cannot be substituted safely, is refused when saving a launch
or a template, and again at spawn for an older stored command.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_save_checks_placeholder_placement_in_both_commands,
test:crates/farhelm-helm/src/templates.rs::template_put_refuses_bad_placeholder_placement_without_writing,
test:crates/farhelm-proto/src/command_shell.rs::quoted_glued_escaped_and_nonargument_markers_are_refused

### R-9J7NV: Filled values are single-quoted

enforced_by:
test:crates/farhelm/tests/e2e/command_shell.rs::command_cwd_placeholder_does_not_execute_or_expand_its_value, review

### R-GR9KH: {cwd}

enforced_by:
test:crates/farhelm/tests/e2e/command_shell.rs::command_cwd_placeholder_does_not_execute_or_expand_its_value

### R-TFMRJ: Command-launch YOLO

The user states whether the command bypasses human, classifier, AI-reviewer and sandbox safety checks; Farhelm believes
the statement and does not parse the command line to second-guess it (R-Z3TQ4).

enforced_by: review

### R-Z3TQ4: Command lines are never read for meaning

YOLO, the agent type and how to resume come only from the user's explicit declarations.

enforced_by: review

### R-4Y697: {farhelm_args}

`{farhelm_args}` marks where Farhelm places the declared agent type's own launch integration arguments (including the
conversation-reporting hook, the instructions pointer, Codex's `--no-daemon` and, for a declared command, Grok Build's
`--no-leader`). For an agent type that takes no such arguments it is replaced by nothing, so the requirement never
depends on which agent type was declared.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
review

### R-SRHNS: Integration is not switched through the environment

Farhelm passes what turns its agent integration on at launch as arguments. The environment carries the settings that
Farhelm's own reporter reads once an argument has turned it on; they are set on the launched process directly and never
written into the command.

Exception: Goose's reporter on resume. Goose persists the reporter a fresh launch declared in the conversation, and a
Goose resume takes no arguments that could carry it, so the environment switches that saved reporter on or off
(R-Y307A). This is a named exception for that one case, not a mechanism open to other agent types or phases; its cost, a
nested Goose run inheriting the reporter, is accepted (R-F0MC1).

Why: every process the agent starts inherits the environment, including another agent of the same type it shells out to,
so a hook carried there would reach runs that are not the session's.

enforced_by: review

### R-FZ2CQ: A declared type on a command launch

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::restart_and_restart_with_use_their_command_resume_source,
review

### R-2XND9: Opting into Resume

Farhelm fills `{conversation}`, `{farhelm_args}` and `{cwd}` and otherwise runs the resume command as written.

Exception: Codex's workspace-trust markers are filled in either command too (R-AFG7P, in the harness-codex part).

enforced_by: review

### R-G0SAA: Command launches that cannot restart

enforced_by: review

### R-GV6GH: Search on the command tab

Accepting a template keeps the tab unless the template sets a launch kind. The command tab's YOLO assertion, declared
agent type and Resume choice are set only in that tab's own fields, not through search.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_model_taken_on_the_command_tab_switches_to_the_agent_tab,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_name_row_on_the_command_tab_keeps_the_tab_and_its_command,
review

### R-Q5K2X: Agent resume commands

The resume selector Farhelm adds:

- Claude `--resume <conversation-id>`;
- Terminal Codex and Muse `resume <conversation-id>`;
- Goose `session --resume --session-id <conversation-id>`;
- Pi `--session <verified-absolute-file>`;
- OMP `--resume <verified-absolute-file>`;
- Grok uses the unified CLI's exact conversation selector with the verified UUID (R-VCH5M);
- Antigravity (TUI) `--conversation <conversation-id>`.

A directly integrated agent (Antigravity (Farhelm), Claude (Farhelm) or Codex (Farhelm)) has no resume command and no
`{conversation}`. Its stored launch has only a start command. Restart resumes the captured conversation over the agent's
protocol.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::direct_agent_launches_resume_over_their_protocol,
test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data, review

### R-C1SZ9: Command resume commands

`{conversation}`, `{cwd}` and `{farhelm_args}` are filled as single-quoted words, and the rest goes to `bash -c`
unchanged.

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::restart_and_restart_with_use_their_command_resume_source

### R-T396D: What {conversation} means

For Pi and OMP, the verified file path, not Farhelm's internal durable locator; for Codex, the verified persistent
thread ID, not the runtime session ID or encoded locator; for Grok, the verified UUID, never the `grok:` locator or any
evidence path; for Claude, the reported session ID, not the `claude:` locator or its transcript path.

enforced_by: review

### R-BPK4S: No garbled resume

Restart is not offered rather than running a garbled command line.

enforced_by: review

### R-PGWQ6: Filling {cwd}

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_raw_create_accepts_a_cwd_placeholder_in_an_argument_slot,
test:crates/farhelm/tests/e2e/command_shell.rs::command_cwd_placeholder_does_not_execute_or_expand_its_value

### R-XSBCZ: What creation launches

The acceptance case: an official Claude Code session is created and launched in one action in an existing `jj` workspace
where Git reports detached HEAD.

enforced_by: review

### R-MKK54: A working directory always

enforced_by: review

### R-VFWW4: The launch starts in the working directory

A new agent, Restart, Replace and a terminal tab all start there. Resolving a symlink to its target is acceptable.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::opening_a_tab_after_the_working_directory_vanished_names_it,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone,
review

### R-EVPRA: Agents enter the directory after startup files

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::agent_command_sets_pwd_after_launch_environment

### R-KFP3H: Tabs enter it before

As it would in an ordinary terminal.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::tab_window_command_enters_directory_before_login_shell

### R-4YZGR: Direct exec

A legacy session is one from before launch kinds.

enforced_by: test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_forwards_the_selected_model_and_named_start,
test:crates/farhelm/tests/e2e/structured_launches.rs::missing_opencode_only_exits_once_the_model_guard_runs, review

### R-C35HY: Bash parses commands and wrappers

Login-shell aliases and unexported functions are not inherited. The session's restored PATH, markers and working
directory still reach Bash.

Accepted gap: Bash honors an inherited `BASH_ENV` startup file and exported Bash functions, which can change the
environment it runs the command in.

enforced_by:
test:crates/farhelm/tests/e2e/command_shell.rs::command_bash_honors_configured_startup_and_exported_functions, review

### R-06JRG: The SSH-and-type test

This holds even though the supervisor starts at boot. The test settles disputes such as login vs. non-login, or
`.profile` vs. `.bashrc`.

Deliberate exceptions: Farhelm's own directory on PATH (R-HV33S), no forwarded SSH agent on a remote host (R-R70J7), the
credentials chosen for the host in Farhelm (R-MQEMM, R-865TB) with the Git settings that go with a GitHub token
(R-AJ5AV), and, on a Mac, the raised open-file limit (R-HS9EM) and a UTF-8 language when nothing has set one, which the
user's startup files can still change (R-C1KZ2).

Claude (Farhelm) uses the wrapper's launch environment but looks for npm and Claude Code on absolute paths outside the
project and uses the global SDK (R-A6JEC says what that means in home, where the user's own tools are). The selected SSH
endpoint applies to the adapter and Claude Code together.

enforced_by: review

### R-T38X6: A bare claude works

enforced_by: review

### R-HV33S: Farhelm's own directory first on PATH

This is a deliberate exception to R-06JRG. In the Mac app's side-by-side version layout that directory holds the app's
forwarder instead, so `farhelm` reaches the version of Farhelm now running, which after an update and restart is the
newer one.

Accepted gap: other programs in the same directory take precedence over the user's own PATH order.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder,
review

### R-G7PC5: Evaluated at each launch

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::an_rc_file_change_between_launches_reaches_the_relaunched_agent

### R-H0FBP: Local configuration is trusted

That covers shell setup, custom command flags and agent settings files; R-0Q0JE, R-ESR6G and R-9MA1H are its
consequences.

enforced_by: review

### R-0Q0JE: The login-shell PATH

This applies on macOS and Linux. The app, its helm and a local supervisor it starts use that PATH for programs they run
by name, including ssh and Linux's `pw-play`. Session shells start from the PATH the app originally inherited, and a
supervisor already running keeps the PATH it started with.

enforced_by: test:crates/farhelm-desktop/src/login_path.rs::timeout_ends_the_startup_process_group,
test:crates/farhelm-desktop/src/lib.rs::login_path_failures_refuse_before_bootstrap,
test:crates/farhelm-desktop/src/lib.rs::login_path_is_for_tools_only, review

### R-ESR6G: Custom command flags are the user's

Claude Code silently honors only the last `--settings`. Adding Farhelm's hooks that way can discard the user's deny
rules. When expanding `{farhelm_args}` on start or resume, Farhelm checks commands declared as Claude and stored Claude
agent launches (including those saved before R-QTED7 reserved the flag). If a literal word before the first bare `--` is
`--settings` or starts with `--settings=`, Farhelm leaves the user's settings in place and omits its own `--settings`.
For an agent launch the check starts after the wrapper prefix (R-85Y2P).

The session notification explains why Farhelm skipped conversation tracking and what that means for Restart (R-MN1BR,
R-S25PS). It is suppressed if the user disabled Claude hooks or the launch already has a captured conversation.

Farhelm trusts the user's local configuration. Other clashes are accepted, including Muse hook settings and Claude
options hidden in variables, supplied by a wrapper script or passed after a bare `--`. Farhelm does not check those. In
a custom command even a wrapper's `--` ends the check. For example, with hooks enabled,
`env -- claude --settings strict.json {farhelm_args}` puts Farhelm's settings last, so Claude silently drops the user's
settings, including any deny rules.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::claude_settings_win_on_command_start_and_resume,
test:crates/farhelm-supervisor/src/service/core.rs::stored_claude_settings_are_checked_only_after_the_wrapper,
test:crates/farhelm-supervisor/src/service/core.rs::only_literal_claude_settings_options_suppress_hooks, review

### R-9MA1H: Large agent settings files

Larger files are not read by those cleanups.

enforced_by: review

### R-VQ08N: One intended create

enforced_by:
test:crates/farhelm/tests/e2e/create_idempotency.rs::concurrent_creates_under_one_intent_key_yield_one_session, review

### R-DEQC2: A duplicate around a lost connection

The helm-connection part has the details.

enforced_by: review

### R-V9SA6: Identical sessions are sanctioned

The same directory and the same launch, several times, is a sanctioned workflow.

enforced_by: review

### R-2DHS2: Retry keys

The keys are the ones the agent CLI sends.

enforced_by: review

### R-J2SY6: How long a retry key lasts

Every keyed create (agent `create` and `clone`, spawn, or any other create that carries a key) keeps its key reserved
for the created session's lifetime on the target supervisor, whether or not that supervisor knows the asking session; a
retained error session keeps it until Delete, with no age limit. A refusal that left no surviving session keeps its
fingerprint and error detail for 24 hours.

Why: a key that outlives its session protects nothing.

enforced_by:
test:crates/farhelm/tests/e2e/create_idempotency.rs::a_retried_create_returns_the_same_session_across_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/handlers.rs::ordinary_and_spawn_refusals_replay_until_their_window_expires,
review

### R-Z4PSC: Delete removes the retry record

enforced_by:
test:crates/farhelm/tests/e2e/create_idempotency.rs::deleting_a_pending_create_frees_its_key_without_relaunching_its_identity

### R-TC9Y9: A reused key after Delete or expiry

An agent request then needs the approval any new request needs.

enforced_by: test:crates/farhelm/tests/e2e/create_idempotency.rs::a_retry_after_delete_creates_a_fresh_session,
test:crates/farhelm-supervisor/src/service/core.rs::a_deleted_sessions_retry_key_can_create_a_new_session, review

### R-WN0VK: Precondition failures

For Claude (Farhelm) in an existing folder, check the host prerequisites under the authorized launch wrapper before
creating the session (R-9GVWJ). For a fresh managed checkout, run the same check in the verified allocation matching the
preview before cloning, including on recovery. A later failure opening the conversation belongs to the session
(R-158VX).

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_in_missing_directory_errors,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_create_refuses_before_recording_a_session,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_checkout_checks_the_allocated_folder_before_preparation,
review

### R-158VX: Error and Exited

For a command launch or a wrapped agent the program handed to exec is Bash, so a missing command inside the line exits
with Bash's code 127 and its message in the terminal instead. Exited shows the exit code; a session the user stopped
before its agent finished starting is Exited with that annotation.

A structured Codex launch that carries a per-session profile asks Codex for its home before exec (R-T7RS3, launch module
R-JNRYZ). When that question goes unanswered, a missing `codex` included, the session shows Error with Farhelm's
explanation instead of Bash's 127 or an exec failure. A command launch declared as Codex is not probed, so a missing
program inside its line exits with Bash's 127 (Exited), while, when the command carries a per-session profile, an
unusable or unwritable login-shell Codex home fails before exec as Error (R-T7RS3, launch module R-R2YMX).

A directly integrated agent's program can start and its launch still fail: when its protocol session cannot be opened or
kept (R-N0Z5E), the session shows Error with a message naming the cause, and keeps it after the process ends.

A create that failed with no terminal or agent host left, and kept its session (R-A2RY0, R-T6ZVQ), shows Error with the
create's error, whether or not its program had started (R-NDD3T).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::exec_that_succeeds_and_exits_126_or_127_is_exited_never_error,
test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::unexecutable_invocation_lists_as_error_and_outranks_a_reboot,
test:crates/farhelm/tests/e2e/command_shell.rs::a_missing_command_program_exits_127_without_an_exec_failure_sentinel,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stopping_during_login_shell_startup_keeps_the_stop_annotation,
test:crates/farhelm-supervisor/src/service/status.rs::a_direct_agents_failure_report_ranks_below_a_launch_error_and_above_an_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_restarts_error_outlives_its_agents_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_protocol_stream_is_an_error_with_an_excerpt,
test:crates/farhelm-supervisor/src/service/status.rs::a_stop_during_a_direct_agents_startup_is_exited_not_its_early_end_error

### R-0WZW2: The short form

This is R-158VX's split applied to a bare program and a wrapper. A Codex launch's unanswered home probe is the exception
(R-158VX).

enforced_by:
test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::exec_that_succeeds_and_exits_126_or_127_is_exited_never_error,
test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::unexecutable_invocation_lists_as_error_and_outranks_a_reboot,
review

### R-Q8HQG: The refused-launch alert

This covers New, Clone, Replace with and quick-launch refusals from draft validation, the helm or wake preparation; a
quick launch refused while applying a template shows on the plain warning line instead (R-EZ7S8, R-XENXN). It also
covers a launch that Farhelm dropped while it waited for its checkout folder (R-QHP63), a launch that waited for the
setup setting and cannot go out (R-P8CTX), and a launch answer to the setup offer ("Set up and launch" / "Set up and
replace" or "Launch without" / "Replace without") that cannot launch, with two exceptions (R-5BEXS): after a saved
setting the line saying so can stand in its place, and the one-off answer ("Launch without" / "Replace without") given
before the launcher has shown that a template was dropped does nothing. A launch that the user's own edit canceled gets
a plain line instead (R-QHP63, R-P8CTX). The alert has a warning icon, sits beside Launch (or Restart), puts its prefix
before the refusal's own words, and is announced to assistive technology. The prefix is left out where it would be
untrue:

- the helm's own wait for the host ran out, so the launch or restart may still happen (R-JEEEJ);
- Restart with… was sent and its answer was lost or unusable before the helm's reply deadline (R-N3XXK);
- the answer to a New, Clone or Replace with on an existing host was lost or unusable after it was sent, so the session
  may still start;
- Replace with created the new session, but copying the source's group, pin or mute failed, or the source could not be
  removed or its removal could not be confirmed (R-WBB7X);
- how a new environment's launch ended is unknown.

While a reopened waiting form shows an open YOLO or sandbox confirmation and another launch is busy, a refused press
shows the alert together with the confirmation, which stays (R-G2CDR).

A failed environment launch shows the helm's words whole (R-0NTQR). If a dispatched session create gets no usable answer
and cleanup fails, both the alert and the notice say the session may have started, identify what cleanup failed and why,
and direct the user to check Hosts before deleting or launching again. Neither assumes the environment still exists.

Restart with… keeps "Restart error." for a request never sent and a definite refusal, including a timeout the supervisor
reports. When the helm loses the answer before its deadline, the alert and waiting notice instead say the agent may
already have restarted and to check the session when the host returns. If the helm is still waiting at its deadline, the
separate waiting line and late reporting apply (R-S3ZQR).

The notice shown to a user who has moved on makes the same distinctions, names the session when one is known, and tells
a pending question, or a quick launch that needs more choices, from a failed launch, replace or restart. A launch that
was refused or dropped is told as a failure even when it began as a quick launch or as an answer to a question. For a
Restart with whose answer was lost, it does not say that the restart failed. R-RY0KN says which messages point to
Notifications.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_refusal_beside_launch_is_an_alert,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::only_an_unconfirmed_restart_with_omits_the_error_lead,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_sandbox_cleanup_warning_survives_switching_away,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::waiting_container_launches_keep_their_own_cleanup_warnings,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::enter_keeps_the_waiting_yolo_question_until_an_edit,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hidden_preparation_ending_releases_the_yolo_question,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_waiting_sandbox_question_stays_cancellable,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::waiting_notices_explain_the_next_step,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_stale_yolo_marker_posts_a_refusal,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_waiting_sandbox_confirmation_asks_for_an_answer,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_stale_proposal_posts_a_refusal,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_failed_wake_posts_a_refusal,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_quick_launch_refusal_never_asks_for_more_choices,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::restart_with_starts_on_cancel_and_says_restart_error,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_supervisor_timeout_keeps_restart_error,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_timed_out_restart_with_settles_its_row_before_the_launcher_returns,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::only_the_launch_still_waiting_points_to_notifications,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_timed_out_create_comes_back_without_not_launched,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_timed_out_create_the_user_moved_on_from_has_its_own_notice,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_replacement_that_started_is_not_called_not_launched,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_replacement_that_started_has_its_own_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_that_lost_its_answer_may_still_start,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::launch_without_says_what_launch_would,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_launch_that_waited_for_the_setup_setting_says_why_it_cannot_go_out

### R-RY0KN: A late create

Farhelm names the intended session by the first nonempty value it has before dispatch. In order, these are the session
title, the managed checkout's title, its repository and the folder's last component (`~` or `/` for home or root). With
none of those it uses "New session".

Losing the answer after the bound counts as unconfirmed. The notice advises checking the session list before launching
again. A create whose answer was lost within the bound says so in the launcher (R-Q8HQG) and adds no entry. A new
environment's launch reports through its run (R-0NTQR).

Only the 20-second message and its notice for a user who has moved on point to Notifications. A create whose answer was
lost within the bound makes no such promise.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_lost_create_answer_does_not_promise_a_notification,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_late_create_on_a_changed_host_still_points_to_notifications,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_timed_out_create_the_user_moved_on_from_has_its_own_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_notice_names_the_intended_session, review

### R-EZ7S8: The plain warning line

This covers a quick launch whose templates or recent setups could not be read, and a quick launch refused while applying
a template (such as an invalid, retired or unavailable template target; R-XENXN). The line sits below the command field.
An error that is not a refused launch, such as "Save as template" refusing a wrapper, also keeps the plain line.

enforced_by: review

### R-6F1W6: Folder refusals mark the field

This applies when the refusal says the folder does not exist, is not a directory or is not usable. A folder the launcher
refuses itself is marked without a host (R-S6C04).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::a_folder_refusal_marks_the_field,
test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::a_folder_refusals_mark_ends_with_the_connection
