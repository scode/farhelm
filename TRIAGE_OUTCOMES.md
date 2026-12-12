# Triage outcomes

## trailing-agent-trust-switch-acts-on-unshown-state.md

- Outcome: `fix code`.
- Assessment: In an agent’s Settings, press Space to turn trust off while a refused save still looks on. The next save
  can turn it on instead. Confirmed in the GUI. Space inverts the newly drawn value before it appears. A refusal clears
  the busy flag, so the second save can go through. R-DT3YT and R-TS3VJ favor the visible value, though R-5NHH8 allows
  some early input.
- Decision: Ignore the press until the switch shows the value it would change. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Use the hook switch’s check for a displayed, available choice. Test Space before and after the
  reversal appears. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/visible-control-actions.md`.

## trailing-bulk-replace-before-first-report-drained.md

- Outcome: `fix code`.
- Assessment: Pressing Restart/Replace just after an agent first reports its conversation and exits can erase the
  session, scrollback and Resume link. Confirmed in source. The exit wakes the list before reports drain. Even the first
  row gets a local check, but missing rows pass and Replace ignores Resume on its fresh host read. R-5NHH8 cannot cover
  the two-second fallback when the watcher fails. Timing unmeasured.
- Decision: Check again before replacing. Skip a session if Farhelm can’t confirm its status or it turns out to be
  resumable. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Enforce R-CH7N8 and R-T6SEX. Check pending reports before bulk replacement, refuse changed offers
  and skip unverifiable queued rows with a reason. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/safe-session-replacement.md`.

## trailing-delete-guard-ends-unseen-tab.md

- Outcome: `fix spec+code`.
- Assessment: An ordinary Delete or Replace showing a live agent and no tabs can close a shell the question never
  mentioned, even with confirmations on. Confirmed. New terminal blocks Delete while pending, but its reply can precede
  the updated list. The request then permits everything. R-7KJS4 covers only questions already naming tabs. R-MSEN9
  protects this case, but R-9BG71 omits it.
- Decision: Refuse if the screen showed no tabs and a tab is now open. Apply this to groups and to skipped confirmations
  too. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Explicitly add the no-tabs case to R-9BG71. Carry it through single and bulk actions and refuse
  before teardown, including when the supervisor cannot enforce it. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/safe-session-replacement.md`.

## trailing-upgrade-leaves-claude-oauth-token-on-host.md

- Outcome: `fix spec+code`.
- Assessment: A recipe host may keep passing an old OAuth token to new sessions after upgrading and reconnecting.
  Confirmed in source. An interrupted delivery can leave the previous Cleared record. Schema 107 resets only recorded
  subscriptions, so unchanged Codex settings can skip the rewrite. Separately, failed cleanup of legacy Claude settings
  warns and retries (R-5QXB1).
- Decision: Refresh affected hosts once, explain when failed cleanup retries and leave existing Codex logins alone. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Force one refresh for potentially affected hosts, including already upgraded ones. Test an
  unrecorded delivery. Clarify retry timing in R-VRQS8 and user docs. Preserve Codex logins. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-podman-trust-stance-widened-to-all-hosts.md

- Outcome: `fix spec`.
- Assessment: Farhelm checks that a container host still reaches the expected account. A broader exception could lead
  reviewers to accept sending credentials to a wrong SSH host or sandbox. Confirmed wording. R-4H1R8 extends its
  exception beyond Podman. Its summary and the original wording discuss Podman places. No broader decision surfaced.
  R-569FE and R-BN9KY still govern remote hosts.
- Decision: Keep that exception specific to Podman. Leave the separate rule for editing SSH settings during a connection
  alone.
- Completion criteria: Limit R-4H1R8 to Podman place checks. Preserve R-0T985's existing exception for concurrent SSH
  configuration edits.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-launch-spec-summary-denies-bearer-token.md

- Outcome: `fix spec`.
- Assessment: A reader could treat a session's launch file as safe to print or copy because the launch rules say it
  carries no bearer token. Confirmed. The supervisor writes the session token into the private file and passes it to the
  child (R-SSCZG, R-FXNS8). R-1N0VC lost the provider credential context of the original rule.
- Decision: Say which secret is present and warn readers to keep the file private.
- Completion criteria: Narrow R-1N0VC's summary and detail to managed provider credentials and flag the session token
  explicitly so readers keep the file private.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-refused-destructive-answer-enter-resends.md

- Outcome: `fix spec`.
- Assessment: While Delete sandbox, Delete container or Remove host is busy, backing out with Escape, Close or a
  backdrop click can leave Enter ready to retry after a refusal. Confirmed. R-53Q3V and R-8E0C9 deliberately keep focus
  on the answer after those presses. The refusal enables it again. R-VMEW7 overstates when Enter dismisses the question.
- Decision: Keep the existing focus choice and spell out the retry risk.
- Completion criteria: Keep the decided focus rule. Clarify in R-VMEW7 and R-53Q3V why Enter can retry after intervening
  input and when it dismisses instead.
- Execution: planned in `plans/queue/visible-control-actions.md`.

## trailing-mac-uninstall-mount-guard-off-when-mount-fails.md

- Outcome: `fix spec+code`.
- Assessment: When uninstalling from a remote Mac, a failed mount listing can let removal delete files on a volume
  mounted inside Farhelm's installation folder. Confirmed. Planning, confirmation and final removal use the same Mac
  check. It reports success with no mounts on failure, even with partial output. R-KKKEH describes this only in detail.
  A test requires it.
- Decision: Stop uninstall when that check fails, as on Linux. Leave the separate handling of ambiguous folder names
  alone. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Require refusal on a failed listing in R-KKKEH, as Linux does under R-2JS9V. Test both stages and
  retain separate handling for ambiguous names. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-reused-ssh-master-port-forwards-reason-unstated.md

- Outcome: `fix spec`.
- Assessment: Reopening within a minute can reuse an old SSH connection. Its existing port forwards persist until it
  closes, potentially much longer than a minute. Confirmed omission. R-X13TX labels reuse accepted but only ssh.rs
  explains the socket length tradeoff. New connections disable forwarding. That protection shipped in v0.22.0, before
  the v0.23.0 upgrade floor (R-Q1FGJ).
- Decision: Explain which upgrades could do this and why Farhelm kept the same connection name. New connections already
  disable this feature.
- Completion criteria: Explain in R-X13TX that renaming the socket would permanently consume another path character, and
  qualify which old connections could carry forwards.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-ssh-creds-adopt-races-save.md

- Outcome: `fix spec+code`.
- Assessment: After the app reconnects, adopting a new SSH host identity can overlap a save still running on the helm.
  The new machine can receive tokens chosen for the old one. Confirmed by inspection. R-17MA0 orders commands within one
  connection. Adopt skips the lock used by Save, which checks only the host entry. A late commit can undo the reset. A
  late cache update alone cannot send tokens because delivery rereads the database.
- Decision: Check which machine you chose when saving. Reject the old save if that machine has changed. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Clarify R-M6FBY and R-KRECB. Serialize adoption with saves and reject choices for a superseded
  identity, preserving R-NQMYN and R-MXNY1 in either order. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-ssh-creds-save-not-full-sync.md

- Outcome: `fix spec+code`.
- Assessment: After you remove a token from an SSH host, a power loss on the helm machine can restore that assignment.
  Rotating the token later can send the new value there. Confirmed by inspection. The helm saves the selection with
  SQLite’s normal WAL settings. R-ZVRRD accepts losing recent commits on power loss. R-7D4YH protects specific trust
  revocations but omits these assignments. An app crash alone preserves them.
- Decision: Wait for the same disk write guarantee used when removing a host before confirming the change. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Include SSH credential saves in R-7D4YH. Require and test full synchronization before
  acknowledgement, retaining the Mac drive-cache limit in R-0MBZD. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-ssh-creds-reconnect-false-sent.md

- Outcome: `fix spec+code`.
- Assessment: If an SSH host reconnects during Save credentials and rejects the change, Host settings can still say it
  was sent. Confirmed by inspection. Skipped, cancelled and successful deliveries return the same result. The app infers
  success from a later Connected status, as R-KRECB and R-VJ0D4 prescribe. It ignores the separate warning. R-WTKZZ
  requires reporting failure.
- Decision: Report saving and delivery separately. Say “sent” only for a confirmed delivery. The maintainer requires “a
  gate on actual complexity”.
- Completion criteria: Change R-KRECB and R-VJ0D4 to report delivery explicitly. Test failed reconnects and reserve
  “sent” for confirmed delivery. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-ssh-creds-takeover-settle-not-retried.md

- Outcome: `fix spec+code`.
- Assessment: If credential cleanup fails or times out during Take over, later connections can keep using the previous
  helm’s files without warning. Confirmed. The helm clears its retry flag whenever cleanup returns, even on failure.
  R-VFXDK allows a bounded attempt. R-QXX9C accepts logging alone locally. On managed hosts stale delivery records can
  suppress further writes and the warnings expected under R-WTKZZ and R-JP9V3.
- Decision: Retry on later connections while the helm runs. Show a warning for managed hosts until cleanup succeeds.
  Keep local failures in the log. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Require retry on reconnect in R-VFXDK and R-QXX9C while the helm runs. Keep local failures
  log-only and warn on managed hosts until reconciled. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/host-credentials-and-cleanup.md`.

## trailing-acp-approval-cards-hide-conversation.md

- Outcome: `fix spec+code`.
- Assessment: When an agent asks to create or spawn an Antigravity (ACP) session, a named conversation looks like a
  fresh start. Allow can send the first prompt into existing history. Confirmed. The supervisor gets the ID separately
  (R-JE2Q9). The helm copies only the unchanged command into all three launch cards, omitting a choice covered by
  R-PQBQ7.
- Decision: Identify the conversation on every approval, including when another agent starts it. Older apps that can’t
  show the choice should decline. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Require a labelled, escaped ID under R-PQBQ7. Extend R-Q6W9B so older windows cannot approve
  unseen targets. Test ordinary, prompt and wrapper requests without saving the selector. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate.
- Execution: planned in `plans/queue/agent-launch-and-mode.md`.

## trailing-acp-approval-cards-hide-restart-command.md

- Outcome: `fix code`.
- Assessment: Antigravity (ACP) Launch and Restart approvals say there’s no resume command. Restart omits the command,
  wrapper and any YOLO flag. Partly correct. ACP resumes through its protocol, so there is no separate resume command
  (R-Q5K2X). Restart reuses the start command, but the card shows that command only on Launch.
- Decision: Show the full command and explain how Antigravity resumes the conversation. The maintainer requires “a gate
  on actual complexity”.
- Completion criteria: Show the full stored command on Restart and explain protocol resume on both cards. Test wrapped
  and YOLO launches. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-launch-and-mode.md`.

## trailing-direct-agent-mode-update-bypasses-guarded.md

- Outcome: `fix code`.
- Assessment: A mode change during Antigravity (ACP) startup, Restart or /clear can let a prompt run without asking.
  Confirmed in the driver. Startup trusts replayed mode and skips a final check. Clear checks only the last mode against
  64 retained entries. Repeated reports no longer set YOLO, but changes after a failed start can. Vendor timing is
  unverified.
- Decision: Check the latest permission setting before releasing work. Stop setup if protection has been lost. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Require fresh Guarded evidence before work. Fail on loss during setup, including replay and
  interrupted clears. Preserve earlier valid YOLO observations (R-3CZP5). If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate.
- Execution: planned in `plans/queue/agent-launch-and-mode.md`.

## trailing-direct-agent-ask-bar-truncation-and-update-loss.md

- Outcome: `fix code`.
- Assessment: When a direct agent asks to run a command or edit a file, the approval can cut off the change, omit paths
  or show an earlier diff, even across turns. Confirmed. The supervisor cuts titles at 1 KiB and single diffs at 16 KiB
  per side. It skips revised details for open calls and paths without content. Reconnect can trim the only copy. Vendor
  use of rawInput alone is unknown.
- Decision: Keep the complete request through reconnects. If it’s too large, cancel it and explain why. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Keep exact details with each request through reconnect. Cancel with a warning when they cannot
  fit R-2G0T3, so approval never relies on partial history. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-direct-agent-unbounded-intents-brick-checkpoint.md

- Outcome: `fix code`.
- Assessment: A direct agent that falls behind on input can leave Farhelm unable to reconnect or restart the session.
  Confirmed. The supervisor reserves 64 slots for automatic replies but only checks viewer input. It can save over 4,096
  messages or exceed the byte limit. The reader refuses that sole checkpoint under R-HADPJ. A smaller save before
  reconnect avoids this.
- Decision: Slow down incoming work before the saved session gets too big. Preserve messages already accepted. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Enforce R-PS4ZX across all producers. Keep accepted input and test recovery under both limits.
  Bound outstanding replies while honoring R-GB1W8. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-launch-and-mode.md`.

## trailing-direct-agent-reload-skips-launch-records.md

- Outcome: `fix spec+code`.
- Assessment: After an interrupted create or ambiguous Restart, the supervisor can return without the transcript or
  pending questions. Retrying the create with its key can report success. Confirmed. Reload in core.rs requires a saved
  socket. The retry checks the launch record but never reconnects. R-HQJ57 describes this omission. R-XJFA6 covers
  narrowly timed crashes, leaving persistent non-crash failures unresolved.
- Decision: Use the saved launch information to find the matching agent, without sending the same prompt twice. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Align R-1PMHJ, R-HQJ57 and R-T7E3N with R-RRTQ6 and R-JBGB5. Recover and confirm matching
  recorded launches without repeating input or adopting stale runs. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-reload-skips-agents-dir-check.md

- Outcome: `fix code`.
- Assessment: When the supervisor reconnects to a direct agent or retries cleanup, it can trust a socket in an unsafe
  directory. Confirmed. Reload and the launch record reader build paths directly. Only the later orphan check validates
  the directory. The client checks no peer user ID. R-9Q4QD requires refusal. R-4RH4T concerns races during checks.
- Decision: Check before connecting. Leave only the affected sessions unavailable until the folder is safe. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Use the existing directory check before contact. Reject symlinks, foreign owners and modes other
  than 0700. Keep affected sessions unavailable and cleanup pending without blocking other sessions. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-delete-skips-recorded-hosts.md

- Outcome: `fix code`.
- Assessment: When the displayed run ends, Delete can also kill a leftover direct agent. A bad record can cause refusal
  only after tabs and processes are gone. Confirmed. The guard checks the current run and refuses an unconfirmed launch
  with no runtime, but session_hosts.rs skips direct records. Teardown checks them after cleanup. R-QV14R allows partial
  cleanup, while R-9BG71 and R-PEZB3 still require consent.
- Decision: Check all known runs first. Refuse before cleanup if a run is uncertain or would be stopped without consent.
  The maintainer requires “a gate on actual complexity”.
- Completion criteria: Check every recorded run before teardown. Refuse unsafe records and guarded requests with live or
  uncertain agents. Keep verified connections through cleanup without displacing the active runtime. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-missing-child-sweep-root.md

- Outcome: `fix code`.
- Assessment: On macOS or Linux without a usable systemd user manager, an agent or wrapper with no readable session
  marker can survive Stop, Restart or Delete. Confirmed. The direct runtime ignores the child process ID. All three
  operations omit it from cleanup. A marked ancestor can still lead to an unmarked child. R-VWAAM excludes detached
  survivors only.
- Decision: Follow the programs back to the agent that started them and verify they still belong to it before stopping
  them. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Pin and recheck the child’s process ID and start time per R-KQHJK. Include recorded hosts and
  test unmarked foreground trees. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-restart-skips-current-gen-settle.md

- Outcome: `fix code`.
- Assessment: After an unconfirmed launch leaves no connected runtime, Restart can leave the prior host or its pending
  start alive alongside the replacement. Confirmed. direct_agents.rs deliberately sets the current record aside to
  preserve the transcript. Cleanup after launch runs only with an old handle. R-RZ3CE and R-BQ832 require checking every
  unheld record.
- Decision: Wait for the previous start to finish or stop it safely. Refuse Restart if Farhelm can’t account for both
  runs. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Exempt only a host the runtime actually holds. Settle every other start before relaunch, refuse
  uncertainty and retain records until cleanup succeeds. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-restart-drops-consent-recheck.md

- Outcome: `fix code`.
- Assessment: Restarting an idle direct agent can kill a turn started by a new prompt or by finishing /clear while
  Restart waits. Confirmed. The supervisor checks once before directory and database reads. It checks conversation
  identity later, but work can start under that same identity. It disconnects viewers before checking earlier launches.
  R-BPTZ2 covers a different conversation race.
- Decision: Check again before stopping the old run. If it started working, keep it visible and ask for permission. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Settle earlier launches before detaching. Enforce R-2AHS7 and R-BB0YW by checking work as the old
  run stops accepting input. Test both races and keep viewers attached on refusal. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-restart-reply-drops-open-tabs.md

- Outcome: `fix code`.
- Assessment: After a direct agent restarts, Delete can omit running shell tabs from its warning or skip the question
  altogether. Confirmed. Restart copies the original empty tab list and assumes the host is present. The helm preserves
  a known status but replaces tabs until its immediate refresh completes. The existing test checks only the later list.
  Timing unmeasured.
- Decision: Return the actual tabs and session status as soon as Restart finishes. Distinguish a later display problem
  from a failed Restart. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Build the reply from the published session, including tabs, activity and notifications. Recheck
  availability after cleanup under R-NMG3V. Distinguish checkout lookup failure from Restart failure. Test the reply
  itself. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-run-cleanup.md`.

## trailing-direct-agent-attachment-enter-approves-ask.md

- Outcome: `fix spec+code`.
- Assessment: With a direct agent waiting for permission, press Enter to send an attached file without text. After 400
  ms this picks the highlighted answer instead. Typing a shortcut letter can answer too. Confirmed. Enter, plain
  shortcuts, arrow selection and key hints check text alone. R-1S9PD makes finished uploads part of the draft. R-N40W8
  and R-P8XKC leave “empty editor” ambiguous here.
- Decision: Treat an attached file as a draft. Keep the explicit keyboard shortcut for answering. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Count completed attachments as a draft in R-N40W8 and R-P8XKC and all four checks. Test queuing
  and retain Alt+digit for deliberate answers. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-direct-agent-held-key-approves-ask.md

- Outcome: `fix spec+code`.
- Assessment: When filtering a direct agent’s models, click a choice while still holding “a”. The next repeat can select
  Allow always on a waiting question. Confirmed on the Wayland input path. The click clears text and leaves focus in the
  editor. After 400 ms the shortcut handler accepts repeats. Ordinary letters typed during the delay usually block plain
  shortcuts by creating a draft. R-9K1CK covers Enter only.
- Decision: Ignore repeated keys for permission choices. Require a new press. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Require fresh presses in R-N40W8 and R-K1HWE. Test letters, digits and Alt+digits across a click
  while preserving normal typing repeats. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-direct-agent-ask-bar-stale-rendered-ask.md

- Outcome: `fix spec+code`.
- Assessment: After a direct agent reconnects, a rejection shortcut can approve a different request. A changed command
  or diff can also stay immediately answerable. Confirmed. Recovery after lost output can reuse a request number. The
  bar redraws current buttons and details but keeps the old shortcuts and timer by number alone. Existing R-N40W8 tests
  never reorder choices. Live duplicate numbers from a normal supervisor are unverified.
- Decision: Update shortcuts with the displayed choices. Restart the safety delay when the action or answers change. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Tie keys and clicks to the same displayed request and connection. Specify in R-N40W8 and R-K1HWE
  when changes restart the 400 ms delay. Test replacement, reordered options, duplicates and changed details. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-direct-agent-markdown-link-spoofing.md

- Outcome: `fix code`.
- Assessment: In a direct agent's reply, one continuous address can open just the first part of the hostname. A file
  path can also be cut short. Confirmed. The app renders plain and bold heading text identically but checks links and
  nearby escapes separately for each piece. A hover may underline only the prefix. R-NFHM0 describes the split without
  exempting it from R-Z6HX9 or R-2VP7A.
- Decision: Read the whole visible address across formatting changes. Leave ambiguous fragments unclickable. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Check the whole displayed row. Link only complete addresses and paths, suppress ambiguous
  fragments, and test visible escapes on either side across formatting changes, including tunnel clicks. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-direct-agent-remote-loopback-opens-undisclosed.md

- Outcome: `fix code`.
- Assessment: Before the first tunnel list arrives or after it fails, clicking localhost in a remote agent reply skips
  the warning. Even Cmd-click can open the Mac's own port. Confirmed. The transcript loads independently. At mouse down,
  a missing list counts like a confirmed local host. A reply before release changes nothing. The failure notice doesn't
  block clicks. R-99F5K requires prior disclosure.
- Decision: Wait until the destination is known. If the check fails, explain why the link can’t open safely. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Distinguish unknown from local in transcripts and terminals. Refuse both clicks with an
  explanation until the destination is known and any required preview shown. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-direct-agent-multiline-tool-title-truncated.md

- Outcome: `fix code`.
- Assessment: A direct agent can put a command in a tool title and ask permission without repeating it. Opening the tool
  still leaves the rest of the command hidden. Confirmed. The header takes one line, the drawer and approval details
  omit the title, and a missing request title gets generic text. The header test checks only line one.
- Decision: Make the full command readable before approval, including all lines. The maintainer requires “a gate on
  actual complexity”.
- Completion criteria: Include remaining title lines in the drawer under R-F20D9’s 12-line limit and count. Show the
  entire command in the scrollable approval, even with a separate summary. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-direct-agent-trim-evicts-pending-ask-tool.md

- Outcome: `fix code`.
- Assessment: While a direct agent waits for permission, more output can remove the command, path or diff before the
  question first appears or while you read it. Confirmed. The desktop drops old rows past 8,192 items or 2 MiB under
  R-9AFFA. It keeps the request but looks up details in those rows on each draw. The buttons stay active.
- Decision: Keep the relevant details until the question is answered, even if earlier messages are gone. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Keep an independent copy with each pending request before first draw, release it on resolution
  and test both limits. Preserve history trimming without changing what you can approve. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-acp-gui-ignores-screen-yolo-latch.md

- Outcome: `fix code`.
- Assessment: When Antigravity (ACP) reports switching out of Guarded, the session row and hover can still suggest
  protection. Partly correct. The supervisor reports the switch, but the desktop ignores it for ACP (R-X3YRS). The
  claimed prompt approval card cannot appear. The helm refuses those requests before routing (R-JWP00).
- Decision: Show the unrestricted warning in the list, help text and screen reader description. Keep the original launch
  settings available separately. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Show the YOLO shield and summary, and identify protocol evidence in hover and accessible text
  while preserving launch facts. Keep agent prompts disabled. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-launch-and-mode.md`.

## trailing-direct-agent-error-row-missing-ended-guard.md

- Outcome: `fix spec+code`.
- Assessment: After another agent restarts a failed direct session, Stop or a skipped Delete or Replace from the old
  Error row can kill the new run. Confirmed. Under R-NDD3T the failed process may still be alive. The app deliberately
  allows stopping it. R-5939G explicitly accepts the Stop race only. Confirmed Delete and Replace warn that it may run.
- Decision: Let you stop the failed run you saw. Require a fresh action if another run has replaced it, including for
  Stop where the rules currently allow this. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Clarify R-9BG71 and revise R-5939G. Bind these actions to the run shown so an old Error row
  cannot stop a replacement. Keep the failed process stoppable. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/safe-session-replacement.md`.

## trailing-restart-template-enter.md

- Outcome: `fix code`.
- Assessment: With a valid edit in Restart with, narrowing the window just as you press Enter on a highlighted template
  can stop a working agent. Confirmed. The launcher skips its displayed-choice check only in Restart with. Losing the
  highlight submits the edit with the existing stop permission. CONTRACT/sessions-lifecycle.md R-V600X says “The
  launcher's ordinary controls, templates, validation and Enter rules apply in restart mode.” R-X617Z makes Enter apply
  the template.
- Decision: Recorded without asking under the clearly settled rule. The maintainer subsequently replaced the size gate
  with a complexity gate.
- Completion criteria: Use the same displayed-choice check as the other modes. Test that only a fresh Enter after the
  resize can restart. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/visible-control-actions.md`.

## trailing-bulk-held-back-replace.md

- Outcome: `fix code`.
- Assessment: In a mixed selection, Restart/Replace can delete an ended session if its suspended sandbox reconnects
  before the click takes effect. Confirmed. A reconnect can add a session to Restart/Replace because the click ignores
  the displayed exclusion. CONTRACT/session-list.md R-QJK5S says “A session whose environment is being deleted,
  suspended, stopped or changing is left out with a line saying so.” crates/gui/farhelm-gui/src/prompt/CONTRACT.md
  R-2TZ5M says “A question or request that goes ahead uses the snapshot that admitted the press.”
- Decision: Recorded without asking under the clearly settled rule. The maintainer subsequently replaced the size gate
  with a complexity gate.
- Completion criteria: Keep the displayed exclusion and reason alongside live checks, as bulk Delete does. Test
  reconnect before redraw with both confirmation settings. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/safe-session-replacement.md`.

## trailing-clear-mode-reply.md

- Outcome: `fix code`.
- Assessment: At Antigravity (ACP) startup or after /clear, an incomplete reply can release prompts before Guarded is
  confirmed. Confirmed at startup and after a clear. The driver treats a matching ID without result or error as success.
  Actual vendor occurrence is unverified. R-GB1W8 in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md says “Output
  on the protocol stream that is not a protocol message is noticed a few times and otherwise skipped.”
- Decision: Recorded without asking under the clearly settled rule. The maintainer subsequently replaced the size gate
  with a complexity gate.
- Completion criteria: Skip the incomplete reply and leave the switch pending under R-3CZP5. Use existing warnings and
  test both paths with a later valid reply. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/agent-launch-and-mode.md`.

## trailing-clear-reconnect-reverts.md

- Outcome: `fix code`.
- Assessment: After a direct agent shows a fresh conversation, later prompts and Restart can use the old one
  indefinitely. Confirmed if the link breaks before the next save and subsequent output pushes the answer out of the
  host journal. Replay then treats the clear as unfinished and republishes the old ID. R-BWGME covers a missing answer.
  R-BPTZ2 covers a brief overlap.
- Decision: Make sure Farhelm can recover the new conversation before showing that clearing succeeded. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Make the new ID recoverable before showing success or prevent rollback to the older ID. Test
  journal eviction and subsequent prompts and Restart under R-QHC43. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/clear-and-restart.md`.

## trailing-clear-during-restart.md

- Outcome: `fix spec`.
- Assessment: If a direct agent finishes clearing while Restart detaches the viewer, Restart can continue the previous
  conversation. Confirmed timing window. Restart checks the conversation and transcript together before detaching. A
  changed stored ID stops relaunch, but a later switch can miss storage. R-K32D7 and R-BQ832 support this cutoff.
  R-BPTZ2 allows a brief overlap without explaining why.
- Decision: Keep that cutoff and document it. A change already visible when Restart makes its choice must still count.
- Completion criteria: Clarify R-BPTZ2 and R-BQ832. Accept the matched pair at the decision because it is consistent.
  Keep refusing mismatches already visible then.
- Execution: planned in `plans/queue/clear-and-restart.md`.

## trailing-clear-restart-held-prompts.md

- Outcome: `fix spec+code`.
- Assessment: A direct agent can show a prompt as queued during setup after /clear, then lose it on Restart. Confirmed.
  Setup reads Idle. A snapshot listing the held prompt settles the desktop send under R-A70GF. Restart carries only
  transcript history, which lacks that prompt. R-650Q4 describes dropping unwritten input. R-BWGME promises held
  delivery except on another clear or failure.
- Decision: Refuse Restart while those prompts are waiting. Let you retry once they’ve gone through. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Specify in R-BQ832 and R-BWGME that Restart refuses while setup holds prompts. Check before
  detaching so users can retry after delivery without silently transferring work to another run. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate.
- Execution: planned in `plans/queue/clear-and-restart.md`.

## trailing-clear-replay-lost-prompt.md

- Outcome: `fix code`.
- Assessment: A direct agent can lose a later queued prompt on disconnect and show no warning after /clear succeeds
  during recovery. Confirmed. The desktop can have shown a queued prompt that the last checkpoint lacks. Replay resets
  the transcript and repeats only the discard warning. R-650Q4 in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md
  requires “each lost message or queued prompt gets a warning.”
- Decision: Recorded without asking under the clearly settled rule. The maintainer subsequently replaced the size gate
  with a complexity gate.
- Completion criteria: Apply the existing discard warning handling to each missing prompt so its warning survives replay
  in the fresh snapshot. Test that case without resending. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/clear-and-restart.md`.

## trailing-escape-draining-queue.md

- Outcome: `fix spec+code`.
- Assessment: In Antigravity (ACP), Escape meant to retract the last visible queued prompt can cancel the turn as that
  prompt leaves. Confirmed in source. The previous prompt’s echo frees the next send before redraw. Escape checks the
  live queue and cancels even before the turn appears. R-5NHH8 and R-XRNS6 permit early input but don’t explain
  accepting this switch. Timing unmeasured.
- Decision: If the message you saw has already gone, ignore that press. Keep a deliberate interrupt available. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Make R-ATSYP and R-DBDAA explicitly protect the displayed action. Ignore a stale retraction and
  test Escape before presentation, preserving intentional early interrupts. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate.
- Execution: planned in `plans/queue/queued-prompt-delivery.md`.

## trailing-startup-queue-unmount.md

- Outcome: `fix code`.
- Assessment: Switching away while a direct agent starts can silently discard every prompt waiting for it, including
  attached file references. Confirmed. Submit empties the saved draft and keeps the queue only in the open pane.
  Selecting another session destroys that pane. Reopening starts with an empty queue. R-ATSYP promises delivery in
  order. R-F8PMQ currently protects only drafts.
- Decision: Keep the queue with the session. Deliver messages in order when ready, even while you’re looking elsewhere.
  The maintainer requires “a gate on actual complexity”.
- Completion criteria: Keep unsent work per session and run across selection changes. Test an actual session switch and
  ordered delivery once ready, including while another session is selected. Never resend previously dispatched work. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/queued-prompt-delivery.md`.

## trailing-startup-queue-retarget.md

- Outcome: `fix spec+code`.
- Assessment: Before a direct agent finishes starting, Restart with can send queued instructions and file paths into
  another conversation, potentially with different permissions. Confirmed. R-0B625 permits a named restart before
  capture. Restart detaches without reporting exit. The pane keeps its queue and sends it when the new run becomes
  ready. The snapshot lacks a run identifier, and a replay can erase the restart separator.
- Decision: Keep waiting work tied to the original run. Warn on replacement and let ordinary reconnects continue safely.
  The maintainer requires “a gate on actual complexity”.
- Completion criteria: Specify in R-ATSYP and R-A70GF that waiting prompts belong to one run. Warn on replacement and
  test that ordinary reconnects still work. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/queued-prompt-delivery.md`.

## trailing-slash-tab-clear.md

- Outcome: `fix spec+code`.
- Assessment: In a direct session, completing an agent command named clear with trailing whitespace and pressing Enter
  can discard queued prompts. Confirmed in code. The supervisor accepts trailing spaces. Tab compares exact names,
  closes the menu and forgets the selection. Enter trims spaces and runs Farhelm’s /clear. Actual vendor use is
  unverified.
- Decision: Make Tab followed by Enter do what clicking that command does. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Clarify R-P8XKC and R-51AQN so completion keeps the agent command’s identity until edited. Test
  that Tab then Enter sends the same prompt as clicking the row and preserves queued work. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-slash-retry-clear.md

- Outcome: `fix spec+code`.
- Assessment: A direct agent can advertise its own /clear. Pressing Enter after recovering that prompt on reconnect or
  recalling it from history can discard unrelated prompts. Confirmed in code. Both paths restore plain text with the
  menu closed. R-P8XKC then treats it as Farhelm’s command, despite R-A70GF offering a resend. A pending permission
  request can keep other work queued.
- Decision: Keep a recovered message as a message until you edit it. Still allow deliberately typing Farhelm’s /clear.
  The maintainer requires “a gate on actual complexity”.
- Completion criteria: Amend R-P8XKC and R-51AQN to keep recovered or recalled prompts as prompts until edited. Test
  both routes and keep explicitly typed /clear working. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-slash-inert-clear.md

- Outcome: `fix spec+code`.
- Assessment: After you Tab-complete a direct agent’s own /clear, losing and regaining the host can turn Enter into a
  discard of queued prompts. Confirmed in code. The unavailable session hides the editor. Its menu treats automatic
  closure like dismissal, forgetting the selection while keeping the text. A pending permission request can still hold
  the queue after reconnect.
- Decision: Require a fresh choice if reconnecting lost the selection. Keep the draft and attachments. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Clarify R-51AQN and R-P8XKC so automatic closure retains the protection against substituting
  Farhelm’s /clear. Require a fresh choice and test that draft, attachments and queue survive. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-slash-arrow-clear.md

- Outcome: `fix spec+code`.
- Assessment: When a direct agent removes the command below your highlight, quick Down then Enter can discard queued
  prompts. Confirmed in code. Down uses the shortened list and wraps to Farhelm’s /clear. Enter trusts that selection
  before the screen updates. R-5NHH8 allows early input generally. R-51AQN protects an existing pick but leaves this
  navigation case unclear.
- Decision: Use the rows you saw. If your intended choice has gone away, leave the queue alone. The maintainer requires
  “a gate on actual complexity”.
- Completion criteria: Make R-51AQN explicitly bind navigation to the displayed rows. If the intended row disappeared,
  refuse the pick and preserve the queue. Test withdrawal between display and Down. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-slash-scrolled-clear.md

- Outcome: `fix code`.
- Assessment: In a direct session, type / and scroll a long command menu with the wheel. Enter can still clear waiting
  prompts after the warning leaves view. Confirmed. The menu scrolls without moving the default highlight. Enter checks
  room for the menu as a whole. R-G9KB0 requires ignoring an unseen target. R-P2EH0 exempts only explicit arrow choices.
- Decision: Require a visible default. Keep Enter working for a choice you explicitly highlighted with the arrow keys.
  The maintainer requires “a gate on actual complexity”.
- Completion criteria: Check the displayed row’s visibility before accepting an automatic highlight. Test wheel
  scrolling without arrow keys and preserve explicit arrow choices. The menu needs to distinguish both kinds of
  highlight. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-slash-hidden-recall.md

- Outcome: `fix code`.
- Assessment: Direct agents can offer multiword commands. After a click, recalling the prompt or recovering it on
  reconnect can put invisible or direction-changing characters in the editor. Confirmed. ACP accepts spaces and Unicode
  formatting characters. The menu sends the whole name, but slash.rs escapes only the first word on both return paths,
  even after withdrawal. R-07RYQ and R-3K9DF cover the whole name.
- Decision: Show hidden characters throughout the whole command when it returns to the editor. The maintainer requires
  “a gate on actual complexity”.
- Completion criteria: Keep the full command name separate from arguments. Test both return paths after withdrawal and
  handle older history safely when the boundary is unknown. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/prompt-history-drafts.md`.

## trailing-slash-literal-escape.md

- Outcome: `fix code`.
- Assessment: A direct agent can offer both a name containing an invisible character and one containing its literal
  escape notation. Recalling the literal one and pressing Enter sends the other. Confirmed. The menu distinguishes both,
  but view.rs mixes raw prompts with already escaped Ctrl+C drafts. To avoid double escaping, slash.rs leaves the
  literal opener unchanged and then matches the other name. R-51AQN protects already escaped entries only.
- Decision: Remember which text was original and which was added for display. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Distinguish raw and displayed history. Escape once and test both names through recall, reconnect
  and Ctrl+C under R-3K9DF. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/prompt-history-drafts.md`.

## trailing-slash-recovery-notice.md

- Outcome: `fix code`.
- Assessment: After reconnecting with another draft open, a direct agent’s unconfirmed prompt appears in a warning.
  Trying an unavailable model or effort removes it. Confirmed. In view.rs the missing send leaves history. The pinned
  warning shows up to two wrapped lines and exposes the full first line to accessibility tools. Local refusal deletes
  it. R-A70GF requires the warning but leaves its lifetime open.
- Decision: Show the two warnings separately so the message stays available. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Show both notices independently beside the editor. Test refusal with a new draft and scrolled
  transcript so neither message hides the other. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/queued-prompt-delivery.md`.

## trailing-tunnel-tab-change.md

- Outcome: `fix code`.
- Assessment: A drag from a transcript link can open it if you switch to a shell tab by keyboard, move away and back
  there, then return to the agent and release with Cmd held. Confirmed in source. The tab switch keeps the press but
  removes the movement listener. After repaint, a slight pointer move over the same link restores mouse input. R-NFHM0
  and R-Y6G4A require cancellation.
- Decision: Cancel the press when you leave the conversation. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Cancel pending link presses and drags when hiding the transcript. Test movement and release on
  another tab so returning requires a fresh click. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-tunnel-normalized-length.md

- Outcome: `fix code`.
- Assessment: A remote agent's localhost link can fit the 4,096-byte limit as printed but exceed it after the app
  encodes a non-ASCII path. Confirmed. The transcript keeps only the encoded address. The tunnel check rejects it, so
  Cmd-click opens locally. Shell tabs and the helm check the original bytes. R-EAST9 and R-KJ5VF call for consistent
  behavior without specifying which spelling to count.
- Decision: Use the same length check everywhere. Refuse if the destination can’t be shown safely. The maintainer
  requires “a gate on actual complexity”.
- Completion criteria: Keep the printed address for tunnel checks and requests. Test both sides of the limit and refuse
  when the required preview cannot fit. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-template-delete-after-save.md

- Outcome: `fix code`.
- Assessment: Save a template while switching to another and Tab to busy Delete. Enter or Space just as Save finishes
  can delete the next template before you see it. Confirmed. Both editors reuse the focused button. The key redraws the
  new handler before presentation, so the name check passes. R-NNAQK and R-95N90 require the displayed deletion kind.
  R-5NHH8 complicates same-kind cases.
- Decision: Require the name, kind of deletion and enabled button to have appeared together. The maintainer requires “a
  gate on actual complexity”.
- Completion criteria: Require the enabled button, editor, saved name and deletion kind to have appeared together. Test
  switching, renaming and repairing after Save without changing focus policy. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate.
- Execution: planned in `plans/queue/visible-control-actions.md`.

## trailing-checkpoint-permission-details.md

- Outcome: `fix code`.
- Assessment: After a supervisor restart a direct agent can still ask for permission, but its saved command or diff may
  disappear or revert to an earlier version. Confirmed. Many paths can put a tool event above 128 KiB while it fits the
  1 MiB stream. Saving shrinks only body text. Recovery silently skips the readable event, contrary to R-PS4ZX and
  R-HADPJ.
- Decision: Save approval details in a form Farhelm can restore. If an older save lacks them, don’t allow a blind
  approval. The maintainer requires “a gate on actual complexity”.
- Completion criteria: Enforce encoded event limits before saving and preserve exact approval details separately. Check
  large starts and updates across recovery, including older checkpoints under R-AE47K. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-approval-previous-run.md

- Outcome: `fix code`.
- Assessment: When Restart resumes a conversation, a new approval can show an old command or path if the agent reuses a
  tool ID before announcing the new call. Confirmed. R-TK73X keeps history. The desktop recognizes the separator but
  searches both runs. A request containing paths alone creates no new tool row. Actual vendor reuse is unknown.
- Decision: Use only details from the new run. Keep the old conversation readable. The maintainer requires “a gate on
  actual complexity”.
- Completion criteria: Use only current-run details and preserve paths supplied without content. Keep prior rows
  readable but withhold approval when the current action is ambiguous. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-tunnel-before-presentation.md

- Outcome: `fix code`.
- Assessment: With tunnel consent enabled, Cmd-click just as a remote agent link's preview appears can open the page
  before the Mac shows its destination. Confirmed in source, timing unmeasured. A modifier event can draw the preview
  before presenting it. The press checks only drawing, bounds and coverage. R-YT23K preserves R-99F5K's explicit
  visibility guard despite R-5NHH8.
- Decision: Wait until the preview has appeared before accepting a click. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Use the existing presentation signal for each new preview. Refuse early presses even if the
  preview appears by release. Test both plain and Cmd-click. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-tunnel-mixed-gestures.md

- Outcome: `fix code`.
- Assessment: Changing Control mid-click on a Mac can leave a transcript link pressed. A later secondary click ending
  with Cmd on the same link can open a tunnel. Confirmed in source for those modifier changes. The Mac maps
  Control-click separately at press and release. The transcript ignores secondary releases and retains the first press's
  preview check across another press. R-99F5K requires one Cmd-click. Native timing untested.
- Decision: Cancel an unfinished click if another starts or the mouse buttons don’t match. The maintainer requires “a
  gate on actual complexity”.
- Completion criteria: Cancel the old press and drag on mismatched releases or intervening presses. Test translated
  button pairs and ordinary clicks. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-carried-tool-identity.md

- Outcome: `fix code`.
- Assessment: When a direct agent keeps commands running across prompts, one command’s details or completion can appear
  under another, including while you approve it. Confirmed for accepted agent input. The supervisor gives some IDs
  substitute names that ordinary IDs can also use. It tracks one open call per name and the desktop picks the newest
  match. Ordinary vendor incidence is unknown.
- Decision: Keep separate identities for the commands even when their displayed labels match. The maintainer requires “a
  gate on actual complexity”.
- Completion criteria: Give distinct calls separate identities through updates, answers, cancellation and recovery. Test
  that carried commands retain their own details and endings under R-N40W8 and R-S4ME6. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate.
- Execution: planned in `plans/queue/permission-request-integrity.md`.

## trailing-replace-before-repair-shown.md

- Outcome: `fix code`.
- Assessment: In Replace with, a template waiting for the model list can repair an invalid draft just before a press on
  the unavailable button. The session can be replaced before you see the change. Confirmed. The button accepts presses
  to explain refusals. It remembers only the source warning and rebuilds the launch from current choices. A Bash
  template needs no YOLO question. R-XRNS6 protects Replace with.
- Decision: Show the new settings and enabled action before accepting a press. The maintainer requires “a gate on actual
  complexity”.
- Completion criteria: Bind clicks and keys to the displayed availability and applied template. Test delayed repair and
  preserve deliberate Enter on a choice button under R-YPHS5. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/visible-control-actions.md`.

## trailing-held-escape-retracts.md

- Outcome: `fix code`.
- Assessment: In the direct-agent editor one held Escape can remove several prompts, then cancel a turn. Held Ctrl+C can
  clear a draft and then interrupt. Confirmed in source. Wayland emits repeats. Neither editor shortcut filters them,
  and the dialog dismissal guard doesn’t apply. R-DBDAA says one prompt per Escape press. Extending that protection to
  Ctrl+C needs a scope decision.
- Decision: Require a fresh press for each removal or interruption. Keep ordinary copying and typing unchanged. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Ignore repeats for these two editor actions. Test both held and fresh presses, keeping ordinary
  copy and menu behavior intact. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/queued-prompt-delivery.md`.

## trailing-slash-pasted-command.md

- Outcome: `fix code`.
- Assessment: Pasting a slash prompt into a direct agent can turn literal notation into hidden characters on Enter, even
  across multiple lines without selecting a command. Confirmed. Multiline text closes the menu, but slash.rs still
  matches the first word against advertised spellings and substitutes the raw name before sending. R-P8XKC promises
  typed text. R-3K9DF covers completions and restored commands.
- Decision: Send pasted and typed text exactly. Translate a displayed command back only when you actually chose it. The
  maintainer requires “a gate on actual complexity”.
- Completion criteria: Track which name Farhelm inserted. Decode only that intact name while advertised. Compare paste
  and Tab with arguments, edits and newlines. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-tunnel-warning-accessibility.md

- Outcome: `fix code`.
- Assessment: When enabling tunnels on a Mac, a screen reader can offer Allow without explaining shared cookies, skipped
  private-network checks or access by other programs. Confirmed in source. The shared dialog exposes its title and
  buttons. Its summary and three paragraphs render as plain strings without accessibility nodes. R-R6TZG requires the
  warning. R-4BWD2 accepts local access after disclosure. No screen reader run.
- Decision: Make the full warning readable before Allow everywhere Farhelm asks. The maintainer requires “a gate on
  actual complexity”.
- Completion criteria: Expose the complete text in reading order through the shared dialog. Verify the accessibility
  tree before Allow from the transcript, terminal, Settings and approval cards. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate.
- Execution: planned in `plans/queue/link-and-tunnel-consent.md`.

## trailing-recalled-command-draft.md

- Outcome: `fix code`.
- Assessment: Recall a bare /model or /effort, press Enter, then Down. Your text returns, but switching sessions can
  bring back the command instead. Confirmed. Completing a recalled setting saves it while history browsing continues.
  Down restores only the display. In crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ says “A history walk
  shows entries without touching the kept draft, so leaving the walk restores what the user had typed.”
- Decision: Recorded without asking under the clearly settled rule. The maintainer subsequently replaced the size gate
  with a complexity gate.
- Completion criteria: Keep the original draft while browsing, including during command completion. Test Down and
  reopening without another edit. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/prompt-history-drafts.md`.

## trailing-slash-release-undo.md

- Outcome: `fix spec+code`.
- Assessment: Press a slash command, undo the edit that replaced your draft, then move slightly and release before
  redraw. The command can run and erase the recovered text. Confirmed for that event order in Wayland source. The
  previous row’s click still targets the editor after the menu closes. Sending clears both saved text and Undo.
  Frequency unknown. R-5NHH8 permits early input, while R-2J825 addresses selection races.
- Decision: Cancel the click if the menu closed or the draft changed before release. The maintainer requires “a gate on
  actual complexity”.
- Completion criteria: Require the same open menu and unchanged draft through release in R-51AQN. Test Undo during a
  press and an ordinary click. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/slash-command-selection.md`.

## trailing-startup-history-upload.md

- Outcome: `fix code`.
- Assessment: While a direct agent starts, look back at a queued prompt. If setup fails and a file finishes uploading,
  switching sessions can lose your separate draft. Confirmed. Setup failure hides the editor. The upload saves the
  recalled text with the file. In crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ says “A history walk
  shows entries without touching the kept draft, so leaving the walk restores what the user had typed.”
- Decision: Recorded without asking under the clearly settled rule. The maintainer subsequently replaced the size gate
  with a complexity gate.
- Completion criteria: Save the chip with the original draft while browsing. Test late success after failure and
  reopening. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate.
- Execution: planned in `plans/queue/prompt-history-drafts.md`.

## trailing-direct-agent-stop-dead-drops-exit-code.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): -
  `crates/farhelm-supervisor/src/service/handlers.rs:919-932,1015-1126` (`handle_stop_session`): computes
  `direct_running` from `entry.direct`, and branches on `if alive_pid.is_some() || direct_running`. When the direct
  agent has already exited (`direct_running == false`, `entry.terminal == None`, `entry.direct == Some(direct)`), it
  enters the `else` branch (line 1023) which only reads `entry.terminal` and `probe`: 1. Line 1044
  (`SentinelError.address`): `entry.terminal.as_ref().map(|t| t.recorded_address().to_owned())` — always `None` for
  direct agents. 2. Line 1056 (`StopRequested` arm):
  `let exit_code = entry.terminal.as_ref().and_then(|host| host.exit_code());` — always `None`. 3. Lines 1080-1125
  (`Ok(None)` arm): `let dead = probe == TerminalProbe::Dead;` (always `false` since `probe` only probes
  `entry.terminal`, giving `TerminalProbe::Gone`) and `exit_code` is always `None`. Thus
  `wrapper_failure_detail(..., final_state && dead, exit_code)` skips never-started wrapper classification and commits
  `Transition::ObservedExit { exit_code: None, .. }` instead of `SentinelError` or
  `ObservedExit { exit_code: Some(code), .. }`. - Confirmed analogous `entry.terminal`-only omissions noted by the
  reviewer: - `crates/farhelm-supervisor/src/service/sweep.rs:2199` (`stop_live_agent` reads
  `entry.terminal.as_ref().and_then(|host| host.exit_code())`). -
  `crates/farhelm-supervisor/src/service/status.rs:821-824` (`observe_entry` `SentinelError.address` reads only
  `entry.terminal`). - `crates/farhelm-supervisor/src/service/launch_artifacts.rs:63` (`append_launch_excerpt` returns
  early when `entry.terminal` is `None`, omitting the stderr excerpt that `R-2SM19` and `R-NB4RF` require for direct
  agents). - Existing shared helper `entry_evidence` (`crates/farhelm-supervisor/src/service/status.rs:132-165`) already
  models `entry.direct` uniformly with `entry.terminal` (`dead: true`, `exit_code: exit.code` when `core.exit` is
  present, `Absent` when `Link::Gone`), and `direct_agent_running` (`direct_agents.rs:201-209`) returns `Some(false)`
  only when `Link::Gone` or `core.exit.is_some()`. - Contradicts `R-JDZK3` and `R-2SM19`
  (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`), `R-NB4RF` and `R-HD3P3`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), and `R-N0Z5E`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`). Basis: All three `clearly_settled` conditions hold: (a)
  Explicit rules with no `open-question:`: - `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `R-JDZK3`: "a processed
  exit record is an exit, with its exit code". - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-N0Z5E`:
  "The runtime's status takes the precedence terminals' does, with R-BDDCN's exception for its own failure report, so an
  exit keeps the stop annotation and exit code the session's record holds." -
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `R-2SM19`: "A launch that never started is classified, and quoted
  from the emulator's screen (a directly integrated agent's from its stderr), only after the host's exit record has been
  processed." - `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, `R-NB4RF` & `R-HD3P3`: "A directly
  integrated agent's agent host has no screen; its excerpt is the last lines of the agent's stderr (R-8SQ2T)." / "Only
  the background observer and an already-dead Stop classification request the quote, and only after proving the shape of
  a never-started launch". (b) Current code directly contradicts them (`handlers.rs:1044,1056,1080,1097,1111`,
  `sweep.rs:2199`, `status.rs:821-824`, `launch_artifacts.rs:63` only read `entry.terminal`). (c) Fix follows directly
  from existing `entry_evidence` and direct-agent runtime status/stderr-tail with no design choice, no spec change, and
  overturning no deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Recorded under the clearly-settled rule (`R-JDZK3`, `R-2SM19`, `R-NB4RF`, `R-HD3P3`, `R-N0Z5E`):
  - Update `handle_stop_session`'s dead-or-absent branch (`crates/farhelm-supervisor/src/service/handlers.rs:1023-1126`)
    to derive `dead`, `exit_code`, and recorded host address from `entry.direct` as well as `entry.terminal` (reusing
    `status::entry_evidence` / a small helper on `SessionEntry`). - Update the sibling `entry.terminal`-only reads in
    `service/sweep.rs:2199` (exit code), `service/status.rs:821-824` (recorded address), and
    `service/launch_artifacts.rs:63` (`append_launch_excerpt` quoting direct-agent stderr tail per
    `R-2SM19`/`R-NB4RF`). - Add focused regression tests covering Stop on an already-exited direct-agent session with a
    non-zero exit code and with an unconsumed launch spec (wrapper failure with stderr excerpt). - Size gate: ~100 lines
    of diff (code, tests, docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment); if execution
    exceeds this gate, block and return the item to the user. If execution reveals significant complexity the plan
    didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
    Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-restart-swallows-confirm-db-error.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1999-2092` (`restart_direct_session`): - When
  `self.store.transition(&id, generation, Transition::ConfirmRunning { address: host.name.as_str().to_string() })`
  returns `Err(error)`, lines 2027-2031 only log `warn!` and set `outcome = LastOutcome::Launching`. - Lines 2048-2090
  publish the new entry with `outcome = LastOutcome::Launching`, drop `spawning`, hint, and end the old agent host. -
  Line 2091 returns `self.with_checkout_metadata(info).await` — i.e., `Ok(SessionInfo)`, reporting `RestartSession` as a
  clean success. - Compare with the terminal-host counterpart `relaunch_into_host`
  (`crates/farhelm-supervisor/src/service/core/host_restart.rs:355-390`), which publishes the new host as
  `LastOutcome::Launching`, drops `spawning`, ends the replaced host, and returns
  `Err(RelaunchFailure::published(error.context("confirming the relaunch in the database; the agent is running and the session lists as unknown until the next observation")))`. -
  Directly violates `CONTRACT/global.md` `R-0GZCQ`: "Every failed operation surfaces a concrete, actionable error in the
  client, and a dialog never closes as though a failed operation succeeded (best-effort exceptions in detail)."
  Confirming a relaunch is not one of `R-0GZCQ`'s best-effort exceptions. - Does not match
  `review_feedback_queue/FILTER.md` ("Rare, self-correcting glitches..." explicitly excludes "success reported for an
  operation that failed"; "Session status and history..." does not cover reporting clean success for a failed mutation
  that closes a dialog as succeeded). - Note on compounding effect: `plans/queue/agent-run-cleanup.md` PR 02
  (`trailing-direct-agent-reload-skips-launch-records.md`) fixes reload finding an unconfirmed direct-agent host from
  its launch record after a supervisor restart, which mitigates the later stranding, but PR 02 does NOT fix
  `restart_direct_session` swallowing the DB error and returning `Ok`. Basis: All three `clearly_settled` conditions
  hold: (a) `CONTRACT/global.md`, `R-0GZCQ` states in so many words (no `open-question:`): "Every failed operation
  surfaces a concrete, actionable error in the client, and a dialog never closes as though a failed operation succeeded
  (best-effort exceptions in detail)." Confirming a restart in the supervisor store is not a best-effort exception. (b)
  Current code (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2027-2031,2091`) contradicts `R-0GZCQ` by
  logging `warn!` and returning `Ok(SessionInfo)`. (c) The fix follows directly from `R-0GZCQ` and the terminal-host
  counterpart in `host_restart.rs:355-390` with no design choice, no spec change, and overturning no deliberate choice
  in code.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Recorded under the clearly-settled rule (`CONTRACT/global.md`, `R-0GZCQ`): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_direct_session`, lines 1999-2092), capture the
  `Err(error)` from `Transition::ConfirmRunning`, keep publishing the new direct-agent entry as
  `LastOutcome::Launching`, dropping `spawning`, hinting, and ending the previous host, and then return
  `Err(error.context("confirming the relaunch in the database; the agent is running and the session lists as unknown until the next observation"))`
  matching `crates/farhelm-supervisor/src/service/core/host_restart.rs:355-390`. - Add a focused regression test
  verifying that a `ConfirmRunning` store error during direct-agent Restart publishes the new host as `Launching`, ends
  the old host, and returns an error rather than `Ok`. - Size gate: ~100 lines of diff (code, tests, docs, excluding
  `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment); if execution exceeds this gate, block and return the
  item to the user. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-restart-unwind-order-wrong.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1904-1997` (`restart_direct_session`'s failed-spawn
  unwind), compared against `unwind_failed_host_relaunch`
  (`crates/farhelm-supervisor/src/service/core/host_restart.rs:773-838`): 1. **Wrong order (sweep before ending
  remaining host)**: lines 1930-1938 run `super::reap_process_tree` on `scope` BEFORE lines 1959-1970 end
  `HostLeft::MayRemain { socket }` via `self.end_agent_host(&socket, &id)`. It also never fences the launch record's
  starter (`fence_starter` / `confirm_failed_restart_host_gone`) before deciding no host remains. A still-running host
  or second stage can spawn a child after the sweep saw an empty scope. 2. **Treats unconfirmed sweep as definitive
  (violates `R-C0AHZ`)**: lines 1971-1995 branch solely on `remaining` (`None` vs `Some(socket)`), ignoring
  `swept.is_err()`. When `reap_process_tree` fails and `remaining` is `None`, line 1984 still calls
  `self.restore_after_failed_direct_restart(entry, generation, &claim.prior)` (`Store::abort_relaunch`), restoring the
  previous launch in `supervisor.db` and `self.sessions` even though replacement processes in `scope` were not confirmed
  gone. This directly contradicts `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, `R-C0AHZ` ("Only a
  definitive relaunch failure (nothing outside the database left running) restores the previous launch; every other
  outcome keeps the replacement"). 3. **Swallows cleanup failures from the returned error (violates `R-0GZCQ`)**: lines
  1946-1948 (`swept` error) and 1964-1966 (`end_agent_host` error) only log `warn!`; line 1996 returns
  `Err(error.context("starting the restarted agent's host"))` without attaching either cleanup failure. - Note: keeping
  the failed launch record on disk (`R-BQ832` / `R-SQ6T4`) is deliberate for direct agents and stays unchanged;
  `publish_ambiguous_direct_restart` (`direct_agents.rs:2210-2241`) only needs `socket: Option<&Path>` so an unconfirmed
  sweep with no remaining host socket still publishes the replacement launch as `LastOutcome::Launching` (with
  `leave_failed_direct_restart_scope` recorded when `scope.is_some()`). Basis: All three `clearly_settled` conditions
  hold: (a) Explicit rules with no `open-question:`: - `crates/farhelm-supervisor/src/service/core/CONTRACT.md`,
  `R-C0AHZ`: "Only a definitive relaunch failure (nothing outside the database left running) restores the previous
  launch; every other outcome keeps the replacement." - `CONTRACT/global.md`, `R-0GZCQ`: "Every failed operation
  surfaces a concrete, actionable error in the client, and a dialog never closes as though a failed operation
  succeeded." (b) Current code (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1930-1996`) directly
  contradicts both rules (sweeps before ending/fencing a remaining host, rolls back even when `reap_process_tree` fails,
  and drops both cleanup errors from the returned error). (c) Fix follows directly from `R-C0AHZ`, `R-0GZCQ`, and
  `unwind_failed_host_relaunch` (`host_restart.rs:773-838`) with no design choice, no spec change, and overturning no
  deliberate choice in code (preserving `R-BQ832`/`R-SQ6T4`'s launch-record retention).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Recorded under the clearly-settled rule (`R-C0AHZ`, `R-0GZCQ`, `R-BQ832`): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_direct_session` unwind, lines 1904-1997): 1.
  End `HostLeft::MayRemain { socket }` (and fence the launch record's starter so no second stage can bind) FIRST, before
  removing unconsumed launch files and running `reap_process_tree`. 2. Treat either a failed host end/fence OR a failed
  `reap_process_tree` as an ambiguous relaunch failure: keep the replacement launch under `generation` as
  `LastOutcome::Launching` (extending `publish_ambiguous_direct_restart` to take `Option<&Path>`), record
  `leave_failed_direct_restart_scope` when `scope.is_some()`, and NEVER call `restore_after_failed_direct_restart`
  (`R-C0AHZ`). Keep the launch record on disk per `R-BQ832`/`R-SQ6T4`. 3. Attach any host-shutdown, fence, or
  process-sweep failure detail to the returned error (`R-0GZCQ`), matching `host_restart.rs:789-838`. - Add focused
  regression tests verifying the unwind order, that a failed process sweep keeps the replacement launch as ambiguous
  rather than rolling back, and that cleanup errors appear in the returned error. - Size gate: ~100 lines of diff (code,
  tests, docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment); if execution exceeds this gate,
  block and return the item to the user. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-direct-agent-inert-surface-leaks-focus-and-links.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) in crates/gui/farhelm-gui/src/direct_agent/view.rs and
  crates/gui/farhelm-gui/src/direct_agent/links.rs. The previously narrowed link-press bug is fixed (set_inert(true)
  calls self.links.dropped() at view.rs:876, covered by a_cmd_press_pending_when_the_view_goes_inert_opens_nothing),
  while the remaining parts still hold: (1) DirectAgentView::render (view.rs:3821-3846) draws the enabled NEW_LINES_ID
  button whenever new_lines > 0 without gating on !self.inert, leaving a focusable Tab stop behind
  chrome::inert_scrim(cx) (view.rs:4025); (2) set_inert(true) (view.rs:865-885) does not clear self.selection or
  self.links hover/disclosure state, and render (view.rs:3731-3733) still calls self.links.follow_hover(cx) and
  self.links.place_disclosure(pressing, window, cx) while self.inert is true, keeping file or remote loopback
  disclosures open above the scrim and unavailable card; (3) render (view.rs:3959-3968, 3972-3983) unconditionally
  attaches key_context(actions::DIRECT_AGENT_CONTEXT), capture_key_down(Self::key_down), and capture_action handlers
  even while self.inert is true, unlike AttachedTerminal::render
  (crates/gui/farhelm-gui/src/terminal/attached.rs:2225-2242). Contradicts CONTRACT/session-view.md R-WHJ9X ("keeps its
  last screen and tabs dimmed and inert under the unreachable card"),
  crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-CZFGC ("the set treats it as it treats an attached terminal: ...
  the inert veil ... draws dimmed and sends nothing while inert"), crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md
  R-40VYY ("An inert surface tracks no handle and draws no editor, so it keeps none"), and focus/CONTRACT.md R-8GH0R.
  Basis: CONTRACT/session-view.md R-WHJ9X requires: "An already-open terminal keeps its last screen and tabs dimmed and
  inert under the unreachable card"; crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-CZFGC requires: "the set
  treats it as it treats an attached terminal: ... the inert veil ... draws dimmed and sends nothing while inert"; and
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-40VYY states: "An inert surface tracks no handle and draws no
  editor, so it keeps none." None carry open-question lines. Current code on main (04a8d5a6) at view.rs:865-885,
  3731-3733, 3821-3846, 3959-3983 directly contradicts these rules, and the fix mirrors AttachedTerminal
  (attached.rs:735-755, 2225-2242) with no design choice or spec change.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Gate the new-lines pill, key context, key capture/action listeners, hover tracking, and link
  disclosure placement in DirectAgentView::render on !self.inert; clear selection and hover/disclosure state in
  DirectAgentView::set_inert(true) (closing any open disclosure layer) to match AttachedTerminal under R-WHJ9X, R-CZFGC,
  R-40VYY, and R-8GH0R. Add focused GPUI regression tests verifying Tab cannot reach NEW_LINES_ID while inert, an open
  link disclosure closes on set_inert(true), and inert key context/handlers are inactive. Size gate: block and return to
  the maintainer if the diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog
  fragment) exceeds about 100 lines. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-direct-agent-composer-sync-paste-breaks-files.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/components/text_input.rs:1142-1152,
  TextInput::render handles input::Paste by calling synchronous cx.read_from_clipboard(), returning early if None. (1)
  On Wayland, vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:693-699 returns None from Clipboard::read() for every
  clipboard offer owned by another program, so DirectAgentView::composer_paste is never called; the Paste action falls
  through to GPUI Kit's text-only async paste, dropping screenshots and pasting text or nothing for copied files. (2) On
  macOS, vendor/gpui-pre-macos/src/platform.rs:1207-1220 calls general_pasteboard.read() (text-first) from
  read_from_clipboard(), whereas read_from_clipboard_payload_async() calls general_pasteboard.read_payload() (File >
  Image > Text priority), so mixed image+text pasteboard items paste the text label instead of attaching the image. Both
  AttachedTerminal::paste (crates/gui/farhelm-gui/src/terminal/attached.rs:1599) and
  DirectAgentView::paste_via_file_upload already use cx.read_from_clipboard_payload_async() for these reasons. Directly
  contradicts CONTRACT/attachments.md R-ZT4FW ("file references first, then image data, then plain text"), R-PGWZB
  ("Pasted or dropped files and images are uploaded ... or in a directly integrated agent's session attached to the next
  prompt as a removable chip"), R-6KW0W, direct_agent/INTERNALS.md R-1S9PD ("An ordinary paste in the editor offers
  files and images before the editor takes text"), and CONTRACT/terminal-links.md R-4YZ96 / R-5W6NH. Basis:
  CONTRACT/attachments.md R-ZT4FW ("classified by flavor: file references first, then image data, then plain text"),
  R-PGWZB ("Pasted or dropped files and images are uploaded ... or in a directly integrated agent's session attached to
  the next prompt as a removable chip"), R-6KW0W, direct_agent/INTERNALS.md R-1S9PD ("An ordinary paste in the editor
  offers files and images before the editor takes text"), and CONTRACT/terminal-links.md R-4YZ96 / R-5W6NH explicitly
  require this behavior with no open-question lines. Current code on main (04a8d5a6) at text_input.rs:1142-1152
  contradicts them, and the fix follows the existing async payload-read pattern in AttachedTerminal::paste with no spec
  change or design fork.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/components/text_input.rs, when on_paste is set on an editable
  TextInput, intercept input::Paste with stop_propagation and read via cx.read_from_clipboard_payload_async(),
  preserving R-4YZ96 and R-5W6NH (drop late plain-text insertion if the user edited, moved the cursor, left the field,
  or pasted again before the async read finishes); pass the resolved ClipboardItem to on_paste and insert plain text
  only when on_paste returns false and the paste target still matches. Add regression tests for foreign Wayland
  file/image paste and macOS mixed image+text paste in the direct-agent composer. Size gate: block and return to the
  maintainer if the diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment)
  exceeds about 100 lines. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-startup-screen-reader.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection of crates/gui/farhelm-gui/src/direct_agent/view.rs and
  vendor/gpui-pre/src/{element.rs,elements/div.rs,elements/text.rs}. In view.rs:2765-2782, DirectAgentView::turn_header
  renders the header state ("connecting…", "◐ starting…", "● ready", "✕ setup failed", "✕ agent connection lost",
  "ended", turn status, and plan progress) in a div().id(TURN_HEADER_ID) with no .role(...) or .aria_label(...). In
  view.rs:3848-3856, the closed-editor status line (closed.line() for Ended, Failed, Lost) renders in
  div().id(ENDED_ID).child(closed.line()) with no .role(...) or .aria_label(...). (Similarly, CONNECTING_ID at
  view.rs:3858-3874 has no role or label.) Per vendor/gpui-pre/src/element.rs:446-450, div.rs:1956-1962, and
  text.rs:256-336, GPUI emits an AccessKit node only when an element has both an id and a non-GenericContainer
  a11y_role(); bare &str / String children have no id or role. By contrast, READY_ID ("Agent ready", view.rs:3382) uses
  HostSentence (host_text.rs:949-956), which sets Role::Label and aria_label. Directly contradicts
  CONTRACT/keyboard-focus.md R-R6TZG ("All consent, warning and status text shown in the desktop app is exposed to
  assistive technology (screen readers and similar)"). Unverified with a live screen reader; confirmed from
  accessibility-tree emission code. Basis: CONTRACT/keyboard-focus.md R-R6TZG states in so many words: "All consent,
  warning and status text shown in the desktop app is exposed to assistive technology (screen readers and similar)" with
  no open-question line. Current code on main (04a8d5a6) at view.rs:2765-2782 and 3848-3856 emits no accessibility nodes
  for these status lines (despite view.rs:288 citing R-R6TZG). The fix follows directly by adding roles and accessible
  labels using existing component patterns, with no spec change or deliberate code choice overturned.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Expose the direct-agent turn header (TURN_HEADER_ID), closed-editor status line (ENDED_ID), and
  connecting placeholder (CONNECTING_ID) to assistive technology with appropriate accessibility roles and labels per
  CONTRACT/keyboard-focus.md R-R6TZG (matching existing status/label conventions in farhelm-gui and avoiding noisy
  live-region spam on 1-second elapsed-time ticks). Add accessibility-node tests covering connecting, starting, ready,
  setup failed, connection lost, and ended states. Size gate: block and return to the maintainer if the diff (code,
  tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment) exceeds about 100 lines. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-marked-menu-metadata-steals-terminal-focus.md

- Outcome: `fix code`.
- Assessment: Partly correct on main (04a8d5a6): one sub-issue is already fixed, and the main bug is confirmed. (1)
  Already fixed: the original report's claim that picking New group… from a right-press marked menu and cancelling sends
  focus to the marked bar's ⋯ button was fixed in commit b2d5ea38b9682c614d82a6b726de0c9c25ebac9b (PR #5143):
  crates/gui/farhelm-gui/src/session_list/marking.rs:1072-1076 now uses ReturnTo::Opener when
  self.marking.menu_lifecycle is true (and commit 182bf603e / PR #5208 further made ReturnTo::Control return to the
  control only if it held focus before opening). (2) Confirmed live bug (covering both the original right-press marked
  menu and the 0707b891 addition for the marked bar's ⋯ menu on macOS): SessionList::apply_metadata
  (marking.rs:1049-1140) calls self.close_marked_menu(window, cx) at line 1057 (which synchronously restores focus to
  where it was before the menu opened per R-DK175, via focus.rs:1864-1868), takes a fresh Mark at line 1058, clears
  marks, and unconditionally calls focus::focus_control(&self.order_focus, &mark, window, cx) at lines 1097 (Move to
  existing group) and 1139 (Pin, Mark read/unread, Mute/Unmute). Its docstring (marking.rs:1045-1046) explains this
  fallback is only "since the toggle the menu returns focus to goes with the bar", which is true only when focus
  actually returned to self.marking.menu_focus (keyboard or Linux click on the bar's ⋯), not after a right-press marked
  menu or a macOS click on the bar's ⋯. CONTRACT/keyboard-focus.md R-DK175 states: "Closing something the user opened
  returns focus to where it was before it opened, on every platform, including those where clicking the button that
  opened it did not move focus to the button. On macOS, closing a session row's menu opened with a click while typing in
  a terminal returns focus to that terminal. Where focus was before it opened and the button that opened it are the same
  control, focus returns there." No open-question exists on R-DK175. Keeping the order_focus fallback only when
  self.marking.menu_focus.is_focused(window) after close_marked_menu directly enforces R-DK175 without overturning the
  existing fallback for a vanishing bar toggle. Basis: Clearly settled under triage.md for the remaining live bug (the
  New group… cancel sub-issue was already fixed in commit b2d5ea38b / PR #5143). (a) CONTRACT/keyboard-focus.md R-DK175
  states with no open-question: "Closing something the user opened returns focus to where it was before it opened, on
  every platform, including those where clicking the button that opened it did not move focus to the button. On macOS,
  closing a session row's menu opened with a click while typing in a terminal returns focus to that terminal. Where
  focus was before it opened and the button that opened it are the same control, focus returns there." (b) Current code
  in crates/gui/farhelm-gui/src/session_list/marking.rs:1057, 1097, 1139 contradicts R-DK175 by unconditionally moving
  focus to self.order_focus after close_marked_menu already restored focus to the terminal or row. (c) Moving focus to
  self.order_focus only when close_marked_menu returned focus to self.marking.menu_focus follows directly with no design
  choice, no spec change, and preserves the existing fallback when the bar toggle actually vanishes.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/session_list/marking.rs (SessionList::apply_metadata), move focus
  to self.order_focus after clear_marks only when closing the marked menu actually left focus on self.marking.menu_focus
  (the bar toggle that disappears with the bar); otherwise leave focus where close_marked_menu restored it per
  CONTRACT/keyboard-focus.md R-DK175. Update apply_metadata's docstring to match. Add regression tests for (a)
  right-clicking a marked row from a focused terminal and choosing a metadata action, and (b) clicking the marked bar's
  ⋯ under the macOS click rule and choosing a metadata action (including Move to an existing group). Size gate: ~100
  lines of diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment); block and
  return to the maintainer if exceeded. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-quiet-hours-search-result-lands-at-top.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6 and clearly settled by R-2KR14. CONTRACT/settings-and-preferences.md
  R-2KR14 states: "A click or Enter on a search result opens it and reveals its control, or the top of its section for a
  choice group or help entry" (no open-question). In crates/gui/farhelm-gui/src/settings/search.rs:511-524, the two
  quiet-hours hour entries (ntfy::QUIET_START_ID and ntfy::QUIET_END_ID) are given Target::Top.
  SettingsDialog::search_target (crates/gui/farhelm-gui/src/settings.rs:1144) maps Target::Top => None, so
  open_search_target (:1226-1231) resets page_scroll to (0, 0) and returns focus to the search field instead of
  revealing the Start/End dropdowns at the bottom of the ntfy card. Both controls are single focusable Select widgets
  with Role::ComboBox (settings/ntfy.rs:1055-1078), not choice groups, and components/select.rs:257 already provides
  Select::focus(&FocusHandle). SettingsDialog::show (settings.rs:1021) already observes self.ntfy for
  finish_handover(cx), so adding FocusHandles on NtfyAlerts and a Target variant (matching Target::NtfySwitch) directly
  fulfills R-2KR14 with no design choice or spec change. Basis: Clearly settled under R-2KR14
  (CONTRACT/settings-and-preferences.md:70-71): "A click or Enter on a search result opens it and reveals its control,
  or the top of its section for a choice group or help entry" (no open-question). Current code contradicts this by
  assigning Target::Top to the two focusable Select controls QUIET_START_ID and QUIET_END_ID (search.rs:511-524), and
  the fix follows directly using existing Select::focus (components/select.rs:257) and NtfyAlerts handover wiring
  (settings.rs:1021, 1231-1244) without changing any spec rule or overturning any deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Give the quiet-hours Start and End Select controls in NtfyAlerts
  (crates/gui/farhelm-gui/src/settings/ntfy.rs) their own FocusHandles via Select::focus, expose them through a search
  target in crates/gui/farhelm-gui/src/settings/search.rs and SettingsDialog::search_target/open_search_target
  (crates/gui/farhelm-gui/src/settings.rs, including handover while the ntfy form is loading/locked, matching
  Target::NtfySwitch), and add a search test verifying that opening "night" / "23:00" (Quiet hours start / end) focuses
  and reveals the corresponding Select control. Size gate: block and return to the maintainer if the total diff (code,
  tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment) exceeds about 100 lines. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tab-close-reads-live-state.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) for both sub-items (2 of 2 still hold). (1) c02/f1: ask_to_close
  (crates/gui/farhelm-gui/src/terminal/set.rs:667-682) reads `skips_questions` live from `session::current_store(cx)` at
  press time (:676-678) instead of receiving the drawn value. Callers at strip × (:1847), AllTabsMenu::close_tab
  (:2881), and TerminalSet::close_shown (:2637; DrawnTab at :858-862 lacks the preference) do not capture it. This
  directly contradicts crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-DT3YT ("Its handlers carry the drawn session key,
  row, skip preference and the parts of the environment's state that determine the command") and
  CONTRACT/destructive-consent.md R-CR7XB ("terminal-tab Close ... Each skipped action runs on the first click through
  the ordinary action path, with consent from the state shown by that render"). (2) c02/f2: TerminalSet::close_shown
  (set.rs:2594-2639) returns false at `if this.inert { return false; }` (:2600-2602) before consulting
  `this.shown_choice` (the ActionFrame at :2603-2604), and DrawnTab does not record whether the strip was drawn inert.
  Because SessionPane::sync sets `set.set_inert(unavailable, cx)` live (session_pane.rs:570) before the frame showing
  the unavailable card reaches the screen, Cmd+W on macOS aimed at a shell tab still on screen returns false from
  close_shown and falls through in MainView::delete_or_close_tab (crates/gui/farhelm-gui/src/main_view.rs:202-208) to
  header Delete (which still asks under CONTRACT/sessions-delete.md R-PAD9D while tabs are open). This contradicts
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-TS3VJ, R-2TZ5M, and CONTRACT/terminal-tabs.md R-M0DN7 ("Exception:
  while a card covers the terminal, the Mac's Cmd+W still deletes the session, as on the main terminal"), and even
  contradicts close_shown's own docstring (:2586-2587). Neither rule has an open-question, and both fixes follow
  directly with no design choice or spec change. Basis: Clearly settled under triage.md for both sub-items. (a)
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-DT3YT states: "Its handlers carry the drawn session key, row, skip
  preference and the parts of the environment's state that determine the command." CONTRACT/destructive-consent.md
  R-CR7XB states for terminal-tab Close: "Each skipped action runs on the first click through the ordinary action path,
  with consent from the state shown by that render." R-TS3VJ, R-2TZ5M, and CONTRACT/terminal-tabs.md R-M0DN7 state that
  the close chord acts only on the shown frame and falls back to Mac session Delete only while a card covers the
  terminal or the main terminal is shown. None carry an open-question. (b) Current code in
  crates/gui/farhelm-gui/src/terminal/set.rs:676-678 and :2600-2602 directly contradicts these rules. (c) Both fixes
  follow directly with no design choice, no spec change, and overturn no deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/terminal/set.rs: (1) Capture `skips_questions` at draw time in the
  strip × click handler, AllTabsMenu row × handler, and DrawnTab, and pass it into `ask_to_close` instead of reading
  `session::current_store(cx)` at press time (per R-DT3YT and R-CR7XB). (2) Record the strip's drawn `inert` state in
  `shown_choice` (`ActionFrame`) and check `shown_choice` before returning `false` for `this.inert` in
  `TerminalSet::close_shown`, so a Mac Cmd+W aimed at a non-inert shell tab still on screen returns `true` (refused)
  when `this.inert` flips before presentation, falling back to session Delete only when the shown frame was drawn inert
  or showed the main terminal (per R-TS3VJ, R-2TZ5M, and R-M0DN7). Add focused GUI tests for both races. Size gate: ~100
  lines of diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment); block and
  return to the maintainer if exceeded. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-sign-in-refusal-overwrites-retarget.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) and clearly settled by `crates/farhelm-helm/src/manager/CONTRACT.md`
  R-H7FQC. In `crates/farhelm-helm/src/manager.rs:4454-4466`, `HostActor::set_refusal` calls
  `self.publish_refresh(..., PublishGuard::Always, ...)`, ignoring `incarnation` bumps from concurrent
  `ConnectionManager::sync_registry` retargets (`manager.rs:2221-2227`), unlike `AttemptOutcome::Skew`
  (`manager.rs:4721`, `PublishGuard::WhileIncarnation(incarnation)`) and `AttemptOutcome::Duplicate` (`manager.rs:4778`,
  re-checking `taken_nudge`). Two confirmed failure routes: (1) restored freeze (`manager.rs:4532-4573`): `incarnation`
  is read before `reload_row().await`, so a retarget or `retry_now` during `reload_row().await` leaves
  `set_refusal(HostState::SignInNeeded, 0)` publishing `SignInNeeded` over the retargeted row's `Connecting` state; (2)
  live refusal (`manager.rs:4612-4647, 4729-4769`): between `take_settled_outcome` and `set_refusal`, a concurrent
  retarget on another worker thread gets overwritten with `SignInNeeded` or the old host's `OwnedElsewhere`. On
  `OwnedElsewhere`, the overwritten state does not self-correct: the next loop pass reloads destination B without
  clearing `self.status.state`, re-reads `known_owner_refusal = Some(OwnedElsewhere)` (`manager.rs:4596-4599`),
  suppresses `Connecting` publication (`manager.rs:4604`), and whenever B fails to immediately complete a supervisor
  hello, re-publishes A's `OwnedElsewhere` and parks indefinitely—Retry (`nudge_now`) does not clear `status.state`, and
  provisioning refuses Probe, Setup, and Update until helm restart or another host edit. Directly contradicts
  `crates/farhelm-helm/src/manager/CONTRACT.md` R-H7FQC: "Publishing the non-connected state together with the new row
  means a hosts list can never pair an edited destination with the old connection's state" (no `open-question:`). Does
  not match `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics" because the
  `OwnedElsewhere` state persists across Retry and blocks Setup/Update/Probe until restart or re-edit. Not covered by
  `BUGS.md`, `TODO.md` Planned, or `plans/queue/`. Basis: Clearly settled under
  `review_feedback_queue/.agents/triage.md`: (a) `crates/farhelm-helm/src/manager/CONTRACT.md` R-H7FQC states with no
  `open-question:`: "Publishing the non-connected state together with the new row means a hosts list can never pair an
  edited destination with the old connection's state." (b) Confirmed in
  `crates/farhelm-helm/src/manager.rs:4454-4466, 4567-4573, 4635, 4730, 4747, 4758, 4764` that `set_refusal` uses
  `PublishGuard::Always`, allowing a concurrent retarget's `Connecting` state to be overwritten with the old
  destination's `SignInNeeded` or sticky `OwnedElsewhere`. (c) Guarding `set_refusal` with the existing
  `PublishGuard::WhileIncarnation(incarnation)` pattern (already used by `AttemptOutcome::Skew` at line 4721) and
  checking for a pending non-preserving nudge before restoring the sign-in freeze follows directly with no design
  choice, no spec change, and overturns no deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Enforce `crates/farhelm-helm/src/manager/CONTRACT.md` R-H7FQC in
  `crates/farhelm-helm/src/manager.rs`: guard `HostActor::set_refusal` with
  `PublishGuard::WhileIncarnation(incarnation)` (returning whether publication applied) and skip
  `wait_out_sign_in_freeze` / `next_nudge` when overtaken by an incarnation bump; before restoring a persisted sign-in
  freeze at `HostActor::run` (`manager.rs:4567-4573`), also check for a pending non-preserving nudge (without letting a
  preserving provisioning nudge lift the freeze) so a concurrent `retry_now` does not publish a spurious `SignInNeeded`.
  Add focused unit tests covering both a concurrent retarget during startup `reload_row` and a concurrent retarget
  racing `OwnedElsewhere` refusal publication so the new destination never inherits sticky `OwnedElsewhere`. Remove
  `review_feedback_queue/trailing-sign-in-refusal-overwrites-retarget.md` and its index entry. Size gate: block and
  return to the maintainer if the implementation diff exceeds ~100 lines (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment). If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tailscale-hold-clears-sign-in-freeze.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) and clearly settled by `CONTRACT/hosts-connection.md` R-K0SBY,
  `crates/farhelm-helm/src/client/CONTRACT.md` R-MX1T3, and `crates/farhelm-helm/src/manager/CONTRACT.md` R-SKZ9H. In
  `crates/farhelm-helm/src/hosts.rs:1181-1203` (`set_tailscale`), toggling Tailscale SSH mode calls
  `state.manager.hold_connection(host, HostState::Connecting { .. }).await` before committing
  `state.podman_places.set_ssh_tailscale(&state.store, &old, spec.tailscale).await`.
  `ConnectionManager::hold_connection` (`crates/farhelm-helm/src/manager.rs:1941-1960`) sets `status.hold = Some(hold)`
  and calls `handle.nudge(false, None)` (a non-preserving nudge). When the host actor is parked in
  `HostActor::wait_out_sign_in_freeze` (`manager.rs:4423-4440`), `wait_after_sign_in_stopped(nudge)` wakes immediately
  and unconditionally runs `self.store.clear_sign_in_needed(self.id).await` (`manager.rs:4437`), setting
  `hosts.sign_in_needed = 0` in SQLite before `set_ssh_tailscale` even begins. If `set_ssh_tailscale` then fails (for
  example, `podman::refuse_referenced_place` at `store.rs:8650` after a concurrent `register_pending_session_container`
  or `update_recipe_place_state`, neither of which takes `host_provision_lock` or `host_write_lock`, or a SQLite error),
  `hosts.rs:1219` calls `release_hold(host, true)`, and because `sign_in_needed` was already cleared (and
  `restore_sign_in_freeze` was already consumed), the actor immediately dials the unchanged host and opens an
  unsolicited sign-in prompt—and the durable freeze is gone even across a helm restart. Directly contradicts R-K0SBY
  ("it does not try the host, or ask again, until the user presses Sign in or edits the host's connection settings"),
  R-MX1T3, and R-SKZ9H (no `open-question:`). Outside `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches
  and imprecise diagnostics" because it mutates durable SQLite state (`hosts.sign_in_needed = 0`). Not covered by
  `BUGS.md`, `TODO.md` Planned, or `plans/queue/`. Basis: Clearly settled under
  `review_feedback_queue/.agents/triage.md`: (a) `CONTRACT/hosts-connection.md` R-K0SBY ("it does not try the host, or
  ask again, until the user presses **Sign in** or edits the host's connection settings"),
  `crates/farhelm-helm/src/client/CONTRACT.md` R-MX1T3, and `crates/farhelm-helm/src/manager/CONTRACT.md` R-SKZ9H
  explicitly state with no `open-question:` that only an explicit retry or connection-settings edit lifts the sign-in
  freeze. (b) Confirmed in `hosts.rs:1181-1219` and `manager.rs:1959, 4436-4439` that `hold_connection` wakes
  `wait_out_sign_in_freeze` and clears `hosts.sign_in_needed` in SQLite before `set_ssh_tailscale` commits. (c) Leaving
  `sign_in_needed` intact when woken by a hold (since `store.rs:8655` clears it on commit) and re-checking
  `row.sign_in_needed` after release follows directly with no design choice, no spec change, and overturns no deliberate
  code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Enforce `CONTRACT/hosts-connection.md` R-K0SBY, `crates/farhelm-helm/src/client/CONTRACT.md`
  R-MX1T3, and `crates/farhelm-helm/src/manager/CONTRACT.md` R-SKZ9H in `crates/farhelm-helm/src/manager.rs`: when
  `HostActor::wait_out_sign_in_freeze` (`manager.rs:4423-4440`) wakes while `self.status.borrow().hold.is_some()`, park
  under the hold without calling `clear_sign_in_needed` (a committed `set_ssh_tailscale` already clears
  `sign_in_needed = 0` in its own transaction at `store.rs:8655`), and after `release_hold` re-read the row and
  keep/restore the `SignInNeeded` freeze if `row.sign_in_needed` is still true. Add a focused regression test verifying
  that a `hold_connection` + `release_hold` without a committed settings change preserves `hosts.sign_in_needed = 1` and
  does not dial the unchanged host. Remove `review_feedback_queue/trailing-tailscale-hold-clears-sign-in-freeze.md` and
  its index entry. Size gate: block and return to the maintainer if the implementation diff exceeds ~100 lines (code,
  tests, and docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment). If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-ssh-creds-replacement-stale-host-alias.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) and clearly settled by `CONTRACT/hosts-connection.md` R-SD8RV and
  `crates/farhelm-helm/src/manager/CONTRACT.md` R-FP9RZ. `CredentialDelivery::reported_host`
  (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1562-1581`) formats `DeliveryFailure::host` from
  `live.binding`'s cached `HostRow` (`row.alias`, falling back to environment name or `row.destination`), which is
  cloned when the connection registers or caches bindings (`register` line 920, `record_saved_choices` line 1139,
  `read_and_cache` line 2275). Meanwhile, editing a host's alias via `POST /api/hosts/{id}/alias` ->
  `write_alias_locked` (`crates/farhelm-helm/src/hosts.rs:1305-1317`) updates SQLite and calls
  `ConnectionManager::sync_registry`, which updates `handle.row` in place without reconnecting
  (`crates/farhelm-helm/src/manager.rs:2242-2245`) and never updates `CredentialDelivery`'s cached row. Thus any alias
  set, edit, or clear on a connected SSH (or environment) host leaves subsequent credential-replacement failure reports
  showing the old alias or raw destination until the host reconnects. Directly contradicts
  `CONTRACT/hosts-connection.md` R-SD8RV ("A host's optional alias replaces its destination everywhere except host
  details") and `crates/farhelm-helm/src/manager/CONTRACT.md` R-FP9RZ ("The alias rides the connection manager's host
  snapshot, so session rows, single-session reads and agent relay views derive one coherent host name"), neither
  carrying an `open-question:`. Does not match `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches and
  imprecise diagnostics" because the trigger is ordinary (renaming any connected host, then later failing a credential
  replacement push), not a rare race or crash. Not covered by `BUGS.md`, `TODO.md` Planned, or
  `plans/queue/host-credentials-and-cleanup.md` (PRs 01-09 do not update `reported_host` or refresh cached aliases in
  `CredentialDelivery`). Basis: Clearly settled under `review_feedback_queue/.agents/triage.md`: (a)
  `CONTRACT/hosts-connection.md` R-SD8RV states with no `open-question:`: "A host's optional alias replaces its
  destination everywhere except host details", reinforced by `crates/farhelm-helm/src/manager/CONTRACT.md` R-FP9RZ ("one
  coherent host name"). (b) Confirmed in `credential_delivery.rs:1562-1581`, `hosts.rs:1305-1317`, and
  `manager.rs:2242-2245` that live alias edits never update `CredentialDelivery`'s cached `HostRow`, so
  `DeliveryFailure.host` reports the old alias or destination until reconnect. (c) Using the host's current display name
  follows directly with no design choice, no spec change, and overturns no deliberate choice in code.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Enforce `CONTRACT/hosts-connection.md` R-SD8RV and `crates/farhelm-helm/src/manager/CONTRACT.md`
  R-FP9RZ so `CredentialDelivery::reported_host`
  (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1562-1581`) reports the host's current alias/display
  name after a live alias edit (either by updating `CredentialDelivery`'s cached alias from
  `ConnectionManager::sync_registry` when `handle.row.alias` changes, or by reading the host's current display name from
  `ConnectionManager`/`HelmStore` when building `DeliveryFailure`). Add a focused test that edits a connected SSH host's
  alias and verifies a subsequent failing credential replacement reports the new alias. Remove
  `review_feedback_queue/trailing-ssh-creds-replacement-stale-host-alias.md` and its index entry. Size gate: block and
  return to the maintainer if the implementation diff exceeds ~100 lines (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment). If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-experimental-recents-direction.md

- Outcome: `fix code`.
- Assessment: Confirmed (2 of 2 sub-items still hold on main 04a8d5a6; 0 fixed or covered).
  crates/gui/farhelm-gui/src/launcher/recents.rs:331-408 (summary_before_permissions, wrapper_summary,
  selection_summary, summary_without_wrapper) concatenates untrusted host/user values (model ID, custom agent name/ID,
  custom permission flags, wrapper prefix) with app words ("Model: ", " · Effort: ", " · Experimental", " · Permissions:
  ", "Wrapper: ") into a plain String. Callers then wrap that whole String as a single HostText part inside a
  HostSentence: (1) recent setup labels/tooltips in launcher/view/search/start.rs:300-308 and
  launcher/search.rs:376-385,472-482, plus narrow search row lines in launcher/view/search.rs:1361-1396; (2) the
  directly visible saved retired-agent (Cursor) summary in Clone/Replace with at launcher/view.rs:2101-2116.
  HostSentence (host_text.rs:634-658) places one LRI/PDI isolate per host part, so those embedded host values are not
  isolated from app labels. This directly contradicts crates/gui/farhelm-gui/src/components/CONTRACT.md:192-205: R-V21EK
  ("A host sentence (`HostSentence`) is one text element, so it wraps between words, with each host value inside a
  left-to-right isolate (U+2066 … U+2069)") and R-N9C6S ("Host text is never concatenated with the app's words in any
  other way than a host sentence"), neither carrying an open-question:. Hidden characters are still escaped and no
  spoofed consent or security bypass is established. Basis: All three clearly_settled conditions in
  review_feedback_queue/.agents/triage.md hold: (a) crates/gui/farhelm-gui/src/components/CONTRACT.md R-V21EK ("A host
  sentence (`HostSentence`) is one text element, so it wraps between words, with each host value inside a left-to-right
  isolate (U+2066 … U+2069)") and R-N9C6S ("Host text is never concatenated with the app's words in any other way than a
  host sentence") state the required behavior in so many words with no open-question:; (b) current code on main 04a8d5a6
  contradicts both in launcher/recents.rs:331-408 and its callers (start.rs:305, search.rs:382,478,
  view/search.rs:1363,1374,1393, view.rs:2104-2114); (c) building the summaries as structured HostSentence parts follows
  directly with no design choice, no spec change, and overturns no deliberate choice in code.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Replace the plain-string concatenation in crates/gui/farhelm-gui/src/launcher/recents.rs
  (summary_without_wrapper, selection_summary, summary_before_permissions, wrapper_summary) with structured HostSentence
  builders that emit app labels via .text(...) and each host/user value (model ID, custom agent name/ID, custom flags,
  wrapper prefix) via .host(...) or .mono(...) so each host value gets its own LRI/PDI isolate per R-V21EK and R-N9C6S.
  Update all callers (launcher/view/search/start.rs, launcher/search.rs, launcher/view/search.rs, and launcher/view.rs
  for saved retired agents) and add tests verifying per-value direction isolation for both recent setups (with
  Experimental/model/wrapper) and saved Cursor summaries (with model/Custom flags). Size gate: if the implementation
  diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment) exceeds about 100
  lines, block execution and return to the maintainer. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-slash-layout-test.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/tests.rs:5261-5290, the_status_line_shows_the_model_and_effort_beside_the_mode
  runs under #[gpui::test] with harness(cx) (TestAppContext, which uses GPUI's fake 0.6em text system) and asserts that
  a 300-character model name keeps the status line to one line (status.bounds.size.height <= exp.size.height) and keeps
  `· exp` inside the pane (exp.right() <= pane.right()). This directly contradicts R-VE9DD
  (crates/gui/farhelm-gui/INTERNALS.md:52-53, 253-259): "Tests whose outcome depends on text layout (wrapping,
  truncation, the terminal cell grid) use the real text system (`HeadlessAppContext` with a real text system)." No
  open-question exists on R-VE9DD, the helper crate::launcher::view_tests::with_real_text_system already exists and is
  used in the same file (tests.rs:1384-1411, the_prompt_caret_and_text_start_two_cells_after_the_mark), and switching
  the test requires no design choice or spec change. Clearly settled per review_feedback_queue/.agents/triage.md. Basis:
  All three clearly_settled conditions hold: (a) R-VE9DD in crates/gui/farhelm-gui/INTERNALS.md:253-258 states with no
  open-question: "Tests whose outcome depends on text layout (wrapping, truncation, the terminal cell grid) use the real
  text system (`HeadlessAppContext` with a real text system)"; (b) current code on main (04a8d5a6) contradicts it at
  crates/gui/farhelm-gui/src/direct_agent/tests.rs:5261-5290 by using #[gpui::test] (fake text system) to assert
  single-line truncation and `· exp` fit; (c) the fix follows directly with no design choice, spec change, or deliberate
  code choice overturned (wrap the test in crate::launcher::view_tests::with_real_text_system as
  direct_agent/tests.rs:1384-1411 already does).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Update the_status_line_shows_the_model_and_effort_beside_the_mode in
  crates/gui/farhelm-gui/src/direct_agent/tests.rs to run under crate::launcher::view_tests::with_real_text_system
  (matching R-VE9DD and the_prompt_caret_and_text_start_two_cells_after_the_mark), preserving all existing assertions.
  Size gate: block and return to the maintainer if the change exceeds about 100 lines of diff (code, tests, and docs,
  excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment). If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-ready-unread-count.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`) for both sub-items (`ready/r19` and `ready/r39`).
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-Q76YA` explicitly requires: (1) "otherwise the rows appended
  since, and not rows a fold opened, are counted on the `↓ N new lines` pill" (lines 29-30), and (2) "So the count is
  rebased as the snapshot is applied, not at the next draw: the rows counted as new just before the snapshot are still
  counted after it" (lines 209-210), with no `open-question:`. Current code contradicts both: 1. (`ready/r19`): In
  `view.rs:1151-1180`, `seen_end` (`usize`) is rebased via
  `self.seen_end = self.appended(self.transcript.rows().len()).saturating_sub(pending);`. When a `Ready` snapshot hides
  startup notices on rebuild (`transcript.rs:269, 287`), `rows` drops without a matching `fold_rows` delta, so
  `appended` can be smaller than `pending`. `saturating_sub` clamps `seen_end` to `0`, shrinking the unread count shown
  on the pill even though the user never read those lines. 2. (`ready/r39`): `view.rs:3576-3582` (`appended`) computes
  `((trimmed + rows).cast_signed() - isize::from(marker) - self.transcript.fold_rows()).max(0).cast_unsigned()`. Because
  `Transcript::rebuild` (`transcript.rs:263, 287`) preserves `fold_rows` across rebuilds (relied on by
  `transcript.rs::fold_changes_are_counted_apart_from_new_rows`), expanding drawers while starting (large positive
  `fold_rows`) followed by a shorter replacement snapshot (e.g. `session/load` + hidden `Ready` checkout notices) makes
  `(trimmed + rows - marker - fold_rows)` negative; `.max(0)` clamps `appended` to `0`, and subsequent live rows
  continue clamping to `0` until they overcome the negative deficit, leaving the `↓ N new lines` pill silent. Fix
  follows directly with no design choice and no spec change: keep `appended` and `seen_end` signed (`isize`) in
  `view.rs` (removing `.max(0)` in `appended` and `.saturating_sub(pending)` in rebasing, clamping only the final pill
  delta `(appended - seen_end).max(0) as usize`), while leaving `Transcript::fold_rows` intact. Meets all three
  conditions of `clearly_settled`. Basis: Clearly settled under `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
  `R-Q76YA` (no `open-question:`): "otherwise the rows appended since, and not rows a fold opened, are counted on the
  `↓ N new lines` pill" and "the rows counted as new just before the snapshot are still counted after it." Current code
  in `crates/gui/farhelm-gui/src/direct_agent/view.rs:1176-1180, 3576-3582` contradicts both via unsigned
  `saturating_sub(pending)` and `.max(0).cast_unsigned()` clamping. Using signed `isize` for `appended` and `seen_end`
  fixes both cases directly with no design choice, no spec edit, and no deliberate code choice overturned.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Keep `DirectAgentView::appended` and `DirectAgentView::seen_end` signed (`isize`) in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs` so rebasing across a shorter `Ready` or replacement snapshot
  preserves the exact pre-snapshot `pending` count and immediately counts subsequent live rows without clamping at zero,
  while preserving `Transcript::fold_rows` across rebuilds. Add regression tests for both (1) a shorter `Ready` snapshot
  preserving an existing scrolled-up unread count and (2) later live output incrementing from zero after expanded
  drawers are replaced by a shorter `Ready` snapshot. Enforce `R-Q76YA` with no spec changes. Size gate: block and
  return to the maintainer if the diff exceeds about 100 lines (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  queue removal, and changelog fragment). If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-restart-link-recheck.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-BQ832`
  (lines 138-149) states in so many words (no `open-question:`): "Refusals come before anything stops: a switch between
  a directly integrated agent and a terminal agent, and a runtime that cannot tell whether its agent runs. One still
  connecting or reconnecting is refused with \"try again shortly\", as Stop refuses it... One that has stopped retrying
  its host is refused with or without consent, sweeping nothing and leaving the host untouched (R-HADPJ), and the
  refusal names only what the user can do about the cause." Current code in
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1714-1769` contradicts this: 1.
  `direct_restart_may_stop(old_status.as_ref())?` is called once at line 1733 before async directory checks
  (`ensure_cwd_usable`, `ensure_cwd_identity`) and store access (`session_token`) at lines 1735-1748. 2. During those
  awaits, connection loss (`runtime.rs:2263` -> `1966-1975`) or an unusable host (`runtime.rs:1953-1961`) publishes
  `Link::Unavailable` while keeping the earlier caught-up `core` installed with `replaying == false`. 3. At line 1757,
  Restart re-samples `link = old.as_ref().map(|old| old.status().link)` and passes it to `restart_carry`
  (`direct_agents.rs:367-411`), which ONLY inspects `link` when `run.replaying` is true (line 378). When `replaying` is
  false, `restart_carry` ignores `Link::Unavailable` / `Link::Connecting` / `Link::Closed` and returns
  `Ok(run.transcript)`, proceeding to `detach_for_restart`, `old.close()`, and `sweep_before_direct_restart` (lines
  1766-1829). Not covered by `plans/queue/agent-run-cleanup.md` PR 06
  (`trailing-direct-agent-restart-drops-consent-recheck.md`), whose acceptance criteria only require rechecking working
  consent (`R-2AHS7`/`R-BB0YW`) and do not require re-enforcing `R-BQ832`'s link availability refusal (which applies
  even WITH stop consent or when `Stopped::NewerCheckpoint` holds under `R-HADPJ`). (Note: both fixes touch
  `restart_direct_session`, so execution should coordinate cleanly with `agent-run-cleanup.md` PR 06.) Meets all three
  conditions of `clearly_settled`: `R-BQ832` explicitly requires refusing connecting/reconnecting/stopped-retrying
  runtimes before stopping anything, code contradicts it on the second status sample, and calling
  `direct_restart_may_stop` on the freshly read status right before detaching/closing follows directly with no design
  choice or spec change. Bucket note: kept `other` for the narrow async timing window, with `could_be_highest: true`
  surfaced because proceeding after losing host visibility risks stopping an agent that started working without consent
  or stopping a host now owned by a newer Farhelm (`R-HADPJ`). Basis: Clearly settled under
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-BQ832` (no `open-question:`): "Refusals come before
  anything stops: ... a runtime that cannot tell whether its agent runs. One still connecting or reconnecting is refused
  with \"try again shortly\", as Stop refuses it ... One that has stopped retrying its host is refused with or without
  consent, sweeping nothing and leaving the host untouched (R-HADPJ)". Current code in
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:378-410, 1756-1769` samples `old.status().link` before
  detaching/closing but skips checking it unless `run.replaying` is true. Re-running `direct_restart_may_stop` on the
  fresh status fixes this directly with no design choice or spec change. Not covered by
  `plans/queue/agent-run-cleanup.md` PR 06, which only specifies rechecking working consent (`R-2AHS7`/`R-BB0YW`).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_direct_session`),
  re-read the runtime's full `DirectStatus` right before detaching viewers and closing the old runtime (alongside
  `carried_run`), and enforce `direct_restart_may_stop` on that fresh status so `Link::Connecting`, `Link::Unavailable`
  (both retrying and `stopped: Some(_)`), and `Link::Closed` are refused per `R-BQ832` even when `run.replaying` is
  false and even with `stop_if_running: true`. Add a focused regression test covering connection loss during Restart's
  pre-detach checks while a caught-up core remains installed. Size gate: block and return to the maintainer if the diff
  exceeds about 100 lines (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog
  fragment). If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-empty-accessibility.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:703-707,725-730, SlashMenu::render sets Role::ListBox and
  aria_label("Commands") on the list container, then when shown.entries.is_empty() returns
  list.child(div().px(px(7.)).text_color(dim).child(EMPTY_TEXT)) where EMPTY_TEXT is "No matching command" (&'static
  str). In vendored vendor/gpui-pre/src/elements/text.rs:256-304, impl Element for &'static str returns id() -> None and
  implements neither a11y_role nor write_a11y_info, so no accessibility node is emitted for EMPTY_TEXT. Reachable
  whenever SessionMetaUpdated withdraws the last matching command or choice while the menu stays open. Directly
  contradicts CONTRACT/keyboard-focus.md R-R6TZG ("All consent, warning and status text shown in the desktop app is
  exposed to assistive technology (screen readers and similar)."). Compare
  crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:997, which exposes empty-list status text with an explicit
  ID, Role::Status, and aria_label. No runtime screen-reader execution was performed. Basis: CONTRACT/keyboard-focus.md
  R-R6TZG states with no open-question: "All consent, warning and status text shown in the desktop app is exposed to
  assistive technology (screen readers and similar)." Current code on main (04a8d5a6) at
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:725-730 renders EMPTY_TEXT ("No matching command") as a bare &'static
  str inside an unnamed div(), which vendor/gpui-pre/src/elements/text.rs:256-304 excludes from the accessibility tree.
  The fix follows directly from R-R6TZG using the desktop app's existing Role::Status + aria_label pattern (e.g.,
  quick_switcher.rs:997), with no design choice, no spec rule change, and no deliberate code choice overturned. Not
  covered by any queued plan, BUGS.md, or FILTER.md.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Expose EMPTY_TEXT ("No matching command") in SlashMenu::render
  (crates/gui/farhelm-gui/src/direct_agent/slash.rs:725-730) with an explicit element ID, Role::Status, and
  aria_label(EMPTY_TEXT) per CONTRACT/keyboard-focus.md R-R6TZG (matching the pattern used for empty list status in
  quick_switcher.rs). Add a focused regression test in crates/gui/farhelm-gui/src/direct_agent/tests.rs verifying that
  the accessible status node appears with the expected text when the agent withdraws the last matching choice while the
  menu is open, and disappears when choices return. Size gate: block and return to the maintainer if the diff exceeds
  about 100 lines (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment). If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tunnel-stale-alias.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) and `clearly_settled` under `CONTRACT/hosts-connection.md` R-SD8RV. In
  `crates/farhelm-helm/src/tunnels.rs:516-522`, `GET /api/sessions/{id}/tunnels` populates `host_name` from the host's
  display name at read time. In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:104,265-270,380-393,580-601`, `Tunnels`
  caches `snapshot.host_name` and `Tunnels::stale(remote, cx)` checks only `consent_read != pushed_consent(cx)` after
  the first read—never checking whether the host's alias/display name changed. `session_pane.rs:494-534` keeps the open
  session mounted across a host rename, and `direct_agent/view.rs:2434-2445` (plus `terminal/attached.rs`) only calls
  `stale()`, so `Tunnels::hint`, the tunnel pill, and close notices continue displaying the old alias indefinitely (even
  if reassigned to another host), while clicks still route by session ID (`tunnels.rs:430-440`). Meanwhile,
  `HostView::name` (`crates/farhelm-proto/src/ui_channel.rs:989-991`) and `SessionRow` already push the live display
  name on rename, and `direct_agent/links.rs:364-365` already comments `(a tunnel opened, the host renamed)` assuming
  renames refresh the hint. Directly contradicts R-SD8RV (`CONTRACT/hosts-connection.md:39-40,265-273`, no
  `open-question:`): "A host's optional alias replaces its destination everywhere except host details; aliases are
  unique among host display names, and the local host may have one." Also contradicts R-EAST9 / R-99F5K's host-naming
  requirement. Not covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or `review_feedback_queue/FILTER.md`.
  Basis: All three `clearly_settled` conditions hold on main (04a8d5a6): (a) `CONTRACT/hosts-connection.md` R-SD8RV
  states verbatim with no `open-question:`: "A host's optional alias replaces its destination everywhere except host
  details; aliases are unique among host display names, and the local host may have one." (with
  `CONTRACT/open-url-and-tunnels.md` R-EAST9 requiring the tunnel hover to name the host); (b) current code in
  `crates/gui/farhelm-gui/src/terminal/tunnels.rs:265-270,380-393` contradicts it by caching `snapshot.host_name` and
  never updating it on host rename; (c) the fix follows directly using the already-pushed host display name
  (`HostView::name`, with fallback to `snapshot.host_name`) with no design choice, no spec change, and overturning no
  deliberate choice (`direct_agent/links.rs:365` already assumes host renames update the hint).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Resolve the session's current host display name from the pushed store (`SessionRow` /
  `HostView::name`, falling back to `snapshot.host_name` when unlisted) or invalidate/refresh `Tunnels` when the host's
  pushed display name changes, so `Tunnels::hint`, the tunnel pill, tunnel list, and close notices immediately reflect
  host renames in both terminals and direct-agent transcripts without requiring a session switch or consent change. Add
  regression coverage verifying that renaming a host updates subsequent and open tunnel hover hints. Size gate: if the
  total diff across code, tests, and docs exceeds about 100 lines (excluding `TRIAGE_OUTCOMES.md`, queue removal, and
  changelog fragment), block execution and bring the item back to the maintainer. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-startup-empty-history.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:1233-1248,1850-1903,3075-3077 (with same-pane
  surface retention confirmed in session_pane.rs:507-534 and terminal/set.rs:1602-1605). When the user queues a prompt
  during a fresh start (with no prior transcript prompts), types a draft, and presses Up, self.history becomes
  Some(Browse { index: 0, draft }) and the editor shows the queued entry. If setup fails, drop_unsendable() clears
  self.queued and composer() hides the editor without unwinding self.history or restoring the draft. A same-pane named
  Restart with (permitted by R-0B625) reuses the same DirectAgentView and reopens the editor while
  self.history_entries() is now empty. Pressing Down calls browse(false, ...) which returns false early at line 1879
  (`let Some(newest) = entries.len().checked_sub(1) else { return false; }`) before taking self.history and restoring
  browse.draft. Directly contradicts crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ ("A history walk shows
  entries without touching the kept draft, so leaving the walk restores what the user had typed."), which has no
  open-question: and was already used under the clearly settled rule for sibling items
  trailing-recalled-command-draft.md and trailing-startup-history-upload.md in TRIAGE_OUTCOMES.md. Not covered by
  plans/queue/prompt-history-drafts.md. Fix follows directly in browse() (~10 lines plus test). Basis: All three
  conditions of the clearly settled rule in review_feedback_queue/.agents/triage.md hold: (a)
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ states in so many words with no open-question: "A history
  walk shows entries without touching the kept draft, so leaving the walk restores what the user had typed." (same rule
  already applied under clearly settled in TRIAGE_OUTCOMES.md for trailing-recalled-command-draft.md and
  trailing-startup-history-upload.md); (b) confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:1878-1897 that
  browse() returns early when entries is empty without restoring browse.draft on Down; (c) handling (!older,
  Some(browse)) on empty entries in browse() follows directly with no design choice, no spec rule change, and no
  overturned deliberate code choice. Not covered by plans/queue/prompt-history-drafts.md.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs, update DirectAgentView::browse() so pressing
  Down (older == false) while self.history is Some(browse) still ends the history walk, restores browse.draft, closes
  any slash menu, and notifies even when history_entries() is empty. Add a regression test covering a queued prompt
  during a fresh start, Up from a draft, failed setup, same-pane restart with no transcript prompts, and Down restoring
  the draft. Size gate: block and bring back to the user if total diff exceeds about 100 lines (code, tests, and docs,
  excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment). If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-hidden-slash-dismissal.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/gui/farhelm-gui/src/layers.rs:2571-2599,
  non-pass-through popovers attach .occlude().on_mouse_down_out(...) to their content wrapper (PlacedPopover.child). For
  a popover capped to the room above its anchor (Anchor::capped_to_room_above, used by the slash menu at slash.rs:597
  with MENU_MIN_ROOM = 44.), PlacedPopover::prepaint (layers.rs:2884-2890) sets self.hidden = true, clears self.surface,
  and returns early without laying out or prepainting self.child whenever room_above_in(anchor, area) < least.
  PlacedPopover::paint (layers.rs:2942-2944) then skips self.child.paint(window, cx). In
  vendor/gpui-pre/src/elements/div.rs:2677-2682,2877-2882, on_mouse_down_out registers its window mouse-down listener
  only during paint_mouse_listeners in Div::paint; floating (never-focus) popovers also have no focus-exit listener.
  Thus, while hidden for lack of room, an outside mouse press does not close the layer, so when room later returns the
  popover reappears still open with its old highlight. Directly contradicts
  crates/gui/farhelm-gui/src/layers/CONTRACT.md R-JARBF ("where that room is less than the least height the opener
  names, the popover is not drawn at all, though it stays open") combined with R-RWZ0K ("Escape, an outside press and
  its anchor going close it as any popover, but it closes alone.") and R-X9JFN (which explicitly names the slash-command
  menu). Reachability caveat: confirmed unconditionally for the layers API; in the shipped desktop window (560 px
  minimum height, and view.rs:3158,3907-3911,4007 reserving MENU_MIN_ROOM above prompt_area when pane height >= 320 px
  and an ask bar is up), hitting room_above < 44 px in the slash view requires tight vertical geometry or tall non-ask
  prompt content. Basis: crates/gui/farhelm-gui/src/layers/CONTRACT.md R-JARBF states (no open-question:) "where that
  room is less than the least height the opener names, the popover is not drawn at all, though it stays open", R-RWZ0K
  states "Escape, an outside press and its anchor going close it as any popover, but it closes alone", and R-X9JFN
  explicitly includes the slash-command menu. Current code on main (04a8d5a6) at
  crates/gui/farhelm-gui/src/layers.rs:2586-2599,2884-2890,2942-2944 skips painting self.child when self.hidden is true,
  so vendor/gpui-pre/src/elements/div.rs:2677-2682,2877-2882 never installs the outside-press listener. Registering the
  same outside-press check without a surface hitbox when hidden follows directly with no design choice, no spec rule
  change, and no deliberate code choice overturned. Not covered by any queued plan, BUGS.md, or FILTER.md.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/layers.rs (PlacedPopover::paint), when self.hidden is true for a
  non-pass-through popover, register a window mouse-down listener (without painting a surface hitbox) that checks
  !on_anchor && !on_descendant_popover and closes the layer via close_as(id, why, window, cx), matching the visible
  outside-press path at layers.rs:2588-2598 and honoring R-JARBF, R-RWZ0K, and R-X9JFN. Extend layers_tests.rs (around
  a_capped_popover_without_its_least_room_is_not_drawn) to verify that pressing outside the anchor while hidden closes
  the layer so restoring room does not bring it back, while no press preserves reopening on resize. Size gate: block and
  return to the maintainer if the diff exceeds about 100 lines (code, tests, and docs, excluding TRIAGE_OUTCOMES.md,
  queue removal, and changelog fragment). If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-recent-setup-wrapper-prefix-elided.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view/recents.rs:134-141, wrapper_tail
  caps narrow search-result wrapper text at .max_w(px(144.)).truncate().text_ellipsis_middle(), called from recent_lines
  in crates/gui/farhelm-gui/src/launcher/view/search.rs:1389-1396. In the wide command pane (empty list and inline typed
  results), recent_choice in crates/gui/farhelm-gui/src/launcher/view/search/start.rs:510-555 prepends
  wrapper_summary(selection) to a single .truncate() details line inside the 250 px PANE_WIDTH column (end-truncated).
  Meanwhile, recent_permission_footer in crates/gui/farhelm-gui/src/launcher/view/search.rs:1162-1216 displays only
  selection.permission_flags when permissions == Some(LaunchPermission::Custom), never wrapper_prefix. setup_key in
  crates/gui/farhelm-gui/src/launcher/recents.rs:112-128 keeps distinct wrapper prefixes as separate rows, and Enter on
  a highlighted empty-pane recent setup launches it immediately (start.rs:152-160, R-Q6GC6). No spec rule accepts the
  wrapper cap; R-BW6CV (CONTRACT/launcher-composer.md:62-63, 279-287) covers only Custom approval flags. Hover help and
  accessible names still carry the full text. Unverified premise: how often real users maintain two recent setups whose
  wrapper prefixes differ only in the clipped portion.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: The scrollable detail strip and its Page Up/Page Down
  paging already exist for Custom approval flags for this exact reason. Showing the wrapper prefix there too closes the
  same keyboard blind spot with very little extra code.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Extend the launcher's pinned recent-setup detail footer
  (crates/gui/farhelm-gui/src/launcher/view/search.rs recent_permission_footer) to display the full wrapper prefix (in
  monospace, using the existing Page Up/Page Down scrolling viewport) whenever the highlighted Recent row carries a
  wrapper prefix, alongside any Custom approval flags. Update CONTRACT/launcher-composer.md R-BW6CV to cover wrapper
  prefixes as well as Custom approval flags, and add wide and narrow GUI tests covering keyboard selection of recent
  setups with long wrapper prefixes. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-custom-agent-footer-press-across-pages.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6 (not runtime-executed). SettingsDialog::render
  (crates/gui/farhelm-gui/src/settings.rs:1894-1896) routes custom agent pages and Add custom agent to
  custom_agents::Editor::footer instead of page_answers. custom_agents::Editor::footer
  (crates/gui/farhelm-gui/src/settings/custom_agents.rs:720-791) assigns fixed element IDs "custom-agent-delete" (:744),
  "custom-agent-discard" (:757), and "custom-agent-save" (:769) across every custom agent page, with no
  ActionFrame/prompt::when_shown check, and renders them into DialogFrame::footer_actions
  (crates/gui/farhelm-gui/src/components/dialog.rs:571-577), whose ancestors use only dialog-level IDs ("settings").
  Regular Settings pages avoid this via section-keyed IDs ("settings-footer-save-{key}" /
  "settings-footer-discard-{key}") and self.page_frame.capture(...) in
  crates/gui/farhelm-gui/src/settings/editing.rs:606-645 (verified by a_press_held_across_a_page_change_saves_nothing in
  settings/tests.rs:935-971). Runtime GPUI global element-ID collision for custom agent footers is strongly supported by
  identical DialogFrame ancestry but not executed. Relevant rules: R-G9KB0 (CONTRACT/helm-connection.md), R-DT3YT and
  R-TS3VJ (crates/gui/farhelm-gui/src/prompt/CONTRACT.md), and R-2JC9M
  (crates/gui/farhelm-gui/src/settings/INTERNALS.md).
- Decision: Accepted Q1 per-item recommendation (`fix code`: The same protection is already built and tested for every
  other Settings page footer, and extending it to custom agent footers is a small, clean consistency fix.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Scope custom agent editor footer button IDs (Delete, Discard, Save) by section/registration key
  so a pointer press started on one custom agent page cannot complete on another, and bind Save and Discard to a
  presented action snapshot (matching editing.rs::page_answers and R-2JC9M/R-TS3VJ). Update R-2JC9M if needed to cover
  custom agent footers, and add a regression test mirroring a_press_held_across_a_page_change_saves_nothing across two
  custom agent pages. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-activity-hold-marks-watched-unseen.md

- Outcome: `fix code`.
- Assessment: Confirmed in current code on main (04a8d5a6). In
  `crates/farhelm-supervisor/src/service/ticker.rs:1587-1593, 1744-1793`, working-session activity crossings past the
  one-minute quantum are stored in `held_activity_at` and not written to `last_activity_at` until either a hinting
  transition (such as working -> idle via `publish_held_activity`), session exit (`publish_held_for_ended`), or the
  once-per-quantum fleet flush (`flush_held_activity`). Meanwhile, all three seen-marking paths record the currently
  published `last_activity_at`: automatic open-session marking
  (`crates/gui/farhelm-gui/src/session_list/selection.rs:279-300`), manual Mark read
  (`crates/gui/farhelm-gui/src/session_list/seen.rs:101-110`), and mute expiry/unmute
  (`crates/farhelm-helm/src/session_mute.rs:29-55`). When a session has worked past a quantum without flushing, any seen
  mark taken before the idle sample or flush records the older published stamp P; once idle or the flush publishes the
  held stamp F > P, `R-ZYMSN` turns the row unseen (blue) for output that predates the mark. This contradicts `R-QCJP5`
  ("only subsequent activity can make it unseen again") and is not covered by `R-88N50`'s accepted gap (which only
  accepts working-row age lag and states the unseen dot is not delayed). Real-world hit frequency depends on fleet size
  and timing (unverified).
- Decision: Accepted Q1 per-item recommendation (`fix code`: False unread dots directly undermine the signal users rely
  on to spot sessions needing attention and clearly break the unmute rule, so fixing the behavior while keeping
  fleet-wide batching intact is worthwhile; the choice of mechanism needs maintainer sign-off.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent held activity timestamps from turning an already-watched, manually marked-read, or newly
  unmuted session back into unseen (blue) when published later, while preserving the once-per-minute fleet-wide batching
  for steady working drift (`R-3YG7J`) and respecting `R-ZYMSN` and `R-QCJP5`. Add regression tests covering switching
  away after watching output finish, manual Mark read on a working session, and mute expiry while held activity is
  pending. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-close-wait-reason-scrolled-off.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6 across all three bundled routes. (1) Switch refusal below the fold
  (g03/f4): close_settled (crates/gui/farhelm-gui/src/settings/editing.rs:1078-1086) calls reveal_save_failure -> show
  (crates/gui/farhelm-gui/src/settings.rs:1002-1007), which resets page_scroll to (0, 0), and then
  scroll_to_close_refusal (editing.rs:837-846), which acts only for Section::Notifications ntfy errors. On Checkouts,
  checkouts.rs:110-119 draws SPARE_ERROR_ID below SPARE_DOCS_ID, which
  the_tallest_sections_last_line_clears_the_footer_scrolled_to_the_end (settings/tests.rs:5375-5384) already confirms
  starts below the visible body at 720x560. (2) Notifications wrong-scroll (g02/f2): when a Sounds switch near the top
  of Notifications is refused during a waiting close, switch_settled records CloseRefusal::page(Section::Notifications)
  (settings.rs:1292-1295), and scroll_to_close_refusal checks alerts.save_refused() || alerts.test_failed()
  (ntfy.rs:789-797) without checking which refusal stopped the close; if an older failed Send test or ntfy refusal is
  still present, render (settings.rs:1851-1853) scrolls to the bottom, moving the Sounds switch error out of view. (3)
  Credentials Close & Save with missed hosts (g01/f3): show_delivery_reports (editing.rs:856-863) resets page_scroll to
  (0, 0), and overview (credentials.rs:608-620) draws credentials-undelivered-0 at the top, but
  Credentials::close_editor (credentials.rs:442-459) calls focus::focus_after_editor_close(&self.add[group.0], ...) with
  the Save dispatch mark; when the window is too short for both the top report and the Add button, revealing the focused
  Add button overrides the scroll reset (explicitly admitted in settings/credential_tests.rs:282-284). Not fully covered
  by FILTER.md "Dialog explanations out of view but reachable by scrolling" because route (2) actively scrolls away to
  an unrelated error and routes (1)/(3) hide the entire close-stop reason at an ordinary 560px height rather than only
  part of an unusually large explanation. Relevant rules: R-NR1D5, R-MBG7X (CONTRACT/settings-and-preferences.md),
  R-FCTN5 (crates/gui/farhelm-gui/src/settings/INTERNALS.md).
- Decision: Accepted Q1 per-item recommendation (`fix code`: When Settings refuses to close, hiding the reason
  off-screen—or actively scrolling away from it to an unrelated older error—makes Escape or Close appear broken, and all
  three routes share one clean fix in Settings' close-reveal handling.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Record the specific refused control/form in CloseRefusal so scroll_to_close_refusal scrolls to
  the actual refusal that stopped the close (covering switches below the fold like Checkouts' spare switch and avoiding
  scrolling away from Notifications' Sounds switches when an older ntfy error exists). When a closing save shows
  Credentials delivery reports, prevent close_editor's focus move to the Add button from scrolling the top missed-host
  report out of view. Add short-window (e.g. 720x560) regression tests asserting shows_whole for each route. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-uninstall-stop-kills-hosts-summary-says-never.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). crates/farhelm-helm/src/provisioning/CONTRACT.md:347 (R-VN3V4 summary)
  states "The unit uses `KillMode=process`, so restarting or stopping the supervisor never kills terminal hosts, agent
  hosts and their sessions." Its own detail (lines 838-839) notes "or Farhelm is uninstalled from the host, which ends
  them on purpose," and R-69HF6 (CONTRACT.md:380-381) plus R-VFTYR (INTERNALS.md:60, 291-295) document that Linux
  uninstall removes the unit file and runs daemon-reload before stopping, causing systemd to forget `KillMode=process`
  and kill everything in the cgroup. Implementation matches detail (units.rs:633 renders `KillMode=process`; plan.rs:930
  relies on the reload). Only the summary wording is overstated.
- Decision: Accepted Q1 per-item recommendation (`fix spec`: It is a one-line spec fix that keeps the summary accurate
  and prevents a future contributor from assuming any systemd stop of the supervisor unit preserves sessions even after
  a unit-file reload.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Reword R-VN3V4's summary line in crates/farhelm-helm/src/provisioning/CONTRACT.md to qualify
  "never" with the Linux uninstall exception (pointing to R-69HF6 / R-VFTYR, where removing the unit file and reloading
  systemd before stopping intentionally ends terminal and agent hosts). Run `python3 -B scripts/spec-for check`. Remove
  the feedback file and its index entry.
- Execution: pending.

## trailing-provisioning-run-cap-blocks-other-hosts.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6). `crates/farhelm-helm/src/provisioning/service.rs:74-75` defines
  `MAX_CONCURRENT_RUNS = 4` (`run_slots`, lines 306, 811, 851) and `MAX_CONCURRENT_PLANS = 4` (`plan_slots`, lines 314,
  813, 853). `run_slots` is acquired fleet-wide by `launch_claimed_run` (`service.rs:2748`, covering Add/Setup
  confirmation, manual and automatic Update, and Uninstall), `start_session_environment`
  (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:506`, new sandbox and container session launches), and
  `execute_tensorlake_add` (`tensorlake_add.rs:1029`, Tensorlake host setup). `plan_slots` is acquired fleet-wide by
  probes (`service.rs:968, 1800, 2157`, `tensorlake_add.rs:731`). `CONTRACT/host-operation-waits.md` R-AHFM9 ("Other
  hosts never wait on one host's management operations, install or update, or other slow work") and R-N7GHQ forbid
  cross-host waits, and none of the accepted waits (R-EMX7P, R-F39XV, R-V1P6N, R-AJH9F, R-R4XDT) accept a fleet-wide
  cap. `crates/farhelm-helm/src/tensorlake/CONTRACT.md` R-DMA03 mentions "the fleet-wide run limit" without accepting
  cross-host blocking or naming the bound. Furthermore, R-R4XDT states automatic updates may run "one host at a time",
  whereas automatic updates currently use `launch_claimed_run` and can occupy all four slots concurrently. Source
  analysis only; real wait durations depend on link speed. Not covered by `BUGS.md`, `review_feedback_queue/FILTER.md`,
  `TODO.md` Planned, or `plans/queue/`.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: The helm legitimately wants some concurrency bound,
  but automatic updates should not be able to fill all four slots and stall interactive setups or new sandbox launches;
  separating or capping background updates and documenting the remaining fleet bound resolves both the user pain and the
  spec contradiction cleanly.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update `CONTRACT/host-operation-waits.md` (R-AHFM9 / a new exception rule) and
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` (R-DMA03) to record the chosen fleet concurrency policy, and align
  `crates/farhelm-helm/src/provisioning/service.rs` and `tensorlake_add.rs` with it (e.g., cap automatic updates to one
  slot per R-R4XDT or give interactive environment launches/manual runs their own budget so background updates cannot
  starve them, with regression tests covering cross-host progress while updates occupy their budget). Remove
  `review_feedback_queue/trailing-provisioning-run-cap-blocks-other-hosts.md` and its index entry. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-unbounded-error-breaks-listing.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:1727-1737
  (`AcpDriver::on_response`), the `Call::Initialize` and `Call::NewSession` error arms pass the agent's JSON-RPC error
  `message` verbatim into `self.fail(...)` without clamping, unlike `Call::NewConversation` (1744), `Call::LoadSession`
  (1757), `Call::ResumeSession` (1768, 1785), `Call::SetMode` (1819), and `Call::SetConfig` (1873) which use
  `clamp_label` (1024 B), and `Call::Prompt` (1798) which uses `clamp_text(&message, 4096)`. `AcpDriver::fail`
  (acp.rs:752-760) stores the untruncated string in `Phase::Failed { detail }`, and `AcpDriver::restore`
  (acp.rs:621-715) does not bound `Phase::Failed { detail }` either (whereas `checkpoint::decode_body` at
  checkpoint.rs:414-416 clamps `runtime.error` via `clamp_label`). Because stdout lines can be up to `MAX_PARTIAL` (4
  MiB, checkpoint.rs:85), a multi-megabyte error message (especially with JSON escaping expansion, or combined across
  sessions) flows verbatim through `Core::status()` (runtime.rs:1290-1297) -> `service::status::session_status()`
  (status.rs:248-255) -> `service::listing::list_all()` (listing.rs:132-138) -> `list_reply()` (handlers.rs:637-645).
  When the encoded `ControlMsg::SessionList` exceeds `MAX_FRAME_LEN` (8 MiB, R-069ZK), `reply_frame`
  (connection.rs:1100-1118) replaces the entire listing with `ControlMsg::Error { kind: ErrorKind::Internal }` per
  R-17MFR, breaking session listing for the whole host until the session is removed or replaced. Both reviewer records
  (`g13/f4` and cross-group confirmation `g17/c8`) hold. Not covered by any queued plan, BUGS.md, or FILTER.md (failure
  persists until deletion/replacement). No spec rule mandates the exact cap (1024 B vs 4096 B), so this is
  needs_decision.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Every other error path in the same protocol handler already
  clamps error text; clamping the two missed startup error paths and checkpoint restore is a tiny, low-risk fix that
  closes a host-wide listing outage.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Clamp the JSON-RPC error `message` in both `(Call::Initialize, Err(message))` and
  `(Call::NewSession, Err(message))` in `crates/farhelm-supervisor/src/direct_agent/acp.rs` (matching the existing
  `clamp_label` or `clamp_text` convention used by the other RPC error arms), and clamp `Phase::Failed { detail }` in
  `AcpDriver::restore()` so restored checkpoints are bounded too. Add unit tests verifying oversized `initialize` and
  `session/new` errors and restored `Phase::Failed` details are clipped. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-turn-end-strands-pending-ask.md

- Outcome: `fix code`.
- Assessment: All 3 sub-items confirmed on current main (04a8d5a6): 1. Main finding (`g13/l1` — turn end leaves pending
  permissions stuck): Confirmed. `AcpDriver::end_turn` (crates/farhelm-supervisor/src/direct_agent/acp.rs:1650-1677)
  clears `self.state.turn`, cancels open tools, and calls `send_queued`, but never clears or withdraws
  `self.state.permissions`. `AcpDriver::on_input(DirectAgentInput::CancelTurn)` (acp.rs:2292-2310) returns `Ok(())`
  immediately if `self.state.turn` is `None`. `Core::status()` (runtime.rs:1299) sets
  `waiting: !view.pending_permissions.is_empty()` regardless of `turn`, leaving the session permanently
  `SessionStatus::Waiting` and causing `prompt_direct_agent` (service/core.rs:2359-2365) to refuse deliveries. Triggered
  cleanly when `CancelTurn` races an in-flight `session/request_permission` and the agent answers `session/prompt` with
  `cancelled`, or if the agent times out/aborts a permission request and finishes the turn. 2. Follow-up (`send/s2` —
  held prompt sent while permission pending and no turn open): Confirmed. `AcpDriver::takes_prompt_now`
  (acp.rs:1633-1635) returns `self.state.phase == Phase::Ready && (self.state.turn.is_none() || self.mid_turn_open())`.
  Because `self.state.permissions.is_empty()` is only checked inside `mid_turn_open()` (acp.rs:1620-1628), whenever
  `self.state.turn.is_none()` (including right inside `end_turn` when a permission request survived the turn),
  `takes_prompt_now()` short-circuits to `true` and immediately dispatches queued or incoming prompts while a permission
  request is still pending, contradicting `CONTRACT/harness-antigravity.md` R-7SXR6 ("While a permission request is
  pending, a prompt waits as for any agent"). 3. Follow-up (`send/s26` — permission request arriving after cancel_sent
  keeps turn waiting): Confirmed. `AcpDriver::on_request` (acp.rs:1927-1954) admits `session/request_permission` without
  checking `self.state.turn.as_ref().is_some_and(|t| t.cancel_sent)`. Combined with early interrupt in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:1603-1625`, a question already written by the agent before it reads
  `session/cancel` lands in `self.state.permissions`, keeping the cancelled turn in `Waiting` until a second Esc/Ctrl+C
  (or forever if the turn finishes first per `g13/l1`). Note: `R-HCKBW` (direct_agent/CONTRACT.md:632-633) says a second
  cancel answers any permission request pending then, so auto-cancelling on `cancel_sent` vs settling at `end_turn` (and
  whether an agent can legitimately ask outside a turn, and whether `end_turn` sends a cancelled RPC reply or resolves
  locally) involves design choices. Not covered by `plans/queue/permission-request-integrity.md` (its 9 PRs cover tool
  identity, truncation, keyboard guards, stale shortcuts, multiline titles, history trim, checkpoint details, and
  cross-run tool lookup), BUGS.md, or FILTER.md (persisting stuck Waiting state is excluded from the rare-glitch and
  sub-second-race filters).
- Decision: Accepted Q1 per-item recommendation (`fix code`: The three issues stem from the same missing checks in the
  direct-agent turn/permission state machine and can be fixed cleanly together so sessions never strand stale Waiting
  prompts or send prompts past pending asks.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update `crates/farhelm-supervisor/src/direct_agent/acp.rs` so that: (1) `takes_prompt_now()`
  requires `self.state.permissions.is_empty()` whether or not a turn is open (matching R-7SXR6 / R-S4ME6); (2)
  `end_turn()` clears/withdraws any remaining `self.state.permissions` when a turn ends (deciding whether to send
  cancelled RPC replies or resolve locally); and (3) `on_request()` immediately cancels `session/request_permission`
  arriving while `turn.cancel_sent` is true (reconciling R-HCKBW wording if needed). Add scripted tests in
  `acp/tests.rs` covering cancel-vs-permission races, turn completion with leftover permissions, and held prompts when a
  permission is pending with no turn open. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-direct-agent-connects-before-journal-replay.md

- Outcome: `fix spec+code`.
- Assessment: Both the main finding (`g14/f3`, all 4 routes) and the follow-up (`clear/l23`) are confirmed on current
  main (04a8d5a6): - In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2191-2211` (`serve()`), after decoding
  the checkpoint and calling `core.replay_until(info.end)` and `core.reconcile(&info)`, `serve()` immediately installs
  `state.core = Some(core)`, sets `Link::Connected` (line 2209), and calls `refresh(shared)` (line 2210) BEFORE reading
  any journal tail events between `checkpoint_offset` and `info.end`. - Inside the live loop (runtime.rs:2217-2290),
  `flush()` (line 2229) runs ahead of `connection.next_event()` (line 2260), and `tokio::select!` services
  `shared.wake.notified()` alongside single `AgentEvent`s. - Route 1 (prompts delivered into Waiting/Exited/Failed):
  `Core::status()` (runtime.rs:1284-1311) only withholds `conversation` when `self.replaying()` (line 1307); `phase`,
  `waiting`, `turn`, and `exit` come from the pre-replay checkpoint. `prompt_direct_agent` (service/core.rs:2352-2385)
  and `handle.input()` (runtime.rs:1791-1805) accept prompts while `replaying()` is true, before buffered
  `session/request_permission` or `Exited` records are replayed. - Route 2 (stale viewer snapshots & actions):
  `DirectAgentHandle::attach()` (runtime.rs:1765-1787) serves the pre-replay snapshot without checking `replaying()`,
  and `DirectSender::stream()` (service/direct_stream.rs:130-136) sends `ReplayComplete`. - Route 3 (spurious
  `SessionsChanged` / stale liveness): `refresh(shared)` publishes `Link::Connected` with pre-replay `CoreStatus`,
  causing `direct_evidence()` (service/status.rs:156) to report `Owned { dead: false }` before buffered
  `Exited`/`Failed` records are processed. - Route 4 (premature `caught_up` on zero-output exit): `caught_up()`
  (runtime.rs:2295-2297) checks only `core.offset() >= info.end`. When `info.end == 0 && info.child_exit.is_some()`,
  `caught_up()` returns `true` before `AgentEvent::Exited` is read, so `core.begin()` sends `initialize` to a dead
  child, which `agent-host` discards with `InputAck(Discarded)`, producing a spurious undelivered-message notice. -
  Follow-up (`clear/l23`): While `replaying()` on an idle checkpoint whose un-replayed tail holds a
  `session/request_permission`, `handle.input(NewConversation)` enters `AcpDriver::clear` (acp.rs:1254-1304), sees idle
  `Phase::Ready` with empty permissions, transitions to `Phase::Clearing`, and then when replay reaches the pre-existing
  `session/request_permission`, `on_request` (acp.rs:1933-1934) cancels it as arriving during a clear—contradicting
  R-QHC43 ("The command neither cancels work nor answers a question") and R-2G0T3. Not covered by
  `plans/queue/clear-and-restart.md` (its PRs cover checkpointing new conversation IDs, Restart decision cutoff,
  refusing Restart with held prompts, and preserving lost-prompt warnings). Not covered by BUGS.md or FILTER.md
  (state-changing `/clear` cancelling a waiting question or sending a prompt into a waiting/exited agent is not
  self-correcting). Note spec interaction: `R-K32D7` and `R-BQ832` (direct_agent/INTERNALS.md) currently describe
  `Core::replaying()`, and `R-KMFRF` forbids relying on a second `Info` around `Read`, so gating `Link::Connected` on
  replay (and handling `info.child_exit.is_some()` via the initial `Info` without a second `Info`) touches existing
  internals rules—hence needs_decision.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Finishing the buffered journal replay before
  publishing the session as connected eliminates all five failure routes (stale status, stale attaches, slipped prompts,
  `/clear` cancelling a waiting ask, and handshakes sent to a zero-output dead child) at the single source, matching how
  terminal hosts already wait to catch up.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, drain the initial host journal tail
  through `info.end` (and wait for the `Exited` record when the initial `Info` reports `child_exit.is_some()`, without
  requiring a second `Info` per R-KMFRF) on the local `Core` while `Link::Connecting` before installing `state.core`,
  publishing `Link::Connected`, or calling `core.begin()`. Update `R-K32D7` and `R-BQ832` if `replaying()` is superseded
  by keeping `Link::Connecting` through catch-up. Add tests for buffered permission requests, buffered `/clear`
  conflicts, and zero-output exited children on adoption. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-gap-before-begin-fails-startup.md

- Outcome: `fix code`.
- Assessment: Partly correct on current main (04a8d5a6); 1 of 2 coupled failure mechanisms still holds and 1 was already
  mitigated: 1. Confirmed (`g13/f8` and `g14/f7` part 1): `serve()`
  (crates/farhelm-supervisor/src/direct_agent/runtime.rs:2224-2228) waits until `caught_up` before calling
  `core.begin()`, so `driver.phase()` is `DriverPhase::NotStarted` during initial journal catch-up. Because `agent-host`
  shares one journal cap (`DEFAULT_AGENT_JOURNAL_CAP` = 32 MiB, crates/farhelm-supervisor/src/hosts/spawn.rs:121;
  R-02TNB) across stdout and stderr, heavy pre-protocol stderr output (e.g. a noisy managed-checkout clone or post-clone
  script before first connect or across a supervisor restart before `begin()` is checkpointed) can emit
  `AgentEvent::Gap` while the driver is in `Phase::NotStarted`. `Core::on_gap` (runtime.rs:620-645) calls
  `self.driver.on_gap(...)`, and `AcpDriver::on_gap` (acp.rs:2391-2421) only special-cases `Phase::Ready`,
  `Phase::Failed`, and `Phase::Clearing`; `Phase::NotStarted` falls into
  `_ => self.fail("the agent's output was lost while its session was starting", out)`. Once `Phase::Failed` is set,
  `Core::begin()` (runtime.rs:535) skips `driver.begin()`, permanently failing startup before `initialize` is ever
  sent. 2. Already mitigated (`g14/f7` part 2): The feedback also claimed that `Core::on_gap` setting
  `self.stdout.skipping = true` (runtime.rs:627-630) would silently discard the agent's first `initialize` response and
  wedge startup even if `AcpDriver::on_gap` ignored `Phase::NotStarted`. On current main, commit `5d78ce0a6` ("feat:
  clear a direct agent's conversation in the running agent (#5280)") updated `Lines::feed` (runtime.rs:219-241, called
  with `whole_json = true` for stdout at line 557) so the first line after a gap is retained whenever
  `is_whole_json_object(&line)` is true (R-2G0T3). Thus the agent's `initialize` JSON-RPC reply would NOT be discarded.
  (Not setting `stdout.skipping = true` when `NotStarted` is still cleaner, though no longer a wedge.) Not covered by
  any plan in plans/queue/, BUGS.md, or FILTER.md (permanent startup failure is not self-correcting). No spec rule
  explicitly states pre-`begin` gap handling in so many words, so needs_decision.
- Decision: Accepted Q1 per-item recommendation (`fix code`: The remaining bug is a one-line oversight in a match arm
  (treating "not started yet" the same as "handshake in flight"), and fixing it prevents noisy checkout preparation from
  permanently failing session launch.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, handle `Phase::NotStarted` as a no-op in
  `AcpDriver::on_gap` (`Phase::NotStarted | Phase::Failed { .. } => return`). Optionally in `Core::on_gap`
  (`runtime.rs`), avoid setting `self.stdout.skipping = true` and invoking `self.driver.on_gap` while
  `self.driver.phase() == DriverPhase::NotStarted` (still advancing offset, resetting stderr, and emitting `OutputGap`).
  Add unit tests in `acp/tests.rs` and `runtime/tests.rs` verifying that a gap before `begin()` emits `OutputGap` and
  still completes the `initialize` handshake normally. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-restart-carries-earlier-run-state.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) as narrowed on 2026-12-11 (after `acp-agent-ready-cue`, commit
  `9b2ddc5f8` #5287): - Routes 1 and 2 ARE fixed in the desktop app:
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:504-509` resets `self.exited = false`, `self.turn = None`, and
  `self.last_turn = None` upon replaying `RESTART_SEPARATOR`, and `Transcript::rebuild` (transcript.rs:288-289) restores
  `self.plan = snapshot.plan` and `self.meta = snapshot.meta` after replaying `snapshot.transcript`. - What remains
  confirmed on main: 1. Supervisor carried events: `DirectAgentHandle::carried_run()`
  (crates/farhelm-supervisor/src/direct_agent/runtime.rs:1861-1875) copies `core.transcript_events()`
  (runtime.rs:1360-1362) verbatim, and `restart_direct_session` (service/core/direct_agents.rs:1756-1778) captures it
  before stopping/closing the old run and appends `RESTART_SEPARATOR`. Thus the new run's `snapshot.transcript` still
  contains prior-run `Exited`, `SessionMetaUpdated`, `PlanUpdated`, and unclosed `ToolCallStarted` events verbatim
  (`SessionMetaUpdated` and `PlanUpdated` also consume transcript event/byte budget despite drawing no rows). Note that
  `restart-carried.blob` / `restart-carried.view.json` are permanent golden fixtures under R-AE47K, so older checkpoints
  will still contain carried `Exited`. 2. Route 3 (open tool calls draw as running above Restart separator): Confirmed
  in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:498-510,924-925,1075-1076`. Replaying `RESTART_SEPARATOR`
  does not close earlier `Item::Tool` rows with `outcome == None`, so tool calls that were in progress when a live
  Restart happened keep drawing with `Mark::Running` and status `"running"` above the separator indefinitely. Not
  covered by `plans/queue/permission-request-integrity.md` PR 09 (`trailing-approval-previous-run.md` only restricts
  live permission-detail lookup to the current run, without closing open tool rows or filtering carried events),
  BUGS.md, or FILTER.md. Bucket should be lowered from `high` to `other` now that the prompt-editor lockout and
  clobbered plan/metadata are fixed; only the stale "running" indicator on pre-Restart tool calls and stream cleanliness
  remain.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Fixing open tool calls to close on Restart and dropping
  redundant metadata/plan updates from the carried history is straightforward and keeps carried transcripts accurate,
  though discarding is also reasonable given the remaining impact is minor.) on the 2026-12-12 triage page (submission
  1). The maintainer requires an actual-complexity gate.
- Completion criteria: When building Restart's carried transcript (in `DirectAgentHandle::carried_run` /
  `restart_direct_session`, and/or on `RESTART_SEPARATOR` in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`),
  close any open tool calls from the previous run as `Cancelled` before the Restart separator and filter prior-run
  `SessionMetaUpdated` / `PlanUpdated` (and optionally `Exited`, while keeping desktop handling for older golden/pre-fix
  checkpoints under R-AE47K). Add regression tests for restarting a run with an open tool call. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-unavailable-link-serves-stale-state.md

- Outcome: `fix code`.
- Assessment: Both reviewer records (`g14/l2` and `g16/f12`) are confirmed on current main (04a8d5a6): - In
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1953-1975` (`run()`), neither `Ended::Unusable` nor
  `Ended::Lost` clears `state.core`, updates `status.core`, or replaces `state.viewers`; on `Ended::Unusable` the task
  parks in `wait_closed(&shared).await` permanently. - `DirectStatus::session_status()` (runtime.rs:1500-1533) checks
  `core.exit` and `core.error`, then matches `(&self.link, &self.core)` as `(Link::Gone, _)`, `(_, None)`, and
  `(_, Some(core))`—completely ignoring `Link::Unavailable`, `Link::Connecting`, and `Link::Closed` whenever `self.core`
  is `Some`. - Consequence 1 (missed `SessionsChanged` hints, `g14/l2` + `g16/f12`):
  `service::status::direct_evidence()` (status.rs:146-165) maps
  `(Link::Connecting | Link::Unavailable { .. } | Link::Closed, _)` to `TerminalEvidence::Unattributed` ->
  `SessionStatus::Unknown` (for non-terminal runs). However, `watch_direct_status`
  (service/core/direct_agents.rs:975-993) detects changes via `listed_status(&status)` (direct_agents.rs:506-514), which
  compares `status.session_status()`, `status.host_missing()`, `status.yolo_latched()`, and `core.conversation`. Across
  `Connected <-> Unavailable` (and `Connecting`), all four fields stay identical, so `hints.mark()` is never
  called—contradicting `service/CONTRACT.md` R-MQYER and leaving the helm/UI showing stale status until the 30s backstop
  poll. - Consequence 2 (stale attach & stuck viewers on permanent `Ended::Unusable`): `DirectAgentHandle::attach()`
  (runtime.rs:1765-1787) inspects `status.link` only in the `None =>` arm of `match &state.core`. Once a core was
  restored, `Ended::Unusable` leaves existing viewers attached forever with no events, every input gets
  `"the agent's host is not connected right now; try again shortly"` despite `stopped: Some(_)`, and new `attach()`
  calls succeed with the stale snapshot and dead channel instead of refusing as unavailable (contradicting R-ZE9PQ and
  R-N0Z5E). - Consequence 3 (`prompt_direct_agent`, dormant per R-JWP00): `service/core.rs:2352-2385` checks
  `handle.status().session_status()`, bypassing its `Unknown` refusal and falling through to `handle.input()`'s
  misleading `"try again shortly"` error even when permanently unusable. Not covered by plans/queue/, BUGS.md, or
  FILTER.md (permanent `Ended::Unusable` leaves viewers and attaches stuck indefinitely). Not clearly_settled because
  `Ended::Lost` deliberately retains `state.core` so re-adoption can run `core.warn_about_lost_input(&old)`
  (runtime.rs:2204-2206, R-650Q4), so choosing whether transient disconnects refuse new attaches / detach existing
  viewers (vs only permanent `Ended::Unusable` doing so) is a design choice.
- Decision: Accepted Q1 per-item recommendation (`fix code`: This is a clean, small supervisor fix that brings the
  runtime's status, change hints, and attach handling into alignment with its own availability rules and pairs naturally
  with fixing dead-host viewer detachment.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: (1) Update `DirectStatus::session_status()` in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs` to return `SessionStatus::Unknown` for
  `Link::Unavailable { .. } | Link::Connecting | Link::Closed` when no `exit` or `error` is recorded (matching
  `service/status.rs::direct_evidence`), so `watch_direct_status` / `listed_status` emits `SessionsChanged` hints across
  `Connected <-> Unavailable` transitions (R-MQYER) and `prompt_direct_agent` refuses as `Unknown`. (2) On
  `Ended::Unusable` in `run()`, clear `state.core` (and `status.core` as appropriate) and replace `state.viewers` so
  existing viewers detach and new `attach()` calls fail with `NotServing`. (3) In `DirectAgentHandle::attach()`, check
  `status.link` before serving `state.core` (while keeping `state.core` intact across transient `Ended::Lost` so
  `warn_about_lost_input` keeps working on reconnect). Add unit tests covering `DirectStatus::session_status()`,
  `listed_status()` transitions, and `attach()` / viewer detachment after `Ended::Unusable`. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-gone-host-leaves-viewers-stuck.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6). In
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1949-1952`, `run()` handles `Ended::Gone` with
  `set_link(&shared, Link::Gone); return;` without acquiring `shared.state.lock()`, clearing `state.core`, or replacing
  `state.viewers` (unlike `close_shared()` at runtime.rs:1986-1998 and `serve()` re-adoption at runtime.rs:2200-2201).
  Because `DirectAgentHandle` stays in `SessionEntry::direct` holding `Arc<Shared>`,
  `state.viewers: broadcast::Sender<DirectAgentOutput>` remains alive indefinitely. Consequently: 1. Any
  already-attached `DirectSender` (service/direct_stream.rs:138-155) stays blocked on `self.events.recv()` forever,
  never seeing `RecvError::Closed` and never detaching the viewer, so the viewer never re-attaches to receive
  `missing_agent_host` (service/handlers.rs:1803-1811). 2. Any viewer input hits `DirectAgentHandle::input()`
  (runtime.rs:1795-1799), which sees `link != Link::Connected` and returns
  `"the agent's host is not connected right now; try again shortly"` forever. 3. In `DirectAgentHandle::attach()`
  (runtime.rs:1765-1787), the `Link::Gone => "the agent's host is gone"` branch (line 1783) is only inside the `None =>`
  arm of `match &state.core`. If `Ended::Gone` fires between `handle_attach`'s `!handle.status().host_missing()` check
  (handlers.rs:1806) and `handle.attach()` (handlers.rs:1812), `attach()` returns `Ok` with the stale snapshot and dead
  channel instead of refusing (contradicting R-ZE9PQ). Note: `watch_direct_status` DOES see `host_missing()` flip to
  `true` and marks `SessionsChanged`, so the session list updates even while open viewers stay frozen. Not covered by
  plans/queue/, BUGS.md, or FILTER.md (frozen viewer state persists until manually closed/reopened). Needs maintainer
  decision rather than clearly_settled because R-05KGH / R-ZE9PQ do not literally name `Ended::Gone` viewer detachment,
  and there is a minor detail on whether `handle.attach()` should distinguish `Gone` (NotFound) from `Unavailable` and
  how it shares cleanup with `Ended::Unusable` (u_idx=15).
- Decision: Accepted Q1 per-item recommendation (`fix code`: Closing the viewer channel and clearing cached state on
  host death is a few lines matching how runtime shutdown already works, and immediately prevents permanently frozen
  session views.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: On `Ended::Gone` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs::run()`, lock
  `shared.state`, clear `state.core = None`, and replace `state.viewers = broadcast::channel(1).0` before returning (and
  check `link == Link::Gone` in `DirectAgentHandle::attach()` so concurrent attaches are refused cleanly rather than
  returning a stale snapshot). Add a runtime test attaching a viewer to a live host, killing/ending the host, and
  asserting the viewer's receiver observes `RecvError::Closed` and subsequent `handle.attach()` calls fail. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-unbounded-live-events-detach-viewers.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) across all parts of the finding (2 original records `g13/f6`,
  `g14/l4` plus 3 `/clear` follow-up records `queue/q23`, `clear/l32`, `clear/l33`): 1.
  `crates/farhelm-supervisor/src/direct_agent/transcript.rs:159-218` (`fit_event`) checks
  `encoded_len(&event) <= MAX_EVENT_BYTES` (128 KiB) and shrinks/splits only `AssistantTextDelta`, `ThoughtDelta`,
  `UserPrompt` (text only), `Notice`, and tool-call body text (`shrink_body`, lines 221-239). It falls through to
  `other => vec![other]` for `SessionMetaUpdated`, `PlanUpdated`, and `PermissionRequested`, and `shrink_body` never
  trims `locations` or `ToolBody::Diff.path`. 2. `crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2833`
  (`config_options`, `collect_choices`) permits up to `MAX_KEPT_LIST` (64) options × 64 choices (4,096 choices) with
  `id` <= 256 B and `name` <= `MAX_KEPT_LABEL` (1,024 B), plus 64 modes and 64 commands, with no total byte budget on
  `SessionMeta`. A single valid ACP message under `MAX_PARTIAL` (4 MiB) can produce a `SessionMetaUpdated` > 1 MiB.
  Likewise 64 `ToolLocation` paths + 64 `ToolBody::Diff` paths up to `DIRECT_AGENT_MAX_PATH_BYTES` (4 KiB, with
  `wire_path` only rejecting `\0`, so control chars can expand up to 6× in JSON) can exceed both 128 KiB and 1 MiB. 3.
  Live broadcast through `DirectSender::send` (`crates/farhelm-supervisor/src/service/direct_stream.rs:174-179`) calls
  `DirectAgentOutput::encode()` (`crates/farhelm-proto/src/direct_agent.rs:498-503`), which fails with
  `DirectAgentError::TooLarge` (> `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` = 1 MiB) and terminates every viewer attachment with
  `ForwarderEnd::StreamFailed`, including after `/clear` when carried settings confirm (`clear/l33`). 4.
  `transcript::snapshot()` (`transcript.rs:404-450`) progressively trims `state.meta` and `state.plan`, then iterates
  `transcript.events().rev()` and `break`s on the first event exceeding the remaining budget (`used + len > limit`), so
  an oversized `SessionMetaUpdated` or `ToolCall*` event hides all earlier transcript history, including `/clear`
  discard counts (`R-QHC43`, `queue/q23`) and the `R-650Q4` warning that discarded prompts may still run (`clear/l32`).
  5. `checkpoint::encode` (`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:264-291`) never sheds `body.driver`
  (which holds `AcpState.meta`), and `checkpoint::restore_events` (`checkpoint.rs:462-491`) silently drops any event
  whose `encoded_len(&part) > MAX_EVENT_BYTES` after `fit_event`. Partial plan overlap:
  `plans/queue/permission-request-integrity.md` PR 08 (`trailing-checkpoint-permission-details.md`) enforces encoded
  event limits on tool-call history events when checkpointing/restoring permission details, but does NOT address
  `SessionMetaUpdated`, `PlanUpdated`, live viewer disconnection on large metadata, or `/clear` discard counts and
  lost-discard warnings hidden behind oversized metadata. Unverified: whether any currently shipped ACP agent actually
  advertises > 1 MiB of options/choices in practice; however, Farhelm explicitly treats agent metadata size as untrusted
  and already trims `state.meta` in `snapshot()`.
- Decision: Accepted Q1 per-item recommendation (`fix code`: The snapshot path already invests in trimming huge agent
  settings lists, so leaving live events and transcript entries untrimmed breaks the same boundary in an inconsistent
  way and also lets large settings lists erase required conversation-clear notices. Bounding live events and snapshots
  together is a straightforward, contained supervisor fix.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Ensure every event emitted into a direct-agent transcript and broadcast live fits
  `MAX_EVENT_BYTES` (and `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` for `PermissionRequested`, consistent with `R-2G0T3` and
  `checkpoint::restore_events`): - Bound `SessionMetaUpdated` and `PlanUpdated` (using a bounded wire/display projection
  or byte cap that preserves carried-setting selection and avoids bloating unsheddable driver checkpoint state beyond
  `R-PS4ZX`). - Bound `ToolCall*` `locations` and `ToolBody::Diff` paths in `fit_event` (coordinating with
  `plans/queue/permission-request-integrity.md` PR 08 if landed first so pending permission details remain lossless). -
  Prevent oversized or redundant `SessionMetaUpdated` events in the transcript from crowding out `/clear` discard counts
  (`R-QHC43`) and lost-discard warnings (`R-650Q4`) in fresh snapshots. - Add regression tests in
  `crates/farhelm-supervisor/src/direct_agent/` covering large `configOptions` metadata live broadcast, post-`/clear`
  carried-setting confirmation, post-`/clear` snapshot retention of discard counts and warnings, large tool-call path
  lists, and `fit_event` outputs encoding cleanly under `DirectAgentOutput::encode()`. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-delete-cannot-signal-stopped-host.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6) for both bundled reviewer records (`g16/f6` and `g17/f6`): 1.
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1437-1485` (`Supervisor::end_agent_host`): - Connects
  with `AgentConnection::connect_with(socket, ClientDeadlines::default())`, checks
  `agent_host_tag_refusal(&info.tag, session_id)`, calls `connection.shutdown().await`, and on `Ok(())` immediately
  calls `self.remove_ended_socket(socket).await` and returns `Ok(())`. - `AgentConnection::shutdown()`
  (`crates/farhelm-supervisor/src/hosts/agent_client.rs:469-482`) returns `Ok(true)` on `Goodbye` and `Ok(false)` on EOF
  after flushing `Shutdown`; it does NOT wait for the agent host process to exit (contrary to `hosts::stop::shut_down` /
  `R-SCC4F`: "A `Goodbye` or a closed connection is not enough"). So Delete can remove launch records and the DB row
  while the agent host is still alive and holding its socket. - If `connect_with` returns
  `Err(ConnectError::Busy { peer } | ConnectError::Unavailable { peer, .. })` (e.g., a `SIGSTOP`-stopped or wedged agent
  host), or if `connection.shutdown().await` fails even after `agent_host_tag_refusal` proved session ownership (with
  `connection.peer()` available via `super::client::connect`), `end_agent_host` returns `Err(...)` with no fallback to
  verified process signaling (`terminate_verified` / `hosts::stop::signal`), even though `hosts::stop` already supports
  verified signaling for agent hosts (`crates/agent-host/CONTRACT.md` R-B3W16, `--socket <abs path>`). - Unlike terminal
  hosts (`crates/farhelm-supervisor/src/service/session_hosts.rs`, `host_launch.rs:774-860`), `DirectAgentRuntime`
  tracks no adopted `HostProcess`. 2. Spec contradiction in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: -
  `R-FYA95` summary (lines 92-93) promises "`Shutdown`, else the verified signal to the adopted process, never whatever
  now serves the socket" with no agent-host qualification; `R-FYA95` detail (lines 258-261) merely describes that an
  agent host has no adopted process and is never signalled, without declaring an accepted gap or rationale. - `R-JTD92`
  (summary lines 90-91, detail lines 237-244) promises unconditional Delete signals a recorded socket's known process
  without a sweep root, with no agent-host exception even in detail. - `R-1P2ZG` ("Undeletable until a person acts",
  lines 329-335) omits stopped/unresponsive agent hosts, and `CONTRACT/sessions-delete.md` `R-K3WPG` promises Delete
  removes the session in any state. 3. Plan check: `plans/queue/agent-run-cleanup.md` PR 03
  (`trailing-direct-agent-delete-skips-recorded-hosts.md`) explicitly states "Keep terminal-only signaling separate" and
  does not add verified signaling or exit confirmation for agent hosts.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Farhelm's standalone host-stop command already
  performs verified process signaling on agent hosts using the same socket argument check as terminal hosts, so reusing
  that mechanism plus waiting for real process exit closes both the permanently-undeletable bug and the premature-exit
  race cleanly while making the Delete rules consistent.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Align direct-agent host termination with terminal hosts and resolve the spec contradiction in
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: - Track the adopted `HostProcess` on the direct-agent
  runtime (from peer credentials / verified `--socket <path>` command line, matching terminal hosts). - In
  `Supervisor::end_agent_host` (and Delete's agent-host teardown), after sending `Shutdown` to a verified host, wait up
  to `END_WAIT` for the host process (or socket) to actually be gone before removing the socket file and reporting
  success (`R-SCC4F`). - Fall back to verified signaling (`terminate_verified` / `hosts::stop::signal`) when `Shutdown`
  fails or the proven host lingers, and on unconditional Delete when a recorded agent-host socket does not answer
  usefully (`R-JTD92`, `R-FYA95`), while continuing to refuse foreign or unreadable tags (`R-EEMBV`, `R-HADPJ`). -
  Update `R-FYA95` detail in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` to reflect verified signaling and
  exit confirmation for agent hosts, and add regression tests for a stopped (`SIGSTOP`) or lingering agent host on
  unconditional Delete. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) in crates/gui/farhelm-gui/src/direct_agent/view.rs. Trace
  DirectAgentView::deliver (view.rs:1082-1099) when self.sending holds Prompt #1 (stale: true, before_clear: false) and
  self.queued holds Prompt #2: (1) output(Snapshot) applies a snapshot where the agent is Ready/idle and Prompt #1 is
  absent from transcript.last_prompt() and transcript.held(); (2) replay_ended -> went_live (view.rs:1268-1270) ->
  settle_stale (view.rs:1197-1223) takes self.sending (setting it to None) and sets self.restore = Some(sending.text);
  (3) still inside the same deliver() call at view.rs:1096, self.flush() runs and checks self.can_send()
  (view.rs:1412-1421), which does not check self.restore.is_none() or pause on an unconfirmed prompt; (4) flush()
  (view.rs:1459-1481) immediately pops Prompt #2 and sends DirectAgentInput::SendPrompt via handle.input before the next
  frame even renders the restored Prompt #1 or UNSENT_TEXT notice. Violates CONTRACT/direct-agents.md R-ATSYP ("queue
  locally and are sent in order once it is ready or the turn ends") and undermines direct_agent/CONTRACT.md R-A70GF. Not
  covered by plans/queue/queued-prompt-delivery.md (whose 5 PRs address Escape retraction, Restart retargeting,
  session-switch unmount, slash-refusal notice preservation, and held Escape/Ctrl+C). Needs a product decision because
  R-A70GF and R-89Q4W do not specify what becomes of subsequent queued prompts when an earlier prompt is unconfirmed
  (pause queue until user acts vs drop dependent queue back with a warning vs reorder on resend).
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Running a dependent follow-up prompt after its
  prerequisite silently dropped breaks the core ordered-queue promise and could cause unwanted agent edits, and choosing
  between pausing or dropping the remaining queue needs an explicit rule.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Decide and specify in CONTRACT/direct-agents.md R-ATSYP,
  crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-A70GF, and INTERNALS.md R-89Q4W what happens to locally queued
  prompts behind an unconfirmed prompt settled as missing on reconnect (e.g., drop the dependent local queue with a
  clear notice, or pause auto-flushing until the user resolves/dismisses the unconfirmed prompt). Update
  DirectAgentView::settle_stale / can_send / flush so no later queued prompt is sent ahead of an unconfirmed
  predecessor, and add regression tests covering reconnect with a missing in-flight prompt plus queued follow-ups. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-unwritten-gap.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:1134-1164, Core::reconcile classifies an accepted-but-unwritten
  intent (start < input_accepted, end <= input_accepted, end > input_written, stdin open) as intent.inherited = true. In
  Core::on_gap (runtime.rs:636-641), unsent is built with .filter(|intent| !intent.sent && !intent.inherited), excluding
  inherited intents. Consequently, when an adoption Info proves both input_written <= intent.start and an existing
  journal gap ends at gap.to <= info.end (so no byte of the clear request had been written to stdin when the lost output
  occurred, per crates/agent-host/CONTRACT.md R-2EFTN and R-BEYC2), AcpDriver::on_gap (acp.rs:2407-2413) sees
  clear_request_unsent(unsent) == false, calls clear_cut_short, returns to Phase::Ready, sends held prompts to the old
  conversation, and later ignores the agent's session/new reply (acp.rs:1708-1713) even though the host remains
  committed to writing the original request. Direct-agent CONTRACT.md R-BWGME explicitly exempts a request "not yet
  handed to the agent, whose answer the lost output cannot have held", and R-650Q4 requires waiting on
  accepted-but-unwritten messages. Neither plans/queue/clear-and-restart.md nor any other queued plan covers this path.
  Live unacknowledged writes (before Info proves non-delivery) remain ambiguous and out of scope; runtime execution not
  run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: The host already reports the exact input and output
  positions needed at reconnect to prove the clear request had not reached the agent yet, so keeping the clear alive is
  a small, localized fix that avoids sending prompts to the wrong conversation.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Record the adoption Info watermarks (input_written and output end) when reconciling inherited
  intents so Core::on_gap treats an inherited clear request (OutboundKind::NewConversation or OutboundKind::ClearSetup)
  as unsent whenever adoption Info proves input_written <= intent.start and gap.to <= adoption_end (without resending
  the inherited message, per R-650Q4 and R-BWGME). Add regression tests covering adopted unwritten clear/setup requests
  with a pre-existing journal gap while keeping ambiguous live writes and post-Info gaps giving up as before. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-oversize-reply.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:242-244,256-259,555-569, stdout lines exceeding MAX_PARTIAL (4
  MiB, checkpoint.rs:85) are dropped and Core::on_output only emits a warning NoticeKind::Warning ("ignored a message
  from the agent longer than 4 MiB") without notifying the driver. When the dropped line was the agent's reply to a
  clear's session/new or setup step (Call::NewConversation, Call::SetMode/SetConfig with startup: true), AcpDriver stays
  in Phase::Clearing (acp.rs:1230,1301,2496) with that pending request in state.requests. Phase::Clearing maps to
  DriverPhase::Ready (session shows Idle), takes_prompt_now() requires Phase::Ready so all subsequent prompts queue
  indefinitely (acp.rs:1634,2266), and further /clear attempts hit new_conversation_refusal() ("a fresh conversation is
  already being started", acp.rs:1230), discarding held prompts without unblocking new conversations. Neither on_gap nor
  broken-stdin recovery triggers. R-BWGME (direct_agent/CONTRACT.md:543-548) specifies lost-output recovery by citing
  R-2G0T3 (journal gaps), not explicitly overlong dropped lines. No evidence real ACP clear replies approach 4 MiB; not
  covered by queued plans, BUGS.md, or FILTER.md (persists in checkpoints until Restart). Runtime execution not run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: A dropped protocol message is genuinely lost output, and
  routing it through the existing lost-output recovery path is a small fix that prevents a permanent silent wedge while
  keeping Guarded fail-closed.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: When Core::on_output drops an overlong stdout line while the driver is waiting on protocol
  output, route that loss through the driver's lost-output recovery (preserving Guarded fail-closed semantics under
  R-3CZP5 and message ordering) so an oversized reply to /clear (or startup/setup) cannot leave the session wedged in
  Phase::Clearing. Add regression tests for an oversized session/new and clear-setup reply. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-stale-click.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:762,823-826, row() builds each slash-menu OptionRow with an on_click
  closure capturing only entry and WeakEntity<DirectAgentView>, not the drawn attachment ID (view.attachment). In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:1082-1099,1181-1190,1253-1299, deliver() can process
  StreamState::Attached(new_attachment), Snapshot, and ReplayComplete in a single update batch, updating self.attachment
  and self.live = true before GPUI repaints. In vendor/gpui-pre/src/window.rs:6429-6463, dispatch_mouse_event dispatches
  against rendered_frame.mouse_listeners without flushing dirty views (unlike dispatch_key_event at :6510). A click
  completing on the still-rendered /clear row invokes run_slash_entry -> run_slash (view.rs:1991-2104), which reads the
  new live self.attachment and sends DirectAgentInput::NewConversation to the replacement attachment before its
  transcript is ever drawn. Neither plans/queue/slash-command-selection.md PR 07 (trailing-slash-release-undo.md, which
  checks same open menu and unchanged draft — neither of which changes on stream reattach) nor
  plans/queue/clear-and-restart.md removes this cause. R-DT3YT and R-2TZ5M (prompt/CONTRACT.md) and R-G9KB0
  (CONTRACT/helm-connection.md) favor acting on the shown target, while R-5NHH8 and R-XRNS6 accept some sub-second early
  input without explicitly addressing cross-attachment /clear retargeting. Runtime/GUI execution not run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Binding the click handler to the drawn connection is a
  tiny, clean change that prevents a click on the old transcript's menu from clearing a replacement conversation you
  have not seen yet.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Capture the drawn stream attachment ID (or equivalent rendered attachment identity) when
  constructing slash-menu row click handlers in crates/gui/farhelm-gui/src/direct_agent/slash.rs, and ignore the click
  in DirectAgentView::run_slash_entry if self.attachment has changed since the row was drawn. Add a GUI test verifying
  that a click on a rendered /clear row after a stream reattachment before redraw does not clear the replacement
  attachment, while an ordinary click on the same attachment still works. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-checkpoint-held-batch.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection, and only PARTIALLY overlapped by
  plans/queue/agent-launch-and-mode.md PR 04 (trailing-direct-agent-unbounded-intents-brick-checkpoint.md). Two
  interacting gaps exist: (1) AcpDriver::opened (acp.rs:893-898) stores result.session_id with no length check (up to
  MAX_PARTIAL = 4 MiB), unlike new_conversation_opened (acp.rs:1379) which validates
  self.adapter.accepts_conversation(&session_id); every outbound session/prompt, set_mode, set_config_option, and cancel
  embeds self.session_id() (acp.rs:1592-1596). (2) send_queued (acp.rs:1640-1646) drains all held prompts (up to 16) in
  one step for mid_turn_prompts agents, Core::on_input (runtime.rs:801-805) checks intent_bytes() only before driver
  execution, Core::apply appends all generated intents unchecked, and flush() checkpoints the entire batch via
  checkpoint::encode (12 MiB budget) before writing any intent; checkpoint::decode (checkpoint.rs:384,396-398) then
  rejects any single intent > MAX_INPUT (1 MiB) or aggregate intent_bytes > MAX_INTENT_BYTES + MAX_INPUT (3 MiB) as
  Unreadable::Bound, stranding the live host as Unknown on adoption (runtime.rs:2174-2179, R-HADPJ).
  Plans/queue/agent-launch-and-mode.md PR 04 covers enforcing R-PS4ZX's count and byte bounds across all producers
  including batches released from holds, which addresses gap (2), but does NOT mention bounding the opening session_id
  in opened() — leaving gap (1) uncovered (an opening session_id > 1 MiB would break even a single intent against
  MAX_INPUT, and a large ID inflates every request). Contradicts R-PS4ZX ("so no checkpoint records more than a later
  runtime can read"). No evidence any real agent uses huge conversation IDs; ordinary desktop serializes one prompt in
  flight unless an unsolicited user_message_chunk clears sending during cancel (view.rs:1126-1133). Runtime execution
  not run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Validating the conversation ID length when a session first
  opens is a tiny defensive check (matching what /clear already does) and closes the one half of this issue that the
  queued checkpoint-bounds plan does not cover.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: Bound the conversation ID accepted in AcpDriver::opened
  (crates/farhelm-supervisor/src/direct_agent/acp.rs) so an unbounded opening sessionId cannot inflate outbound messages
  past MAX_INPUT or break checkpoint decode bounds (keeping non-continuable runs working within a safe byte bound or
  failing startup cleanly past it), and verify with a regression test alongside PR 04 of
  plans/queue/agent-launch-and-mode.md that a batch of released held prompts with maximum-length conversation IDs always
  produces a readable checkpoint under R-PS4ZX. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file
  and its index entry.
- Execution: pending.

## trailing-slash-default-live.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:1508-1513, submit() resolves Enter via slash_shown_open() ->
  slash_shown() (view.rs:1943-1959), which rebuilds entries from live self.transcript.meta(). While
  self.slash.highlighted is None (the default after any edit, view.rs:1914), slash_shown() recomputes
  slash::default_highlight() (index 0 for commands when no built-in matches, or exact/active/0 for choices). An
  available_commands_update or config_option_update (crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,
  2074-2080) updates meta in place, so pressing Enter before the updated frame is presented (GPUI draws dirty frames
  before key dispatch without presenting, vendor/gpui-pre/src/window.rs:6509-6512) dispatches the newly substituted
  command via Entry::run (slash.rs:444) and consumes the draft and chips (view.rs:1584-1596). R-51AQN
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:310-312) states "The highlight is held by the row's identity,
  never its index: the agent changing its rows never moves it to another", and R-DT3YT/R-TS3VJ/R-2TZ5M
  (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-180) require controls to act on presented state, while
  R-5NHH8/R-XRNS6 (CONTRACT/helm-connection.md:83-90,321-341) allow sub-second early input outside named guards
  (R-YT23K). Not covered by plans/queue/slash-command-selection.md (PR 05 covers arrow navigation; PR 06 covers
  wheel-scrolled visibility of automatic highlights).
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Binding Enter on the default row to the row that was
  actually shown on screen prevents an agent metadata refresh from silently hijacking a prompt and its attached files,
  and aligns the default highlight with the existing row-identity rule; clarifying the spec settles the interaction with
  the general early-input allowance.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Clarify R-51AQN (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md) on how automatic default
  highlights bind to the presented row identity (and whether Enter refuses or ignores an unpresented replacement). Track
  the presented row identity via prompt::when_shown in DirectAgentView/Slash, refuse or ignore Enter when live metadata
  replaced that default before presentation, and add a regression test covering an available_commands_update
  reordering/replacing index 0 between presentation and Enter. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-reappearing-pick.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:1519-1535, pressing Enter on a withdrawn agent /clear sets
  self.clear_refusal = Some(PICK_GONE_TEXT). When SessionMetaUpdated re-advertises that command before the next Enter,
  GPUI's dispatch_key_event (vendor/gpui-pre/src/window.rs:6509-6512) draws the dirty frame before dispatching the key
  without presenting it. During render() (view.rs:3895-3902), self.clear_refusal is cleared because slash_shown_open()
  finds the re-advertised row in live self.transcript.meta(). submit() (view.rs:1508-1512) then dispatches Entry::run on
  the re-advertised agent /clear and sends it with attached chips (view.rs:1548-1596) before the screen ever showed the
  row again. R-51AQN (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:316-317) states "The refusal ends when the
  pick is shown again or the user edits, chooses another row or dismisses the menu", and R-TS3VJ
  (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:162-170) distinguishes shown (presented via prompt::when_shown) from
  drawn. Not covered by plans/queue/slash-command-selection.md or FILTER.md (sending a prompt + chips is not recoverable
  through ordinary use). Not clearly_settled because reading R-51AQN's "shown again" as requiring a when_shown
  presentation gate against R-5NHH8 is an interpretation of the rules rather than a direct mandate with no design
  choice.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Requiring the restored row to be presented on screen honors
  the existing rule that the refusal ends only once the pick is shown again, and is inexpensive if combined with
  presented-row tracking for the slash menu; discarding is a close alternative if treated standalone.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Gate retirement of PICK_GONE_TEXT and acceptance of a reappearing slash pick in
  crates/gui/farhelm-gui/src/direct_agent/view.rs on presentation (prompt::when_shown, R-TS3VJ) rather than draw alone,
  so Enter still refuses until a frame showing the restored row is presented on screen. Add a regression test delivering
  SessionMetaUpdated and Enter before frame presentation. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-slash-hover-target.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution.
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:703-707,812-826 draws SlashMenu as a Role::ListBox of OptionRow
  controls (Role::ListBoxOption). crates/gui/farhelm-gui/src/components/option_row.rs:33 explicitly states "Hover only
  paints: it never moves the selection, as in the old switcher", and option_row.rs:175,197-200,214-216 only changes
  background on hover and registers on_click without moving selection. Meanwhile direct_agent/view.rs:1508-1512
  dispatches Enter on self.slash.highlighted (moved only by arrows/Tab) or default index 0 (which is /clear on `/`).
  Spec tension: CONTRACT/keyboard-focus.md R-9GM3R says "A menu has one highlight, set by whichever moved last (pointer
  or keys), and Enter acts on it" (and R-ZQNZD says focus wording elsewhere yields to it), while
  CONTRACT/direct-agents.md R-QHC43 calls it a "non-focusing command menu", layers/CONTRACT.md R-X9JFN groups it with
  the launcher's floating lists, CONTRACT/keyboard-focus.md R-W4PPP distinguishes "pop-up suggestion lists and menus",
  and components/CONTRACT.md R-1A6DV describes OptionRow as driven by the owning field's Up/Down and Enter. Neither
  R-9GM3R nor R-51AQN explicitly states whether field-driven suggestion/command popovers are exempt from
  pointer-moves-highlight. Not covered by any plan or filter.
- Decision: Accepted Q1 per-item recommendation (`fix spec`: Field-driven autocomplete popups (like the quick switcher
  and launcher lists) deliberately keep Enter tied to keyboard navigation so a resting mouse cursor above the editor
  cannot unexpectedly redirect Enter to a different command; clarifying the menu rule in the spec removes the wording
  contradiction cleanly.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify CONTRACT/keyboard-focus.md (R-9GM3R) and
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-51AQN) to distinguish dropdown/context menus (where pointer
  movement moves the single highlight Enter acts on) from field-driven suggestion lists and the direct-agent
  slash-command picker (where pointer hover shades rows for clicking without moving the keyboard highlight). Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-startup-write-discarded.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection of crates/farhelm-supervisor/src/direct_agent/acp.rs,
  runtime.rs, and crates/agent-host/CONTRACT.md. AcpDriver::begin (acp.rs:2170-2192) enters Phase::Initializing and
  sends initialize as OutboundKind::Protocol. If the agent closes stdin while staying alive with stdout still open,
  agent-host discards the write and resolves InputAck::Discarded (and sets StdinState::Closed, R-2EFTN: "Once stdin
  breaks, every later byte is discarded"). Core::acknowledged (runtime.rs:1266-1271) / settle_inherited
  (runtime.rs:1183-1191) removes the intent and calls lost(intent.kind) (runtime.rs:1197-1209), emitting a warning
  notice ("Protocol message was not delivered: the agent stopped reading its input") and calling
  driver.on_undelivered(kind, &mut out). AcpDriver::on_undelivered (acp.rs:2479-2488) only settles Phase::Clearing
  (NewConversation | ClearSetup) and ignores OutboundKind::Protocol during Initializing | Opening | Configuring. With no
  exit or closed stdout, direct_agent_phase() (runtime.rs:1326-1333) stays DirectAgentPhase::Starting indefinitely, and
  the desktop view continues queueing prompts locally that can never be sent. Note: R-650Q4 explicitly requires the
  warning (which occurs) and only mandates ending a clear on broken stdin; R-N0Z5E / R-8SQ2T cover failed starts and
  closed stdout but do not explicitly specify broken stdin during startup. Also note the doc comment at acp.rs:2473-2478
  deliberately limits on_undelivered to Clearing, and adding a new OutboundKind variant would touch checkpoint format
  compatibility (R-AE47K), whereas failing startup on any discarded write during Initializing/Opening/Configuring (since
  R-2EFTN guarantees stdin stays permanently closed once any byte is discarded) avoids a checkpoint bump. Unverified
  whether any real agent closes stdin while keeping stdout open during startup.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Once the agent's input pipe breaks during startup, the
  handshake can never succeed, and transitioning startup to Failed on a discarded startup write is a tiny,
  self-contained fix that avoids leaving the user typing into a dead queue.) on the 2026-12-12 triage page (submission
  1). The maintainer requires an actual-complexity gate.
- Completion criteria: When a direct agent's startup phase (Initializing, Opening, or Configuring) receives an
  undelivered-write notification from the runtime (meaning the agent's stdin permanently closed per R-2EFTN), transition
  the driver to Failed with a clear error message so the session enters Error/Failed instead of remaining stuck in
  Starting and accepting unsendable queued prompts, without breaking checkpoint format compatibility (R-AE47K). Update
  R-650Q4 / R-N0Z5E if clarifying broken stdin during startup, and add a runtime/driver regression test with discarded
  initialization while stdout stays open. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-custom-agents-same-name-recents-indistinguishable.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. CustomAgent::validate and validate_saved
  (crates/farhelm-proto/src/custom_agents.rs:29-49) check only non-empty and presentation-safe characters for
  display_name, with no uniqueness check. recent_agent_words
  (crates/gui/farhelm-gui/src/launcher/view/search.rs:1245-1266) renders only the display name unless !term.is_empty()
  && id.contains(&term) && !name.raw().to_lowercase().contains(&term), so empty-field recent setups and name-matching
  search rows never show the registration ID visually. Meanwhile summary_without_wrapper
  (crates/gui/farhelm-gui/src/launcher/recents.rs:389-396) already appends " ({id})" whenever name.raw() != id, but only
  for hover help and screen-reader accessible names. Under R-Q6GC6 (CONTRACT/launcher-flow.md:272-277), pressing Enter
  on a highlighted recent row in the empty command field launches it immediately through the ordinary Launch path. No
  spec rule mandates or explicitly accepts omitting the ID on duplicate display names.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Appending the ID only when two custom agents share a
  display name is a tiny change, keeps unique names uncluttered, and prevents keyboard users from launching the wrong
  custom agent from the recent list.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In recent_agent_words (crates/gui/farhelm-gui/src/launcher/view/search.rs), display the custom
  agent ID beside the display name in visible recent-setup rows whenever another registered custom agent (or displayed
  recent setup) shares the same display name. Add a launcher test verifying two custom agents with the same display name
  are visually distinguishable in the empty-field recent column and search results. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-withdrawn-start-row-enter-silent.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view/search.rs:693-715
  (reflow_search), narrowing below command_pane_fits clears search_box.start_highlight = None and recaptures
  start_enter_frame with None (unshown). In search_enter (search.rs:326-345), when the shown frame does not match the
  current empty-field row (None), line 337 returns silently without calling refuse_stale_choice(None, window, cx) or
  notifying. This silent drop is pinned by assert_narrowing_drops_enter in
  crates/gui/farhelm-gui/src/launcher/search_view_tests.rs:1333-1349, which also confirms a second Enter then submits
  the draft without the template. Note: unlanded plans/queue/visible-control-actions.md PR 03
  (trailing-restart-template-enter.md) only extends this same silent check to Restart with and does not add the
  vanished-choice message, so it does not cover this finding. Spec tension: CONTRACT/launcher-composer.md R-WHFSN states
  "If an explicitly highlighted choice disappears before Enter, or a clicked row has already disappeared, the field
  shows 'That choice is no longer available; choose a current result', keeps the query and clears the highlight. That
  Enter applies no choice and launches nothing. The same rule applies to the empty field's recent setups and templates."
  Meanwhile crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-TS3VJ permits refusing an Enter aimed at an unpresented
  frame without mentioning a notice. Not clearly_settled because commit 0198cd145 deliberately implemented and tested
  the silent drop via when_shown, and R-WHFSN's fixed wording ("choose a current result") fits awkwardly when the side
  column is hidden in narrow mode.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Showing the existing vanished-choice notice matches the
  product rule as written and prevents a user from reflexively hitting Enter a second time thinking the key was
  missed—especially in Replace with, where a second Enter deletes the source session.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/launcher/view/search.rs (search_enter), when the previously shown
  empty-field frame had a highlighted start row (Some(_)) and narrowing or another update cleared it to None before
  Enter, call refuse_stale_choice(None, window, cx) to show R-WHFSN's vanished-choice notice instead of returning
  silently, while keeping the silent drop for plain unpresented frames with no withdrawn highlight. Update
  assert_narrowing_drops_enter in crates/gui/farhelm-gui/src/launcher/search_view_tests.rs to assert the refusal notice
  after the first Enter (and ensure Restart with gets the same behavior if combined with visible-control-actions PR 03).
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-permanent-yolo-saved-setting-unreported-after-close.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view.rs:1043-1059, changed() clears
  self.yolo = None and self.yolo_setting_saved = None on any draft edit. yolo_in_flight
  (crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:285-288) checks only
  self.yolo_inline(cx).is_some_and(|inline| inline.in_flight(cx)), so it returns false once changed() cleared self.yolo
  even while the host-setting write started by stop_asking_then_launch (yolo_question.rs:531-619) is still in flight.
  Consequently on_dismiss (view.rs:236-241) no longer returns Dismissal::Stay, so Escape or Close closes and drops the
  launcher entity. When the host-setting write completes with Outcome::Done/Accepted (yolo_question.rs:576-594), current
  is false and stale_permanent_answer(&answered, true, cx) (yolo_question.rs:356-387) calls launcher.update(...) on the
  dropped WeakEntity, silently doing nothing. Spec context: CONTRACT/launch-agent-options.md R-Y0FQK promises that once
  the host has saved the setting, the launcher says that the host now starts YOLO sessions without asking;
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-JGR7C says an inline question's owner keeps itself open while the
  attempt is unsettled so it cannot close under the running action. Not clearly_settled because there are two distinct
  valid designs (keep the launcher open until its host-setting write settles even after an edit, or allow closing and
  surface a window-level notice if the write succeeds).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Tracking the in-flight write separately from the retired
  question is a tiny fix that stays consistent with how the launcher already holds still during setting writes and
  guarantees the user always sees that the host setting changed.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: Track an in-flight permanent YOLO host-setting write on Launcher independently of self.yolo
  (e.g., an in-flight counter/flag cleared in the operations callback in
  crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs) so yolo_in_flight stays true until the write settles even
  after an edit clears self.yolo, keeping on_dismiss returning Dismissal::Stay per R-JGR7C so R-Y0FQK's saved-setting
  notice is always shown. Add a regression test extending the_launcher_holds_still_while_stop_asking_is_out in
  crates/gui/farhelm-gui/src/launcher/yolo_tests.rs to edit a field during the write, press Escape/Close (verifying the
  launcher stays open), then settle the write and assert the saved-setting notice appears. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-stale-yolo-answer-freezes-template-refusal.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:377-383,
  Owner::stale_permanent_answer (when setting_saved is false) reads launcher.refusal(cx) once and freezes the string in
  launcher.note = Some(Note::WakeRefusal(reason)). In render (crates/gui/farhelm-gui/src/launcher/view.rs:3028-3034),
  Some(Note::WakeRefusal) unconditionally overrides the live refusal alert (which otherwise recomputes from
  self.refusal(cx) every frame). close_save_panel in crates/gui/farhelm-gui/src/launcher/view/save.rs:95-104 clears
  self.save_panel without clearing self.note, and launcher.note is only cleared by changed() (view.rs:1054) or submit()
  (view.rs:1549). The same freezing affects all transient refusals in Launcher::refusal (view.rs:1294-1303:
  HOST_CHANGE_IN_FLIGHT, SOURCE_BUSY, TEMPLATE_PANEL_OPEN). Not covered by FILTER.md "Rare, self-correcting glitches"
  because the Save-as-template -> permanent answer -> Cancel sequence is fully deterministic via shipped controls (no
  narrow timing window). Not clearly_settled because R-Y0FQK does not specify live clearing vs frozen text and two fix
  shapes exist (reuse the live refusal alert via pressed/dedicated flag vs clear Note::WakeRefusal when transient
  blockers end).
- Decision: Accepted Q3 per-item recommendation (`fix code`: It is a tiny, low-risk fix that stops the UI from telling
  the user to cancel a template panel they just cancelled.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs (Owner::stale_permanent_answer),
  when launcher.refusal(cx) is Some, display the refusal through the launcher's live refusal path (e.g., setting
  launcher.pressed = true with no frozen Note::WakeRefusal) or clear the stored note when transient refusal conditions
  end, so closing Save as template or finishing a host/source operation immediately clears the stale refusal. Add a GUI
  test extending a_permanent_answer_with_save_as_template_open_shows_the_launch_refusal to click save-template-cancel
  and assert launcher-refusal disappears. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-settings-search-selection-reset-on-registration-push.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. SettingsDialog::render (crates/gui/farhelm-gui/src/settings.rs:1843)
  calls self.search.refresh_custom_catalog(cx) every frame. Search::refresh_custom_catalog
  (crates/gui/farhelm-gui/src/settings/search.rs:653-657) calls self.match_current_query(cx) whenever
  self.update_custom_entries(cx) (:660-694) reports any change in custom agent entries (comparing full Entry structs
  including display name, ID, and command) or when current_store is temporarily None. match_current_query (:709-727)
  unconditionally resets self.selected = 0 and self.scroll.scroll_to_item(0). Consequently, an external custom agent
  change resets the highlighted search result and scroll position even when the query matches no custom agents at all,
  and Enter (open_search_result, settings.rs:1206-1212) opens result 0. Not covered by FILTER.md "Rare, self-correcting
  glitches" because the lost selection does not self-correct on refresh. Relevant rules: R-2KR14
  (CONTRACT/settings-and-preferences.md), R-5NHH8 (CONTRACT/helm-connection.md).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Preserving the selected result by identity when the catalog
  refreshes is roughly ten lines of code and matches the existing intent of keeping open searches stable across
  redraws.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In Search::refresh_custom_catalog (crates/gui/farhelm-gui/src/settings/search.rs), preserve the
  selected entry's identity (section and id) across catalog updates when that entry still appears in the recomputed
  matches, avoiding an unnecessary scroll reset, and fall back to index 0 only if the selected entry disappeared. Add a
  regression test verifying an unrelated custom-agent update preserves the highlighted search result. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-close-question-discard-silent-noop.md

- Outcome: `fix code`.
- Assessment: Partly correct at 04a8d5a6. The silent-Discard behavior is still present in
  crates/gui/farhelm-gui/src/settings/editing.rs:967-977: the Discard alternative closes Settings only when every live
  edit is Dirty and permitted by an approval captured when the close question opened; otherwise it returns silently
  without closing Settings, showing a message, or switching to the changed page. By contrast, Save's advance_loop
  (editing.rs:693-698) calls reveal_save_failure(next.section()) for unpermitted drafts. However, one of the three
  example async triggers in the report—the Codex auth.json native file picker—was removed in commit 38a6c2c35 (#5218,
  noted in settings/credentials/editor.rs:5-6). The other two async triggers still exist on main: a custom agent catalog
  push removing a dirty custom agent flips removed in custom_agents.rs:216-218, changing Editor::edit_revision
  (:383-385); and an in-flight ntfy read answering can change stored.token_set, flipping token_will_clear() in
  NtfyAlerts::edit_revision (ntfy.rs:779-781). Relevant rule: R-7HPJ6 (CONTRACT/settings-and-preferences.md:376-381)
  requires changed drafts to stay in Settings for a fresh action, but does not specify silence.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Revealing the changed page on a declined Discard is a tiny
  change that makes Discard consistent with Save and removes a confusing silent no-op.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In the Settings close question's Discard handler
  (crates/gui/farhelm-gui/src/settings/editing.rs), when an edit is no longer permitted by the captured approvals,
  reveal the first unpermitted draft's section (matching Save's advance_loop behavior) so the user sees which page
  changed instead of a silent no-op; optionally show a brief notice if appropriate. Add a regression test using one of
  the still-live async routes (e.g. a custom agent deleted externally while the close question is open). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-close-save-closes-over-inline-delete-question.md

- Outcome: `fix spec+code`.
- Assessment: Partly correct at 04a8d5a6. The primary defect is confirmed: finish_close
  (crates/gui/farhelm-gui/src/settings/editing.rs:866-872) checks only !layers::has_interactive_child(layer, window,
  cx), and layers::has_interactive_child (crates/gui/farhelm-gui/src/layers.rs:1825-1833) inspects only LayerStack
  children. The leftover Tensorlake sandbox Delete question (settings/tensorlake_sandboxes.rs:345) and leftover Podman
  container Delete question (settings/containers.rs:312) both use prompt::ask_inline, which is explicitly not a layer
  (R-4F46F, prompt/CONTRACT.md:270-279), and neither checks save_loop while Settings remains interactive during a
  pending close-Save. Thus when the close-Save completes, finish_close dismisses an open inline leftover Delete question
  unanswered (and if Delete was already confirmed and is in flight, closing Settings drops its in-dialog error line;
  reopening reloads leftovers). Two secondary items in the report do not hold on main: (1) the Codex login editor's
  native file chooser was removed in 38a6c2c35 (#5218), and (2) the recipe editor's inline Delete confirmation
  (settings/recipes/editor/leaving.rs:245) is explicitly excluded from holding Settings open by R-T2QB1
  (CONTRACT/settings-and-preferences.md:391-399). R-56SP9 (:383-389) currently names only "a dialog or menu opened from
  Settings", so extending it to inline leftover questions requires a spec+code update.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: The existing rule was added specifically so a newer
  confirmation is not swept away by an older closing save, and checking the two leftover lists' inline confirmations is
  a small extension that keeps the behavior consistent.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Update R-56SP9 in CONTRACT/settings-and-preferences.md to state that an open inline Delete
  confirmation (or pending leftover delete) in the Tensorlake or Containers leftover lists also keeps Settings open when
  a closing save finishes, while preserving R-T2QB1's exclusion for a form's own footer Delete confirmation. Update
  SettingsDialog::finish_close (crates/gui/farhelm-gui/src/settings/editing.rs) to check those inline questions/deletes
  and add a regression test. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-agent-docs-trust-scope-installed-hosts.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). All five per-agent docs pages still scope the trust switches to "installed
  hosts": website/src/content/docs/docs/agents/codex.md:35, muse.md:42-43, pi.md:14-15, antigravity.md:22, and
  claude.md:17. Meanwhile website/src/content/docs/docs/using/start-a-session.mdx:402 lists "installed hosts and hosts
  you create with **Add host**" as separate groups; CONTRACT/launch-agent-options.md R-DAWVX states "Local hosts, SSH
  hosts and persistent hosts created with Add host follow Settings for workspace trust";
  crates/farhelm-helm/src/workspace_trust.rs:31-37 routes all non-session-owned hosts to HostSettings; and
  crates/gui/farhelm-gui/src/settings/agent_trust.rs:60 (`TRUST_LAUNCHES`) uses the updated wording in the app itself.
- Decision: Accepted Q5 per-item recommendation (`fix code`: Small, straightforward docs edit across five short pages
  that aligns the per-agent guides with the Start a session guide and in-app Settings text.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this
  plan at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the workspace-trust wording on
  website/src/content/docs/docs/agents/{codex,muse,pi,antigravity,claude}.md so they match R-DAWVX, Settings → Agents,
  and start-a-session.mdx (stating that the switches apply on local hosts, SSH hosts, and persistent hosts created with
  Add host, or linking clearly to the Workspace trust scope definition). If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-antigravity-initial-prompt-after-custom-double-dash.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) for argv placement and absence of refusal; agy's runtime handling
  of `--prompt-interactive=` after `--` is inferred from CLI convention and Farhelm's own custom_positional_tail_len
  premise rather than executed here. In crates/farhelm-helm/src/launches.rs:624-649 and 976-984, compile inserts
  workspace_trust_arguments and resume_arguments before custom_positional_tail_len for LaunchHarness::Antigravity (TUI),
  leaving FARHELM_ARGS_PLACEHOLDER at the end. In crates/farhelm-supervisor/src/service/core.rs:15391-15397, the
  supervisor appends harness.initial_prompt_arguments(text) after placeholder expansion;
  crates/farhelm-proto/src/launch.rs:392 returns vec![format!("--prompt-interactive={prompt}")] for
  LaunchHarness::Antigravity. Nothing refuses the combination in SessionLaunch::validate_initial_prompt
  (crates/farhelm-proto/src/session_launch.rs:290-310). Note: Antigravity (ACP) is unaffected because it does not
  support Custom permission flags and sends its initial prompt over the protocol (R-X38P6, R-JE2Q9). Spec tension:
  CONTRACT/harness-antigravity.md R-Q3RE3 promises "Antigravity (TUI) initial prompts work for both fresh and named
  starts", while R-DN4FH says "the supervisor appends one attached `--prompt-interactive=<prompt>` argument". Not
  covered by FILTER.md "Rare edge cases in harnesses without first-class support" because losing/misdelivering the
  user's initial prompt is outside that filter's enumerated consequence list (and FILTER.md requires not matching when
  unclear).
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; Passing both a bare
  double-dash inside Custom permission flags and a separate initial prompt on Antigravity (TUI) is a very narrow edge
  case on a non-first-class harness (and Antigravity (ACP) does not have this problem). Unless you expect users to rely
  on that combination, discarding saves cross-layer plumbing.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-hook-log-parser-drops-identity-pair.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm/src/hook.rs:422-458, run_inner emits
  `Outcome::detail("bad-payload", reason).about(&report.conversation, &report.source)` for sub-agent refusals
  (`subagent-report`, `agent-id-not-a-string`) and finish_report emits
  `Outcome::detail("write-failed", error.to_string()).about(&report.conversation, &report.source)...`; hook.rs:142
  explicitly documents `write-failed No such file or directory (os error 2) conv-1 -`. In
  crates/farhelm-supervisor/src/hook_report.rs:585-602, parse_log_line matches only "acked", "refused" (with unreadable
  special case), and "written" | "refused"; both "write-failed" and "bad-payload" fall into `_ => (None, payload)`,
  leaving `about` as None and putting `<conversation> <source>` inside `detail`. In
  crates/farhelm/tests/e2e/hook_identity.rs:2598, antigravity_hook_writes_json_on_early_exit_and_write_failure calls
  `assert_sole_hook_log_outcome(state.path(), "sess-blocked", "write-failed", None, None)`, asserting `about == None`
  for a line that carries `conv-x -`. No module spec rule defines parse_log_line; R-NVQND / R-86WE2 / R-3ZGTQ govern
  hook reporting behavior itself. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Fixing the parser and tightening the one test assertion is
  a small, clean change that keeps the structured reader aligned with the documented log format and prevents future
  tests from trusting a wrong result.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update parse_log_line in crates/farhelm-supervisor/src/hook_report.rs to split the trailing
  `<conversation> <source>` identity pair for `write-failed` lines and for `bad-payload` lines carrying a sub-agent
  refusal identity pair (without misparsing single-word or `no-reader:` bad-payload lines that have no identity pair).
  Add unit tests in hook_report.rs covering both shapes, and update
  antigravity_hook_writes_json_on_early_exit_and_write_failure in crates/farhelm/tests/e2e/hook_identity.rs to assert
  the reported identity on the `sess-blocked` `write-failed` line. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-screen-fixture-publication-unrecoverable-after-upgrade.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In scripts/capture-agent-screens.py:927-935, capture_harness computes
  `version = harness_version(version_argv)` and `target = FIXTURES_ROOT / name / version`, and only calls
  recover_fixture_publication(target); publish_fixture_pairs (lines 866-874) likewise only recovers `target`. Nothing
  else invokes recover_fixture_publication, and parse_args (lines 989-1004) provides no recovery flag or version
  override. Meanwhile, load_version_fixtures in crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs:121-140
  scans every version directory under the harness and panics if `.capture-publish` exists, printing "fixture publication
  is unfinished in <dir>. Run the capture tool again to recover it". docs/agent-screen-fixtures.md:45-48 says "rerun
  capture for the same installed version", which is prose rather than a spec acceptance. docs/harness-drift-tests.md:5
  and scripts/harness_upgrades.py confirm upgrades of claude and codex are routine. scripts/INTERNALS.md (R-Z9TZJ) has
  no rule accepting this gap. No runtime checks were executed.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Scanning every existing version directory for a leftover
  journal before capturing is a small, clean improvement in the capture script that makes the fixture test's recovery
  advice true even after routine agent upgrades.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: Update scripts/capture-agent-screens.py so capture_harness (and/or a dedicated --recover mode)
  scans all existing version directories under FIXTURES_ROOT/<harness> for an unfinished `.capture-publish` journal and
  runs recover_fixture_publication under each directory's version lock before capturing. Add a unit test verifying
  recovery of version A's journal when the installed harness reports version B, and update docs/agent-screen-fixtures.md
  (and the panic message in crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs if appropriate). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-pinned-uninstall-test-cannot-tell-pins.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/provisioning.rs:8049-8260,
  tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift creates `relocated` with
  `relocated.same_peer(&original)` and `relocated != original` (differing only in `control_dir`) and sets
  `confirmed = relocated` for `change == "none"`. Lines 8231-8237 assert that every line of `confirmed.options()`
  appears in the sign-in receipt (`ssh-options`). However, TailscaleSshAccess::options() in
  crates/farhelm-helm/src/ssh/tailscale.rs:167-183 returns only HostName, HostKeyAlias, UserKnownHostsFile, static
  options, and ProxyCommand — it omits control_dir and ControlPath. Thus `confirmed.options() == original.options()`, so
  the setup-master check cannot distinguish the confirmation pin from the planning pin. (The backend-step check at line
  8257 uses `SshAccess` PartialEq, which includes control_dir, and SetupSignIn::establish_for_run in
  crates/farhelm-helm/src/provisioning/setup_sign_in.rs:510-527 correctly uses transport.prepared_access().) Governs
  R-HG9BC and R-HMDVC (both cite this test in enforced_by). No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The test already goes to the trouble of creating a
  relocated pin specifically to distinguish the confirmation setup connection from the planning one; adding one
  assertion on the recorded socket path finishes what the test already set out to check at negligible cost.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Strengthen tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift in
  crates/farhelm-helm/src/provisioning.rs so that for the accepted (`change == "none"`) case it also asserts that the
  sign-in fixture's recorded SSH arguments contain the ControlPath / `-S` socket under `confirmed`'s control directory
  (`confirmed_access.control_socket(root.path(), SharedConnection::Provisioning)`), distinguishing the confirmation pin
  from `original`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-recipe-launch-combined-budget-checked-after-billing.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6). `CreateReq::prepare_sandbox_launch`
  (`crates/farhelm-helm/src/sessions.rs:1197-1279`) checks only
  `title.len() > farhelm_proto::text::MAX_SESSION_TITLE_BYTES` (64 KiB, lines 1218-1222) and
  `launch.validate_initial_prompt` (lines 1267-1269), with no combined 64 KiB budget check. Meanwhile, the supervisor
  (`crates/farhelm-supervisor/src/service/handlers.rs:393-414`) enforces `CREATE_FIELD_CAP` (64 KiB, line 86) across the
  sum of `parent + cwd + create_launch_field_bytes(&mode) + named_start + prompt + checkout_bytes + title` per
  `CONTRACT/session-creation.md` R-34SJ0 ("A create's text (directory, commands, title and the rest of the launch) must
  fit in 64 KiB together"). Both `/api/environment-sessions` (`crates/farhelm-helm/src/lib.rs:602`, no custom
  `DefaultBodyLimit`, calling `provisioning/tensorlake_add.rs:359`) and agent-requested environment launches
  (`crates/farhelm-helm/src/agent_requests.rs:4807`, before the approval card, reachable when template merging or
  compiled launch pushes the total past 64 KiB despite the asking supervisor's 64 KiB `edits` cap) call only
  `prepare_sandbox_launch`, then register and allocate/bill the sandbox or container before the new host's supervisor
  rejects session creation and tears it down. No module spec rule explicitly requires helm-side enforcement of the
  combined 64 KiB cap before allocation, so this is not `clearly_settled`. Not covered by `BUGS.md`,
  `review_feedback_queue/FILTER.md`, `TODO.md` Planned, or `plans/queue/`.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The helm already does pre-billing validation for individual
  fields; sharing the supervisor's combined byte calculation is small, avoids drift between helm and supervisor, and
  prevents wasting a billed sandbox or showing an unfulfillable approval card.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Share the supervisor's combined 64 KiB create-field byte calculation in `farhelm-proto` and run
  it inside `CreateReq::prepare_sandbox_launch` (`crates/farhelm-helm/src/sessions.rs`) covering `cwd` (`"~"`), compiled
  launch, prompt, named start, checkout fields, and title, so both REST and agent-requested environment launches refuse
  before host registration, billing, or approval cards. Add regression tests for combined >64 KiB inputs on both paths
  and remove `review_feedback_queue/trailing-recipe-launch-combined-budget-checked-after-billing.md` and its index
  entry. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain
  the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-agent-clone-log-comment-cites-removed-note.md

- Outcome: `discard`.
- Assessment: Confirmed on 04a8d5a6. At crates/farhelm-helm/src/agent_requests.rs:4301-4308, the clone audit info! call
  still says ``// See \``create_for_agent\`'s own note on why both logged values are safe.``and logs``asking =
  asking_session``and``source =
  request.source_session_id.as_str()``directly, while commit 443eac14b0 (#5032, closing archived outcome``helm-agent-create-dispatch-logs-asking-session-unescaped.md``) removed that note from ``dispatch_agent_create``(now lines 3240-3247) and changed it to``escape_for_log(asking_session).as_str()``. All 8 other audit info! sites in ``agent_requests.rs`` (``:1579``, ``:2560``, ``:3242``, ``:3564``, ``:3636``, ``:3799``, ``:3885``, ``:4865``) use ``escape_for_log``. Both binaries (``crates/farhelm/src/main.rs:3002-3011``, ``crates/farhelm-desktop/src/lib.rs:479-487``) configure ``tracing_subscriber``0.3.23's default fmt formatter, whose``DefaultVisitor::record_str`` (``tracing-subscriber-0.3.23/src/fmt/format/mod.rs:1264-1274,
  1332-1338``) formats non-``message`` ``&str``fields via``Debug`` (``char::escape_debug``), escaping controls and Unicode format/separator characters. ``INTERNALS.md``R-RJVZX explicitly accepts safe escaping by the configured formatter and says not to add duplicate escaping where the logger already provides it. (Note: runtime equivalence between``char::escape_debug``and every entry in``farhelm_proto::text::is_presentation_unsafe``, such as ``Lo`
  Hangul fillers, was not checked by running code.)
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; This has zero
  user-visible effect and no security risk. Fixing just the comment leaves the create-versus-clone style mismatch
  behind, while making all call sites consistent pulls in opposite directions between matching the local escaping helper
  and following the logging rule's preference against duplicate escaping. Dropping it avoids churn for a minor internal
  comment issue; if you prefer to stop future reviewers from tripping on the broken reference, a tiny comment-only or
  consistency fix is also straightforward.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-permanent-yolo-answer-suspended-host-silent-close.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). When a resumable sandbox or container host suspends while the YOLO
  confirmation is open, the question stays open. Clicking "Start, and don't ask again on this host" runs
  stop_asking_then_launch (crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:531-543), which first calls
  (owner.current)(&ask, &attempt, cx). In launcher_owner (yolo_question.rs:427-445), current requires
  ask.request.is_some() && launcher.request(false, source, cx).as_ref() == ask.request.as_deref(). Launcher::request
  builds bodies via LaunchDraft::create_body/restart_body/replace_body, which call connected_host
  (crates/gui/farhelm-gui/src/launcher/request.rs:491-495, 675), requiring HostStateView::Connected. While the host is
  Suspended, connected_host returns None, so ask.request is None and current returns false. stop_asking_then_launch then
  calls attempt.succeeded(cx) (closing the YOLO question) and owner.stale_permanent_answer(&ask, false, cx). In
  stale_permanent_answer (yolo_question.rs:371-383), matches_yolo_target is true and launcher.refusal(cx) is None
  because host_refusal (request.rs:465-488) allows a host where can_wake(host) is true. It therefore falls through to
  the else branch and shows "Not launched. The launch changed. Review the current setup and launch again." without
  writing the host setting or waking the host. Meanwhile, the one-time answer ("Start YOLO session anyway") skips
  owner.current and wakes the host and launches. Spec context: CONTRACT/launch-agent-options.md R-M95NG only explicitly
  grants wake carry-over to the one-time answer ("A verified installation can keep it through a wake or reconnect to
  that same installation"), R-W3WBW describes "Stop asking" saving the setting and retrying, and R-Y0FQK requires giving
  the reason the launch cannot go ahead—not falsely claiming the launch changed.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Because the "start YOLO without asking" setting is
  stored on the helm and does not need the host to be connected, letting the permanent answer save the setting and wake
  the host—just like the one-time answer beside it—is the most natural behavior for users and eliminates the false error
  message.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Decide whether "Start, and don't ask again on this host" should work across a suspended verified
  host (write the helm-side host setting, then wake and launch via the same path as the one-time answer, updating
  CONTRACT/launch-agent-options.md R-M95NG) OR stay unavailable while suspended with an accurate explanation (keeping
  the confirmation open or disabling/explaining that the host is suspended instead of closing with "The launch
  changed"). Add a GUI test alongside wake_tests.rs::answer_yolo_during_suspension covering the permanent answer while
  suspended. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-quick-switcher-hint-strip-screen-reader-fragments.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. header_hints
  (crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1295-1337) builds div().id("quick-switcher-hints") with no
  Role and no aria_label; its children are separate key_chip/div fragments plus an unnamed
  command_glyph(Icon::BoltFilled, ...) SVG in Mode::Templates. Immediately below, footer_hints
  (quick_switcher.rs:1340-1367) uses .role(Role::Label).aria_label(format!("Up and Down to move, Enter to {enter},
  Escape to close")). Grep of crates/gui/farhelm-gui/src/session_list/ confirms no test asserts the role or accessible
  label of either quick-switcher-hints or quick-switcher-footer-keys (tests only check absence of quick-switcher-hints
  when a query is non-empty). Relevant rule: R-R6TZG (CONTRACT/keyboard-focus.md:161-169, covering consent, warning, and
  status text). Actual screen-reader voicing was not observed.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The footer hint strip in the very same dialog already uses
  this exact pattern, and applying it to the header hint strip—which teaches the hidden template-search and new-session
  commands—takes only a few lines plus a test.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Add Role::Label and a clear single-sentence aria_label for each mode (Sessions and Templates) to
  header_hints (quick-switcher-hints) in crates/gui/farhelm-gui/src/session_list/quick_switcher.rs, matching
  footer_hints, and add regression assertions checking the accessible labels of both quick-switcher-hints and
  quick-switcher-footer-keys. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-rename-dialog-no-escaped-title-view.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed from source at 04a8d5a6. crates/gui/farhelm-gui/src/session_list/rename.rs:540-650 renders only
  the raw-seeded TextInput ("rename-title"), session_context (agent, host, directory, status—no title), and
  unavailability/refusal notices; no escaped rendering of the current title appears anywhere in the dialog. Neither
  Farhelm nor GPUI Kit's text input escapes invisible/bidi characters in the editing field. Spec tension: R-07RYQ
  (CONTRACT/security.md:380-395) requires host-supplied text to be escaped "wherever the text appears" (with raw PTY
  output as the only listed exception, and R-C4JRZ in CONTRACT/session-creation.md showing comparable protection for
  invisible characters in template prompts), while R-3K9DF (crates/gui/farhelm-gui/src/components/CONTRACT.md:160-179)
  states host text yields its raw value for editing and operations (with only the direct-agent composer slash-command
  exception), and R-HT9A2 (CONTRACT/sessions-lifecycle.md:234-240) describes the current Rename layout without a
  separate current-title line. Platform font shaping of specific invisible/bidi code points was not observed live.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Showing an escaped current-title line only when the
  title actually contains invisible or directional characters preserves the clean layout for ordinary titles while
  honoring the rule that hidden host-supplied characters never go unseen.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Restore an escaped view of the current title in the Rename dialog
  (crates/gui/farhelm-gui/src/session_list/rename.rs) whenever escaping changes it (so ordinary titles stay uncluttered
  while titles carrying invisible or direction-changing characters stay visibly disclosed), update R-HT9A2
  (CONTRACT/sessions-lifecycle.md) to reflect that conditional escaped line, and add a regression test with a title
  containing U+200B / U+202E. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-welcome-dialog-advertises-inert-cmd-n.md

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. WelcomeContent::render_at
  (crates/gui/farhelm-gui/src/welcome/content.rs:65-95) unconditionally draws NEW_SESSION_SHORTCUT_NAME ("⌘N" on macOS)
  as a key chip on the "Start a session" button for both the empty main pane (dialog == None) and the Welcome modal
  dialog (dialog == Some(...)). Pressing Cmd+N invokes NewSession -> session_list::open_new ->
  launcher::entry::open_with (crates/gui/farhelm-gui/src/launcher/entry.rs:139), which returns false whenever
  layers::focus_layer_open(window, cx) is true—always true while Welcome is open. R-Y8HCE
  (CONTRACT/feedback-announcements-help.md:166-175) explicitly states "Global chords stay inactive while it is open." It
  does not state whether the button's ⌘N chip should appear inside the dialog.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Other dialogs in the app use key badges on buttons to show
  keys that actually activate that button inside the dialog; hiding the inert ⌘N badge when rendered as a modal is a
  trivial fix that avoids teaching a non-working shortcut.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: In WelcomeContent::render_at (crates/gui/farhelm-gui/src/welcome/content.rs), omit the ⌘N key
  chip when rendering inside the Welcome dialog (dialog.is_some())—or replace it with the Return key chip if
  preferred—so the dialog does not advertise an inactive global shortcut. Keep the ⌘N chip in the empty main pane and
  add a test verifying the Welcome dialog does not show the inactive shortcut chip. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-stop-and-suspend-promises-closing-absent-tabs.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/environment.rs:402-411,
  stop_target maps (shows_agent_ended = false, _) to StopTarget::Program(program) regardless of
  row.info.tabs.is_empty(). All four text sites then unconditionally mention closing terminal tabs:
  ProviderUi::suspend_question (crates/gui/farhelm-gui/src/environment_ui.rs:887-890), suspend_cancel (:918-921),
  suspend_action (:936-939), and the row menu item description (crates/gui/farhelm-gui/src/session_list/menu.rs:1476).
  Meanwhile stop::guard (crates/gui/farhelm-gui/src/session_list/stop.rs:66-71) accurately sets refuse_if_tabs_open:
  row.info.tabs.is_empty(), so the supervisor refuses if a tab opens meanwhile; only the UI wording overstates. Plain
  Stop already distinguishes the no-tabs case in stop::consequence (stop.rs:124). Relevant rules:
  CONTRACT/destructive-consent.md R-T55JR and R-9BG71, CONTRACT/environments-sandbox-sessions.md R-JNWNQ,
  CONTRACT/environments-containers.md R-BNK7N and R-D683N.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The fix is tiny and brings Stop and suspend into alignment
  with plain Stop and the already-fixed ended-session cases, so the prompt accurately matches what the user sees and
  authorizes.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Split StopTarget::Program (or carry a has_tabs flag) in
  crates/gui/farhelm-gui/src/environment_ui.rs and session_list/environment.rs so a running sandbox or container session
  with no open terminal tabs omits tab wording in the row menu description, hover help, Stop and suspend confirmation
  text, and Cancel help (matching stop::consequence). Update the StopTarget::Program doc comment and add GUI test
  coverage for a running environment session with no tabs. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-template-editor-controls-edit-live-editor.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/templates/editor.rs:1575-1596, on_editor and
  with_editor apply their mutation closure directly to dialog.editor.as_mut() without checking whether dialog.editor is
  still the editor instance whose frame drew the control. By contrast, footer() (editor.rs:1278-1329) captures
  name_focus = self.name_focus(cx) and checks dialog.is_open_editor(name, cx) on Save and Duplicate. Every non-footer
  editor control still routes through on_editor/with_editor: Replace name (editor.rs:1079), + Add field toggle
  (editor.rs:1193), add-field items (editor.rs:1219), and all row controls in
  crates/gui/farhelm-gui/src/templates/editor/rows.rs (launch-kind switch, field remove, agent select, radio/select
  choices including permissions, model suggestions, placement/host/destination/session-name controls). Not covered by
  plans/queue/visible-control-actions.md PR 04 (trailing-template-delete-after-save.md), which only guards Delete after
  Save. Not covered by FILTER.md "Races a person would have to win inside a sub-second window" because the stray draft
  edit is not automatically replaced on refresh/prompt—it remains in the newly opened template's unsaved draft until
  discarded or saved. Not clearly_settled because R-DT3YT literally scopes to controls that ask a question or send a
  request, whereas these controls edit a local unsaved draft.
- Decision: Accepted Q3 per-item recommendation (`fix code`: All field controls already go through two small shared
  helpers in the same file as Save and Duplicate, so adding the exact same editor-identity check there fixes every
  control in one tiny, low-risk change.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Capture the drawn editor's identity (the name field's focus handle, matching footer()'s
  TemplatesDialog::is_open_editor check) in on_editor and with_editor in crates/gui/farhelm-gui/src/templates/editor.rs
  so every non-footer editor control ignores clicks once another editor has replaced it. Add regression coverage in
  crates/gui/farhelm-gui/src/templates/leave_tests.rs using click_before_redraw on a list row followed by a press on a
  field control (add/remove/radio) to verify the newly opened template's draft is unchanged. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-records-tool-git-version-floor.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via code inspection and installed Git release notes; 2 of 2 merged sub-items
  confirmed in source/Git docs, host Git versions unverified. (1) xtask/src/records/backup.rs:97-128 runs
  `git fetch --porcelain --no-tags --no-write-fetch-head ...`; /usr/share/doc/git/RelNotes/2.41.0.txt:113-114 confirms
  `git fetch --porcelain` was added in Git 2.41. On older Git (e.g. Apple CLT Git 2.39, Debian 12 Git 2.39), git rejects
  `--porcelain` with a usage error and backup.rs:114-124 misclassifies it as Cause::Fetch ("could not fetch from the
  records repo"). (2) xtask/src/records/git.rs:45-70 (`child_env`) passes `http.extraHeader` and isolation settings via
  `GIT_CONFIG_COUNT`/`GIT_CONFIG_KEY_<i>`/`GIT_CONFIG_VALUE_<i>` (Git 2.31, RelNotes/2.31.0.txt:127-130) and
  `GIT_CONFIG_GLOBAL=/dev/null` (Git 2.32, RelNotes/2.32.0.txt:90-93). Git 2.28-2.30 silently ignores these env vars
  (`git init --initial-branch=main` in clone.rs:887 fails loudly below 2.28). No `git --version` check exists in
  xtask/src/records/ and .agents/agent-records.md states no minimum Git version. Unverified: whether any host actually
  running records or backup has Git < 2.41 or < 2.32. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no
  rules yet.
- Decision: Accepted Q6 per-item recommendation (`fix code`: A small upfront version check and one-line note in the
  agent-records guide is cheap and avoids confusing failure alerts if backups ever run on a Mac with Apple's older
  bundled Git, while leaving you the option to discard if all your hosts already run modern Git.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add a startup Git version check in xtask/src/records/ (or replace `git fetch --porcelain` in
  xtask/src/records/backup.rs if supporting Git < 2.41 is desired, with a >= 2.32 floor for env-based config isolation)
  that fails cleanly with a clear minimum-version message; document the minimum Git version in .agents/agent-records.md;
  add unit tests for version parsing and refusal. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-records-tool-honors-ssh-askpass.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection and installed gitcredentials(7) / git(1); 2 of 2 merged
  sub-items confirmed for code and Git prompt order, host env and Cloudflare 401-vs-403 unverified. Per
  gitcredentials(7) "REQUESTING CREDENTIALS", without a helper Git tries GIT_ASKPASS, then core.askPass, then
  SSH_ASKPASS, then the terminal; git(1) confirms GIT_TERMINAL_PROMPT=0 only disables terminal prompting. (1)
  xtask/src/records/git.rs:45-93 (`child_env`, `Git::at`) strips `GIT_*` and sets `GIT_TERMINAL_PROMPT=0` and
  `credential.helper=`, leaving `SSH_ASKPASS` intact and setting neither `GIT_ASKPASS` nor `core.askPass` (despite
  git.rs:21 "nothing may ever wait for a password"); SlotClone::open holds `.git/records.lock` (clone.rs:137-150) for
  the full run. Unverified for (1): whether Cloudflare Artifacts returns HTTP 401 (triggering credential prompt) vs 403
  on a rejected Bearer token, and whether executor hosts set SSH_ASKPASS + display. (2)
  scripts/test-records-git-credential.py:96-121 strips `GIT_*` and sets `GIT_CONFIG_NOSYSTEM=1`,
  `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_TERMINAL_PROMPT=0`, leaving `SSH_ASKPASS` intact while calling
  `git credential fill` for `github.com` expecting non-zero exit (no Cloudflare premise needed; only requires running
  the test in a desktop session with SSH_ASKPASS set). Checked specs: xtask/CONTRACT.md, xtask/INTERNALS.md,
  scripts/CONTRACT.md have no rules yet; scripts/INTERNALS.md has no records-tool rules.
- Decision: Accepted Q6 per-item recommendation (`fix code`: The fix is only a few lines across two files and directly
  delivers the non-interactive guarantee both files already promise, preventing surprise hangs on Linux desktops.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent Git from invoking SSH_ASKPASS in both xtask/src/records/git.rs (remove SSH_ASKPASS and
  set GIT_ASKPASS="" or core.askPass="", and assert this in isolation_settings_are_always_present) and
  scripts/test-records-git-credential.py (remove SSH_ASKPASS and disable GIT_ASKPASS in
  test_attended_clone_command_configures_a_working_helper). If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-records-backup-false-rewritten-history-alarm.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection and installed git-fetch(1) OUTPUT section.
  xtask/src/records/backup.rs:97-128 runs
  `git fetch --porcelain --no-tags --no-write-fetch-head <remote> refs/heads/*:refs/heads/*` and sets
  `rewritten = stdout.lines().any(|line| line.starts_with('!'))` (line 114), mapping any `!` line to Cause::Rewritten
  ("agent-records backup refused a rewritten history in the records repo; the backup kept the old history"). Installed
  git-fetch(1) OUTPUT explicitly defines `!` as "for a ref that was rejected or failed to update", covering local
  ref-update failures (e.g., lock contention, stale ref `.lock` file, ENOSPC, permissions) as well as non-fast-forward
  rejections. Note: git-fetch(1) OUTPUT shows `--porcelain` lines have the format
  `<flag> <old-object-id> <new-object-id> <local-reference>` (no reason/summary column on stdout), so verifying a real
  rewrite should check `git merge-base --is-ancestor <old> <new>` (or inspect stderr) rather than a non-existent
  porcelain summary field. Unverified: live reproduction of `cannot lock ref` emitting a `!` line in `--porcelain` mode
  was not executed (read-only). Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet.
- Decision: Accepted Q6 per-item recommendation (`fix code`: The whole point of a separate rewritten-history
  notification is to flag a possible destructive force-push, and confirming non-fast-forward via an ancestry check is a
  small, clean fix that avoids false alarms.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In xtask/src/records/backup.rs, classify a failed fetch as Cause::Rewritten only when a `!` line
  represents an actual non-fast-forward update (e.g., verify with `git merge-base --is-ancestor <old> <new>` for
  non-zero old OIDs, or inspect stderr for non-fast-forward rejection), classifying local ref-update failures (stale
  lock, permission error, etc.) under Cause::Fetch (or a local-update cause). Add a test simulating a local ref lock
  failure alongside the existing rewritten-history test. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-records-sync-kill-hides-recreated-log.md

- Outcome: `discard`.
- Assessment: Verified on main (04a8d5a68) via source inspection. In xtask/src/records/clone.rs:271-281,
  `SlotClone::sync` collects `own` paths absent in the new remote tree but present in the working tree (a file the
  slot's own accepted-but-reported-failed push deleted and the agent then re-created), calls `hold` (clone.rs:315-344)
  to rename them to `.git/records-hold-<pid>/<i>`, runs `merge` (`read-tree -m -u` + `update-ref`, clone.rs:290-311),
  and then calls `release` (clone.rs:347-376) to move them back. Grep confirms `HOLD_DIR` ("records-hold") appears only
  at clone.rs:94 and clone.rs:323 (plus test assertion at xtask/tests/records.rs:1624); `SlotClone::open`
  (clone.rs:120-154) and `sync` never check for leftover `records-hold-*` directories. If killed between `hold` and
  `release`: `stage_remote_entry` (clone.rs:273, 742) already ran `update-index --force-remove`, so before `merge` the
  next run's `matches(new, path)` sees absent locally and remotely (treats as synced), and after `merge` `HEAD == new`
  so the path is not even changed. The file remains silently under `.git/records-hold-<pid>/<i>` (and PID reuse in the
  same rare scenario could rename over `<i>`). The clone.rs:47-55 doc claims interrupted operations heal via rule 2
  without covering this window. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet; INTERNALS.md
  R-7NVTN ("No start-up sweeps") explicitly does not apply to maintainer tooling.
- Decision: Accepted Q6 per-item recommendation (`discard`, not worth engineering time at this time; Triggering this
  requires an accepted-but-reported-failed push that deleted a file, re-creating that exact file, and a hard kill inside
  a few-millisecond window in internal tooling — likely not worth extra crash-recovery code, though a small fix is
  straightforward if you want the clone's recovery story to be airtight.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-records-config-parse-error-bypasses-redaction.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection of xtask/src/records/ and cached
  toml-1.2.3+spec-1.1.0/src/de/error.rs. xtask/src/records/mod.rs:61-63 promises "Failure messages never quote the
  configured remote ... or the Cloudflare account id" (rationale in error.rs:33-35: messages end up in logs/reports that
  may be published). Two unredacted routes confirmed: (1) xtask/src/records/config.rs:115-116 maps
  ``toml::from_str(text)`` errors via ``e.to_string()``. In xtask/Cargo.lock:268 (``toml`` 1.2.3+spec-1.1.0),
  ``Display for toml::de::Error`` (src/de/error.rs:116-140) prints the offending raw source line
  (``{line_num} | {content}``). Because RawConfig and RawArtifacts use ``#[serde(deny_unknown_fields)]``, a typo,
  duplicate key, or syntax error on the ``remote`` or ``account_id`` line quotes the raw URL or account ID.
  ``toml::de::Error`` exposes ``message()`` (line 64) and ``span()`` (line 69) so line/column can be reported without
  echoing the line. (2) xtask/src/records/config.rs:168-181 echoes ``{value}`` directly in
  ``[artifacts] {key} \``{value}\` must be
  ...``, printing a mistyped ``account_id``. All three commands (mod.rs:159, mod.rs:188, backup.rs:66) return ``config::load(...)``errors before any``redact_remote`
  / account-id replacement (and unparsed values would not be known to the redactor anyway). Checked specs:
  xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet; CONTRACT/global.md R-BN9KY covers Farhelm's product trust
  boundary rather than xtask.
- Decision: Accepted Q6 per-item recommendation (`fix code`: The config parser already exposes the error message and
  position separately from the raw source line, so fixing both leaks takes about twenty lines and keeps the tool's
  redaction guarantee consistent.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In xtask/src/records/config.rs, format TOML parse errors using `e.message()` and line/column
  derived from `e.span()` without echoing the raw config source line, and omit the rejected value when reporting invalid
  `[artifacts]` fields (name the key only). Add unit tests verifying that a malformed config line containing a fake
  remote URL or account ID does not echo either string in the failure message. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-records-path-follows-symlinked-record-dir.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection. xtask/src/records/mod.rs:174-177 (`path_with`) builds
  `clone.root().join(&directory)`, runs `fs::create_dir_all(&absolute)`, and prints it without checking whether the
  record directory or any parent component (`farhelm/`, `farhelm/plans/`, etc.) is a symlink; `create_dir_all` succeeds
  through a symlink to a directory. xtask/src/records/git.rs:32-40 (`FIXED_CONFIG`) does not set `core.symlinks=false`,
  so a Git mode `120000` tree entry in the remote repo is checked out as a real symlink during `sync`. Two routes into
  the remote exist: (a) via the tool itself — `snapshot_tree` (clone.rs:474-484) uses
  `ls-files -z --others --exclude-standard -- <directories>` + `update-index --add --remove`, and `matches`
  (clone.rs:672-684) handles symlinks as `120000` entries; (b) via plain git by any write-token holder. On another host,
  `path` returns the symlinked path inside the clone, so the next holder writes `log.md`/`notes/` into the symlink
  target outside the clone, and `push` snapshots only the symlink itself (reporting `nothing to push` or pushing the
  unchanged link) so the log never reaches the remote. Unverified: route (a) was confirmed by code inspection and
  standard Git behavior, not executed live. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet;
  INTERNALS.md R-JZ3D1 covers hostile local accounts rather than cross-host repo contents.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Agent records are strictly plain text logs and notes, so
  refusing symlinked record folders (and disabling symlink checkout in slot clones) is a small, clean safeguard against
  both stray writes outside the clone and silent log loss on push.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In xtask/src/records/mod.rs and xtask/src/records/clone.rs (and/or git.rs), reject symlinks along
  a record directory's path components from the clone root (checking with `symlink_metadata`) before `path`
  creates/prints it and before `push` snapshots it, and consider setting `core.symlinks=false` in `FIXED_CONFIG` for
  slot clones since agent records never need symlinks. Add integration tests verifying a remote or local symlinked
  record directory is refused. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-records-pattern-name-test-blind-to-sibling.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection of xtask/tests/records.rs:1695-1750
  (`pattern_like_file_names_are_literal`, shifted from reviewed line 1410) and xtask/src/records/clone.rs:641-845. The
  test creates odd-named notes (`[a]*.md`, `?.md`, `:x.md`) and siblings (`ab.md`, `b.md`, `x.md` with `"keep\n"`),
  pushes v1, modifies only the odd-named notes locally on exec-1 and remotely on exec-2, then runs `path plan/b` to
  trigger `set_aside`. Because the siblings carry no local edits, if `GIT_LITERAL_PATHSPECS=1` were removed from
  xtask/src/records/git.rs:61, `set_aside`'s `git rm --cached`, `ls-tree`, and `git checkout old` (clone.rs:806-843)
  would glob-match `ab.md` and `b.md` and overwrite them with their own `"keep\n"` content from `old`, leaving them
  unchanged and `clone_status` empty — every assertion in the test would still pass. Furthermore, `:x.md` is passed as
  `farhelm/plans/a/notes/:x.md` so `:` is never leading (Git only interprets leading `:` as pathspec magic), and
  `only_own_changes` (clone.rs:716) has no sibling commits in the range to expose glob matching. The behavior itself
  remains guarded by the unit test `isolation_settings_are_always_present` in xtask/src/records/git.rs:295-298 asserting
  `GIT_LITERAL_PATHSPECS=1`. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Strengthening the test takes only a handful of lines and
  turns a currently ineffective end-to-end check into one that actually catches regressions in how Git handles wildcard
  filenames.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In xtask/tests/records.rs (`pattern_like_file_names_are_literal`), give each sibling file
  (`ab.md`, `b.md`, etc.) an unpushed local edit on exec-1 before triggering set-aside and assert the local edit
  survives intact (with exactly the expected set-aside stderr lines), optionally add a remote sibling commit to exercise
  `only_own_changes`, and remove or clarify the inaccurate leading-colon `:x.md` claim since record paths always start
  with `farhelm/`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-wayland-submit-overtakes-field-paste.md

- Outcome: `fix spec`.
- Assessment: Confirmed from source at 04a8d5a6 for the mechanism; real-world frequency with a responsive clipboard
  owner was not measured. Clipboard::read (vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:689-699) returns None
  for another application's clipboard selection, forcing GPUI Kit's text input onto its async read_async background-pipe
  path. TextInput (crates/gui/farhelm-gui/src/components/text_input.rs:592-596) emits TextInputEvent::Submitted
  immediately on InputEvent::PressEnter without checking for or awaiting an in-flight paste. SignInForm
  (crates/gui/farhelm-gui/src/sign_in_form.rs:43-49, 84-149) immediately reads field.text(cx), submits the pre-paste
  value, and marks the field read-only so the arriving paste is dropped. R-5W6NH (CONTRACT/terminal-links.md:34-35,
  177-182) states in summary "On Wayland, keys typed during a paste fetch may arrive before the pasted text, and a
  text-field paste is dropped if the field is edited or left first (accepted)" and in detail lists typing, cursor move,
  leaving, or pasting again, without explicitly naming Enter/submit overtaking a paste.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: The async paste lives inside the third-party text-input
  library and exists specifically so slow Wayland clipboard owners cannot freeze the desktop app; spelling out submit
  alongside the already-accepted key-ordering rule is much simpler unless real-world password-manager pastes are
  observed failing.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify R-5W6NH (CONTRACT/terminal-links.md) to state explicitly that pressing Enter or
  submitting a form while a Wayland text-field paste is still being fetched can overtake the paste and submit the prior
  text (dropping the late paste if the field becomes read-only or closes), matching the existing accepted key-ordering
  tradeoff for Wayland responsiveness (R-4YZ96). Remove the feedback file and its index entry.
- Execution: pending.

## trailing-kept-failed-close-tab-listed-live.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-supervisor/src/service/core/host_tabs.rs:1098-1107, the
  (Ok(()), Err(survivors)) arm of close_host_tab calls mark_end_failed(&entry.session.host_tabs, &tab.host) with a
  comment claiming "The tab stays, hidden and marked". However, end_launch_host
  (crates/farhelm-supervisor/src/service/core/host_launch.rs:747-776) returns Ok(()) not only on orderly host.shutdown()
  (which updates runtime liveness so finished() is true), but also when Shutdown fails/times out, host.abort() is called
  (crates/farhelm-supervisor/src/hosts/terminal.rs:2421-2427, which cancels the runtime task without updating liveness),
  and end_adopted_process succeeds via verified signal. On that signal-ended path, tab.host.evidence() remains
  HostEvidence::Owned { dead: false, .. }, so HostTab::finished() (host_tabs.rs:199-205) stays false. Because
  listed_host_tabs (host_tabs.rs:289-295) filters only by !tab.finished() and has_open_tabs_for_stop
  (crates/farhelm-supervisor/src/service/core.rs:14311-14312) delegates to listed_host_tabs(..., false), the
  confirmed-dead tab remains listed as live in the tab strip and blocks Stop's refuse_if_tabs_open guard until a
  backed-off retry sweep succeeds (up to 60 s between tries). Unverified premise: how frequently a compound Shutdown
  timeout + signal success + AfterEnd sweep failure happens in practice, and what attaching to the aborted runtime
  displays. Relevant rules: CONTRACT/terminal-tabs.md R-W9PAV,
  crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md R-P4JPM. Does not cleanly match FILTER.md "Rare,
  self-correcting glitches" because the stale listing persists for as long as the sweep keeps failing and changes Stop's
  refusal behavior, and the code comment itself contradicts the behavior.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Making the force-ended path hide the dead tab just like the
  orderly-shutdown path is a small, clean change that matches the code's stated intent and avoids showing a dead tab as
  live.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Record on HostTab when a tab's terminal host has been confirmed ended (including via the
  abort-and-signal path in end_launch_host) so HostTab::finished() returns true on the (Ok(()), Err(survivors)) arm of
  close_host_tab, keeping listed_host_tabs and has_open_tabs_for_stop consistent with the orderly-shutdown path and the
  existing comment. Add focused unit or e2e test coverage for a signal-ended tab whose AfterEnd sweep fails. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-pointer-menu-does-not-follow-row.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/layers.rs:2812, popover_origin matches
  `(Some(_), Placement::AtPoint(at)) => *at`, deliberately ignoring anchor bounds on subsequent frames; the
  Placement::AtPoint docstring (layers.rs:417-422) explicitly documents this: "The point does not follow the anchor: a
  list that scrolls under an open context menu leaves the menu where it opened." Both row context menus
  (crates/gui/farhelm-gui/src/session_list/menu.rs:478) and combined marked context menus
  (crates/gui/farhelm-gui/src/session_list/marking.rs:952) use anchor.at_point(at). Meanwhile CONTRACT/keyboard-focus.md
  R-ZQ9X6 says "when the session list reorders, a focused row or its open menu moves with its session",
  CONTRACT/session-list.md R-0R196 says only that a right press opens the menu at the pointer, and
  crates/gui/farhelm-gui/src/layers/CONTRACT.md R-MRDFC says it is anchored to its row's ⋯ button and placed at the
  press. Order hold blocks reorders while a row menu is open, so the shift occurs when a row above disappears, changes
  height, or the list scrolls. The menu header names its session and commands still act on the opened session's key, so
  nothing targets the wrong session.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Keeping a right-click context menu fixed where the user
  clicked is standard desktop behavior and was chosen deliberately; clarifying the rule avoids repeated findings without
  making context menus jump under the pointer.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify CONTRACT/session-list.md R-0R196 and CONTRACT/keyboard-focus.md R-ZQ9X6 (and
  crates/gui/farhelm-gui/src/layers/CONTRACT.md R-MRDFC if needed) to state that a context menu opened at the pointer
  stays at its opening coordinates while the list shifts, closing if its row disappears, whereas menus opened from the
  row's ⋯ button move with the row. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-marked-menu-close-test-no-stays-open-control.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs:359-415,
  a_marked_context_menu_closes_when_its_lifecycle_actions_change opens the right-press marked menu (menu_lifecycle =
  true), pushes a listing change that changes lifecycle actions and asserts `!drawn(cx, MENU_ID)`, then reopens and
  pushes a listing leaving only one mark and asserts `!drawn(cx, MENU_ID)`. It never pushes a non-changing listing (e.g.
  unchanged rows or an updated activity timestamp) and asserts `drawn(cx, MENU_ID)`. Checked all occurrences of MENU_ID
  and menu_lifecycle across crates/gui/farhelm-gui/src/session_list/ (marking.rs, marking_tests.rs, bulk_tests.rs,
  context_menu_tests.rs, attention/tests.rs): no test exercises `menu_lifecycle == true` staying open across a push.
  Shipped code in marking.rs:561-604 (`marks_projected`) implements the condition properly. Related product rule:
  R-3VDST in CONTRACT/session-list.md. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Adding one non-changing push and a stays-open assertion to
  the existing test is a few lines of work and prevents a regression that would make the menu vanish under the user's
  pointer whenever live sessions update.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In a_marked_context_menu_closes_when_its_lifecycle_actions_change
  (crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs), push a session-listing update that keeps the same
  marked rows and offered lifecycle/metadata actions (e.g. changing only an activity stamp) before the first changing
  push, and assert that the marked menu remains drawn. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-shift-f10-marked-row-opens-combined-menu.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/row.rs:568, Shift+F10 calls
  SessionList::open_context_menu(&keyed_key, None, window, cx). In
  crates/gui/farhelm-gui/src/session_list/menu.rs:444-449, open_context_menu checks
  `shown.len() >= 2 && shown.iter().any(|marked| marked == key)` and calls open_marked_context_menu(key, at, window, cx)
  regardless of whether `at` is Some or None. This was deliberate in the implementation: open_marked_context_menu's
  docstring (crates/gui/farhelm-gui/src/session_list/marking.rs:930) explicitly says "(`None` for Shift+F10, beside the
  row's ⋯ button)". However, CONTRACT/session-list.md R-0SXN6 says "Shift+F10 on a focused row or group header, or a
  control inside it, opens its menu beside the row, where ⋯ opens it", R-3VDST names only "a right press on a marked
  row" for opening the combined bulk menu, and menu.rs:16-25 module docs similarly say Shift+F10 opens the same menu as
  its ⋯ button while a right press on a marked row opens the marked menu. Group headers never reach the combined menu.
  The combined menu is clearly labelled ("N marked").
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Having Shift+F10 mirror right-click gives keyboard users
  direct access to the combined context menu on marked rows (while the row's three-dot button still reaches the
  single-row menu), and it matches the code's deliberate intent.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Update CONTRACT/session-list.md R-0SXN6 and R-3VDST (and align the overview comment in
  crates/gui/farhelm-gui/src/session_list/menu.rs:16-25) to state explicitly that Shift+F10 on a marked row with two or
  more marked rows displayed opens the combined marked menu beside the row, matching a right press for keyboard users
  (while the row's ⋯ button continues to open that row's own menu). Remove the feedback file and its index entry.
- Execution: pending.

## trailing-copy-download-status-line-overwrite.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/terminal/files/download.rs:170-184, FileLinks
  maintains a single self.status: Option<Status> slot (SENTENCE_ID = "terminal-file-message") shared by all downloads
  (self.downloads map) and the copy task (self.copying). FileLinks::show unconditionally replaces self.status and
  cancels any active fade deadline. Thus: (1) a slow download finishing calls saved() -> show("Saved to …",
  Leaves::Fading), overwriting an earlier copy failure shown via copy_failed() -> show("Copy failed: …",
  Leaves::AtPress), which then fades after 5 s; (2) a copy finishing calls show("Copied to clipboard", Leaves::Fading),
  replacing "Downloading…" and fading after 5 s while the download is still running. Relevant rules:
  CONTRACT/file-links.md R-NY7J3 ("'Copy failed:' with the reason, which stays until the next click") and R-9XT34
  ("success fades after a few seconds; a failure stays until the next click or download there"). Does not cleanly match
  FILTER.md "Rare, self-correcting glitches" because the vanished failure does not self-correct and can be triggered
  during any multi-second download.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Preventing an earlier download's completion from silently
  erasing a copy failure is a small fix that preserves the user's only explanation for why a copy did nothing.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent a completing download or copy success from overwriting an unclicked failure message in
  FileLinks (or separate download and copy status display so neither erases the other's active failure or in-progress
  status), preserving R-NY7J3 and R-9XT34. Add GUI tests covering both orders: copy failure followed by an earlier
  download finishing, and copy success finishing while a download is still running. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-skip-confirmations-help-omits-open-tabs.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). crates/gui/farhelm-gui/src/settings/choices.rs:305-307 (tooltip) reads
  "Stop, delete, replace, restart and close terminal tabs on the first click" and lines 357-360 (help) read "Stop,
  delete, replace, restart and close terminal tabs on the first click. YOLO, host and trash confirmations still follow
  their own rules." Both omit the single-session open-tabs Delete exception (CONTRACT/sessions-delete.md R-PAD9D;
  CONTRACT/destructive-consent.md R-CR7XB) and the environment (sandbox/container) Delete exception (R-KZ5JW). The
  omission was noted as known curation context in releasing/changelog.d/terminal-tab-shortcuts.md:15-16. No spec rule
  prescribes the exact Settings help text string.
- Decision: Accepted Q5 per-item recommendation (`fix code`: A small, low-risk copy fix that makes the Settings switch
  match what Farhelm actually does and removes a minor source of user confusion.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at
  the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the SkipSessionConfirmations help text (and tooltip if needed) in
  crates/gui/farhelm-gui/src/settings/choices.rs so it notes that deleting a single session with open terminal tabs and
  deleting a sandbox or container session still ask for confirmation (matching R-PAD9D, R-CR7XB, and R-KZ5JW). Update
  any matching GUI text assertions. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-tailscale-approved-path-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/agent_requests.rs:17655-17739,
  host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user sends only two Allow answers:
  `{destination: "ssh://user@dev", tailscale: true}` (400 Bad Request) and
  `{destination: "ssh://user@dev", tailscale: false}` (204 No Content -> `HostAddAccepted { tailscale: false }`).
  Searching crates/farhelm-helm/src/agent_requests.rs and approvals.rs for `"tailscale":true` / `tailscale: true`
  confirms no helm test posts an Allow with `tailscale: true` and a valid destination. Shipped code in
  approvals.rs:779-794 and agent_requests.rs:3709 correctly validates and forwards `tailscale: true`. Product rules
  R-BMVF5 and R-5VGK6 (CONTRACT/agent-cli-launch.md) require accepting edited Tailscale choices and reporting when
  approved as a Tailscale host. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The happy path of approving a Tailscale host addition is
  the primary path of the feature, and covering it takes only a small addition to the existing helm test.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Extend host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user (or add a sibling
  test) in crates/farhelm-helm/src/agent_requests.rs to approve a valid Tailscale host-add card with `tailscale: true`
  (including approving a non-Tailscale request with `tailscale: true` if helpful), asserting HTTP 204 and
  `AgentReply::HostAddAccepted { tailscale: true, .. }`. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-claude-refused-start-command-restart-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). R-3NW63 (crates/farhelm-supervisor/src/service/core/INTERNALS.md:267-271,
  enforced_by: review) specifies that a start command failing pre-stop checks only loses the fresh option and resumes
  unchecked with a warning. Shipped code in crates/farhelm-supervisor/src/service/core.rs:13154-13166 implements this
  correctly (logs a warning and sets `fresh_start = None` on `Err` from `fresh_restart_argv`). Searching crates/
  confirms no test exercises `fresh_restart_argv` returning `Err` during Claude Restart: every fixture in
  crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs uses a valid start command. Likewise, for R-K0Y45
  (INTERNALS.md:283-291), a_transcript_that_is_not_a_file_still_resumes tests only a directory (`Transcript::NotAFile`),
  not a dangling symlink or FIFO. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Adding a small test to the existing Claude restart suite
  directly protects the safety promise that an invalid start command cannot turn a working Restart into a refusal during
  future refactors.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add a test in crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs where a Claude
  session has a missing transcript and a stored start command that fails pre-stop validation (e.g. invalid placeholder
  or non-executable argv), and assert that Restart still succeeds and runs the resume command. Optionally add a
  dangling-symlink transcript case to pin symlink non-following under R-K0Y45. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-blocked-alert-master-switch-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-proto/src/ntfy.rs:262-264,
  `Settings::sends_blocked_alerts` is `self.enabled && self.notify_blocked && !self.topic.is_empty()`, and
  AlertKind::sends in crates/farhelm-helm/src/ntfy.rs:436-441 delegates `Self::Blocked` to it, matching R-0880Z
  (CONTRACT/notifications-alerts.md:220-235). However,
  waiting_alerts_need_the_master_switch_the_waiting_switch_and_a_topic (crates/farhelm-proto/src/ntfy.rs:650-673) tests
  only `sends_waiting_alerts()`, and blocked_alerts_follow_their_switch_and_carry_the_reason
  (crates/farhelm-helm/src/ntfy_tests.rs:1010-1055) keeps both the master switch and waiting switch on throughout (and
  the later grace-period / quiet-hours tests in ntfy_tests.rs at lines 2001, 2038, 2352 also keep the master switch on).
  Thus no test verifies that `sends_blocked_alerts` returns false when the master switch is off or topic is empty, or
  true when waiting alerts are off. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Extending the small switch-gating unit test takes only a
  few lines and directly guards a privacy-relevant gate that prevents agent-written reasons from being posted to ntfy
  when alerts are switched off.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Extend the switch-gating unit tests in crates/farhelm-proto/src/ntfy.rs (beside
  waiting_alerts_need_the_master_switch_the_waiting_switch_and_a_topic) to cover `Settings::sends_blocked_alerts`: true
  with master on, blocked on, waiting off, and topic set; false when master is off, blocked is off, or topic is empty.
  Optionally also exercise master-off in the helm sender tests in crates/farhelm-helm/src/ntfy_tests.rs. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-ntfy-criteria-refusal-test-unchecked.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/ntfy_tests.rs:609-650,
  custom_criteria_save_keep_reset_and_refuse states in its docstring that "text over the cap is refused with the fixed
  message and changes nothing". After asserting the over-cap save returns `SaveError::Invalid` mentioning "1000
  characters" (lines 635-643), the test immediately runs the whitespace reset save (lines 644-649) without reading back
  `store.ntfy_config()` to verify that `"the build is red"` and the other settings remained intact. Shipped code in
  crates/farhelm-helm/src/ntfy.rs validates before persisting, so current behavior is correct. Related product rules:
  R-ZVSZZ (CONTRACT/agent-integration.md) and R-8BSR6 (CONTRACT/notifications-alerts.md). No runtime tests were
  executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Adding a couple of lines to read back the stored settings
  makes the test actually check the "changes nothing" promise already written in its own docstring.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In custom_criteria_save_keep_reset_and_refuse (crates/farhelm-helm/src/ntfy_tests.rs), read back
  the stored ntfy settings immediately after the over-cap save refusal and assert that `custom_blocked_criteria` is
  still `Some("the build is red")` (and the switches are unchanged) before proceeding to the whitespace reset save. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-restart-extra-instructions-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). R-WZ1M0 (CONTRACT/agent-integration.md:412-421) and R-6K6BY
  (crates/farhelm-supervisor/src/service/capture/CONTRACT.md:96-97) require sessions restarted while the blocked-agent
  instruction setting is on to receive `extra_instructions`. Shipped code threads `extra_instructions` from
  `ControlMsg::RestartSession` through handlers.rs, core.rs (`restart_session_named`, `RelaunchPlan`), host_restart.rs
  (`relaunch_into_host`), and direct_agents.rs. Searching all tests across crates/ confirms that every supervisor and
  e2e restart test still passes `extra_instructions: None`: only the helm test in
  crates/farhelm-helm/src/sessions_tests.rs:4046-4067 checks that the helm sends it on RestartSession (against a fake
  supervisor), while supervisor/e2e coverage with `Some(...)` exists only for CreateSession (hook_identity.rs:2897),
  create retry (core.rs:17741), and pure expansion (agent_kind/mod.rs:3393, 3585). No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: A single focused supervisor or end-to-end test closes a
  blind spot across several internal relaunch handoffs where dropping the instructions field would otherwise fail
  completely silently.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add a supervisor test (or extend crates/farhelm/tests/e2e/hook_identity.rs) that restarts a
  session with `extra_instructions: Some(...)` and asserts that the relaunched agent's injected start hook command
  carries `--extra-instructions` with that text (and prints it after the pointer if tested end to end). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-paste-upload-docs-linux-file-copy.md

- Outcome: `fix code`.
- Assessment: Confirmed for the Paste via File Upload clause; partially fixed on main (04a8d5a6). The older paragraph
  the finding noted on lines 74-75 ("On Linux, a file you copy in a file manager pastes as text...") was already removed
  in commit e8e6347b3 (#4744, "docs: refresh the docs through 9d8fe55a"). However,
  website/src/content/docs/docs/using/work-in-a-session.mdx:87-88 still states: "Screenshots and files upload just as
  they do with an ordinary paste, and a file that an ordinary paste on Linux turns into its path is uploaded as that
  path's text." In code, vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:34-36 (`ReadOrder::Payload`) prioritizes
  `text/uri-list` local files before images and text, and both ordinary paste and Paste via File Upload use
  `read_from_clipboard_payload_async()` + `attachments::classify` (crates/gui/farhelm-gui/src/terminal/attached.rs:1599,
  1627-1635; direct_agent/view.rs:2228). So the remaining clause now dangles after the removed Linux note above it and
  is misleading for Wayland file managers that supply `text/uri-list` (whether all common Linux file managers supply
  `text/uri-list` is not runtime-verified here, only assumed by #4682).
- Decision: Accepted Q5 per-item recommendation (`fix code`: The preceding sentence it referred to was already deleted,
  so removing or clarifying this leftover clause is a one-sentence cleanup that prevents Linux users from expecting a
  path-only text upload when their file will actually be uploaded.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of the
  queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Remove or reword the stale Linux clause in
  website/src/content/docs/docs/using/work-in-a-session.mdx ("and a file that an ordinary paste on Linux turns into its
  path is uploaded as that path's text") so it accurately reflects that copied files upload on Linux just as on macOS
  (optionally noting that a file manager offering only a plain-text path uploads that text). If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-restart-always-resumes-text-stale.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). crates/farhelm/src/agent/CONTRACT.md:119 (R-K9R36 summary) states
  "`farhelm agent restart` always resumes and forwards the caller's consent unchanged to the owning supervisor..."
  without noting the missing-Claude-transcript fresh-start exception (CONTRACT/sessions-restart.md R-KFY26) or Grok
  Build 2.x's lookup-failure exception (R-X7AK4). In code, crates/farhelm/src/main.rs:883-890 (`refuse_restart_mode`)
  still returns "farhelm agent restart no longer takes --mode: every restart resumes the session's own conversation, so
  drop --mode..." and lines 348-352 doc comment says "Removed: every restart resumes the session's own conversation."
  Behavior is unaffected; only the spec summary and the removed-flag error message are slightly stale.
- Decision: Accepted Q5 per-item recommendation (`fix spec+code`: Very small wording alignment across one spec sentence
  and one error string; worth fixing if keeping spec and CLI wording strictly consistent, though low impact if
  discarded.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate. Planning
  priority (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining
  work see these fixes first.
- Completion criteria: Qualify R-K9R36 in crates/farhelm/src/agent/CONTRACT.md with a pointer to R-KFY26 (and R-X7AK4 if
  appropriate), and reword the retired `--mode` refusal in crates/farhelm/src/main.rs (`refuse_restart_mode` and the
  hidden `mode` arg doc comment) so it explains that Restart has one mode rather than promising every restart resumes.
  Update any CLI test matching that refusal string and run `python3 -B scripts/spec-for check`. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-drift-runner-budget-too-short.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) for the source-level budget mismatch; live slow-day run duration remains
  unverified (no live drift runs executed). scripts/run-harness-drift.py:136-138 still enforces a single fixed
  `--timeout 720` for every drift category/harness, with an outdated comment sizing it for a base case's two turns and
  startups. For conversation_rotation (crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs and
  docs/harness-drift-tests.md:155-157), Pi and OMP run 6 turns (6 x 180s TURN_LIMIT = 1080s alone, plus 4 startups x 90s
  START_LIMIT and 60s COMMAND_LIMIT steps) and Codex/Muse run 5 turns (900s alone). For the Codex base case
  (crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:25-32, 305-516), commit 45b365c2a (#5219) shortened the
  probe's chain wait from TURN_LIMIT (180s) to CHAIN_LIMIT (30s, line 709), but also expanded codex_command_tree_probe
  to run a private shared server (DAEMON_LIMIT 60s + daemon_answers checks) and TWO probe sessions (positive + negative
  control, each with attach + two START_LIMIT 90s waits + shell mode + CHAIN_LIMIT 30s) on top of base_session's ~600s
  inner limits — so Codex base's worst-case inner sum still far exceeds 720s. Note also that base.rs:314
  (`DAEMON_SCOPE_MAX = "--property=RuntimeMaxSec=720"`) and docs/harness-drift-tests.md:75-76 both hardcode 720s, so any
  budget change must keep those aligned. No module spec rule governs the drift timeout.
- Decision: Accepted Q6 per-item recommendation (`fix code`: When a live drift run spends real vendor turns, getting cut
  off by an undersized outer timeout loses the exact step diagnostic and forces a re-run; sizing the budget per category
  (or raising it for multi-turn cases and aligning the Codex server scope cap) is a small, clean fix.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Size the per-case `--timeout` in scripts/run-harness-drift.py per category (or per
  category/harness) so multi-turn categories like conversation_rotation and the Codex base case fit their inner step
  limits, update the budget comment in run-harness-drift.py, keep `DAEMON_SCOPE_MAX` in
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs (if Codex base's budget changes) and
  docs/harness-drift-tests.md aligned, and update tests for scripts/run-harness-drift.py if applicable. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-credential-delete-refusal-close-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/settings/credential_tests.rs:220-241,
  a_close_waits_for_a_credential_delete states in its docstring (citing R-NR1D5) that "a credential Delete has no draft
  for the close question to name, so a close that went on over it would drop a refusal unseen", yet it only replies 200
  Done (`helm.reply(delete, 200, Some(json!({})))`) and asserts Settings closed. The only other test clicking
  `credential-delete` (lines 1033-1055) also replies 200 Done without a close waiting. Shipped code in
  crates/gui/farhelm-gui/src/settings/credentials/editor.rs:275-296 calls
  `editor.save_receipt.settled_other(refused, cx)` before clearing `deleting` and recording the refusal error, so the
  refusal route appears to work by inspection, though it is unexecuted here. Related rules: R-NR1D5
  (CONTRACT/settings-and-preferences.md), R-4EZSC / R-FCTN5 / R-0SXH8
  (crates/gui/farhelm-gui/src/settings/INTERNALS.md). No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Not hiding a refused Delete is the stated reason the close
  wait exists, and adding a test case for the refusal path in the existing Settings test module is small and
  straightforward.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Extend a_close_waits_for_a_credential_delete or add a sibling test in
  crates/gui/farhelm-gui/src/settings/credential_tests.rs where Escape (or Close) waits while a credential Delete is in
  flight and the helm replies with a refusal (e.g. 409), asserting that Settings remains open on Credentials, the
  credential editor is still drawn with `credential-error` showing the helm's reason, and no close prompt appears. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-notify-reason-limit-messages-disagree.md

- Outcome: `fix code`.
- Assessment: Confirmed in current code on main (04a8d5a6). `validate_agent_verb`
  (`crates/farhelm-supervisor/src/service/handlers.rs:3820-3830`) rejects `AgentVerb::Notify` when
  `reason.len() > AGENT_NOTIFY_REASON_CAP * 4` (2000 bytes) with
  `"the reason is {len} bytes, more than the 2000 a notification may carry; keep it to one short sentence"`. Meanwhile
  `notify_reason` (`crates/farhelm-helm/src/agent_requests.rs:1304-1324`) strips presentation-unsafe characters and
  collapses whitespace before enforcing `AGENT_NOTIFY_REASON_CAP` (500 characters) with
  `"more than the 500 a notification may carry"`. Thus an agent gets two conflicting "a notification may carry" limits
  (2000 bytes vs 500 characters), and a raw string over 2000 bytes whose cleaned form would be <= 500 characters is
  refused at the supervisor even though `R-7CNC8` (`CONTRACT/agent-cli-core.md:119`) says only an empty reason or one
  over 500 characters is refused (`R-ZZ53A` and `R-AW5H3` only say the supervisor bounds bytes without specifying the
  2000-byte pre-cleaning cutoff).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Rewording the supervisor's refusal is a tiny, clean fix
  that stops agents from getting contradictory size instructions when shortening an oversized reason.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Reword the supervisor's byte-cap refusal in `validate_agent_verb`
  (`crates/farhelm-supervisor/src/service/handlers.rs`) so it does not claim a notification may carry 2000 bytes
  (instead citing the 500-character notification limit), and update its unit test. If `fix spec+code` is chosen, also
  note the raw 2000-byte pre-cleaning relay bound beside `R-7CNC8` / `R-ZZ53A`. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-notify-accepts-invalid-asking-id.md

- Outcome: `fix code`.
- Assessment: Partly correct on current main (04a8d5a6). The originally reported bell notice
  (`NoticeContent::AgentBlocked`) and `SessionRef::new(...).unwrap_or_else(|_| session_id.to_owned())` fallback were
  removed when blocked marks replaced bell notices in schema 105 (`crates/farhelm-proto/src/notices.rs:33-35`). However,
  `notify_blocked` (`crates/farhelm-helm/src/agent_requests.rs:1335-1362`) still does NOT validate `session_id` with
  `bare_session_id_problem(session_id)` before writing to `session_blocked` (`state.store.mark_blocked(&key)`) and
  enqueuing an ntfy alert with `session_id.to_owned()` as the title fallback (`cached_session` is always `None` for an
  inadmissible ID). Every other asking-session path (`resolve_target` at `agent_requests.rs:1586`, approvals, and
  `session_listing` at `agent_requests.rs:5113`) rejects or skips inadmissible IDs. Per-host mark storage is still
  capped at `LIST_SESSIONS_CAP` (`R-13P8M`) and ntfy cleans/caps the alert title (`R-645Y8`), so no unsafe display or
  unbounded storage occurs.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Adding the same session-ID check that other agent handlers
  already use is a tiny, self-contained consistency fix that keeps invalid IDs out of stored blocked marks and outgoing
  alerts.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Validate `session_id` with `farhelm_proto::session_ref::bare_session_id_problem(session_id)` at
  the start of `notify_blocked` (`crates/farhelm-helm/src/agent_requests.rs`), refusing inadmissible IDs with
  `invalid_request` (matching `resolve_target`) before writing to `session_blocked` or enqueuing an ntfy alert, and add
  a unit test verifying the refusal stores no mark and queues no alert. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-custom-agent-delete-close-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/settings/custom_agents.rs:595-629, the Delete
  completion handler calls `editor.save_receipt.settled_other(refused, cx)` before retiring the editor on
  `Outcome::Done` or recording the error on `Outcome::Refused`, while the catalog-push path also handles
  `deleted_while_deleting`. However, the only test issuing a custom-agent Delete
  (creating_and_deleting_a_custom_agent_follows_the_catalog in crates/gui/farhelm-gui/src/settings/tests.rs:633-668)
  pushes the catalog removal, settles, asserts Settings already closed, and only then sends the 204 Delete reply — so it
  exercises only the push-first path, leaving both (a) reply-before-push close resume and (b) refused-Delete staying
  open on the agent's page with `custom-agent-error` completely untested. Furthermore, the test no longer asserts the
  post-Delete Settings page state (Add custom agent heading / removed nav entry) in a flow that keeps Settings open, and
  the comment at tests.rs:633 still says "Changes and Reply arrive together" even though the test settles between them.
  Related rules: R-NR1D5 (CONTRACT/settings-and-preferences.md), R-4EZSC / R-FCTN5
  (crates/gui/farhelm-gui/src/settings/INTERNALS.md), R-X0YPF (CONTRACT/harness-custom.md). No runtime tests were
  executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The reply-first completion and refused-Delete paths are the
  core of the Delete completion handler, and restoring the dropped post-Delete page checks alongside them is a small,
  clean addition to the existing Settings tests.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/settings/tests.rs: (1) add a test where Escape/Close waits during a
  custom-agent Delete whose 204 reply arrives before any catalog push, asserting Settings closes cleanly with no prompt;
  (2) add a test where the Delete is refused while a close waits, asserting Settings stays open on the agent's page with
  `custom-agent-error` and no prompt; (3) restore the post-Delete page assertions (Add custom agent heading and removed
  nav item) in a Delete flow that keeps Settings open; and (4) update the stale comment at line 633. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tensorlake-key-clear-close-untested.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/settings/tensorlake_key.rs, Clear (lines
  519-538) calls form.empty_later(cx) before form.save_receipt.settled_other(refused, cx) ("After empty_later, so a
  waiting close sees the field emptied"), and Test (lines 577-584) passes failed = matches!(form.outcome, Some((Err(_),
  _))) to form.save_receipt.settled_other(failed, cx). Neither close-wait route is exercised by any test:
  tensorlake-key-clear is only pressed in credential_tests.rs:1238 and tensorlake_sandbox_tests.rs:334,862,910 (none
  close Settings while Clear is in flight); tensorlake-key-test close waits are tested in tensorlake_tests.rs:363-406
  (200 on clean form) and credential_tests.rs:1207-1231 (200 with typed key), never with an error reply while closing.
  Product code matches R-4EZSC and R-FCTN5 by inspection; this is a pure test-coverage gap.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The deferred field-clearing order on key clear is subtle
  and load-bearing, and adding two focused tests is small and keeps regressions from slipping in.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add GPUI tests in crates/gui/farhelm-gui/src/settings/ (credential_tests.rs or
  tensorlake_tests.rs) pinning: (1) with a typed key and tensorlake-key-clear in flight, pressing Escape/Close waits
  without prompting and closes without a save prompt once Clear returns 200; (2) with tensorlake-key-test in flight and
  a close waiting, an error reply keeps Settings open on the key form's page showing the failure outcome without
  prompting. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-two-tensorlake-keys-close-save-replaces.md

- Outcome: `discard`.
- Assessment: Confirmed on current main (04a8d5a6). `crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs:297-353`
  (`closing_while_a_key_save_is_out_waits_and_asks_about_the_other_draft`) explicitly pins this exact flow: typing
  `fictional-first-key` on Tensorlake and `fictional-second-key` on Credentials, clicking Save on Tensorlake, and
  clicking Close while the save is in flight makes Close wait for the first save (`CONTRACT/settings-and-preferences.md`
  R-NR1D5); when it returns 200 and clears the Tensorlake field, only the Credentials draft remains unsaved, so the
  close question opens (R-NS0X3) showing `"Unsaved: Tensorlake API key in Credentials"` without
  `"You entered two different Tensorlake keys."` and with Save as the primary choice. This satisfies the letter of
  R-NR1D5, R-NS0X3, and R-MBG7X ("Two different unsaved Tensorlake keys leave Settings open on Credentials with a
  message to save the desired key first"), because only one draft is unsaved once the first save settles, and the test
  docstring explains the rationale ("the question then names only the other draft, which the person sees and answers
  afresh; nothing replaces the saved key without that answer"). However, no spec rule explicitly accepts or forbids this
  close-after-pending-save sequence, so it is a product judgment call rather than `covered_spec`. Not covered by
  `BUGS.md`, `review_feedback_queue/FILTER.md`, `TODO.md` Planned, or `plans/queue/`.
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; This requires a
  very unusual sequence (typing two different Tensorlake keys on two pages, saving one, and clicking Close before it
  settles), and the resulting prompt explicitly names the remaining unsaved Tensorlake key before asking the user to
  click Save or Discard. Keeping the behavior simple avoids extra cross-wait state for an unlikely edge case.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-spec-impl-codex-clear-test-claim-stale.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). The deleted standalone test
  `real_codex_stop_names_the_persisted_transcript_after_clear` (removed in 197fcf86) no longer exists anywhere in the
  repo. Both R-X0ZC7 (crates/farhelm-supervisor/src/service/core/INTERNALS.md:421-428) and R-EFH4B
  (CONTRACT/harness-codex.md:291-305) still list
  `test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex` in `enforced_by`
  alongside `a_pending_clear_promotes_only_its_exact_unchanged_transcript`. In conversation_rotation.rs:136-141, Codex
  `/clear` uses `BeforePrompt::Unspecified` and only checks that a resumable capture of a different conversation appears
  after the next prompt — it does not verify inside the Stop callback that the transcript file already exists on disk or
  that the old header remained intact.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: The code intentionally delegated the pending-before-file
  check to deterministic fixtures when the drift category was introduced; narrowing the two spec enforcement notes
  aligns the spec with that choice cheaply.) on the 2026-12-12 triage page (submission 1). Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Either (a) remove
  `test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex` from the `enforced_by`
  lists of R-X0ZC7 (crates/farhelm-supervisor/src/service/core/INTERNALS.md) and R-EFH4B (CONTRACT/harness-codex.md) (or
  add a Coverage note explaining that `drift_codex` only exercises post-prompt rotation while the pending-before-file
  path is covered by deterministic fixtures), and run `python3 -B scripts/spec-for check`; or (b) add a real-agent
  callback-time transcript check in the drift suite if live vendor pinning is wanted. Remove the feedback file and its
  index entry.
- Execution: pending.

## trailing-rotation-driver-echo-matches-menu-row.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) in source; live partial-render timing and Muse menu highlight order remain
  unverified. In crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs:393-403, typing_step sets
  echoed = screen.matches(rotation.command).count() > baseline.command and returns Typing::Matched when echoed &&
  baseline.menu_open(screen, rotation). Real vendor slash menus render the command name on the same line as its
  description (as shown in the fixture at line 1626), so a single menu row increments both counts even if the composer
  holds only a prefix. Muse (lines 256-266) assigns identical menu descriptions ("clear terminal and start a fresh
  session") to /clear and /new. Unit test pre_prompt_checks_agree_with_the_declared_capture_timing (lines 1408-1445)
  asserts !rotation.menu.contains(rotation.command) while claiming "The menu line never contains the command, so the
  echo and the menu remain independent evidence", and an_open_menu_without_a_counted_echo_is_not_retyped (lines
  1650-1655) omits the command name from its menu row fixture. No module spec rule governs this drift-test matching
  heuristic (crates/farhelm/INTERNALS.md R-J8PDG/R-TX2BM/R-7241Y cover only private vendor config mirrors).
- Decision: Accepted Q6 per-item recommendation (`fix code`: Tightening the echo check to the composer line and making
  the unit fixtures realistic is small and prevents false passes (especially on Muse, where /clear and /new share a
  description) and flaky mid-burst failures.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update typing_step in crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs
  to check for the command echo on the composer line (independent of menu rows), and update the unit-test fixtures
  (including an_open_menu_without_a_counted_echo_is_not_retyped and
  pre_prompt_checks_agree_with_the_declared_capture_timing) to render realistic menu rows that include the command name.
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-brick-override-launch-after-quit-fatal.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In releasing/mac-vm-test/guest_ui.py:203-204, structured Quit on an override
  update records 'override_quit' in self.operations.completed, and guest_ui.py notes Quit is asynchronous (the provider
  only acknowledges the key press). In releasing/mac-vm-test/guest_operations.py:751-755, perform() checks
  stopped['desktop_running'] and raises ObservationNotReady only when check in ('p2-announcements', 'reopen'); for
  update-discovery/update-relaunch (launch_override), it raises RuntimeError('quit the app normally through native UI
  before managed launch'). dispatch() (lines 487-498) treats non-ObservationNotReady exceptions as fatal via
  self.fail(...), closing the gate for the attempt. How often a model tester ignores the instruction to poll versions
  before calling launch_override is unverified from source. No module spec rule in releasing/CONTRACT.md or
  releasing/INTERNALS.md governs brick-test harness internals.
- Decision: Accepted Q6 per-item recommendation (`fix code`: It is a tiny consistency fix that prevents an unnecessary
  failed brick-test attempt if a tester calls launch right after quit.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: In releasing/mac-vm-test/guest_operations.py perform(), when launch_override sees desktop_running
  and 'override_quit' is in self.completed, raise ObservationNotReady instead of RuntimeError (mirroring
  reopen/p2-announcements), and add a unit test in releasing/mac-vm-test/. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-brick-managed-envelope-feedback-guard.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In releasing/mac-vm-test/guest_workflow.py:399-412, instructions() appends
  "Do not select Send feedback now or begin P2 early." to app-start and update-relaunch with the comment "The Send
  feedback guard stays on every startup checkpoint: the inline Welcome still offers Send feedback, and the live send
  belongs to P2 alone." That function builds only the plain envelope. managed_instructions() (lines 424-461) returns
  contracts['app-start'] (lines 458-461) and update_instructions()
  (releasing/mac-vm-test/checkpoint_contract.py:390-438) for update-relaunch, neither of which contains the Send
  feedback guard. test_guest_workflow.py:138-152 (test_every_plain_startup_keeps_the_tester_off_send_feedback)
  explicitly notes the managed envelope lacks the guard on candidate starts. Whether a model tester would actually click
  Send feedback unprompted during candidate startup is unverified. No spec rule governs brick-test instructions.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Adding one sentence to the managed startup instructions and
  updating the test is trivial and removes the risk of an accidental live feedback submission during early checkpoints.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Append the Send feedback guard to the managed app-start and update-relaunch instructions in
  releasing/mac-vm-test/guest_workflow.py and releasing/mac-vm-test/checkpoint_contract.py, ensure comments accurately
  match scope, and extend test_guest_workflow.py to pin the managed envelope too. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-brick-addendum-checks-after-window-drag.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In releasing/mac-vm-test/brick_test.py:327-333, required_checks() orders
  'fresh' as ... 'remote-terminal', 'addendum', 'window-drag' with the comment "Keep it after the addendum too, since a
  missing gesture ends the pass and those earlier checks use different input." However, add_check() (lines 1408-1421)
  inserts entry['required'][check_id] = {...}, appending extra-* checks after 'window-drag' in dict order. The
  dispatcher (lines 952-953) iterates entry['required'] in dict order, and require_no_failure() (lines 1456-1474)
  refuses further work after any non-pass bonus result. Thus any extra-* check added to 'fresh' runs after 'window-drag'
  and is skipped if 'window-drag' fails or cannot run. No spec rule governs brick_test.py ordering.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Small, clean fix that delivers the exact protection the
  recent window-drag reorder intended to achieve.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: Update releasing/mac-vm-test/brick_test.py so extra checks added via add_check() on the fresh
  pass run before window-drag (either by inserting before window-drag in add_check or ordering window-drag last at
  dispatch), and add a unit test verifying window-drag remains last after add-check. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cmd-w-double-tap-test-overstates.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6), with a subsequent partial tightening in commit e43637614 (#5205). At
  crates/gui/farhelm-gui/src/terminal/set/tests.rs:4265-4311,
  a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing still begins with "A double tap of a Mac's Cmd+W on a
  shell tab must not reach the session" while leaving the DELETE unanswered (only pinning the in-flight window). Commit
  e43637614 subsequently added shown_choice gating in set.rs:2594-2639 and
  a_cmd_w_after_its_tabs_close_lands_is_refused_until_the_main_terminal_shows (tests.rs:4485-4542), closing the window
  between close confirmation and main-terminal frame presentation (R-M0DN7). Once the main terminal frame is presented
  on screen AND the pushed session row stops listing the closed tab, a second Cmd+W with Skip session confirmations
  enabled deletes the session without confirmation, which matches R-X3S14, R-XEHXG, R-M0DN7, and R-PAD9D as written.
  Whether a human double tap in practice exceeds close round-trip + frame presentation + row push is unverified. Also
  confirmed: set.rs:2617's confirmed_closed check for chosen is unreachable via normal close_tab settle (lines
  2672-2677) because settle moves chosen to fallback in the same update.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The later fix already blocks Cmd+W until the main terminal
  is genuinely shown on screen, so the existing product rule is coherent; tightening the misleading test description is
  a quick, accurate cleanup unless you want an extra post-close cooldown.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: If fixing only the test description (fix code): tighten the docstring of
  a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing in crates/gui/farhelm-gui/src/terminal/set/tests.rs to
  state it pins the in-flight close window under R-XEHXG (noting R-M0DN7's separate post-settle pre-presentation guard),
  and remove or clarify the unreachable confirmed_closed check in close_shown if not needed. If widening the product
  guarantee (fix spec+code): update R-XEHXG/R-M0DN7/R-PAD9D and TerminalSet to add a post-close debounce or confirmation
  guard after a Cmd+W tab close even once the main terminal is shown. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-second-close-inherits-first-refusal.md

- Outcome: `discard`.
- Assessment: Confirmed from source at 04a8d5a6. wait_to_close (crates/gui/farhelm-gui/src/settings/editing.rs:998-1012)
  retains an existing PendingClose on a repeated Close/Escape and only replaces pending.mark = mark, keeping the earlier
  pending.refused and pending.delivery_generation. If two operations were in flight, op 1 failed (recorded via
  PendingClose::refuse in close_settled at :1064 or close_settled_later at settings.rs:1309) while op 2 remained in
  flight, the user interacted and pressed Close again, then once op 2 finishes close_settled (:1075-1088) sees
  has_moved_on(&pending.mark) == false and jumps to op 1's refused page (or Credentials overview) instead of asking to
  close or closing. Important fix caveat verified in source: because pressing Close/Escape itself increments the input
  generation before Mark::take(cx) at editing.rs:999, checking has_moved_on(&old_mark) inside wait_to_close is ALREADY
  true on a plain double-Escape with no other input in between—so the reviewer's suggested fix would silently drop an
  unshown refusal from op 1 if the user pressed Escape twice while waiting! Fixing cleanly without breaking
  double-Escape requires tracking non-close input separately. Relevant rules: R-NR1D5
  (CONTRACT/settings-and-preferences.md:344-352), R-4EZSC and R-FCTN5 (settings/INTERNALS.md).
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; The overlap
  requires two slow Settings operations running together while you react to one and close again before the other ends,
  the current behavior fails safe by never hiding a failure, and fixing it without breaking double-Escape adds extra
  input-tracking state for a minor one-extra-click annoyance.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-docs-shots-marks-left-after-failure.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In scripts/docs-shots/release-notes.py:486-497, restart_replace_bar marks
  each session in STOPPED_SESSIONS via mark_stopped_session, waits for "2 marked" and id:session-marked-start, and only
  returns clear_marks at line 497. In scripts/docs_shots.py:423-449, capture_pages runs cleanup() only after
  shot.steps(bridge) returns; an exception inside steps logs the failure and continues to the next shot. reset()
  (docs_shots.py:305-325) only sends Escape while layer-* entries exist and toggles hosts-panel / clicks
  session-terminal-tab-agent; it never clears session-list marks. Contrast terminal_tab_close
  (release-notes.py:515-539), which wraps post-mutation waits in try/except and calls close_tab() before re-raising.
  Minor unverified runtime detail: whether any subsequent shot's clicks happen to clear marks before capture (reset()
  itself does not, and the immediately following right_click_session right-clicks another row without clearing marks).
  No spec rule governs docs-shots cleanup.
- Decision: Accepted Q6 per-item recommendation (`fix code`: A few-line cleanup guard matches the pattern already used
  right below it in the same file and prevents one failed screenshot from contaminating later ones.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Wrap the marking and wait steps of restart_replace_bar in scripts/docs-shots/release-notes.py in
  try/except that clears any applied marks before re-raising (matching terminal_tab_close), or clear marks in reset() in
  scripts/docs_shots.py. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-blocked-mark-click-needs-mouse-reporting.md

- Outcome: `fix spec`.
- Assessment: Confirmed in current code on main (04a8d5a6). Product rule `R-KAMR0`
  (`CONTRACT/session-status-row.md:576-577`) promises the blocked mark clears "when the user types, pastes, clicks or
  drags in its terminal; the app's own focus reports, pointer motion with no button held and wheel scrolling do not
  count". In code, however, the helm clears the mark on terminal input only for frames forwarded over the terminal
  WebSocket (`crates/farhelm-helm/src/attention.rs:122-135`, matching module rule `R-X79PX` in
  `crates/farhelm-helm/src/session_list/CONTRACT.md:502-503`), and the desktop app forwards mouse frames only when the
  running program has enabled mouse reporting (`crates/gui/farhelm-input-mapping/src/pointer.rs:111-116`,
  `crates/gui/farhelm-gui/src/terminal/attached.rs:3636`). A click when mouse reporting is off sends at most
  `SessionAttention::Interaction` (`crates/gui/farhelm-gui/src/session_pane.rs:716-740`), which the helm deliberately
  ignores for blocked marks (`attention.rs:76`, `R-7MAKJ`). How often common agent TUIs run with mouse reporting off is
  not verified.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Narrowing the product rule to match the module rules and
  existing user docs is a tiny, zero-risk fix, though making plain terminal clicks clear the mark is also a reasonable
  product choice if you prefer clicks to work consistently regardless of mouse reporting.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: If `fix spec`: narrow `R-KAMR0` (`CONTRACT/session-status-row.md`) to state that clicks or drags
  in a terminal clear the blocked mark only when forwarded to the running program (when mouse reporting is on), aligning
  it with `R-X79PX` and `R-7MAKJ`. If `fix spec+code`: distinguish deliberate pointer clicks in an active session pane
  from wheel scrolling so clicks clear the blocked mark even with mouse reporting off, and align `R-KAMR0`, `R-X79PX`,
  `R-7MAKJ`, and `R-0Y33Y`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-notify-abort-stores-mark-without-wake.md

- Outcome: `fix code`.
- Assessment: Confirmed in current code on main (04a8d5a6). `AgentVerb::Notify` returns `false` from `is_mutating()`
  (`crates/farhelm-proto/src/lib.rs:2650-2659`, whose comment still refers to the retired bell notice), so
  `SupervisorClient::spawn_agent_answer` (`crates/farhelm-helm/src/client.rs:2790, 2896-2898`) registers its task in
  `agent_tasks` where `abort_agent_tasks` (`client.rs:2113-2122`) cancels it on connection withdrawal. Inside
  `notify_blocked` (`crates/farhelm-helm/src/agent_requests.rs:1335-1362`), `state.store.mark_blocked(&key).await?` runs
  on the blocking SQLite thread (`crates/farhelm-helm/src/store/session_blocked.rs:201-263`), followed sequentially by
  `if marked.newly_blocked { state.manager.events().bump(); }`, `attention::cleared_marks(... &marked.evicted)`, a
  cached title lookup, and `state.ntfy.enqueue_blocked(...)`. Aborting the future while `mark_blocked` is pending lets
  the DB commit complete while skipping the revision bump, evicted-mark alert withdrawals, and alert enqueue; a retry
  sees `newly_blocked == false` and still does not bump. Whether the connection withdrawal itself promptly triggers an
  unrelated host-state bump in practice is unverified, and even then evicted alerts and the new alert remain skipped.
  Note that flipping `is_mutating()` to `true` directly would break
  `notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags` (`CONTRACT/agent-cli-core.md:574`), so a server-owned task
  or separate ownership distinction is needed under `R-S6GA7` / `R-CWTPV`.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Moving the short blocked-report sequence onto a
  server-owned task is a small fix that directly matches Farhelm's server-owned work principle without changing
  session-lock behavior, while also cleaning up a stale comment.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: Run `notify_blocked`'s mark-bump-evict-alert sequence
  (`crates/farhelm-helm/src/agent_requests.rs`) on a server-owned task per `R-S6GA7` and `R-CWTPV` without taking the
  supervisor's session change fence (preserving `notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags`), update the
  stale `is_mutating` comment in `crates/farhelm-proto/src/lib.rs`, and add a regression test proving cancellation
  during `mark_blocked` still bumps events, processes evictions, and enqueues the alert. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-switch-before-row-update-sends-no-attention.md

- Outcome: `fix spec`.
- Assessment: Confirmed in current code on main (04a8d5a6). `selection::switch_to`
  (`crates/gui/farhelm-gui/src/session_list/selection.rs:325-343`) sends `SessionAttention::Switch` only when
  `reads_waiting` is true on the app's local store row (or quick-switcher row). During the helm-to-app push window after
  the helm sees a wait or records a blocked mark, the user's switch qualifies under `R-KAMR0`
  (`CONTRACT/session-status-row.md:574-575`), `R-8XZ82` (`CONTRACT/notifications-alerts.md:250-252`), and `R-Q43TG`
  (`CONTRACT/notifications-alerts.md:57`), yet the desktop app drops the signal. Module rule `R-B7W3Y`
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md:189-198`) requires the waiting gate on the unsound rationale
  that a switch to a non-waiting row "would withdraw nothing", without accepting the propagation gap. The
  `selection.rs:36-38` comment claims the pane's `interaction` signal covers it, but `interaction` requires further
  input after the row catches up and never clears a blocked mark (`crates/farhelm-helm/src/attention.rs:76`). Practical
  helm-to-app push latency under load is unverified.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: On a local desktop-to-helm connection the propagation
  window is normally tiny, so documenting it as an accepted gap preserves zero traffic on ordinary switches with minimal
  work—though always sending the switch signal is also simple if you prefer to close the gap completely.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: If `fix spec`: update `R-B7W3Y` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) to
  replace the unsound "would withdraw nothing" rationale with an explicit accepted gap for switches during the
  helm-to-app row-update propagation window, and correct the `selection.rs` comment about interaction clearing blocked
  marks. If `fix spec+code`: remove the `reads_waiting` gate in `selection::switch_to` so every user switch in an active
  window sends `SessionAttention::Switch`, update `R-B7W3Y` accordingly, and add a test covering a switch before the row
  reads waiting. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-waiting-alert-attention-counted-from-listing.md

- Outcome: `fix spec`.
- Assessment: Confirmed in current code on main (04a8d5a6). In `crates/farhelm-helm/src/manager.rs:5924, 6016-6020`,
  `alert_policy.observe` receives `tokio::time::Instant::now()` taken after `refresh_once` and `publish_refresh` finish,
  rather than `refresh_started` (line 5924) or the remote wait start. `Policy::observe`
  (`crates/farhelm-helm/src/ntfy.rs:249-270`) records that instant as `Spell::Pending(now)` -> `Alert::started_at`, and
  `Attention::withdrawn_since_start` (`ntfy.rs:591-602`) withdraws an alert only when `last_aware >= alert.started_at`.
  Terminal input arriving before that post-refresh instant is dated earlier (`attention.rs:148`) and fails to withdraw
  the alert (though input that answers the prompt usually ends the waiting spell before settling + grace expires).
  `CONTRACT/notifications-alerts.md` `R-Q43TG` states attention counts "from the moment the wait or report began, the
  3-second settling time included", whereas `R-5M4P1` accepts late helm observation only for alert delay and `R-441ZS`
  (`crates/farhelm-helm/src/notices/INTERNALS.md:79`) uses "the spell's first Waiting reading". How often users act in
  this window without ending the wait is unverified.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Because the helm cannot reliably know the exact remote wait
  start on its own clock anyway, aligning the product wording with the existing observation-based alert rules is the
  cleanest and most accurate resolution.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: If `fix spec`: clarify `R-Q43TG` (`CONTRACT/notifications-alerts.md`) to state that for a
  detected wait, attention counts from when the helm first observes the session as waiting (aligning with `R-5M4P1` and
  `R-441ZS`). If `fix spec+code`: also pass `refresh_started` into the spell's attention-start timestamp in
  `crates/farhelm-helm/src/manager.rs` and `crates/farhelm-helm/src/ntfy.rs` (keeping the 3-second settling check
  accurate) and state the remaining host-to-helm observation gap in `R-Q43TG`. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-copy-skipped-claims-newer-copy-that-failed.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/terminal/files/copy.rs:214, FileLinks::copy
  calls components::note_clipboard_write(cx) immediately at click time before spawning the async download_bytes read
  (deliberately documented at copy.rs:27-28 and :211-214). When an earlier copy pending in another terminal finishes
  reading, copy.rs:246 compares components::clipboard_writes(cx) != started and displays SKIPPED ("Copy skipped:
  something newer was copied", copy.rs:51) with Leaves::Fading. If the newer copy fails after starting
  (TransferError::TooLarge at :255, host error at :258, or classify() rejecting binary/mismatched image bytes at :265),
  it never writes to the clipboard, making SKIPPED's user-facing text, its docstring (copy.rs:49-50), and
  CONTRACT/file-links.md R-NY7J3 / R-1JGRX ("cancelled by a newer clipboard write") false. The second terminal still
  shows its own "Copy failed:" line. Existing test a_later_clipboard_write_in_the_app_cancels_a_pending_copy
  (crates/gui/farhelm-gui/src/terminal/files/tests.rs) does not test a newer contents copy that fails.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Keeping the simple latest-click-wins rule while making
  the status text and spec truthful is a tiny change and avoids surprising clipboard overwrites from an abandoned older
  copy.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Either (preferred) reword SKIPPED in crates/gui/farhelm-gui/src/terminal/files/copy.rs:51 (e.g.
  "Copy skipped: a newer copy was started" or a wording accurate for both clipboard writes and started file copies),
  update its docstring, clarify CONTRACT/file-links.md R-1JGRX and R-NY7J3 that starting another file-contents copy
  cancels an earlier pending one at the click, and add a test covering a newer contents copy that fails; or defer
  incrementing the clipboard write counter until a copy actually writes to the clipboard. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-grid-decode-error-reconnects-forever.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) for both grid (terminal) and direct-agent streams (both findings in the file
  hold). In crates/farhelm-helm-client/src/terminal.rs:824-834, Stream::<C>::serve handles binary frame decode failures
  (`C::decode(&bytes)` returning Err) identically for both Grid and DirectAgent codecs by logging a warning and breaking
  with `Ended::Dropped { attached, skip_wait: false }`. In Stream::run (:650-679), `Ended::Dropped` never notifies the
  GUI of a protocol fault (so AttachedTerminal's R-MGAHC and DirectAgentView's R-48NJ4 fault counters are never
  incremented and the red stream-error band is never reached). Worse, if any frame decoded before the bad one
  (`attached == true` via mark_attached at :826 or :842), :654 (`if attached { self.ladder.reset(); }`) resets the
  reconnect ladder on every failure, causing an infinite 0.5 s reconnect-and-full-replay loop; if the very first frame
  fails (`attached == false`), the ladder climbs six rungs and probes every 30 s forever. This directly contradicts
  CONTRACT/terminal-core.md R-13JEK ("A stream that keeps sending messages the terminal cannot read gets the bounded
  retries, then stops on an error line with a way to retry, without re-probing") and
  crates/farhelm-helm-client/CONTRACT.md R-FCWQN ("Recovery stops instead of climbing the ladder for a non-5xx attach
  refusal (R-MSPRF) and for a stream that keeps sending unreadable messages (R-13JEK)"). Not classified clearly_settled
  because the current handling was deliberate and pinned in
  crates/farhelm-helm-client/src/terminal/tests/parity.rs:108-109 ("An undecodable message is a lost link") and
  terminal.rs:831, and fixing it involves an architectural choice (emitting a StreamEvent::ProtocolFault for GUI fault
  counters vs bounding decode faults inside helm-client's Stream). Does not match FILTER.md "Harm whose route is not
  established in shipped code" because R-13JEK and R-FCWQN explicitly specify how the client must behave on unreadable
  streams from a buggy/skewed peer. Hostile-host DoS is accepted under R-S4PS3.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The spec's own rationale—that reconnecting only replays the
  same broken message—applies even more strongly here because a post-replay decode error causes a tight half-second
  infinite replay loop; surfacing decode errors into the existing six-retry protocol-fault path aligns both streams with
  the contract.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Surface binary wire-decode errors from Stream::<C>::serve in
  crates/farhelm-helm-client/src/terminal.rs as protocol faults (for both Grid and DirectAgent codecs) rather than
  Ended::Dropped, so the reconnect ladder is not reset on `attached` and both AttachedTerminal (R-MGAHC) and
  DirectAgentView (R-48NJ4) count wire-decode faults alongside post-decode faults and stop on the red stream-error band
  after six retries without re-probing (honoring R-13JEK and R-FCWQN). Update parity.rs and add regression tests for
  both pre-attach and post-attach repeated decode errors on terminal and direct-agent streams. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-user-visible-text-errors.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6): both bundled sub-items (2 of 2) still hold, and neither is covered by a
  plan, spec exception, bug entry, or filter. (1) p02/f4: scripts/install.sh:1274 still prints "In Farhelm, click ? at
  the top of the sidebar and choose Send feedback" (mirrored in scripts/test-install-sh.sh:1524, 1923, 2049), and
  docs/install_uninstall.md:59 still says "(the gear at the top of the sidebar)", contradicting
  CONTRACT/feedback-announcements-help.md R-QDVED ("The host rail's foot has a ? button below the settings gear") and
  help_menu.rs:3. (2) r02/f4: crates/farhelm/src/main.rs:1403-1404 (`SupervisorCmd::Run`) has doc comment "Run the
  supervisor in the foreground (R-FNKWQ's no-fuss try-it path; systemd wraps this same invocation later)." and lines
  285-295 (`AgentCmd::Rename::title`) have doc comment naming "(R-EGXWB)", `CREATE_FIELD_CAP`, and
  `validate_agent_verb`. Because clap derive turns doc comments into `--help` text (verified from code; `--help` binary
  output not executed here), those internal tokens appear in `farhelm supervisor --help` and
  `farhelm agent rename --help`.
- Decision: Accepted Q5 per-item recommendation (`fix code`: Both are quick, low-risk user-facing polish fixes that
  remove obvious rough edges for first-time installers and CLI users.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of the
  queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: (1) Update scripts/install.sh:1274 (and matching assertions in scripts/test-install-sh.sh,
  leaving scripts/fixtures/install-v0.27.0.sh untouched) and docs/install_uninstall.md:59 so they place `?` and the
  settings gear at the foot of the navigation rail (matching R-QDVED). (2) Clean the user-facing clap doc comments on
  `SupervisorCmd::Run` and `AgentCmd::Rename::title` in crates/farhelm/src/main.rs, moving spec rule IDs and internal
  symbol commentary into `//` comments so `--help` stays clean. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-drift-codex-server-outlives-killed-case.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:25-31,
  execute() runs base_session() first and then codex_command_tree_probe(). DAEMON_SCOPE_MAX (lines 310-314) is hardcoded
  to "--property=RuntimeMaxSec=720" with the comment "The whole case cannot outlive that limit, so neither may the
  server." In with_private_codex_daemon (lines 612-631), that fixed 720 s property is inserted into the transient scope
  created only once codex_command_tree_probe() begins. Because systemd counts RuntimeMaxSec from scope activation, if
  base_session() ran for T seconds before the probe started and the drift runner's 720 s timeout kills the test process,
  the detached private Codex server can live up to T additional seconds past the case's timeout (and similarly up to 720
  s after a Ctrl-C). Systemd's RuntimeMaxSec semantics are confirmed by documentation, not executed here. No spec rule
  governs this drift-test helper timeout.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Passing the remaining budget from case start is a few lines
  and makes the timeout match what the comment already promises.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs, either record the case start time
  in execute() and pass the remaining 720-second budget (clamped to a small floor) as RuntimeMaxSec to
  with_private_codex_daemon, or update the DAEMON_SCOPE_MAX comment (and docs/harness-drift-tests.md if it states the
  tighter bound) to describe the actual per-scope 720-second bound accurately. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-spec-for-tooling-gaps.md

- Outcome: `fix code`.
- Assessment: All 6 of 6 sub-items confirmed on main (04a8d5a6): (1) c15/f1: owners_of() in scripts/spec-for:1532-1536
  has no directory check, so passing an existing directory inside a mixed dir (verified live read-only:
  `python3 -B scripts/spec-for crates` exits 1 with "error: new file in mixed directory . must be claimed by a module's
  `owns` (crates)" and "-> modules none"). (2) c15/f2: old_citations() in scripts/spec-for:3159-3161 skips any mention
  whose prefix has `/` other than pure `./`/`../`, letting `spec-lore/frozen/SPEC.md` and
  `spec-lore/frozen/SPEC_impl.md` bypass Check 12 (latent gap; no live hits outside exempt paths). (3) c17/f1:
  crates/gui/farhelm-gui/CONTRACT.md:69-71 marks tests/goldens.txt as `[[bookkeeping]]`, contradicting
  scripts/spec-for:122-124 ("Test code and format fixtures are never marked, even where a test directory holds them",
  though line 123 also says "a marked list may itself live under `tests/`"). (4) c16/f1:
  NewIdTest.test_minted_ids_avoid_used_ones_and_each_other (scripts/test-spec-for.py:3401-3407) checks 50 random draws
  from 32^5 (~33.5M) against 32 used IDs (~5e-5 collision odds if both guards were deleted). (5) c16/f2:
  test_any_test_covers_the_repositorys_test_naming_conventions (scripts/test-spec-for.py:511-525) uses only
  omp-conversation.test.mjs for *-tests/, which already matches *.test.mjs. (6) c16/f3: scripts/test-spec-for.py has no
  byte-budget tests for split CONTRACT/ or INTERNALS/ directories summed across parts, root INTERNALS.md, or non-global
  product parts (ROOT_PART_BUDGET); only global part (line 2724) and single-file module specs are tested.
- Decision: Accepted Q6 per-item recommendation (`fix code`: All six gaps are straightforward, well-scoped fixes in one
  Python tool and its test suite, and fixing them keeps spec routing and structural checks trustworthy for agents.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In scripts/spec-for, scripts/test-spec-for.py, and (if chosen)
  crates/gui/farhelm-gui/CONTRACT.md: (1) handle existing directory inputs in owners_of/resolve (either routing them or
  giving a clear directory-not-allowed error rather than the mixed-dir new-file error); (2) flag
  spec-lore/frozen/SPEC*.md citations in old_citations(); (3) either drop the [[bookkeeping]] mark on tests/goldens.txt
  or document the generated golden-list exception explicitly in scripts/spec-for; (4) inject/mock chooser randomness in
  test_minted_ids_avoid_used_ones_and_each_other to force both a used-ID hit and a duplicate; (5) add a non-.test.* file
  under a *-tests/ directory (e.g. scenarios.mjs) to test_any_test_covers_the_repositorys_test_naming_conventions; (6)
  add Check 8 byte-budget tests for a split module summing over budget across parts, root INTERNALS.md, and a non-global
  product part. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-boat-harness-comment-and-test-overclaims.md

- Outcome: `fix code`.
- Assessment: Both (2 of 2) sub-items confirmed on main (04a8d5a6). (1) c18/f1: In scripts/boat/boat-tests.ts:1013-1063,
  the target-directory test docstring still states "Pins when a link is made, that a path which would clobber the source
  or the tree is refused before anything is packed, and that the command lists what it creates for reset.sh before
  creating it", but the test calls only pure helpers (targetAlias, unpackCommand, warmTreeCommand). The actual pre-pack
  refusal lives in the untested import.meta.main block (lines 815-821) and runLease (lines 551-552); removing lines
  815-821 would leave all tests passing and delay refusal until sandbox unpack after build, upload, and reset. (2)
  c18/f2: scripts/boat/sandbox/reset.sh:9-11 still opens with "Nothing here touches /tmp/farhelm-tmp", directly
  contradicting lines 49-53 (pkill on recorded tree paths) and lines 65-70 (`sudo -n rm -rf -- "$path"` on recorded
  paths from $H/stage/tree, which for agent workspaces live under /tmp/farhelm-tmp) and the later accurate comment at
  lines 59-64. No spec rule governs these comments/tests.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Both fixes are tiny and prevent future maintainers from
  misreading what the root-privileged reset script deletes or assuming the pre-pack guard is pinned by tests.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In scripts/boat/sandbox/reset.sh, reword lines 9-11 to state that reset never wipes
  /tmp/farhelm-tmp wholesale, only the recorded tree and target symlink from the last unpack. In
  scripts/boat/boat-tests.ts, either extract the pre-pack path check from import.meta.main into an exported preflight
  helper and cover it in the test, or narrow the test docstring at line 1013 so it no longer claims to pin the pre-pack
  ordering. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-focus-return-change-loose-ends.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed against main (04a8d5a6): all 9 reviewer findings (10 sections including the commissioner note on
  R-RDWSH) from trailing-focus-return-change-loose-ends.md (post-#5208 / commit 182bf603e2) still hold; 0 are fixed on
  main and 0 are covered by BUGS.md, FILTER.md, TODO.md Planned, or any plan in plans/queue/ (including
  visible-control-actions.md). Verified sub-items (9/9 + 1 commissioner note still hold): 1. [c19/f4, behavior+spec]
  Marked bar bulk Stop/Delete question: crates/gui/farhelm-gui/src/session_list/bulk.rs:936-961 (bar_question_return ->
  ask_bulk -> Question::returns_to -> prompt.rs:608-615 ReturnTo::Always) unconditionally returns focus to the bar's ⋯
  (or action button when no ⋯ is drawn) via focus.rs:1871-1879. Commit 182bf603e2 deliberately retained this ("The bulk
  question keeps returning to the marked bar's menu (R-0Q647)"), but CONTRACT/keyboard-focus.md R-DK175 (lines 90-91,
  458-470) allows no exception and R-ZQNZD (lines 15-16, 134-138) makes crates/gui/farhelm-gui/src/prompt/CONTRACT.md
  R-0Q647 (lines 80-81, 345-352) yield, and R-0Q647 states no rationale. 2. [c09/f4, behavior+spec] Templates editor
  save-before-leaving question: crates/gui/farhelm-gui/src/templates/dialog.rs:558-590 (ask_leave) calls
  Question::returns_to(name) -> ReturnTo::Always(name), so Keep editing / Escape always focuses the Name field even when
  departing from Model/Command via Escape or macOS click. Neither CONTRACT/templates.md R-W310D (lines 80-81, 363-373)
  nor crates/gui/farhelm-gui/src/templates/INTERNALS.md R-1AB5B (lines 129-130, 563-567) records this exception to
  R-DK175. Minor correction to reviewer's side claim: templates/leave_tests.rs:86-137
  (every_departure_from_an_unsaved_draft_asks_first) actually departs from non-name controls (row click, New, Duplicate,
  Close under Linux click rule, after clicking a model suggestion) before asserting name_focused(cx), so returning to
  Name from outside-editor clicks was deliberately tested, whereas departing via Escape from a non-name editor field is
  untested and unstated. 3. [p07/f4 + commissioner note m02/f2, spec] CONTRACT/keyboard-focus.md R-M8STH (lines 77-78,
  410-413) and CONTRACT/session-view.md R-RDWSH (lines 119-120, 493-496) state Escape on session-header questions
  returns focus to the terminal (implemented via ReturnTo::HomeOnEscape in session_pane/header.rs:967 and
  focus.rs:1823-1828), even when the header button held focus, without cross-referencing R-DK175 as an exception (and
  R-DK175 does not mention R-M8STH). 4. [c09/f1, spec] CONTRACT/session-view.md R-RGF7Y (lines 47-48, 251-254) still
  says Add a remote host and Send feedback "get focus back when the dialog closes", contradicting
  welcome/content.rs:106-126 -> hosts/add.rs:371 & feedback.rs:174 (ReturnTo::Control) + focus.rs:1864-1868 under macOS
  clicks (R-DK175, R-4DGJ9). 5. [c19/f2, spec+comments] CONTRACT/session-status-row.md R-HHT6W (lines 32-33, 249-258)
  and crates/gui/farhelm-gui/src/session_list/pins.rs:23-25, 367-369 still state an accepted Move keeps focus on the
  row's menu button, whereas close_menu uses ReturnTo::Control(button) (session_list/menu.rs:514), so macOS clicks and
  right-clicks return focus where it was before opening per R-DK175. 6. [c09/f2, test+comment]
  crates/gui/farhelm-gui/src/focus_tests.rs:3742-3780
  (a_dialog_naming_a_control_no_longer_drawn_returns_focus_to_its_opener) uses open_naming (ReturnTo::Control, line
  3438) with focus on `elsewhere` rather than `named`, so focus.rs:1864-1868 short-circuits before the drawn check at
  lines 1871-1879. No test exercises ReturnTo::Always when its named control stops drawing (prompt_tests.rs only calls
  returns_to at lines 1298 and 3446 with drawn/inline controls), contradicting prompt_tests.rs:1217-1218. 7. [c09/f3,
  comments] Four stale comments remain: rail_notices.rs:24-25 ("Escape, the bell and Close return focus to the bell"),
  rail_notices.rs:908-909 ("return focus to the bell when the feedback dialog closes"), welcome/content.rs:43 ("The host
  and feedback dialogs each return to the link that opened them"), and session_pane/header.rs:28-30, 35-36 (caret menu
  and launcher focus return). 8. [c19/f1, comments] Seven stale comments remain: hosts/menu.rs:126-128, 450, 537-538,
  565; session_list/menu.rs:200-205 (Opening::Button vs Context); session_list/rename.rs:96; and
  session_list/host_rail/avatar_menu_tests.rs:2 ("Escape returns focus to the avatar", contradicting lines 62-66,
  92-94). 9. [r08/f4, comments] Two comments retain R-TB8SP's old caret wording: session_pane/header_tests.rs:1958
  (shifted from 1903; quotes "Cancelling Restart with returns to that persistent caret") and
  session_pane/header.rs:28-29 (same site as c09/f3 item 4). 10. [c09/f5, comment citation]
  crates/gui/farhelm-gui/src/notices_bell.rs:27 still cites R-B3WX3 for the session row's notification bell list;
  R-B3WX3 (CONTRACT/notifications-notices.md:119-120, 463-467) governs rail-bell session ceiling notices' Send feedback
  dialog (rail_notices.rs:910), whereas R-0NJM3 (lines 68-69, 323-325) plus R-DK175 govern closing the session bell's
  list.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: All nine findings are real leftovers from the
  focus-return change and are small to resolve together. A combined spec-and-code pass lets you settle the two
  behavioral exceptions explicitly (deciding whether the bulk prompt and Templates leave prompt should follow the
  general focus-return rule or be documented as exceptions), bring the stale spec rules and comments back in line, and
  restore test coverage for the disappeared-control fallback.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: 1. Settle the two ReturnTo::Always confirmation behaviors per the maintainer's decision: - Bulk
  Stop/Delete from the marked bar (session_list/bulk.rs, prompt/CONTRACT.md R-0Q647, CONTRACT/keyboard-focus.md
  R-DK175/R-ZQNZD): either change to return focus where it was before opening (rewording R-0Q647) or explicitly document
  R-0Q647 as a reasoned exception in CONTRACT/keyboard-focus.md and R-0Q647. - Templates editor leave question
  (templates/dialog.rs, CONTRACT/templates.md R-W310D, templates/INTERNALS.md R-1AB5B, CONTRACT/keyboard-focus.md
  R-DK175): either return focus to the opener when it is still inside the editor (falling back to the Name field only
  when the opener left the editor, e.g., another row or Close on Linux) and add regression coverage for Escape from a
  non-name field, or document the Name-field return as an explicit reasoned exception. 2. Cross-reference
  CONTRACT/keyboard-focus.md R-M8STH and CONTRACT/session-view.md R-RDWSH with R-DK175 so Escape-to-terminal on
  session-header questions is an explicit exception. 3. Reword CONTRACT/session-view.md R-RGF7Y and
  CONTRACT/session-status-row.md R-HHT6W (and session_list/pins.rs comments) to defer to R-DK175 (returning to the link
  / row menu button only if it held focus). 4. Repair
  crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_naming_a_control_no_longer_drawn_returns_focus_to_its_opener (or
  add a dedicated ReturnTo::Always test) so the undrawn-control fallback at focus.rs:1871-1879 is actually exercised,
  and keep prompt_tests.rs:1217-1218 accurate. 5. Update stale focus-return comments in rail_notices.rs (lines 24-25,
  908-909), welcome/content.rs (line 43), session_pane/header.rs (lines 28-30, 35-36), session_pane/header_tests.rs
  (line 1958), hosts/menu.rs (lines 126-128, 450, 537-538, 565), session_list/menu.rs (lines 200-205),
  session_list/rename.rs (line 96), and session_list/host_rail/avatar_menu_tests.rs (line 2). 6. Replace the wrong
  R-B3WX3 citation in notices_bell.rs:27 with R-0NJM3 (or R-DK175 alone), and optionally cite R-B3WX3 on
  rail_notices.rs::feedback_notice_entry. 7. Run `python3 -B scripts/spec-for check` and focused GUI
  focus/prompt/templates tests for any code or test edits. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-stale-open-question-comments.md

- Outcome: `fix code`.
- Assessment: Confirmed on 04a8d5a6: 6 of 6 locations (5 of 5 reviewer records) still hold; 0 fixed, 0 covered. (1)
  crates/farhelm-supervisor/src/agent_kind/goose.rs:95-96 still says `(an open question, R-Y307A)`; R-Y307A
  (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:94-95, 183-194`) and R-SRHNS
  (`CONTRACT/session-creation.md:458-472`) were settled in 542278a54 (#5199) as R-SRHNS's one named exception. (2)
  crates/gui/farhelm-gui/src/session_list.rs:149-150 still says
  `The session pane makes New the focus target when the helm confirms the fleet is empty (R-R9CNH leaves which control is home there open)`;
  R-R9CNH (`CONTRACT/keyboard-focus.md:56-57, 330-340`) settles on Welcome's Start a session (no home while disabled),
  matching `session_pane.rs:284, 588` and `session_pane/tests.rs:698-808`. (3)
  crates/gui/farhelm-gui/src/session_pane.rs:74-75 still says
  `(R-R9CNH, which leaves the empty fleet's home an open question)`. (4)
  crates/gui/farhelm-gui/src/templates/armed_tests.rs:453-454 still says
  `(whether it fades is that rule's open question)` for R-CST41, which
  `CONTRACT/templates-quick-launch.md:116-117, 509-523` settled as a 200 ms fade at full size with no entrance motion
  under reduced motion. (5) crates/gui/farhelm-gui/src/trash/cue.rs:3-5 still says
  `(whether the row's dashed outline first flies into the trash is that rule's open question)` for R-Z7E2H, which
  `CONTRACT/checkouts-trash.md:93-95, 372-382` now requires with the wiggle-only implementation recorded as a known gap
  waiting on R-MM3BQ. (6) crates/gui/farhelm-gui/src/trash/tests.rs:284-285 still quotes pre-542278a54 R-HHXP7 wording
  omitting continued rechecks after a failed read (`CONTRACT/checkouts-trash.md:87-88, 354-365`; settled in #5199 and
  implemented in 0d9f33249 / #5200, while the adjacent test at `:344-349` already cites the updated wording).
- Decision: Accepted Q5 per-item recommendation (`fix code`: All six locations are quick, mechanical comment-only edits
  that fit in one tiny PR with zero runtime risk. Updating them prevents future contributors and agents from treating
  settled decisions as provisional or mistaking the empty-fleet focus target for the sidebar's New button.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate. Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Update all 6 stale comment/docstring locations to match the settled spec rules: (1)
  crates/farhelm-supervisor/src/agent_kind/goose.rs:95-96 (R-Y307A as named exception to R-SRHNS); (2)
  crates/gui/farhelm-gui/src/session_list.rs:149-150 (Welcome's Start a session home per R-R9CNH); (3)
  crates/gui/farhelm-gui/src/session_pane.rs:74-75 (drop open-question clause on R-R9CNH); (4)
  crates/gui/farhelm-gui/src/templates/armed_tests.rs:453-454 (drop open-question clause on R-CST41's 200 ms fade); (5)
  crates/gui/farhelm-gui/src/trash/cue.rs:3-5 (state R-Z7E2H requires the outline flight and wiggle-only is its known
  gap waiting on R-MM3BQ); (6) crates/gui/farhelm-gui/src/trash/tests.rs:284-285 (align quoted R-HHXP7 text with current
  wording including failed reads). Comment-only change; run python3 -B scripts/spec-for check and formatting checks;
  remove review_feedback_queue/trailing-stale-open-question-comments.md and its INDEX.md entry. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-citation-rewrite-misattributions.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6): all 27 reviewer records (r01/f1 through r10/f1 plus c12/f1, spanning
  ~70 locations) still hold, with zero records fixed since reviewed commit 0707b891. Minor drift noted on main: line
  numbers shifted in several edited files; r10/f1 items (6)-(7) (R-QT6HH / R-X6VMT quotes) moved verbatim from
  crates/gui/farhelm-gui/src/terminal/attached.rs to crates/gui/farhelm-gui/src/terminal/chrome.rs:163-167; in r07/f4,
  crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs:1574 collapsed `nightly` to `nightly` (one space per
  side, which still renders as `nightly` in CommonMark and disagrees with `set_query(main.cx, " nightly ")` on line
  1583) rather than zero spaces in source; in r02/f2, R-4JAN2 now includes Antigravity (ACP), but AgentKind in
  crates/farhelm-proto/src/lib.rs:1855-1906 still contains Omp and Custom outside R-4JAN2. Breakdown of the 27 records:
  (a) Substantive wrong/neighboring rule IDs or misleading claims: r01/f1 (agent_requests.rs:7834 cites R-HFCDH instead
  of R-QK3AE), r01/f3 (terminal.rs:471,501 cites R-D7EJM instead of R-PSX9S; proto/src/io.rs:27 says R-FA3JX/R-7VNHE cut
  only viewers that stop consuming entirely), r02/f1 (proto/src/lib.rs:979,8108 cites R-RSKP3 exit-code rule for Unknown
  liveness), r02/f2 (proto/src/lib.rs:1855 AgentKind doc omits Omp/Custom from R-4JAN2), r02/f6
  (proto/src/lib.rs:396-398 claims R-H5R6G asks list be "rendered WHOLE" while R-H5R6G says holding does not mean
  drawing), r02/f7 (hook_identity.rs:2998-3002 quotes R-3XDE5 under R-H4XZZ), r03/f2 (text_input.rs:95 quotes R-T7BJX
  without citing it), r04/f1 (hosts/remove.rs:61,283, hosts/environment_tests.rs:365,
  docs/gpui/parity/settings-and-hosts.md:1799,2086 attribute Delete sandbox/container start-on-Cancel to R-4PAGG, while
  R-4PAGG is unexpected risk and R-YNKQ8 says host removal starts on confirming button), r04/f2 (hosts/settings.rs:45,
  settings/tests.rs:441 cite auto-update switch R-CST9V instead of R-ZAXXN/R-68T9A), r05/f1
  (launcher/environment_tests.rs:215 R-W2PMD; recents_view_tests.rs:385,428 R-CHJ9S), r06/f2 (filters/tests.rs:146
  R-EJKGK; operations.rs:141-143 CONTRACT/agent-cli-approvals.md vs R-3YG60; rail_notices/tests.rs:760 R-Q48J6 missing
  R-0GZCQ), r06/f3 (list_tests.rs:133 points to gui/INTERNALS.md instead of R-DQE7Y in focus/INTERNALS.md), r07/f1
  (stop.rs:15 credits R-9BG71 with R-7KJS4's acceptance), r07/f2 (selection.rs:36 cites R-JGNN8 instead of R-Q43TG),
  r08/f1 (session_list/tests.rs:959 quotes R-KD04V under R-J5DDH/R-SWM7Z), r08/f3 (card_tests.rs:1593 cites
  CONTRACT/keyboard-focus.md instead of R-KB8RG), r08/f5 (header_tests.rs:4076 cites R-KG94Z/R-51HMW for reset
  forgetting text-size hold; R-TH7YZ states it for sidebar only, R-PFA82 covers UI-session teardown), r08/f6
  (session.rs:296 R-CTQCG vs R-269TH; settings.rs:32 R-GP73S vs R-ZAXXN; recipe_tests.rs:901 R-JXQ38 vs R-327ED), r09/f1
  (sounds.rs:10 R-48FS7 vs R-85PA5; templates/armed.rs:234 R-Y78T9 vs R-B589R; sidebar.rs:3 R-HMEQP/R-SJJ3S;
  dispatch_tests.rs:1167 R-Y78T9 vs R-RTA1T), r09/f3 (templates/editor.rs:24, editor_tests.rs:880,1490 cite
  initial-prompt rule R-FFS9P for all template text fields, matching R-FFS9P's own enforced_by but wider than its text),
  r10/f1 item 16 (docs/gpui/screenshot-scenes.json:2378 calls R-8JZA6 an "accepted gap" when layers/CONTRACT.md marks it
  a "Known gap"), and c12/f1 (crates/farhelm-common/src/supervisor_socket.rs:134 falsely states the crate's tests spawn
  no processes, while crates/farhelm-common/src/files.rs:1245,1607 both call Command::new). (b) Stale verbatim quotes
  from retired root spec or PLAN_M6 under rule IDs whose substance mostly matches: r01/f2 (6 locations, including
  R-MYHGM "marked stale", R-08DR0 "host-unreachable notice", R-9A5T9 "names are never a refusal", R-93YW1
  "ask-don't-guess"), r03/f1 (~20 locations, also including wrong-rule quotes at desktop/updates.rs:9 R-WJQWR vs
  R-AP3N5, feedback/tests.rs:257,280,406, focus_tests.rs:1981 R-YNKQ8 vs R-9K1CK), r07/f3 (8 locations, also missing
  R-P951M and R-AVK7G), and r10/f1 items 1-15,17 (including files/tests.rs:1247 R-VSRPH vs R-MMYJW,
  trash/listing/tests.rs:475-476 missing R-WC0GZ, gui-e2e-smoke.py:1174-1176 R-0JGEP vs R-7RRYK). (c) Prose/docstring
  breaks: r01/l3 (manager.rs:2994-2995 dropped verb "and R-1QVQG never the session list") and r07/f4
  (quick_switcher/tests.rs:1574 collapsed spaces in `nightly`). (d) Four small spec gaps surfaced: r04/f1 (Delete
  sandbox/container focus on Cancel vs R-YNKQ8/R-4PAGG), r08/f5 (reset forgets text-size hold missing from
  R-KG94Z/R-51HMW), r09/f3 (R-FFS9P text scoped to prompt despite every-field enforced_by test), and r06/f2 item 1
  (whole-query replacement on PUT /ui/session-query missing from ui_channel/CONTRACT.md).
- Decision: Accepted Q5 per-item recommendation (`fix spec+code`: Misleading rule links, false concurrency comments, and
  calling an open gap accepted can cause future contributors or automated compliance checks to undo intentional
  safeguards (such as starting sandbox deletion on Cancel or retrying a socket test across process forks). Fixing both
  the comments and the four small specification wording gaps keeps the codebase and specification aligned in one pass;
  alternatively, you can scope the fix to only the substantive misattributions and spec gaps to avoid low-value
  quote-rewording churn, or discard the whole bundle if comment cleanup is not worth the effort right now.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate. Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Fix the confirmed comment, citation, and prose defects across all 27 records in
  trailing-citation-rewrite-misattributions.md (including the two moved comments in
  crates/gui/farhelm-gui/src/terminal/chrome.rs:163-167, the false process-spawning comment in
  crates/farhelm-common/src/supervisor_socket.rs:134, the "accepted gap" vs "Known gap" wording for R-8JZA6 in
  docs/gpui/screenshot-scenes.json:2378, the dropped verb in crates/farhelm-helm/src/manager.rs:2994-2995, and the
  `nightly` code span in crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs:1574). Replace stale verbatim
  quotes with either the cited rule's current text or unquoted paraphrases. Reconcile the four surfaced spec gaps: (1)
  clarify in CONTRACT/keyboard-focus.md (R-YNKQ8 / R-4PAGG) whether deleting a disposable sandbox or container starts
  focus on Cancel; (2) state in R-KG94Z (or R-51HMW) that a reset forgets an unanswered terminal text-size hold,
  matching R-TH7YZ; (3) widen R-FFS9P (or add a companion rule in CONTRACT/templates.md) so the invisible-formatting
  escaping and remove-then-add reset apply to every template editor text field, matching its enforced_by test; and (4)
  state whole-query replacement for PUT /ui/session-query beside R-EJKGK in
  crates/farhelm-helm/src/ui_channel/CONTRACT.md (or stop citing R-EJKGK for it). Run
  `python3 -B scripts/spec-for check` and remove the feedback item and its INDEX.md entry in the same change. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-module-manifests-under-declare.md

- Outcome: `fix spec`.
- Assessment: Partly correct on current main (`04a8d5a68`): 42 of 43 bundled reviewer sections still have confirmed gaps
  (37 wholly open, 5 partly fixed), while 1 section is fully fixed on main. Summary of the 43 sections across three
  trailing review passes (29 original from `b2d540a8..0707b891`, 3 additions through `c077ca07`, 11 follow-ups through
  `f677bd92`): - **Fully fixed on main (1 section):** - `m10/f4`: `crates/farhelm-supervisor/src/store/CONTRACT.md` now
  declares `hosts-connection` in `implements` (fixed in `65877eaec`, #5306). - **Partly fixed on main (5 sections):** -
  `m01/f2`: `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` gained `security` in `implements` (`6e9144dd0`, #5234),
  fixing its primary claim; its secondary note that `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` omits `security`
  remains open (also filed separately as `link/l22`). - `m06/f4`: `crates/farhelm-helm/src/credentials/CONTRACT.md`
  gained `crates/farhelm-helm/src/sessions` in `depends` (`15f6ee58e`, #5226); still omits
  `crates/farhelm-helm/src/tensorlake` (`credentials.rs:128,182` and `provisioning/credential_delivery.rs` still import
  `tensorlake::recipes`). - `m07/f1`: `crates/farhelm-helm/src/environment/CONTRACT.md` gained
  `crates/farhelm-helm/src/credentials` in `depends` (`15f6ee58e`, #5226); `environment` still omits `approvals`,
  `sessions`, and `session_list` (`sessions/sandbox.rs`, `environment/podman_probe.rs`), and
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` still omits `crates/farhelm-proto` and
  `crates/farhelm-helm/src/session_list`. - `m11/f3`: `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` gained
  `harness-grok` in `implements` (`65877eaec`, #5306); still omits `harness-codex` (R-WVNE3). - `p05/f2`:
  `service/capture` gained `harness-grok` (`65877eaec`, #5306), but still omits `harness-codex`, `harness-omp`,
  `harness-muse`, `harness-antigravity`, `harness-custom`; `procs/CONTRACT.md` still omits `harness-custom` and
  `harness-antigravity` (`procs/positional.rs` still has `PositionalReporter::Custom`); `launch/CONTRACT.md` and
  `service/sweep/CONTRACT.md` still omit `harness-claude`. - Note on `m12/f12`:
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` gained
  `exports = ["crates/farhelm-supervisor/src/service/core/host_handover", "crates/farhelm-supervisor/src/service/core/host_launch"]`
  in `e527fe255` (#5247), making `host_launch` now reachable from `service/sweep`, though `service/sweep/CONTRACT.md`
  still omits `service/core`, `service/core/host_launch`, and `service/capture` from `depends`. - **Wholly open on main
  (37 sections):** - High-sensitivity `implements` / participant gaps: `m12/f11` (`service/core/host_launch/CONTRACT.md`
  lacks `environments-credentials` in `implements`, `farhelm-common` and `agent_kind` in `depends`, and
  `crates/SHARED/agent-credentials.md` lacks `host_launch` in `participants`); `m07/f3` (`helm/environment` and
  `helm/tensorlake` lack `environments-credentials` for R-JABXZ / R-CZ971); `p05/f3` (`gui/approvals`,
  `gui/session_list`, `helm/store`, `helm/preferences` lack `session-identity`); `p01/f3` (`helm/manager` and
  `gui/hosts` lack `agent-cli-approvals`; `gui/approvals` lacks `agent-cli-core`); `link/l22` (`gui/approvals` lacks
  `security`); `agents/l5` (`helm/launches` lacks `agent-cli-approvals`); `restore/r10` (`supervisor/direct_agent` lacks
  `destructive-consent`, verified `direct_agents.rs:1732-1733`); `link/l7` (`helm/sessions` lacks `security` for
  `tunnels.rs` / R-ZRGPV). - Other `implements` gaps: `m01/f4` (`farhelm-grid-model` lacks `open-url-and-tunnels` and
  `depends` on `crates/farhelm-proto`); `m09/f1` (`supervisor/launch` lacks `terminal-tabs`); `m10/f3`
  (`supervisor/hosts` lacks `session-view` for R-KXZG3); `p04/f3` (`helm/manager`, `gui/hosts`, `supervisor/service`,
  `helm/store`, `helm/provisioning` lack `environments-containers` and/or `environments-sandbox-sessions`); `p06/f4`
  (`helm/provisioning` lacks `host-operation-waits`); `p07/f2` (`gui/focus` and `gui/layers` lack
  `templates-quick-launch`); `p08/f4` (`helm/ui_channel` lacks `session-view`); `p08/f5` (`gui/layers` lacks
  `session-status-row`); `g15/f8` (`supervisor/launch`, `service/core/host_launch`, `service/core/host_handover` lack
  `direct-agents` — note `g15/f8`'s summary-vs-detail part on R-HQJ57/R-E956A is tracked separately in
  `trailing-direct-agent-spec-summary-mismatches.md`); `g22/l2` & `g23/f5` (`gui/focus`, `gui/desktop`, `gui/store` lack
  `direct-agents`); `link/l21` (`gui/layers` lacks `open-url-and-tunnels`); `retire/r5` (`helm/store` lacks
  `harness-cursor` and `depends` on `crates/farhelm-proto/src/launch`); `retire/r6` (`helm/environment` lacks `depends`
  on `helm/sessions` and `implements` `harness-cursor`); `ready/r9` (`farhelm-proto/src/direct_agent` lacks
  `sessions-restart` for R-MG4R6 / R-TK73X); `slash/l8` (`gui/layers` lacks `direct-agents`). - `depends`-only gaps:
  `m01/f3` (`gui/hosts`, `gui/focus`, `gui/desktop`, `gui/approvals`); `m03/f1` (`gui/templates`, `gui/terminal`,
  `gui/settings`, `gui/store`); `m06/f3` (`helm/launches` -> `helm/manager`); `m10/f2` (`supervisor/hosts` ->
  `farhelm-common`, `dir.rs:26`, `stop.rs:105`); `m12/f9` (`service/status` -> `launch`, `service/sweep`); `m12/f10`
  (`service/core/host_handover` -> `launch`, `host_launch`, `service/sweep`, `service/status`); `m12/f12`
  (`service/sweep` -> `service/core` / `host_launch`, `service/capture`); `m13/f2` (`farhelm-helm-client` ->
  `farhelm-proto/src/launch`); `link/l19` (`gui/approvals` -> `farhelm-input-mapping`). - Non-array / structural items:
  `m11/f2` (five hook-injection rules R-ACMZQ, R-YD5T9, R-T37C2, R-KRQ5X, R-QGPGP still sit in
  `crates/farhelm-supervisor/src/service/capture/INTERNALS.md:130-142` while their code lives in `service/core.rs` and
  `agent_kind/*.rs`); `m12/f1` (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:16-29` `[[owns]]` move claims
  for `session_hosts.rs` and `teardown.rs` still cite nonexistent `service/teardown/`); `link/l11`
  (`website/CONTRACT.md:104-105,148-149` `[[docs]]` entries for `security-model.md` and `settings.md` still omit
  `open-url-and-tunnels`). - Verification of `p05/f1` (originally unverified): `CONTRACT/harness-shells.md` R-T1YQK
  explicitly cites `crates/farhelm-supervisor/src/service/ticker.rs` tests (owned by `service/status`), confirming
  `harness-shells`; `CONTRACT/harness-opencode.md` R-ZMSBZ promises generic activity status via `service/status` +
  `agent_kind` with no OpenCode-specific code in `service/status`, making `harness-opencode` a judgment call.
  `python3 -B scripts/spec-for check --warnings` exits 0 with 0 errors and 307 warnings. Confirmed via
  `scripts/spec-for` that `host_launch.rs` still omits `environments-credentials`, `agent-credentials`, `direct-agents`,
  `farhelm-common`, and `agent_kind`.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Updating the remaining confirmed manifests, documentation
  mappings, and rule placement strengthens automated spec-compliance reviews on sensitive areas (credential delivery,
  sandbox preparation, approvals, destructive confirmations, security escaping, and hook injection) with zero runtime
  code changes. Because adding many links can enlarge routed review bundles and a few placements involve minor judgment
  calls, confirming full vs. scoped cleanup with the maintainer is worthwhile.) on the 2026-12-12 triage page
  (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as much as possible so spec
  reviewers for remaining work see these fixes first.
- Completion criteria: Update the remaining confirmed manifest and spec-tree routing gaps from
  `review_feedback_queue/trailing-module-manifests-under-declare.md` (skipping entries already present on `main`:
  `m10/f4`, `m01/f2` `hosts` + `security`, `m06/f4` `credentials` + `sessions`, `m07/f1` `environment` + `credentials`,
  `m11/f3`/`p05/f2` `capture` + `harness-grok`, and `m12/f12` `service/core` `exports`): 1. Add the confirmed missing
  `implements` and `depends` entries across the ~30 affected module `CONTRACT.md` manifests (settling the minor scoping
  choices explicitly: `p05/f1` add `harness-shells` to `service/status` and decide `harness-opencode`; `retire/r6` map
  `harness-cursor` to the owning admission boundary; `m12/f12` add `service/core`, `service/core/host_launch`, and
  `service/capture` to `service/sweep`; `p08/f5` add `session-status-row` to `layers` or relocate R-A6A1B). 2. Add
  `crates/farhelm-supervisor/src/service/core/host_launch` to `crates/SHARED/agent-credentials.md` `participants`
  (`m12/f11`). 3. Relocate the five hook-injection rules (`R-ACMZQ`, `R-YD5T9`, `R-T37C2`, `R-KRQ5X`, `R-QGPGP`) from
  `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` to
  `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` and/or
  `crates/farhelm-supervisor/src/service/core/INTERNALS.md` where their implementing code lives (`m11/f2`). 4. Fix the
  two stale `[[owns]]` move-claim destinations in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` from
  `service/teardown/` to `service/sweep/` (`m12/f1`). 5. Add `open-url-and-tunnels` to the `security-model.md` and
  `settings.md` entries in `website/CONTRACT.md` (`link/l11`). 6. Run `python3 -B scripts/spec-for check`, verify
  `scripts/spec-for` routes the newly linked sensitive paths (`host_launch.rs`, `environment`, `tensorlake`,
  `direct_agents.rs`, `approvals`, `layers`, `website/CONTRACT.md`), and verify must-read bundle sizes do not regress
  past sharding limits unexpectedly. No product code changes. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-startup-sweep-approval-list-incomplete.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6): all 3 bundled reviewer records (s01/f1, m10/f1, m12/f4) still hold.
  INTERNALS.md:438-452 (R-7NVTN) forbids adding start-up leftover sweeps or inter-process locking without maintainer
  approval and enumerates "Approved so far" as five start-up sweeps (R-AVBFC, R-TTSY5, R-1172X, R-RNNTW, and R-45HRB
  added since the reviewed commit) and one ownership marker (R-5CNBG). Module specs and code still require unlisted
  start-up sweeps and inter-process locks: attachment reconciliation (crates/farhelm-supervisor/src/attachments.rs:442
  `reconcile_at_startup`), repo-cache sweep and permanent flocks (checkouts/INTERNALS.md R-47P4S, R-PVFKG, R-Y79FZ,
  R-VSHMY/R-WJ7CX), spare-claim cleanup and leftover build artifacts (R-X4J3N, R-RAZEW, checkouts/CONTRACT.md R-M3R89),
  trash startup recovery (checkouts/trash/INTERNALS.md R-NB8H4), launch-directory cleanup of vanished sessions' launch
  specs (R-CKFZJ), superseded agent terminal-host ending on reload (host_launch/INTERNALS.md R-SC37A — which also
  conflicts with host_handover/INTERNALS.md:319 R-AVBFC saying "this one start-up cleanup for terminal hosts"), and
  inter-process flocks/locks (R-YHVRD/R-BDJA5, R-B7QRR, R-AGGYF, state-dir locks R-KRH2Q/R-TTSY5). Note: whether each
  pre-existing sweep/lock predates the 2026-10-20 policy decision was not checked in full git history.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Reconciling the list (or stating that it covers additions
  since the policy was adopted plus naming the superseded-host cleanup) stops automated spec reviewers from flagging
  existing required behavior as unapproved.) on the 2026-12-12 triage page (submission 1). Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Update R-7NVTN in INTERNALS.md to clarify the status of pre-existing startup sweeps and
  inter-process locks (either enumerating the existing checkouts, trash, attachment, launch-spec, superseded-host, and
  installation locks/sweeps with their basis, or explicitly stating that the list records approvals since the 2026-10-20
  rule and pointing to pre-existing mechanisms), link R-CH45P and R-7NVTN if helpful, and reconcile R-AVBFC's "this one
  start-up cleanup for terminal hosts" wording in crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md
  with R-SC37A. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-subscription-removal-docs-stale.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). docs/gpui/parity/settings-and-hosts.md:414-433 still describes "the
  agent-login kinds with Codex's `auth.json` pasted or chosen through the platform's file dialog" and cites deleted
  tests (`a_chosen_codex_login_is_hidden_and_saved_only_on_submit`, `switching_agents_empties_the_secret`,
  `a_cancelled_file_dialog_frees_choose_file`), and lines 1287-1292 cite deleted/renamed tests
  (`claude_modes_keep_drafts_and_submit_only_the_selected_credentials`,
  `codex_modes_keep_drafts_and_submit_exclusive_selections`, `switching_an_agents_mode_keeps_each_modes_draft`) and "a
  local refusal for Subscription without a login". Also crates/gui/farhelm-gui/src/components/text_input.rs:39-40 still
  lists "or a credential" among `TextInputState::new_growing` callers, while `git grep new_growing` confirms no
  credential editor uses it.
- Decision: Accepted Q5 per-item recommendation (`fix code`: Quick cleanup if the parity checklist is still kept
  current; also completely safe to discard if the checklist is no longer actively relied on.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this
  plan at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the Credentials and recipe-credential sections of docs/gpui/parity/settings-and-hosts.md
  to note that agent-login cases were retired under R-RCF9H and point to the surviving/renamed tests, and remove "or a
  credential" from the module doc comment in crates/gui/farhelm-gui/src/components/text_input.rs. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-no-subscription-rule-unreconciled.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6): both bundled sub-items (2 of 2) still hold, even after commit 70e518e46
  (#5230) clarified R-RCF9H's "agent vendor OAuth" phrasing. (1) p04/f4: CONTRACT/global.md:423-437 (R-RCF9H) states
  Farhelm "does not accept, store, or deliver agent vendor OAuth tokens, refresh tokens, or consumer subscription login
  files onto any host... on the user's behalf, for any harness" and requires maintainer approval for any such support;
  CONTRACT/environments-credentials.md:425-431 (R-DADGY) and crates/farhelm-helm/src/provisioning/CONTRACT.md:1146-1149
  (R-GWV9V) preserve a custom base image's existing authentication in the prepared snapshot and pass it to created hosts
  without reconciling with R-RCF9H. (2) c14/c5: crates/farhelm-proto/src/credentials.rs:86-96 (`check_secret`) validates
  `EndpointToken` with `check_token` (any 1-4096 visible-ASCII string), so a user can paste an OAuth token into an API
  endpoint token field and Farhelm will store and deliver it, with no explicit statement in R-RCF9H on whether arbitrary
  user-supplied endpoint tokens are out of scope. R-RCF9H explicitly requires a human-in-the-loop decision.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Both points are naturally outside Farhelm shipping
  subscription logins "on the user's behalf" (the user supplied the base image or pasted into an endpoint field), and
  stating that explicitly in the spec prevents future reviewers from misapplying the policy or inventing fragile token
  heuristics.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the head
  of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Record the maintainer's decision in CONTRACT/global.md (R-RCF9H),
  CONTRACT/environments-credentials.md (R-DADGY), and crates/farhelm-helm/src/provisioning/CONTRACT.md (R-GWV9V):
  explicitly state whether (a) authentication baked into a user-supplied custom base image is the base author's content
  outside R-RCF9H (or instead must be stripped), and (b) user-pasted arbitrary tokens in the API endpoint token field
  are outside R-RCF9H's "on the user's behalf" rule with no heuristic token-format blocking. Run
  `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-additive-protocol-rule-false-for-launch-types.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). crates/farhelm-proto/CONTRACT.md:100-106 and 301-331 (R-GHG95, R-62WE3)
  state without exception that a new optional field with a decode default whose omission a receiver can ignore
  harmlessly is additive within a shipped protocol version because an older same-version build ignores unknown fields.
  In code, `SessionLaunch`, `CommandLaunch`, `LaunchRequest` (crates/farhelm-proto/src/session_launch.rs:86, 133, 158)
  and `NamedConversationStart`, `LaunchSelection`, `ContainerConfigWire` (crates/farhelm-proto/src/launch.rs:22, 1027,
  1097) all carry `#[serde(deny_unknown_fields)]`. crates/farhelm-proto/src/lib.rs:1338-1340 explicitly notes: "The one
  strict member is `launch` ([`SessionLaunch`] refuses unknown fields), so a new launch field is never additive: it
  needs a protocol bump." Because `ControlMsg::SessionList` carries `Vec<SessionInfo>` (each holding `launch`), an
  unbumped new launch field would cause an older same-version helm to fail decoding the entire session list and drop the
  host connection on every reconnect.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: A small spec correction prevents a developer or agent
  following the new additive-field rule from shipping an unbumped launch field that would break mixed same-version host
  connections.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the
  head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update R-GHG95 (summary and detail) and R-62WE3 in crates/farhelm-proto/CONTRACT.md to state
  explicitly that the additive-field rule applies only to tolerantly decoded types, and that strictly decoded types (the
  launch structures under SessionLaunch/LaunchRequest, which refuse unknown fields) are never additive and always
  require a protocol version bump. Optionally add a unit test pinning which types reachable from ControlMsg/SessionInfo
  are strict vs. tolerant. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-spec-text-product-parts.md

- Outcome: `fix spec`.
- Assessment: Verified all 20 of 20 sub-items on current `main` (`04a8d5a6`): 20 confirmed still present, 0 already
  fixed, 0 covered by spec/plan/bug/filter. 1. `CONTRACT/hosts-provisioning.md` (`R-R4XDT`): summary/heading say
  automatic updates "run ... one host at a time", whereas old `P0602.1` and
  `crates/farhelm-helm/src/provisioning/automatic.rs::scan` + `service.rs::start_automatic_update` (lines 2060-2118)
  serialize only planning/admission (`automatic_update_admission` dropped before `launch_claimed_run`) and overlap up to
  `MAX_CONCURRENT_RUNS = 4` (line 74). 2. `CONTRACT/environments-sandbox-sessions.md` (`R-H5QV0`): summary/detail say
  only the automatic-creation setting skips the sandbox question and Clone uses the same path, omitting agent
  new-environment launches (`create --recipe`, recipe templates, sandbox clone) whose approval card replaces the
  size/pricing dialog (`CONTRACT/agent-cli-environments.md` `R-4DZPF`, `R-GHTWC`, `R-VC2HW`). 3. `CONTRACT/security.md`
  (`R-NBT3T`): summary says Settings allow HTTP "for a private ntfy server" (detail empty), but
  `crates/farhelm-helm/src/ntfy.rs::Config::saved` (lines 59-71) and `crates/gui/farhelm-gui/src/settings/ntfy.rs:308`
  accept `http://` for any host with no warning. 4. `CONTRACT/desktop-chrome-and-ui.md` (`R-5Q8F9`): summary/detail
  promise a cancellable loading state blocking edits after a quick-switcher template pick, directly contradicting
  `crates/gui/farhelm-gui/src/templates/INTERNALS.md` (`R-NBMCM`), `templates/dispatch.rs::pick_from_switcher` (lines
  307-340), and `launcher/view.rs::apply_batch` (`waiting_batches`, lines 1099-1111) which open New on plain prefill
  immediately. 5. `CONTRACT/environments-sandbox-sessions.md` (`R-V1F7P`, plus weaker ambiguity on `R-4S0RT`): `R-V1F7P`
  requires a reason on a row with a missing answer during bulk Delete, yet
  `crates/gui/farhelm-gui/src/session_list/bulk.rs:116-121` deliberately settles a 504 row quietly and holds back later
  rows for that environment with `AFTER_CARRIES_ON` (and `R-V1F7P`'s own `enforced_by` cites
  `bulk_tests.rs::a_504_settles_its_row_quietly_and_stops_its_environments_queue`); `session_list/attention.rs:80-84`
  similarly notes `R-4S0RT` is to be revised because sidebar attention rows offer Details rather than inline Retry. 6.
  `crates/INTERNALS.md` (`R-K4WGF`): claims `farhelm_helm::build_is_newer` "always" decides which build is newer, but
  `crates/farhelm-supervisor/src/installation/install.rs::newer_than` (lines 1475-1480, no dev-build rule) and
  `crates/farhelm-proto/src/version.rs::below_upgrade_floor` (`R-DV5XJ`, lines 21-32) compare versions in crates that
  cannot depend on `farhelm-helm`. 7. `CONTRACT/agent-cli-launch.md` (`R-NZY6Z`, `R-FE9CH`): both carry `(accepted)`
  only in their summary lines while their detail sections omit any acceptance statement (dropping `P0499.25`'s "known,
  accepted gap" for `R-NZY6Z`; adding `(accepted)` on `R-FE9CH`). 8. `CONTRACT/agent-cli-approvals.md` (`R-RS4TZ`):
  detail's acting-verb list omits `farhelm agent host add|edit|remove` (`R-P0GA9`,
  `crates/farhelm-proto/src/lib.rs::AgentVerb::is_mutating` lines 2650-2687) and `create --recipe` (`R-4DZPF`), and its
  exception list omits keyed managed-checkout create replay (`R-EQS6E`/`R-CZKAR`/`R-HNG9K`,
  `crates/farhelm-helm/src/agent_requests.rs:2434-2520`) which sibling `R-6QGPK` includes. 9.
  `CONTRACT/durability-and-upgrades.md` (`R-QQQV3`, helm half of `R-CVE73`): describes a newer helm connected to an
  older supervisor predating notification resolution (added at protocol 43), but `PROTOCOL_VERSION` is 101
  (`crates/farhelm-proto/src/lib.rs:275`) and `crates/farhelm-proto/src/io.rs:528-568` (`R-AF6SM`) refuses every
  protocol mismatch as `VersionSkew`. 10. `CONTRACT/checkouts-trash.md` (`R-W0T59`): summary says "no check compares
  device numbers otherwise", while its detail scopes that to checks against a recorded identity and
  `crates/farhelm-supervisor/src/checkout_trash.rs` (`:184`, `:196`, `:377`, `:1039`) relies on `st_dev` mount-boundary
  guards required by `R-RXSFZ`/`R-SSM0S`. 11. `CONTRACT/attachments.md` (`R-EH4TX`): summary lists only cancel and
  disconnect (Quit included), omitting the disk-stage timeout named in its own detail (line 237). 12.
  `CONTRACT/checkouts.md` (`R-QQNRA`): summary unqualifiedly promises reboot/remount support on btrfs/NFS/overlayfs for
  managed checkouts, omitting that rows without a recorded birth time (`R-FE45V`, `R-WW17C`,
  `crates/farhelm-supervisor/src/working_copies.rs::same_directory` lines 606-613 and `device_change_unconfirmed` line
  765) are refused if `st_dev` changes. 13. `CONTRACT/environments-recipes.md` (`R-M56KF`): summary/detail state "Build,
  Rebuild and Retry" are Tensorlake-only and "A container base offers none of them", contradicting `R-7Y32C` and
  `crates/gui/farhelm-gui/src/settings/recipes/places.rs:246-270` (per-place Rebuild enabled for container-image bases
  on usable container hosts; only Tensorlake snapshot actions are absent). 14. `CONTRACT/hosts-connection.md`
  (`R-8E43S`): summary widens old `P0029.6` ("never installs") to "never installs or updates", contradicting
  `CONTRACT/hosts-ui.md` `R-TSR6T` (installed desktop app's local row always offers Update). 15.
  `CONTRACT/hosts-connection.md` (`R-X43PM`): summary drops the "owned by another helm" condition, claiming every Add
  without an install identity is refused, contradicting `crates/farhelm-helm/src/provisioning.rs:5623`,
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-DMXPN`, and `R-FG2Z5`. 16. `CONTRACT/templates-quick-launch.md`
  (`R-ESBSE`): summary omits the moved-on exception ("unless the user pressed a key or clicked first (`R-8E0C9`)") that
  its detail (line 241) and `launcher/view.rs::apply_batch`/`apply_now` apply. 17.
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-JF74J`): detail (line 502) still cites "(the terminal area, or the
  main area with no session open)", contradicting settled `CONTRACT/templates-quick-launch.md` `R-CST41` and
  `crates/gui/farhelm-gui/src/templates/armed.rs:448-460` (centered on main area, 9 px lower on Mac). 18.
  `CONTRACT/session-creation.md` (`R-Q8HQG`, `R-EZ7S8`): `R-Q8HQG` promises a bordered alert beside Launch for every
  refused launch including quick launch and `R-EZ7S8` limits the plain line to unreadable templates/recent setups,
  contradicting `templates/CONTRACT.md` `R-XENXN`, `templates/dispatch.rs:151,317,425`, and
  `launcher/view/search.rs:835-848` (template refusals draw as a plain warning line below the command field). 19.
  `CONTRACT/sessions-restart.md` (`R-75ND8`): summary/detail still omit the accepted Codex MCP/unknown-source gap
  (`R-WB6GW` in `CONTRACT/harness-codex.md`) even though `R-3XDE5` and `R-Q6EV7` list it (and commit `65877eaec` / #5306
  recently edited `R-75ND8` for `R-X7AK4` without adding `R-WB6GW`). 20. `CONTRACT/sessions-delete.md` (`R-0H21T`):
  detail (lines 142-144) still says Delete "leaves the folder where it is" after a failed/unreconcilable archive move,
  contradicting its own summary, `R-74JV4`, and `crates/farhelm-supervisor/src/service/teardown.rs:833-856`.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Every sub-item is confirmed and most are clear
  contradictions introduced when splitting the specifications or when later behavior decisions were never folded back
  into the text. Fixing them in the specs aligns the rules with shipped behavior and settled decisions without touching
  working code—while letting you opt into a code change on any of the handful of behavioral items (such as the
  quick-switcher loading state, timed-out bulk deletion row, or plain-HTTP alert warning) if you prefer the older spec
  wording instead.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the
  head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update all 20 verified specification inaccuracies in one or more cohesive spec-only PRs (unless
  the maintainer opts for code changes on any of the behavioral items) and run `python3 -B scripts/spec-for check`: 1.
  `CONTRACT/hosts-provisioning.md` (`R-R4XDT`): restore "plan and start" in summary/heading and state that runs overlap
  up to the fleet-wide run limit (or serialize runs if maintainer chooses code change). 2.
  `CONTRACT/environments-sandbox-sessions.md` (`R-H5QV0`): qualify summary/detail to launcher paths and cross-reference
  `R-VC2HW` for agent new-environment approval cards. 3. `CONTRACT/security.md` (`R-NBT3T`): clarify that Settings
  accept any `http://` ntfy URL (intended for private servers) and state the public-network exposure in detail (or add
  warning/restriction if maintainer chooses code change). 4. `CONTRACT/desktop-chrome-and-ui.md` (`R-5Q8F9`): reconcile
  with `templates/INTERNALS.md` `R-NBMCM` by recording the brief no-loading-state behavior as an accepted gap or
  dropping the loading-state promise (or implement the loading state if maintainer chooses code change). 5.
  `CONTRACT/environments-sandbox-sessions.md` (`R-V1F7P`, `R-4S0RT`): revise `R-V1F7P` to match the 2026-11-16
  bulk-Delete 504 behavior (settle row quietly, hold remaining environment rows with carries-on line) and clarify
  `R-4S0RT` that the sidebar links to Hosts for Retry (or change code if maintainer prefers). 6. `crates/INTERNALS.md`
  (`R-K4WGF`): scope back to the desktop updater and host list, referencing `R-DV5XJ` and the installer's version
  comparison as separate rules. 7. `CONTRACT/agent-cli-launch.md` (`R-NZY6Z`, `R-FE9CH`): add explicit "Accepted gap:"
  text in `R-NZY6Z` detail (restoring `P0499.25` wording) and align `R-FE9CH` summary/detail acceptance wording. 8.
  `CONTRACT/agent-cli-approvals.md` (`R-RS4TZ`): add `farhelm agent host add|edit|remove` (`R-P0GA9`) and
  `create --recipe` (`R-4DZPF`) to the verb list and add keyed managed-checkout replay (`R-EQS6E`/`R-CZKAR`/`R-HNG9K`)
  to the exception list. 9. `CONTRACT/durability-and-upgrades.md` (`R-QQQV3`, `R-CVE73`): retire stale `R-QQQV3` (and
  narrow `R-CVE73` to any case still reachable) since `R-AF6SM` refuses protocol-skewed supervisors. 10.
  `CONTRACT/checkouts-trash.md` (`R-W0T59`): narrow summary to checks against a recorded directory identity, noting
  mount-boundary checks belong to `R-RXSFZ`. 11. `CONTRACT/attachments.md` (`R-EH4TX`): add disk-stage timeout to
  summary to match detail. 12. `CONTRACT/checkouts.md` (`R-QQNRA`): qualify summary to checkouts recorded with a
  creation time (`R-W0T59`), noting legacy/creation-time-less refusal (`R-FE45V`, `R-WW17C`). 13.
  `CONTRACT/environments-recipes.md` (`R-M56KF`): scope "Build, Rebuild and Retry" wording to Tensorlake snapshot
  actions and cross-reference `R-7Y32C` for per-place container Rebuild. 14. `CONTRACT/hosts-connection.md` (`R-8E43S`):
  narrow summary back to "never installs" and point to `R-TSR6T` for local desktop-app Update. 15.
  `CONTRACT/hosts-connection.md` (`R-X43PM`): add the "owned by another helm" condition to summary/detail. 16.
  `CONTRACT/templates-quick-launch.md` (`R-ESBSE`): note the moved-on exception (`R-8E0C9`) in the summary. 17.
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-JF74J`): update parenthetical anchor wording to match `R-CST41`
  (main area in every connected state). 18. `CONTRACT/session-creation.md` (`R-Q8HQG`, `R-EZ7S8`): narrow `R-Q8HQG` to
  draft/helm/wake refusals and widen `R-EZ7S8` to template-refused quick launches citing `R-XENXN`. 19.
  `CONTRACT/sessions-restart.md` (`R-75ND8`): add `R-WB6GW` to the summary and detail lists of accepted tracking gaps.
  20. `CONTRACT/sessions-delete.md` (`R-0H21T`): update detail so it matches summary and `R-74JV4` (folder may already
  be at its journaled archive destination after a failed move). Remove the feedback file and its index entry.
- Execution: pending.

## trailing-spec-text-supervisor-modules.md

- Outcome: `fix spec`.
- Assessment: Verified all 14 sub-items on current main (04a8d5a6): 13/14 fully confirmed, 1/14 partially addressed
  (14/14 still have remaining spec-text defects). 1. R-A9FF3 (m09/f4, crates/farhelm-supervisor/INTERNALS.md:8-33):
  PARTLY FIXED. Commits 15f6ee58e (#5226) and 2a803019f (#5245) already added `<state_dir>/agent-credentials`,
  `<state_dir>/github-token` (each 0600), and `<state_dir>/agents/` (0700) to R-A9FF3's summary and detail. Remaining
  omissions still hold: the lead-in still reads as a complete list while omitting `supervisor.lock` (core.rs:1500),
  `running-version` (app_bundle.rs:134), `desktop-supervisor.json` (managed_supervisor.rs:52,194), `attachments/`
  (attachments.rs:133), `integrations/` (pi_extension.rs:97), `spare-builds/` (spare_builder.rs:359), `container-launch`
  (container.rs:148), `checkout-preparation/` (launch.rs:2067), and legacy `snapshots/` cleanup (core.rs:4363);
  `<state_dir>/launch/` still omits `.held`/`.launched` marks and host/tab/agent launch records. 2. R-HGZ4T (m12/f6,
  crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:126-127,407-413): CONFIRMED. Summary still claims
  `accepted only from the helm's full-authority connection`; detail says only that the helm sends it over its
  full-authority connection and session-authenticated peers are refused, matching code (connection.rs:164-165,
  handlers.rs:3154-3155 accept any full-authority local peer). 3. R-CMP9H (c07/f1,
  crates/farhelm-supervisor/src/service/core/CONTRACT.md:82-83,289-295): CONFIRMED. Summary still claims
  `only the OMP launch-provenance columns clear`, omitting `codex_report_pin` (cleared in store.rs:5006
  `begin_relaunch_named` and shared across all pinned kinds per service/core/INTERNALS.md R-9KS5Z and R-7YANS;
  store.rs:4997 comment still calls it `The Codex pin`). 4. R-FMHBT (m09/f2,
  crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:92-93,177-181): CONFIRMED. Summary still says unqualified
  `an existing Codex session gains --no-daemon`, dropping the legacy-session exclusion stated in its detail (:179),
  agent_kind/INTERNALS.md R-89EZQ (:188-189), and agent_kind/mod.rs:1734-1746. 5. R-SSCZG (m09/f5,
  crates/farhelm-supervisor/src/launch/INTERNALS.md:20-21,84-91): CONFIRMED. Still claims only one exception
  (agent-requested create's initial prompt) where the launch spec holds data absent from the session row, omitting named
  start / named Restart with transient argv (`create_start_argv`, core.rs:1949,9580). 6. R-QGEBR + R-T7MEZ + R-3CPK9
  (m10/l1, crates/farhelm-supervisor/src/hosts/CONTRACT.md:144-148,472-497): CONFIRMED. All three Discovery rules remain
  unscoped and contradict sibling rules R-MF7C8 (:164) and R-YMW5B (:172) and hosts/stop.rs:663-677
  (`remove_left_socket`), which unlinks gone sockets without the state lock or re-running the goneness/inode check. 7.
  R-F8MHP (m10/l2, crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md:20-21,86-91): CONFIRMED. Summary still
  says `Recursive deletion lives only in the trash module` (detail :88 has no `only`), contradicting repo_cache.rs:368
  (`std::fs::remove_dir_all`). 8. R-JT6BN (m10/f5, crates/farhelm-supervisor/src/checkouts/CONTRACT.md:106-107,258-268):
  CONFIRMED. Detail omits `ENAMETOOLONG`, which working_copies.rs:1934-1951 (`rename_refused_without_moving`) rolls back
  as an outright refusal. 9. R-0FP2B (m11/f1, crates/farhelm-supervisor/src/service/CONTRACT.md:105-106,204-206):
  CONFIRMED (and staler). Still reads `The supervisor database (version 36) holds the owner record`, while
  `SUPERVISOR_SCHEMA_VERSION` in crates/farhelm-proto/src/lib.rs:290 is now 41. 10. R-NCAFY vs R-2BBXB (m12/f2,
  crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md:231-238 vs CONTRACT.md:230-234): CONFIRMED.
  R-NCAFY (and host_tabs.rs:88-89) still give `about twenty seconds` worst case while R-2BBXB gives `40 seconds` and
  host_reclaim.rs:177-181 documents up to 40 s for the fence (up to 48 s with connect refusal). 11. R-JNRMR (m12/f3,
  crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:273-283): CONFIRMED. Parenthetical still names only
  `(today serve's reload)` as the exclusive scan, omitting the startup reclaim (`host_reclaim.rs:791`, R-ZBTJ4). 12.
  R-1P2ZG (m12/f5, crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:105,329-339): CONFIRMED. Known-gap list omits
  unrecorded startup placeholders served by an unexpected host (specified in R-DMQQK :276-288 and listed in
  session_hosts.rs:104-105). 13. R-6EKEX (m12/f7,
  crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:66-68,131-143): CONFIRMED. Reload unavailability
  causes omit a running child whose process cannot be read to pin (`Unavailability::ChildUnpinned`,
  hosts/terminal.rs:560,1792; host_handover.rs:842-845; already named in R-WQRM7 and R-1P2ZG). 14. R-E9Y4G / R-5TQY9
  (m12/f8, crates/farhelm-supervisor/src/service/status/CONTRACT.md:100-102,399-413): CONFIRMED. R-E9Y4G states
  unqualified monotonic allocation for work-start keys, whereas new sessions deliberately use
  `created_at.saturating_mul(1_000)` and only raise the allocator floor afterwards (core.rs:11893,11936-11940).
  Unverified: whether helm-side tie-breakers mask the same-second case; backward clock steps are unaffected.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Every remaining issue is a confirmed spec wording error,
  contradiction, or overstated summary where the intended behavior is already settled by the code and sibling rules.
  Fixing them is straightforward, purely textual work that keeps the module specifications trustworthy for future
  reviews and prevents false alarms during spec-compliance checks.) on the 2026-12-12 triage page (submission 1).
  Planning priority (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for
  remaining work see these fixes first.
- Completion criteria: Update the supervisor module specification files for all 14 items without changing runtime
  behavior, then run `python3 -B scripts/spec-for check`: 1. `crates/farhelm-supervisor/INTERNALS.md` (R-A9FF3): either
  enumerate the remaining state-directory entries (`supervisor.lock`, `running-version`, `desktop-supervisor.json`,
  `attachments/`, `integrations/`, `spare-builds/`, `container-launch`, `checkout-preparation/`, and the remaining
  `<state_dir>/launch/` records/marks) or qualify the summary and lead-in as non-exhaustive pointers to owning modules
  (keeping the already-added `agents/`, `agent-credentials`, and `github-token` mode constraints). 2.
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (R-HGZ4T): align summary with detail and code (accepted on a
  full-authority connection, refused on a session-authenticated connection). 3.
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (R-CMP9H): state that resuming restarts clear the
  launch-provenance columns including the shared report pin (`codex_report_pin`) alongside OMP's reporter asset and
  launch program. 4. `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` (R-FMHBT): restore the qualifier in the
  summary that `--no-daemon` applies to agent sessions and declared-Codex command sessions, excluding legacy sessions
  (referencing R-89EZQ). 5. `crates/farhelm-supervisor/src/launch/INTERNALS.md` (R-SSCZG): add named starts and named
  Restart with (transient argv carrying the selected conversation) as a second exception beside an agent-requested
  create's initial prompt. 6. `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (R-T7MEZ, R-QGEBR, R-3CPK9): scope the
  Discovery removal rules to a running supervisor (discovery and startup reclaim) and cross-reference
  `stop-terminal-hosts` (R-MF7C8, R-YMW5B) as the unlocked exception. 7.
  `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md` (R-F8MHP): drop the summary's false "only" (or scope to
  checkouts and archives, noting the repository-cache sweep in R-PVFKG). 8.
  `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (R-JT6BN): add destination path too long (`ENAMETOOLONG`) to the
  outright rename-refusal list. 9. `crates/farhelm-supervisor/src/service/CONTRACT.md` (R-0FP2B): drop the stale
  parenthetical `(version 36)` or reword historically ("Schema 36 added the owner record..."). 10.
  `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md` (R-NCAFY): reconcile the worst-case settle
  cost with R-2BBXB / `ORPHAN_RECLAIM_BUDGET` (~20 s normally, up to ~40 s when process-table reads stall, ~48 s with
  connect refusal). 11. `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (R-JNRMR): include the
  startup reclaim (R-ZBTJ4) alongside `serve`'s reload in the exclusive-scan parenthetical. 12.
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (R-1P2ZG): include unrecorded startup placeholders whose
  socket is served by an unexpected host (or cross-reference R-DMQQK). 13.
  `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` (R-6EKEX): add a host whose running child
  cannot be read to pin (`Unavailability::ChildUnpinned`) to the reload unavailability causes. 14.
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (R-E9Y4G, R-5TQY9): narrow R-E9Y4G to work-start bursts and
  clarify in R-5TQY9 that a new session's initial key is a whole-second creation timestamp that raises the allocator
  floor rather than reserving monotonically. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-spec-text-helm-modules.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6): all 6 bundled sub-items plus the 1 commissioner lead still hold on main,
  with partial overlap from unlanded plan `plans/queue/host-credentials-and-cleanup.md`: (1) m05/f3:
  crates/farhelm-helm/src/store/CONTRACT.md:38-39, 79-86 (R-7D4YH) omits `own_sessions_without_asking` from its
  FULL-sync list even though store.rs:8890 writes it at FULL and `trust_revocations_commit_with_full_sync` tests it (and
  secondary note: `remember_environment_seal` also uses FULL); PR 07 of `host-credentials-and-cleanup.md` edits R-7D4YH
  for SSH credential saves but still omits `own_sessions_without_asking`. (2) m05/f4:
  crates/farhelm-helm/src/credentials/CONTRACT.md:114-115, 405-411 (R-FZTH7) says only delivery and identity adoption
  touch `hosts.tensorlake_credential_delivery`, omitting schema 107's `REMOVE_SUBSCRIPTION_LOGINS` SQL JSON edits
  (store.rs:485-518), and store/INTERNALS.md does not document that JSON coupling; PARTIALLY COVERED by unlanded
  `host-credentials-and-cleanup.md` PR 01, which adds a schema-upgrade exception to R-FZTH7 but does not update
  store/INTERNALS.md. (3) m04/f1: crates/farhelm-helm/INTERNALS.md:70-74 (R-ZAP99) says 202 Accepted is reserved for
  R-JC44E's list, omitting `POST /api/hosts/{id}/podman-probe` (`refresh_podman_probe`, hosts.rs:1851). (4) m05/l1:
  crates/farhelm-helm/src/manager/INTERNALS.md:60-61, 287-296 (R-DG7E9) lists only 3 triggers for a fresh retry ladder,
  omitting host edits (contradicting manager/CONTRACT.md R-H7FQC), provisioning attach, and Retry on a retired actor
  (R-2K0SM). (5) m05/l2: crates/farhelm-helm/src/manager/INTERNALS.md:25-26, 177-183 (R-0VR9F) and
  manager/CONTRACT.md:10 (`[[owns]]` ensure.rs) say ensure-hosts runs through the REST add path, whereas
  `ensure::ingest` runs its own batch transaction `HelmStore::ensure_ssh_hosts` (store.rs:8308) with different
  duplicate/rollback semantics. (6) m05/f2: crates/farhelm-helm/src/store/INTERNALS.md:7-8, 28-29, 92-98 (R-SQ5AE) names
  only Tensorlake rows and `SandboxDeleted`, whereas `remove_host_row` (store.rs:9232-9269) takes
  `Option<&environment::Destroyed>` and guards both Tensorlake and Podman rows. (7) Commissioner lead:
  crates/farhelm-helm/src/provisioning/CONTRACT.md:1089-1090 (R-KKKEH) cites `test:macos.rs::...` without the crate path
  (overlaps PR 04 of `host-credentials-and-cleanup.md`, which updates R-KKKEH's test reference).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: All six items are confirmed, straightforward spec-text
  fixes in one crate that prevent future refactors from breaking durability, migration JSON paths, retry behavior, or
  Podman deletion guards.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan
  at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Fix the remaining helm module spec inaccuracies in one spec-only pass (coordinating with
  `plans/queue/host-credentials-and-cleanup.md` PRs 01, 04, and 07 if still unlanded): (1) add
  `own_sessions_without_asking` (and optionally note `remember_environment_seal`) to R-7D4YH in
  crates/farhelm-helm/src/store/CONTRACT.md; (2) add the schema-migration exception to R-FZTH7 (if not already updated
  by PR 01) and document schema 107's JSON-path dependency in crates/farhelm-helm/src/store/INTERNALS.md; (3) include
  the Podman probe refresh in R-ZAP99 (crates/farhelm-helm/INTERNALS.md); (4) add host edits (R-H7FQC), provisioning
  attach, and retired-actor Retry (R-2K0SM) to R-DG7E9 (crates/farhelm-helm/src/manager/INTERNALS.md); (5) correct
  R-0VR9F and manager/CONTRACT.md's `[[owns]]` reason for ensure.rs to describe the `ensure_ssh_hosts` startup batch
  transaction; (6) generalize R-SQ5AE and the preamble in store/INTERNALS.md to cover both Tensorlake and Podman rows
  with `environment::Destroyed`; (7) qualify R-KKKEH's `enforced_by` test paths with the crate prefix in
  provisioning/CONTRACT.md. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-spec-text-gui-modules.md

- Outcome: `fix spec`.
- Assessment: Confirmed: all 8/8 sub-items still hold on main (04a8d5a6), and none are fixed or covered by any unlanded
  plan in plans/queue/INDEX.md, BUGS.md, or FILTER.md. (1) R-VKBN0
  (crates/gui/farhelm-gui/src/launcher/CONTRACT.md:57-58,137-142) still claims the initial prompt is bound to a create
  key and fresh-checkout retry identity and re-read after async key minting; contradicts CONTRACT/helm-connection.md
  R-8BYNK, store/CONTRACT.md R-B403W, launcher/INTERNALS.md R-QH0VN ("The GUI sends no request keys (R-8BYNK)"), and
  launcher/request.rs:670-728 (CreateSessionBody has no key/retry field). (2) R-12H9H
  (crates/gui/farhelm-gui/src/session_list/CONTRACT.md:173-180) still claims only four surfaces ask effectively_waiting
  ("and nothing else does"), whereas session_list/selection.rs:340-342 (switch attention signal, R-B7W3Y) and
  session_pane.rs:245-253 (interaction attention) also call SessionRow::effectively_waiting. (3) R-S3PJN
  (crates/gui/farhelm-gui/src/components/CONTRACT.md:491-493) and crates/gui/clippy.toml:94,98 still list the channel
  watchdog and heartbeat as GUI-crate timer-ban exemptions, though they run in crates/farhelm-helm-client on tokio
  outside crates/gui/. (4) R-9KBGZ (crates/gui/farhelm-gui/src/components/CONTRACT.md:62,184) and host_text.rs:314 still
  say "only printable ASCII other than `<`, `(` and `)`" (which includes space 0x20), contradicting CONTRACT/security.md
  R-ZTSHZ ("also show spaces visibly") and host_text.rs:317-318 (ch.is_ascii_graphic(), escaping space as <U+0020>,
  pinned by an_identity_spells_everything_but_plain_ascii). (5) R-GV0F6
  (crates/gui/farhelm-gui/src/session_list/CONTRACT.md:106-107) summary says unconditionally "the trash mounts no timer
  or channel of its own", contradicting R-63DS4 (:110-111) and trash.rs:373 (ticker::after 3 s recheck while removing).
  (6) R-RY5HT (crates/gui/farhelm-gui/src/store/CONTRACT.md:360-361) and operations.rs:10-11 list only 6 operation-key
  kinds, omitting 10 Key variants in operations.rs:370-400 (SessionGroup, NewSessionGroup, Tunnels, Approval, Feedback,
  Trash, Credential, CustomAgent, Tab, Recipe) that deliberately avoid blocking session/host lifecycle keys. (7) R-BH250
  (crates/gui/farhelm-gui/src/templates/INTERNALS.md:134,586-591) still describes the old app's template reread on
  launcher open and Templates dialog close ("using the existing revision bump and focus return"), whereas the desktop
  app reads pushed templates directly from the store (launcher/view.rs:33-38, R-8WRYM). (8) R-AH1B8
  (crates/gui/farhelm-gui/src/templates/CONTRACT.md:60-61,165-170) still describes an old-app "Delete with no usable
  reply reports that deletion may have happened" stopgap that does not exist in templates/editor.rs:878-923 or
  operations.rs:47-49,1059-1061 and contradicts store/CONTRACT.md R-B403W.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Future work and automated spec-compliance reviews read
  these module rules as authoritative. Several of these 8 items directly contradict other active rules in the same
  module (such as claiming duplicate-launch keys or a legacy delete-recovery message exist when other rules say they do
  not), so fixing them prevents recurring false findings and bad assumptions at low effort.) on the 2026-12-12 triage
  page (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as much as possible so
  spec reviewers for remaining work see these fixes first.
- Completion criteria: Update all 8 desktop GUI module spec rules (and the matching stale comments/lint message): (1)
  R-VKBN0 in crates/gui/farhelm-gui/src/launcher/CONTRACT.md to drop create-key, retry-identity, and async key-minting
  wording while keeping the single body builder requirement; (2) R-12H9H in
  crates/gui/farhelm-gui/src/session_list/CONTRACT.md to drop the false exclusivity claim or include the switch and
  interaction attention checks (R-B7W3Y); (3) R-S3PJN in crates/gui/farhelm-gui/src/components/CONTRACT.md (and
  crates/gui/clippy.toml:94,98) to remove the nonexistent GUI-crate watchdog/heartbeat exemption; (4) R-9KBGZ in
  crates/gui/farhelm-gui/src/components/CONTRACT.md (and host_text.rs:314 docstring) to say visible/graphic ASCII
  excluding space, matching R-ZTSHZ; (5) R-GV0F6 summary in crates/gui/farhelm-gui/src/session_list/CONTRACT.md to scope
  the no-timer statement to trash notices rather than contradicting R-63DS4's 3 s recheck; (6) R-RY5HT in
  crates/gui/farhelm-gui/src/store/CONTRACT.md (and operations.rs:10-11 doc) to reflect the broader key kinds including
  separate keys for tunnels, tabs, and trash; (7) R-BH250 in crates/gui/farhelm-gui/src/templates/INTERNALS.md to
  describe reading pushed templates from the store (or retire it with a history note); (8) R-AH1B8 in
  crates/gui/farhelm-gui/src/templates/CONTRACT.md to retire or rewrite to match GPUI behavior and R-B403W. Run
  `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-spec-text-protocol-and-cli.md

- Outcome: `fix spec`.
- Assessment: Confirmed: all 6/6 sub-items still hold on main (04a8d5a6), and none are fixed or covered by any unlanded
  plan in plans/queue/INDEX.md, BUGS.md, or FILTER.md. (1) R-FTXSA (crates/farhelm/src/agent/CONTRACT.md:76) still
  states "`farhelm spawn --inherit-agent` needs the helm, because every spawn waits for the user", contradicting
  CONTRACT/agent-cli-approvals.md R-RS4TZ, R-M77NW, R-050NV and CONTRACT/agent-cli-core.md R-PHYNF ("asks the user first
  unless a permission waives the card"). (2) R-DT3KE (packaging/CONTRACT.md:19-20,28-31) still claims
  FARHELM_RELEASE_BUILD "does one thing" / "does exactly one thing" (default payload downloads), omitting
  farhelm_helm::RELEASE_BUILD (crates/farhelm-helm/src/lib.rs:187), hidden `farhelm internal build-info` exact stdout
  contract (crates/farhelm/src/main.rs:1544,1964,2246), and the pre-signing gate in
  .github/workflows/sign-sums.yml:274-309 ("Prove the published farhelm is release-shaped"), which is undocumented in
  both crates/farhelm/CONTRACT.md and releasing/CONTRACT.md. (3) R-PSX9S (crates/farhelm-proto/CONTRACT.md:156-157 vs
  detail :492-498) omits from its summary line the distinct obligation in detail that a non-displacing attach refused
  for another holder returns ErrorKind::TakenOver rather than a message-matched Conflict. (4) R-MV2BV
  (crates/farhelm-proto/CONTRACT.md:633-635) still says "The types live in `farhelm_proto::tensorlake::recipes`",
  whereas crates/farhelm-proto/src/tensorlake/recipes.rs is a 4-line compatibility re-export
  (`pub use crate::recipes::*;`) and the actual definitions live in crates/farhelm-proto/src/recipes.rs (which the
  manifest claims). (5) R-EC7RJ (crates/farhelm-proto/src/launch/CONTRACT.md:112) still counts "the five reserved
  supervisor placeholders", while RESERVED_PLACEHOLDERS in crates/farhelm-proto/src/session_launch.rs:55-62 holds six
  (including ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER). (6) R-GC02T (crates/farhelm-proto/CONTRACT.md:88-89,259-265) still
  describes the handshake hello as having only two capped free-text fields (build version and host identity), whereas
  read_hello in crates/farhelm-proto/src/io.rs:516-553 also length-caps auth.session_id, auth.token (128 bytes),
  helm.expected_host_identity, helm.take_over, and helm_owner_refusal.owner_revision (256 bytes each), with role
  uncapped because it is not retained.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: These are concise spec-only corrections that close real
  documentation gaps—especially documenting the byte-exact build-info check that gates release signing and removing a
  false claim that every agent spawn waits for human approval.) on the 2026-12-12 triage page (submission 1). Planning
  priority (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining
  work see these fixes first.
- Completion criteria: Update all 6 protocol, CLI, packaging, and releasing spec points: (1) R-FTXSA in
  crates/farhelm/src/agent/CONTRACT.md to say inherited spawn needs the helm because the owning helm decides every spawn
  (approval or waiver, R-RS4TZ); (2) R-DT3KE in packaging/CONTRACT.md to note the release-build mark is also reported by
  `farhelm internal build-info` for release validation, and add rules in crates/farhelm/CONTRACT.md and
  releasing/CONTRACT.md covering `farhelm internal build-info`'s exact output contract and sign-sums.yml's pre-signing
  release-shape check; (3) R-PSX9S in crates/farhelm-proto/CONTRACT.md to surface the ErrorKind::TakenOver obligation
  for refused non-displacing attaches in the summary (or split into its own rule); (4) R-MV2BV in
  crates/farhelm-proto/CONTRACT.md to point to `farhelm_proto::recipes` (noting `tensorlake::recipes` as a compatibility
  re-export); (5) R-EC7RJ in crates/farhelm-proto/src/launch/CONTRACT.md to drop the hardcoded count "five" in favor of
  the shared reserved placeholder list; (6) R-GC02T in crates/farhelm-proto/CONTRACT.md to cover all retained text
  fields of the hello and their caps rather than counting two. Run `python3 -B scripts/spec-for check`. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-boat-pool-and-lease-bugs.md

- Outcome: `fix code`.
- Assessment: All 6 of 6 sub-items confirmed on main (04a8d5a6) (sub-item 4's external `boat` CLI
  exit-0-without-exit-frame behavior is unverified from source, though the missing code guard is confirmed): (1) g01/f1:
  runRenew (scripts/boat/boat-tests.ts:601-614) commits writeLease inside withPoolLock before running ensureTtl outside
  the lock, fails to exclude m.dirty (as does extend at line 835), and succeeds even with zero usable members in
  pool.json. (2) g01/f2: down() (scripts/boat/pool.ts:688-720) reads const pool = readPool() at line 689 before
  acquiring withPoolLock at line 690, deletes readPool() inside the lock (line 703), then checks listing.sandboxes and
  logs deleted count against the stale pre-lock pool (lines 713-719). (3) g01/f3: runRelease
  (scripts/boat/boat-tests.ts:618-634) prints the full doomed list as deleted (line 625) instead of excluding stuck, and
  prints "the lease had expired" (lines 626-630) whenever a.delete && !doomed.length && !lease.disposable even when the
  lease is live and releaseDeletions (pool.ts:400-405) returned [] because members were already gone or shared. (4)
  g01/f4: bexec (pool.ts:109-116) keeps r.code when !res.sawExit without forcing nonzero; if local boat exec exits 0
  without an exit frame, bexecOk (pool.ts:119-124) deletes the sandbox via markDirty and returns success, runExec
  (boat-tests.ts:769-773) deletes it and exits 0, and runRust (boat-tests.ts:367) checks only r.code === 0 without
  checking r.staged. (5) g01/f5: boat-tests.ts:811 sets config.budget = Number(a.budget) without validation; malformed
  input yields NaN so room < missing (pool.ts:603) is false and bypasses the budget guard (up --count at line 823 is
  similarly unvalidated). (6) g01/f6: create() (pool.ts:489-495) uses unguarded .map((l) => JSON.parse(l)) on boat new
  stdout, so a non-JSON or truncated line throws before writePool (line 494) records an already-emitted sandbox ID and
  hides r.stderr. No spec rule governs scripts/boat/.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Several of these bugs can silently leave billing sandboxes
  orphaned, extend broken sandboxes, or bypass the sandbox budget cap, and all six are small, self-contained fixes in
  two scripts.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all six defects in scripts/boat/boat-tests.ts and scripts/boat/pool.ts with unit tests: (1)
  in runRenew, validate usable (!m.dirty) members, push TTLs before committing writeLease under withPoolLock
  (re-checking lease liveness), and skip m.dirty in extend; (2) in down(), read the pool snapshot inside withPoolLock
  right before deleteMembers and use that snapshot for post-delete verification and count; (3) in runRelease, exclude
  stuck from the deleted output and gate the expired message on !leaseLive(lease, now); (4) in bexec, force a nonzero
  code when !res.sawExit (and check staged in runRust); (5) validate --budget and up --count as positive safe integers
  and invert the claim() room guard to !(room >= missing); (6) parse boat new stdout lines safely with try/catch in
  create() so emitted IDs are recorded and stderr is surfaced. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-drift-and-screen-test-gaps.md

- Outcome: `fix code`.
- Assessment: All 3 of 3 sub-items confirmed on main (04a8d5a6): (1) g02/f1: in
  crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:788-826, native_phase polls up to NATIVE_LIMIT
  (180 s) via settled_snapshot(env, id) without calling term.check(&screen, true).await?, so an agent crash/exit or
  refusal stalls for the full 3 minutes before failing with a generic missing-script/missing-witness timeout. (2)
  g02/f2: OMP_HELPER_SOURCE (subagent_rejection.rs:478-489) loops over (SIGTERM, SIGKILL), calls os.killpg(pid, sig),
  polls os.waitpid(pid, os.WNOHANG)[0], and breaks out of both loops once direct child pid is reaped—skipping SIGKILL
  for any surviving descendants in process group pid that ignored SIGTERM (contradicting lines 430-434 "Nothing it
  starts outlives it (R-NVVVC)"; systemd scope teardown on session Delete still acts as outer backstop on systemd
  hosts). (3) g02/f3: Session::idle_after (crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:804-820)
  documents "Idle as [Self::idle] reads it, with the turn's evidence present", but checks only seen.reading ==
  anchored(ScreenState::Idle) && seen.status == SessionStatus::Idle, omitting !seen.workspace_trust_prompt &&
  !seen.claude_trust_prompt that Session::idle (lines 679-690) asserts.
- Decision: Accepted Q6 per-item recommendation (`fix code`: All three fixes are small and clean, make drift failures
  faster to diagnose, keep the helper cleanup honest, and ensure stuck trust flags after a turn cannot slip past the
  screen-status drift check.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity
  gate.
- Completion criteria: (1) Call term.check(&term.host.screen_tail(SCREEN_BYTES).to_lowercase(), true).await? in
  native_phase's polling loop in crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs; (2) in
  OMP_HELPER_SOURCE (same file), probe os.killpg(pid, 0) after reaping pid on SIGTERM and escalate to SIGKILL if any
  process-group member remains (handling ChildProcessError on waitpid); (3) include !seen.workspace_trust_prompt &&
  !seen.claude_trust_prompt in Session::idle_after (or share an is_idle predicate with Session::idle) in
  crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-agent-host-accounting-and-test-gaps.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6) across all 5 distinct sub-items (from 6 reviewer records, with
  `g07/f2` and `g08/f2` overlapping): 1. `g07/f1` — `INPUT_COST` accounting (`crates/agent-host/src/tunables.rs:31-39`,
  `crates/agent-host/INTERNALS.md:86,106-108` `R-WK4CM`): `InputSegment` (`crates/agent-host/src/host.rs:141-150`) has
  four fields (`Vec<u8>`, `usize`, `u64`, `u64` = 48 bytes on 64-bit), whereas `tunables.rs:32-38` and
  `INTERNALS.md:107-108` still quote terminal-host's 32-byte entry and "< 1.5x" budget (actual worst-case 1-byte `Input`
  overhead is ~1.7x-2.0x of `MAX_PENDING_INPUT`). Still bounded within `CONTRACT.md` `R-44FSA`; requires choosing either
  updating `R-WK4CM` + doc comment to ~2x, or bumping `INPUT_COST` (e.g., to 96) and updating `R-WK4CM`'s table. 2.
  `g07/f2` + `g08/f2` — oversized `Checkpoint` wire exception & host-decoder per-field ceilings
  (`crates/agent-host/tests/protocol_codec.rs:773-823,942-1074`, `tests/host_lifecycle.rs`, `src/host.rs`): production
  code satisfies `R-WBBN6` and `R-7ZG3F` (decoding `Checkpoint` with `MAX_FRAME` so `blob.len() > MAX_CHECKPOINT` gets
  `CheckpointRejected::TooLarge` without closing the connection), and `decode_host_v1` checks per-field limits, but no
  codec or host test exercises a `MAX_CHECKPOINT + 1` `Checkpoint` frame on the wire or `decode_host` rejecting
  oversized `CheckpointRecord`, `Output`, `InfoReply.tag`, or wire `Error.message`. 3. `g08/f1` — simultaneous
  checkpoint rejection precedence (`crates/agent-host/tests/journal_model.rs:716-749`):
  `checkpoint_rejections_come_in_order` (cited as `enforced_by` for `R-7ZG3F`) tests `TooLarge`, `BeforeCurrent`, and
  `AfterEnd` only in isolation, never testing `TooLarge` + `BeforeCurrent` or `TooLarge` + `AfterEnd` together.
  Production code in `src/journal.rs` currently checks them in the right order. 4. `g09/f2` — `pre_exec` low fd
  collision (`crates/agent-host/tests/host_process.rs:431-455`):
  `descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory` sets `target = if leak_fd == 7 { 8 } else { 7 }`
  and calls `dup2(leak_fd, target)` in `pre_exec` with `stdin(Stdio::piped())`. Under standard fd allocation (0..2
  stdio, 3 `leak`, 4..5 stdin pipe, 6..7 `std::process::Command`'s exec-error pipe), `dup2` onto fd 7 closes the
  exec-error pipe before `execve()` completes, weakening the post-exec premise check (note: stdlib pipe fd numbering
  verified by source analysis, not runtime trace; using a high fd such as 64/65 avoids collision regardless). 5.
  `g09/f3` — `StreamClosed` live-pipe test gap (`crates/agent-host/tests/host_lifecycle.rs`, `host_process.rs`,
  `src/host.rs`): zero references to `StreamClosed` in `host_lifecycle.rs`, `host_process.rs`, or `src/host.rs` (only
  unit-tested in `protocol_codec.rs` and `journal_model.rs`), leaving `R-W8GJX`'s independent single-pipe close
  unverified on real OS pipes (also `InfoReply` during `EXIT_DRAIN_TIME` under `R-BEYC2` and `Shutdown` stdin cutoff
  under `R-2EFTN` are not tested at the process level in `host_lifecycle.rs`). No production bugs; all 5 sub-items are
  internal documentation/accounting accuracy and test-coverage/test-hygiene improvements.
- Decision: Accepted Q7 per-item recommendation (`fix spec+code`: Because running agent hosts outlive Farhelm updates
  and cannot easily be patched in place, tightening the descriptor-leak test, pinning the real-pipe close behavior, and
  fixing the oversized-checkpoint and rejection-precedence tests is worthwhile low-risk insurance alongside correcting
  the internal memory-charge note.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Address the five confirmed sub-items in `crates/agent-host/`: 1. Resolve `INPUT_COST` vs
  `InputSegment` (48 bytes) in `crates/agent-host/src/tunables.rs` and `crates/agent-host/INTERNALS.md` (`R-WK4CM`) —
  either update the prose to reflect the ~2× worst-case bound or raise `INPUT_COST` (e.g., to 96) and update `R-WK4CM`'s
  table. 2. Add tests in `crates/agent-host/tests/protocol_codec.rs` (and an in-process `src/host.rs` test) verifying
  `ClientMessage::Checkpoint` with `MAX_CHECKPOINT + 1` bytes decodes and yields `CheckpointRejected::TooLarge` on an
  open connection (`R-WBBN6`, `R-7ZG3F`), plus `decode_host` refusals for oversized `CheckpointRecord`, `Output`,
  `InfoReply.tag`, and wire `Error.message`. 3. Update `checkpoint_rejections_come_in_order` in
  `crates/agent-host/tests/journal_model.rs` to assert `TooLarge` takes precedence over both `BeforeCurrent` and
  `AfterEnd` when combined. 4. Change `target` in `crates/agent-host/tests/host_process.rs`
  (`descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory`) to a high fd (e.g., 64, fallback 65) so
  `pre_exec` `dup2` cannot collide with `Command::spawn`'s internal exec-error pipe. 5. Add a real-pipe process-level
  test in `crates/agent-host/tests/host_lifecycle.rs` verifying independent `StreamClosed` records per pipe (`R-W8GJX`)
  while the other pipe keeps streaming and the child stays alive, and cite it in `crates/agent-host/CONTRACT.md`
  `R-W8GJX`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-test-and-helper-gaps.md

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a6). Bundled 6 sub-items; 5 of 6 fully confirmed and 1 of 6 partly confirmed (4 of
  5 cited rule IDs are wrong, 1 is right): 1. [g05/f2, confirmed]
  crates/farhelm-supervisor/src/service/request_modes.rs:193-203 still comments that the SyncCredentialFile conformance
  case performs "A real write (with its fsyncs) into the fixture's own state directory", whereas
  crates/farhelm-supervisor/src/service/handlers.rs:11287-11298 runs on an undeclared connection and asserts
  ErrorKind::Unauthorized returned immediately by credential_files.rs:232-234 before validate() or spawn_blocking. 2.
  [g12/f2, confirmed] crates/farhelm-supervisor/src/service/core.rs:32906-32921 hook_snapshot(AgentKind::AntigravityAcp)
  passes "agy" to program_snapshot (core.rs:18646-18675), which returns AgentKind::Antigravity with resume_template
  Some(["agy", "--conversation", "{conversation}"]); pre-existing AgentKind::Antigravity => "antigravity" also falls
  through to AgentKind::Generic. No current test calls hook_snapshot(AgentKind::AntigravityAcp). 3. [g18/f2, confirmed]
  crates/farhelm/tests/e2e/direct_agents.rs:1147-1169 login_shell_keeps_the_protocol_apart sets only HOME and SHELL in
  launch_env, omitting ZDOTDIR; ambient ZDOTDIR leaks into zsh -l -i and breaks the_protocol_survives_a_login_zsh. 4.
  [g18/f4, partly confirmed] In crates/farhelm/tests/e2e/direct_agents.rs, four rule-ID citations are genuinely
  unrelated: R-5JTFV at line 1744 (stop_leaves_the_final_transcript_viewable), R-ZD519 at line 494
  (a_direct_agent_starts_streams_and_takes_prompts_from_viewers_and_agents), R-HADPJ at line 1037
  (a_pending_permission_survives_a_supervisor_restart), and R-AE47K at line 1197
  (an_output_gap_while_no_supervisor_reads_is_recovered). However, R-2FVZK at line 1037 IS accurate:
  CONTRACT/session-status-row.md:453-460 explicitly covers direct-agent status restoration after supervisor restart and
  cites a_pending_permission_survives_a_supervisor_restart in enforced_by. 5. [g18/f5, confirmed] All tests in
  crates/farhelm/tests/e2e/direct_agents.rs use scopeless_seams() (ScopeManager::disabled()), and no test in crates/
  combines agent-stdio (protocol_stdio_command) with launch-wrapped/systemd-run --scope or Mac version-lock hold
  (R-HRGEV). 6. [g19/f5, confirmed] crates/farhelm-helm-client/src/fake/terminal.rs:432-441 sets delivered solely from
  phase and attachment without running Codec::encode, diverging from Stream::<C>::serve in
  crates/farhelm-helm-client/src/terminal.rs:869-875 which drops the whole input group on encode failure. Runtime tests
  were not run (read-only verification).
- Decision: Accepted Q7 per-item recommendation (`fix code`: The four comment, citation, helper, and zsh-isolation fixes
  are tiny cleanups, and tightening the desktop test fake plus adding launch-wrapper pipe-handoff tests closes concrete
  regression blind spots (one of which already let a real pipe leak slip past tests).) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update the stale SyncCredentialFile comment in
  crates/farhelm-supervisor/src/service/request_modes.rs; fix hook_snapshot in
  crates/farhelm-supervisor/src/service/core.rs so AgentKind::AntigravityAcp (and Antigravity) return matching
  IntegrationSnapshots with resume_template: None for AntigravityAcp; add ZDOTDIR to launch_env in
  login_shell_keeps_the_protocol_apart in crates/farhelm/tests/e2e/direct_agents.rs; replace the four mismatched rule-ID
  citations (R-5JTFV, R-ZD519, R-HADPJ, R-AE47K) in direct_agents.rs while keeping R-2FVZK; add direct-agent protocol fd
  handoff tests covering Linux launch-wrapped/systemd-run --scope (probed_scope_manager) and macOS hold; and check
  Codec::encode in FakeStream::act (crates/farhelm-helm-client/src/fake/terminal.rs) with parity test coverage. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-spec-summary-mismatches.md

- Outcome: `fix spec`.
- Assessment: Partly correct on main (04a8d5a6): of the 10 tracked rule items (excluding R-Z6HX9 already noted fixed in
  the file's TLDR, and noting g15/f8's three manifest omissions in launch/CONTRACT.md, host_launch/CONTRACT.md, and
  host_handover/CONTRACT.md are tracked separately in trailing-module-manifests-under-declare.md), 1 is already fixed on
  main, 2 are covered by unlanded plans in plans/queue/INDEX.md, and 7 still hold and remain uncovered. Already fixed on
  main (1/10): - R-89Q4W (g20/l1, crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:12-15): commit c1beab44c (#5284)
  changed "none of ours relayed without its turn's start" to "no prompt relayed without its turn's start" (further
  refined in 9b2ddc5f8 / #5287 to "no prompt relayed to the ready agent without its turn's start"), now matching detail
  (:94-96). Covered by unlanded plans (2/10): - R-HQJ57 (g15/f8,
  crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:77-78 vs :353-355):
  plans/queue/agent-run-cleanup.md PR 02 ("Must change", lines 849-875) explicitly rewrites both the summary line and
  detail of R-HQJ57 to separate terminal-host convergence from agent_host recovery (R-1PMHJ). - R-3K9DF (slash/l13,
  crates/gui/farhelm-gui/src/components/CONTRACT.md:60-61 vs :167-170): plans/queue/slash-command-selection.md PR 02
  (lines 492-503) and plans/queue/prompt-history-drafts.md PR 01 (lines 341-350) both explicitly rewrite R-3K9DF's
  summary line to include the direct-agent prompt editor exception. Still hold and uncovered (7/10): - R-M3TA9 (g10/f1,
  crates/farhelm-supervisor/src/hosts/CONTRACT.md:160-161 vs :538-543): summary omits that on a refused directory, the
  other directory's hosts are still stopped and the refusal fails the run. - R-B2T5W (g10/f1,
  crates/farhelm-supervisor/src/hosts/CONTRACT.md:162-163 vs :553-563): summary omits that stop uses its own client with
  a fixed version-1 codec rather than the terminal client's codec. - R-77XBE (g11/f1,
  crates/farhelm-proto/src/direct_agent/CONTRACT.md:40-41 vs :139-142): summary omits the detail's non-empty lower bound
  ("A permission request offers at least one option", enforced in crates/farhelm-proto/src/direct_agent.rs:611-613). -
  R-E956A (g15/f8, crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:46-48 vs :242-243): summary
  states Restart reads history after stopping, omitting detail's direct-agent reversal (copies transcript before
  stopping and waits for nothing, R-KTME5). - R-3CZP5 (clear/f3,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:199-200 vs :478,496-497): summary says "An unrestricted mode
  latches YOLO for the run", whereas detail and acp.rs:1203-1211 require a switch (repeating the already-recorded mode
  latches nothing); agent-launch-and-mode.md does not edit R-3CZP5's text. - R-QHC43 vs R-BWGME (slash/l14,
  CONTRACT/direct-agents.md:250-251 and website/src/content/docs/docs/using/work-in-a-session.mdx:299-302 vs
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:532-533 and acp.rs:921-943,1089-1109,1405-1434,2857-2875):
  R-QHC43 and the user docs promise unqualifiedly that `/model` and `/effort` choices survive `/clear` and Restart uses
  the launch settings, whereas R-BWGME and acp.rs warn and leave the agent's own setting if the new/restarted
  conversation does not offer that choice. - R-A6JEC (ready/r10,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:193-196 vs :405-407): summary omits the detail's
  preservation/ordering obligation that a `session/load` replay replaces the carried transcript only after the current
  run's checkout-preparation notices, which stay (R-20EX4).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Farhelm's spec-routing workflow directs contributors and
  reviewers to rely on summary lines first, so detail-only obligations and summary reversals (especially the fixed-codec
  host-stop rule, the YOLO switch distinction, and the checkout-notice ordering rule) are easy traps for future edits,
  and the model/effort fallback wording affects the user-facing docs page directly. Fixing all 7 remaining items is
  small and low risk.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at
  the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the 7 remaining uncovered spec mismatches (dropping the already-fixed R-89Q4W and leaving
  R-HQJ57 and R-3K9DF to their queued plans agent-run-cleanup.md, slash-command-selection.md, and
  prompt-history-drafts.md): (1) R-M3TA9 summary in crates/farhelm-supervisor/src/hosts/CONTRACT.md to note that a
  refused directory fails the run while still stopping the other directory's hosts; (2) R-B2T5W summary in
  crates/farhelm-supervisor/src/hosts/CONTRACT.md to note the separate client with a fixed version-1 codec; (3) R-77XBE
  summary in crates/farhelm-proto/src/direct_agent/CONTRACT.md to state that permission requests carry at least one
  option; (4) R-E956A summary in crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md to note the
  direct-agent exception (copying transcript before stop, waiting for nothing); (5) R-3CZP5 summary in
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md to state "A switch to an unrestricted mode latches YOLO"
  (repeating an already-recorded mode does not); (6) CONTRACT/direct-agents.md R-QHC43 and
  website/src/content/docs/docs/using/work-in-a-session.mdx to qualify `/model` and `/effort` survival on `/clear` (and
  launch settings on Restart) with the warning-and-fallback behavior when the new conversation does not offer that
  choice (aligning with R-BWGME); (7) R-A6JEC summary in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md to note
  that checkout-preparation notices stay ahead of a load's replay. Run `python3 -B scripts/spec-for check`. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-ssh-creds-ui-draft-and-save-glitches.md

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): all 4 bundled sub-items in
  `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` still hold (4/4 open; none fixed or covered by
  `plans/queue/host-credentials-and-cleanup.md`, except one minor sub-detail noted below): 1. `g06/l1` (stale untouched
  drafts after refused save + undecodable 200 fallback): `pushed()` (`credentials.rs:346-349`) returns early while
  `self.saving` is true, and `settled()` (`credentials.rs:529-558`) clears `self.saving` on `Outcome::Refused` (and
  `Outcome::Accepted`) without re-syncing untouched drafts from `session::current_store(cx)`, violating `R-67WK1` and
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` R-VJ0D4 ("a host push replaces the choices the user has not touched
  and keeps the ones they have"). At `credentials.rs:545`, an undecodable 200 reply also hardcodes `connected = false`
  instead of reading the store's state (note: PR 08 in `plans/queue/host-credentials-and-cleanup.md` will replace
  `connected`-inferred wording with explicit delivery confirmation, superseding that minor fallback detail, while
  neither PR 06 nor PR 08 fixes untouched drafts staying stale after a refused save). 2. `g06/f5` (skipped redraw of
  Save credentials): `pushed()` (`credentials.rs:358-371`) computes `changed` only from `self.github.follow(...)`,
  `fields.mode.follow(...)`, and `fields.token.follow(...)`; `fields.url.follow(...)` returns `()` and never sets
  `changed`, and a push matching a touched draft returns `false`, so `cx.notify()` is skipped and `render()`
  (`credentials.rs:793-809`) leaves Save credentials showing the wrong active/busy state. 3. `g06/l2` (controls editable
  while catalog is pending/failed, Save permanently busy): `save()` (`credentials.rs:468`) and `render()`
  (`credentials.rs:809`) block Save when `!self.catalog.is_loaded()`, yet `agent_block()`
  (`credentials.rs:644, 666-674`) only disables mode radios and URL inputs during `self.saving`, allowing edits that
  Save silently ignores while closing triggers the discard confirmation (`unsaved()` at line 309). Has a genuine design
  choice: allow Save while catalog is unloaded (matching `RecipeEditor::save`) vs lock mode radios and URL inputs until
  loaded. 4. `g06/l3` (stale/contradictory error alerts): `self.error` (`credentials.rs:146`) is a bare
  `Option<HostText>` cleared only when a new save request starts (`credentials.rs:515`), never on edits (`pick`,
  `choose_mode`, URL edits, `pushed`), so reverting to stored leaves the red error stuck permanently with Save inactive;
  and alternating between validation errors (`self.error`) and busy-key refusals (`self.refused`) renders both alerts
  simultaneously (`credentials.rs:708-732`). Not covered by `BUGS.md`, `review_feedback_queue/FILTER.md`, or `TODO.md`
  Planned. Per `review_feedback_queue/AGENTS.md`, "Priority buckets", the `highest` escalation noted for `g06/l1` (a
  second client or CLI adopting/clearing credentials concurrently) is not established in the shipped single-UI
  embedded-helm build.
- Decision: Accepted Q3 per-item recommendation (`fix code`: All four are small, concrete UI defects in the same editor
  file, and letting Save work when switching an agent to None or editing a base URL even if the credential catalog
  failed to load matches the recipe editor and avoids stranding a user who wants to turn off an endpoint.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all four glitches in `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` with GPUI
  regression tests in `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`: (1) in `settled()` on
  `Outcome::Refused`/`Outcome::Accepted`, re-sync untouched drafts from `session::current_store(cx)` via `pushed()` (and
  coordinate any undecodable-200 fallback with PR 08 of `plans/queue/host-credentials-and-cleanup.md`); (2) in
  `pushed()`, always notify when the host's stored `credentials` changed so Save credentials redraws for URL-only
  changes and pushes matching touched drafts; (3) apply the chosen catalog-loading policy (recommended: allow Save
  credentials when `!self.catalog.is_loaded()`, matching `RecipeEditor::save`, since token pickers stay disabled until
  loaded and the helm validates retained names; alternatively lock mode radios and URL inputs until loaded); (4) pair
  `self.error` with the drafted snapshot so edits clear stale validation/refusal errors, and clear `self.refused` on
  validation error and `self.error` on `NotStarted::Busy`. Remove
  `review_feedback_queue/trailing-ssh-creds-ui-draft-and-save-glitches.md` and its index entry. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-ssh-creds-warning-masks-attention-and-update.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6): both bundled sub-items still hold (2/2 open): 1. `g06/f6`
  (`phase::host_tone` downgrades red `Tone::Attention` to amber `Tone::Advisory`): in
  `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-166`, `host_tone(host)` returns `Tone::Advisory` whenever
  `credential_warning(host).is_some() || tunnels_failed(host)`, without checking whether `tone(&host.state)` is
  `Tone::Attention`. Unlike `tunnels_failed(host)` (line 208, gated on `HostStateView::Connected`),
  `credential_warning(host)` (lines 176-189) reads top-level `HostView::credential_warning` unconditionally, so blocking
  red states (`IdentityMismatch`, `OwnedElsewhere`, `IdentityUnverified`, `Duplicate`, `Retired`, `VersionSkew`,
  `Stopped`, `Deleting { failure: Some(_) }`) are downgraded from red to amber on the host rail dot and Hosts panel
  status dot + text (`hosts.rs:1241-1259, 1304-1320`), conflicting with `Tone::Attention` (`phase.rs:119-121`) and
  `CONTRACT/hosts-ui.md` R-X5SGW ("A connection dot keeps the phase's meaning"). Note that `Connecting` turning amber is
  explicitly tested (`phase/tests.rs:762-764`). 2. `g06/f7` (attention list drops `'Needs update'` and required `Update`
  action when `VersionSkew` also has `credential_warning`): in
  `crates/gui/farhelm-gui/src/session_list/attention.rs:233-246`, `classify` checks `problem(host, status)` before
  `Kind::Update` (per `CONTRACT/hosts-ui.md` R-2CZJV). Inside `problem()` (lines 275-289), `phase_problem()` (lines
  319-325) returns `(None, None)` for `HostStateView::VersionSkew` when `status.update == Some(Urgency::Required)` on
  the assumption that the `Kind::Update { required: true }` branch will render it (`CONTRACT/hosts-ui.md` R-JPHQX: "A
  protocol skew whose required Update is on offer is an Update row (R-X9NQB), not a problem"). When `credential_warning`
  (or `status.warned`) is also present, `problem()` returns `Some(("Credentials not delivered", None))`, emitting
  `Kind::Problem` with only `"Credentials not delivered"` and `Details`—omitting `"Needs update"`/`"Update required"`,
  omitting R-X9NQB's warning that sessions stay unreachable until updated, and dropping the host from `Update`,
  `Update all`, and `Always update` (R-KNYCP, R-4NQ49), even though the host cannot reconnect to deliver credentials
  until it is updated. Not covered by `BUGS.md`, `review_feedback_queue/FILTER.md`, `TODO.md` Planned, or
  `plans/queue/host-credentials-and-cleanup.md`. Requires a product/spec decision on how `R-2CZJV`, `R-JPHQX`, and
  `R-X9NQB` prioritize a required protocol-skew update alongside a non-blocking credential warning.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Blocking red conditions should never look like amber
  advisories, and a host stuck in protocol skew literally cannot reconnect to deliver credentials until it is updated—so
  keeping the required Update action visible and updating the attention precedence rule is the cleanest fix for users.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: (1) Update `phase::host_tone` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-166`) to
  preserve `Tone::Attention` (red) over amber `Tone::Advisory` when `credential_warning` is present, keeping existing
  amber behavior for `Connecting` and `Connected`, with tests in `phase/tests.rs`. (2) Clarify `CONTRACT/hosts-ui.md`
  R-2CZJV, R-JPHQX, and R-X9NQB for a required protocol-skew update combined with a credential (or setup) warning, and
  update `crates/gui/farhelm-gui/src/session_list/attention.rs` (recommended: keep `Kind::Update { required: true }`—or
  show `"Needs update; Credentials not delivered"` per maintainer's choice—so required version-skew updates are never
  hidden and the host stays updatable) with tests in `attention/tests.rs`. Remove
  `review_feedback_queue/trailing-ssh-creds-warning-masks-attention-and-update.md` and its index entry. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-acp-command-template-allows-direct-agent.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) across all three layers cited: 1. GUI Templates editor:
  crates/gui/farhelm-gui/src/templates/editor/rows.rs:303 filters Command template built-in agents via
  declarable_by_command() (excluding AntigravityAcp per R-GFBK1), but
  crates/gui/farhelm-gui/src/templates/fields.rs:245-250 (Field::refusal) checks only LaunchHarness::is_shell on Command
  templates, not !agent.declarable_by_command(). Switching an Antigravity (ACP) Agent template to Command renders
  "Antigravity (ACP) (not offered)" yet allows saving, contradicting CONTRACT/templates.md R-BKGDB ("Incompatible
  template fields stay visible and prevent saving until corrected or removed") and
  crates/gui/farhelm-gui/src/templates/INTERNALS.md R-72V1B / R-GFBK1. 2. Shared save validator:
  crates/farhelm-proto/src/launcher.rs:598-715 (check_template_shape) — called by PUT /api/templates/{name}
  (crates/farhelm-helm/src/templates.rs:104) and write_template_for_agent
  (crates/farhelm-helm/src/agent_requests.rs:3530) — never rejects kind == Some(LauncherKind::Command) or
  sets_command_fields() paired with !agent.declarable_by_command() (AntigravityAcp, Bash, Zsh). 3. Agent CLI / helm
  template writes: TemplateFields::sets_agent_only_fields (launcher.rs:499-507) excludes self.agent unconditionally, so
  mixes_launch_kinds (agent_requests.rs:3954-3959) admits Command templates declaring AntigravityAcp (or shells), shows
  an approval card, and persists a template that apply_template (launcher.rs:959) always refuses under R-YHNGN /
  R-8TXJ4. Note on spec tension: crates/farhelm-helm/src/launches/CONTRACT.md R-MDN9D currently describes the shared
  save check as validating name, field size, and placeholder placement while leaving field compatibility to application,
  and crates/gui/farhelm-gui/src/templates/CONTRACT.md R-95N90 makes stored templates that fail check_template_shape
  "Delete permanently" with no Undo. Because tightening check_template_shape affects both rules and also covers
  pre-existing Command+shell templates, this requires a maintainer decision rather than clearly-settled automation.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Refusing impossible Command-plus-direct-agent (and shell)
  combinations in both the desktop editor and the shared helm save check closes an obvious gap where an agent can
  trigger an approval card and save a permanently broken template, with very little code.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update Field::refusal in crates/gui/farhelm-gui/src/templates/fields.rs to refuse any
  !agent.declarable_by_command() agent on a Command template (keeping the shell-specific wording for shells and matching
  apply_template's wording for direct agents). In crates/farhelm-proto/src/launcher.rs, reject (kind ==
  Some(LauncherKind::Command) || sets_command_fields()) paired with agent.is_some_and(|a| !a.declarable_by_command()) in
  check_template_shape (and reconcile sets_agent_only_fields / mixes_launch_kinds if desired), updating R-MDN9D if the
  maintainer chooses fix spec+code. Add unit/editor/helm tests covering GUI tab switch, PUT /api/templates, and agent
  template create/edit. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-acp-tooltip-empty-flags-line.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6): - crates/farhelm-proto/src/launch.rs:713-739
  LaunchHarness::AntigravityAcp.guarded_flags() intentionally returns &[] (per
  crates/farhelm-proto/src/launch/CONTRACT.md R-50PZM, because Guarded is set over ACP rather than via CLI flags). -
  crates/gui/farhelm-gui/src/permission/words.rs:110-113 unconditionally appends "\n\nFlags: " followed by
  harness.guarded_flags().join(" ") whenever permission == Some(LaunchPermission::Guarded). - Consequently,
  permission_help(LaunchHarness::AntigravityAcp, Some(LaunchPermission::Guarded)) returns "...\n\nFlags: \n\nFarhelm
  starts the agent...", affecting launcher Guarded hover/help/search and session-row permission shield hover and
  accessible descriptions. Not covered by plans/queue/agent-launch-and-mode.md (PR 05 covers observed YOLO escalation,
  not this empty Flags line). No spec rule literally states "omit Flags: when empty", so not strictly clearly_settled.
- Decision: Accepted Q2 per-item recommendation (`fix code`: It is a tiny, unambiguous polish fix that removes a visibly
  broken line from every Guarded Antigravity (ACP) tooltip and screen-reader description.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Guard the "\n\nFlags: " paragraph in permission_help
  (crates/gui/farhelm-gui/src/permission/words.rs) on !harness.guarded_flags().is_empty(), and add a unit test
  confirming Antigravity (ACP) Guarded help omits "Flags:" while flag-based harnesses still include it. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-acp-protocol-parsing-and-limits.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) across all 4 of 4 sub-items in
  crates/farhelm-supervisor/src/direct_agent/acp.rs: 1. [g13/f5, confirmed] AcpDriver::opened (acp.rs:893-898) still
  stores result.session_id verbatim without length/empty/control-char checks (unlike new_conversation_opened for /clear
  at acp.rs:1359-1386, which checks non-empty and adapter.accepts_conversation). On session/new with omitted sessionId
  and plan.conversation == None, the driver enters Phase::Ready with session_id: None (sending "sessionId": null); an
  overlong sessionId (> 1 MiB, up to 4 MiB MAX_PARTIAL) breaks outbound RPCs and checkpoint decode_v1.
  AcpDriver::restore (acp.rs:621-715) also does not validate state.session_id. 2. [g13/f7, confirmed] AcpDriver::restore
  (acp.rs:621-715) does not guard state.next_id, state.next_turn, or state.next_permission against u64::MAX while
  request() (acp.rs:720), send_prompt() (acp.rs:1585), and on_request() (acp.rs:1995) use unchecked += 1; open_tools
  entries are count-bounded (acp.rs:637) but not ID-validated against DirectAgentOutput::ToolCallFinished::validate()
  (end_turn at acp.rs:1655 emits them, failing encode); unhandled/requests/startup strings are not length-bounded on
  restore. Relevant rule: R-HADPJ ("Restored blobs are untrusted... refused without a panic"). 3. [g13/f10, confirmed]
  AcpDriver::opened (acp.rs:921-943) still resolves both plan.model and plan.effort upfront against pre-model
  self.state.meta before SetConfig(model) executes, contradicting R-A6JEC / R-GXK7M / R-MM2GQ / R-GSEYX. Notably, /clear
  (new_conversation_opened at acp.rs:1424-1432 and StartupStep::Carry at acp.rs:1089-1109) already defers effort
  resolution until after the model change updates config_options (pinned by
  a_carried_effort_is_chosen_after_the_model_it_depends_on), whereas initial launch in opened() was never updated.
  Adding a new persisted StartupStep variant interacts with checkpoint format compatibility (R-AE47K). 4. [g13/f11,
  confirmed] parse<T> (acp.rs:2572-2574) still uses serde_json::from_value(value).unwrap_or_default(), and
  InitializeResult.agent_capabilities, AgentCapabilities.load_session, AgentCapabilities.session_capabilities,
  ModeState.available_modes, PermissionParams.tool_call, and PermissionParams.options (acp.rs:478-556) remain non-Option
  with #[serde(default)] only, so explicit JSON null zeroes the entire struct. on_line (acp.rs:2237-2245) still matches
  (_, Some(error)) without !error.is_null(), turning {"result": {...}, "error": null} into an RPC error. (Note:
  plans/queue/agent-launch-and-mode.md PR 06 covers the (None, None) incomplete-reply arm, not error: null or parse()
  null handling.) None of the 4 sub-items is covered by plans/queue/, BUGS.md, or FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Deferring launch effort after the model change fixes a
  concrete launch bug that conversation clear already handles properly, and the other three fixes are clean, localized
  hardening in the same driver file that bring initial open and checkpoint restore in line with existing invariants.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/acp.rs: (1) defer resolving plan.effort until after
  SetConfig(model) updates config_options (preserving R-AE47K checkpoint compatibility for formats 1 and 2, adding a
  format bump and golden fixtures if a new persisted step variant is introduced); (2) validate result.session_id in
  opened() (rejecting empty/missing on session/new and overlong/control-char IDs) and validate state.session_id in
  restore(); (3) guard next_id/next_turn/next_permission overflow and validate open_tools IDs (plus bound
  unhandled/requests/startup strings) in restore(); (4) tolerate explicit JSON null per field in incoming ACP wire
  structs (InitializeResult, AgentCapabilities, ModeState, PermissionParams, etc.) and guard the error arm in on_line
  with !error.is_null(). Add unit tests in acp/tests.rs and checkpoint/tests.rs. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-core-edge-cases.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) across all 3 of 3 sub-items and both follow-up routes from the f677bd92
  trailing review: 1. [g14/f4, confirmed] crates/farhelm-supervisor/src/direct_agent/runtime.rs:720-744
  Core::settle_closed_output and closed_output_grace_left check only !self.stdout_closed || self.exit.is_some() ||
  self.error.is_some(), omitting matches!(self.driver.phase(), DriverPhase::Failed(_)). Because Core::status
  (runtime.rs:1290-1297) prefers self.error over DriverPhase::Failed(detail), if a failed Restart or failed Guarded
  start leaves its agent running and stdout closes for 5s without exiting, self.error overwrites the original failure
  message (losing the conversation ID / recovery guidance), contradicting R-N0Z5E and R-A6JEC. 2. [g14/f5 + restore/r18,
  confirmed] AcpDriver::set_modes (acp.rs:1159-1176) accepts up to 64 availableModes without deduplicating by id, and
  transcript::snapshot (crates/farhelm-supervisor/src/direct_agent/transcript.rs:424-430) retains all entries with id ==
  current_mode without truncating to 1. With 64 duplicate current-mode entries carrying large escaped labels (~768+ KiB)
  plus up to 256 KiB of pending permissions, DirectAgentSnapshot exceeds DIRECT_AGENT_MAX_OUTPUT_MESSAGE (1 MiB),
  failing DirectAgentOutput::encode() on every viewer attach (including forced reattach after /clear), contradicting
  R-ZE9PQ and R-7KWMV. 3. [g14/f9 + restore/r16, confirmed] Under crates/agent-host/CONTRACT.md R-W8GJX, descendants
  inheriting stdout can emit output after the agent exits. Core::on_exited (runtime.rs:648-684) sets self.exit and emits
  DirectAgentOutput::Exited while AcpDriver::on_end (acp.rs:2456-2457) keeps Phase::Ready for a previously opened run.
  Core::on_output(Stream::Stdout, ...) (runtime.rs:545-581), on_stream_closed(Stream::Stdout, ...) (runtime.rs:687-702),
  and on_gap (runtime.rs:620-645) never check self.exit.is_some(). Post-exit descendant stdout continues advancing
  last_activity_ms (published by service/ticker.rs:1205), emitting warnings/protocol updates/YOLO latches/unanswerable
  permissions/outbound intents, and (restore/r16) can displace DirectAgentOutput::Exited from the bounded
  transcript/snapshot so GUI direct_agent/transcript.rs:257-298 rebuilds with exited=false and phase=Ready, showing an
  active editor that refuses every prompt (violating R-0HQSX / R-F20D9). Note: stopping post-exit stdout/gap processing
  in Core while keeping offset monotonic fixes both g14/f9 and restore/r16 without a wire change (Exited stays the last
  event in transcript and is always included in snapshot once g14/f5 is fixed). None of the 3 sub-items is covered by
  plans/queue/, BUGS.md, or FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: All three fixes are small, self-contained supervisor
  changes that need no wire-protocol bump: stopping post-exit stdout ingestion cleanly eliminates both the
  activity/mutation bugs and the risk of pushing the exit event out of catch-up snapshots.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: (1) In crates/farhelm-supervisor/src/direct_agent/runtime.rs, return early from
  settle_closed_output and closed_output_grace_left when matches!(self.driver.phase(), DriverPhase::Failed(_)). (2) In
  crates/farhelm-supervisor/src/direct_agent/transcript.rs::snapshot, truncate state.meta.modes to at most 1 entry after
  retaining current_mode, and deduplicate availableModes by id in AcpDriver::set_modes (acp.rs), pinning duplicate IDs
  in the largest-snapshot size test. (3) In Core::on_output (Stream::Stdout), on_stream_closed (Stream::Stdout), and
  on_gap (runtime.rs), continue advancing self.offset (and updating stderr_tail without checkout notices on
  Stream::Stderr) when self.exit.is_some(), but skip stdout protocol/notice/gap handling so Exited remains the terminal
  transcript event and last_activity_ms stops advancing; add unit tests for all three including reattach after post-exit
  descendant output. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-mac-keep-version-inherits-pipes.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-supervisor/src/service/core/direct_agents.rs:695-715 and
  781-785, spawn_direct_agent_in_host runs prepare_launch (wrapping the login shell in
  session_hold::held_window_command, `farhelm internal hold <spec> -- ...`, in the macOS versioned bundle layout) and
  then wraps that command outside it in launch::protocol_stdio_command (`farhelm internal agent-stdio -- ...`).
  launch::exec_protocol_stdio (crates/farhelm-supervisor/src/launch.rs:328-378) dup2s stdout and stdin onto
  PROTOCOL_STDOUT_FD (40) and PROTOCOL_STDIN_FD (41) without FD_CLOEXEC and execs `farhelm internal hold`.
  session_hold::run_hold (crates/farhelm-supervisor/src/session_hold.rs:150-186) calls start_keeper (lines 206-266),
  whose pre_exec closure (lines 233-256) double-forks, calls setsid, redirects 0..2 to /dev/null, and clears FD_CLOEXEC
  on lock_fd and ready_fd, but never closes or marks FD_CLOEXEC on FDs 40 and 41. Thus `farhelm internal keep-version`
  inherits both protocol pipes before launch::take_protocol_stdio (launch.rs:396-428) runs in the shim. Verified normal
  child exit is NOT blocked (crates/agent-host/CONTRACT.md R-W8GJX journals child exit independently of stdout EOF, and
  session_hold.rs:379-454 watches the watched PID via macOS kqueue EVFILT_PROC/NOTE_EXIT). While the keeper lives (100
  ms–1 s polling `.launched`, or for the whole run if best-effort mark_launched fails at session_hold.rs:127-129 or
  shell startup execs another shell per R-JFMA1), it keeps both pipe ends open, suppressing agent-host
  StreamClosed(Stdout) (R-8SQ2T) and stdin EPIPE (R-650Q4) if a live agent closes its streams without exiting. R-HRGEV
  (crates/farhelm-supervisor/src/launch/CONTRACT.md:132-145) accepts pipe inheritance only for daemons left behind by
  the user's login-shell startup files, not Farhelm's own keep-version helper. Not covered by BUGS.md, FILTER.md, or any
  unlanded plan in plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Closing two descriptors before exec in the Mac
  version-keeper helper is a tiny, low-risk fix that keeps Farhelm's own helper from holding protocol pipes open.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/session_hold.rs::start_keeper's pre_exec closure (lines
  233-256), close or mark FD_CLOEXEC on crate::launch::PROTOCOL_STDOUT_FD and crate::launch::PROTOCOL_STDIN_FD (ignoring
  EBADF for terminal launches and ensuring neither collides with lock_fd or ready_fd). Add regression coverage verifying
  that `keep-version` started behind `farhelm internal agent-stdio` does not inherit the parked protocol descriptors. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-startup-reclaim-and-record-handling.md

- Outcome: `fix code`.
- Assessment: All 4 bundled sub-items confirmed on main (04a8d5a6) across crates/farhelm-supervisor/src/service/core.rs,
  core/direct_agents.rs, and core/host_reclaim.rs: (1) Startup takeover race (g15/f6 #1, g16/f5 #1): core.rs:8555-8559
  runs reclaim_orphaned_hosts, reclaim_orphaned_agent_hosts, and retry_pending_scope_cleanups concurrently in
  tokio::join!; unlike host_reclaim.rs:653-656, reclaim_orphaned_agent_hosts (direct_agents.rs:2257-2325) does not read
  pending_scope_cleanups() and calls AgentConnection::connect_with (take-over) at line 2305 on every socket not in
  self.sessions (empty for a deleted session), racing retry_pending_scope_cleanups and violating
  host_launch/INTERNALS.md R-3QJK3 ("host reclaim leaves its record and socket to the retry"). (2) Stale unbacked agent
  .host records never cleared (g15/f6 #2, g16/f5 #2): host_reclaim.rs:686-688 skips is_agent_launch_record(&path), and
  reclaim_orphaned_agent_hosts only scans <state>/agents/ sockets and reads recorded_session_ids() by filename without
  ever settling or removing stale .host files in <state>/launch/, contradicting host_handover/CONTRACT.md R-QGMNC ("the
  start after the host ends clears its record. ... An agent host whose session only its launch records know is left
  running the same way, without the warning"). (3) Missing per-socket deadline timeouts and panic isolation (g16/f5 #3):
  direct_agents.rs:2291-2324 only checks Instant::now() >= deadline at loop top without
  tokio::time::timeout_at(deadline, ...) around connect_with/shutdown or spawning an isolated task, contradicting
  host_handover/CONTRACT.md R-S9BVK ("what is still running at the budget is dropped, logged and left for the next
  start, as is the work of any task that panics... The agent-host reclaim (R-45HRB) runs beside it under the same
  deadline"). (4) Silent skip of corrupted or newer-version launch records on Restart (g16/f11):
  read_agent_launch_record (direct_agents.rs:161-173) returns Ok(None) whenever an existing file's first line is not
  AGENT_RECORD_HEADER, and settle_earlier_agent_hosts (direct_agents.rs:1180-1182) silently continues on Ok(None)
  instead of failing closed as direct_launch_evidence (1054-1063) and settle_failed_direct_restart_host (1372-1377) do,
  violating host_launch/CONTRACT.md R-RZ3CE and direct_agent/INTERNALS.md R-BQ832. Not covered by
  plans/queue/agent-run-cleanup.md (which explicitly forbids expanding startup cleanup, and whose PR 05 addresses only
  the current_generation exemption, not unreadable/newer-version record headers).
- Decision: Accepted Q2 per-item recommendation (`fix code`: All four sub-issues are clear violations of existing
  supervisor cleanup and Restart-safety rules, and aligning direct-agent reclaim with the terminal-host reclaim keeps
  startup cleanup predictable and safe.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Fix all 4 defects in supervisor direct-agent startup reclaim and record settlement: (1) exclude
  pending scope-cleanup sockets/records in reclaim_orphaned_agent_hosts (or serialize with retry_pending_scope_cleanups)
  per R-3QJK3; (2) settle and remove stale unbacked agent .host launch records whose host is confirmed gone per R-QGMNC
  (or explicitly narrow R-QGMNC if the maintainer prefers not to); (3) run reclaim_orphaned_agent_hosts under
  tokio::time::timeout_at(deadline, ...) in a panic-isolated task per R-S9BVK and R-45HRB; (4) fail closed in
  settle_earlier_agent_hosts when a non-tab launch record exists on disk but read_agent_launch_record returns Ok(None)
  (corrupted or newer-version header) per R-RZ3CE and R-BQ832. Add regression tests for each case. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-host-connection-and-shutdown-bugs.md

- Outcome: `fix spec+code`.
- Assessment: All 3 of 3 sub-items confirmed on main (04a8d5a6): 1. (g15/f1)
  crates/farhelm-supervisor/src/hosts/agent_client.rs:301-312: AgentConnection::connect_with maps every Err(error) from
  its initial connection.info(...) to ConnectError::Unavailable { reason: Unavailable::Malformed(format!("its first Info
  failed: {error}")), peer }, even for ClientError::Timeout, Closed, Io, or Host. Current callers
  (direct_agent/runtime.rs:1936-1943, service/core/direct_agents.rs) retry all non-Gone errors and format the error
  string, so impact today is a misleading "malformed" diagnostic on timeout/close/I/O plus a latent bug if callers later
  treat Unavailable::Malformed as non-passing (as hosts/terminal.rs does). 2. (g15/f4) Two coupled issues: (a)
  crates/farhelm-supervisor/src/service/core.rs:8281-8289 (hold_settled) treats PendingPane::Direct as settled when
  status.link == Link::Closed. During stop_in_order (core.rs:17173-17199), checkpoint_hosts_for_exit sets stopping =
  true BEFORE wait_for_pending_holds runs; any late direct-agent create/Restart reaching publishable_direct
  (direct_agents.rs:1001-1010) while stopping == true has host.handle.close() called immediately even though its host is
  still alive and starting, causing hold_settled to stop waiting for `.held` prematurely. Note that
  installation/CONTRACT.md R-PZH2F simultaneously states "including ones still being created when the stop begins" and
  "or whose runtime was closed, needs no wait" (reflecting the failed-start/Delete case, not shutdown-closed runtimes),
  while R-BBM85 accepts that an unheld launch fails visibly on prune. (b) direct_agent/INTERNALS.md R-4TAK1 (and
  direct_agents.rs:44-46) states "An orderly supervisor stop closes every runtime while the terminal hosts' checkpoints
  are gathered", contradicting stop_in_order (core.rs:17190-17199), which actually runs close_direct_agents AFTER
  wait_for_pending_holds alongside close_host_terminals under HOST_CLOSE_WAIT (1 s) rather than alongside
  checkpoint_hosts_for_exit (10 s). 3. (g15/f9) crates/farhelm-supervisor/src/hosts/spawn.rs:619 and 733-769:
  end_unreported_host (shared by both Flavor::Terminal and Flavor::Agent) encodes take-over Hello + Shutdown with
  terminal_host::protocol::encode_client and terminal_host::protocol::PROTOCOL_VERSION instead of the fixed version-1
  lifecycle codec (hosts/lifecycle.rs, R-6Z86Z, R-B2T5W). Works today only because both hosts are at protocol version 1,
  with no guard against a future terminal-host protocol bump. None of the 3 sub-items is fixed on main, in BUGS.md,
  covered by FILTER.md, or covered by any unlanded plan in plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: All three fixes are small and straightforward, clean
  up a real spec-versus-code contradiction in orderly shutdown, and prevent a silent compatibility break when the
  terminal-host protocol version eventually bumps.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: 1. Map ClientError variants in hosts/agent_client.rs::AgentConnection::connect_with to matching
  Unavailable variants (Timeout, Closed, Io, Refused, Malformed) with unit test coverage. 2. In
  service/core.rs::hold_settled, do not treat a shutdown-induced runtime close (publishable_direct when stopping) as
  settled before the `.held` mark appears or the agent ends; update direct_agent/INTERNALS.md R-4TAK1,
  installation/CONTRACT.md R-PZH2F, and direct_agents.rs:44-46 to match stop_in_order's actual phase order (closing
  direct runtimes after wait_for_pending_holds) and distinguish shutdown-closed runtimes from failed-start/Delete
  closes. 3. In hosts/spawn.rs::end_unreported_host, encode Hello + Shutdown using the fixed version-1 lifecycle codec
  (hosts/lifecycle.rs) instead of terminal_host::protocol::PROTOCOL_VERSION. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-supervisor-status-and-exit-bugs.md

- Outcome: `fix code`.
- Assessment: All 5 of 5 sub-items confirmed on main (04a8d5a6), all stemming from supervisor paths inspecting only
  entry.terminal (which is always None for direct agents whose host lives in entry.direct): 1. (g15/f11)
  crates/farhelm-supervisor/src/service/core.rs:10827-10839: replay_created_session computes terminal_missing via
  super::status::agent_terminal_missing(entry.terminal.as_ref()), unconditionally returning terminal_missing: true for
  replayed keyed creates of live direct-agent sessions. Contradicts direct_agent/CONTRACT.md R-KS6WW and
  service/core/CONTRACT.md R-NMG3V. (Note: plans/queue/agent-run-cleanup.md PR 07 fixes Restart replies, not
  replay_created_session.) 2. (g17/f1) crates/farhelm-supervisor/src/service/ticker.rs:1097-1103: publish_held_for_ended
  checks only entry.terminal.as_ref().map(|host| host.evidence()), so every live direct agent evaluates ended = true on
  the next 2 s tick after direct_agents_pass (lines 1182-1226) holds an activity advance, causing immediate per-session
  SQLite writes and hint_sessions_changed() calls instead of waiting for flush_held_activity. Contradicts
  service/status/INTERNALS.md R-3YG7J and service/status/CONTRACT.md R-R1Z4Y. Fixing publish_held_for_ended to use
  entry_evidence also requires direct_agents_pass to flush held activity promptly on Working -> Idle/Waiting transitions
  to preserve R-88N50. 3. (g17/f4) crates/farhelm-supervisor/src/service/launch_artifacts.rs:59-77:
  append_launch_excerpt checks only entry.terminal, returning detail unchanged for direct agents; service/status.rs:795
  and 818-825 then commit that excerpt-free wrapper failure as LastOutcome::Error, permanently masking
  direct.status().core.error (which carries the stderr excerpt) because status.rs:248-255 gives LastOutcome::Error
  precedence. Also confirmed in already-dead StopSession (service/handlers.rs:897-906, 1080-1115): probe is always
  TerminalProbe::Gone for direct agents, so dead is false and wrapper_failure_detail / append_launch_excerpt / exit_code
  are bypassed. Contradicts service/status/CONTRACT.md R-NB4RF, R-HD3P3, and hosts/CONTRACT.md R-2SM19. Note: CoreStatus
  (direct_agent/runtime.rs:387-402) does not currently expose the bounded stderr tail separately from core.error, so a
  small accessor on DirectAgentHandle/CoreStatus is needed. 4. (g17/f5)
  crates/farhelm-supervisor/src/service/status.rs:818-825 (and service/handlers.rs:1044-1047, 1111-1114):
  Transition::SentinelError populates address only from entry.terminal. If a direct Restart's ConfirmRunning write
  failed or an ambiguous Restart left terminal_address = '', committing SentinelError leaves terminal_address empty on
  disk so reload_sessions cannot find the still-running host by address (impacting CONTRACT/direct-agents.md R-0HQSX).
  (plans/queue/agent-run-cleanup.md PR 02 recovers unconfirmed launches from launch records on reload, but does not fix
  SentinelError omitting the socket address.) 5. (g17/f8) crates/farhelm-supervisor/src/service/sweep.rs:2199 (and
  service/handlers.rs:1056, 1097): stop_live_agent and already-dead StopSession read exit_code only from entry.terminal,
  committing StopCompleted / ObservedExit with exit_code: None even when entry.direct already observed core.exit.code
  (lost durably if the host ends or supervisor restarts before a later tick enriches it).
  (plans/queue/agent-run-cleanup.md PR 04 adds child PID sweep roots, not exit_code recording.) None of the 5 sub-items
  is fixed on main, in BUGS.md, or covered by FILTER.md or plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix code`: All five are clear, self-contained parity bugs where
  existing supervisor logic forgot to check direct-agent runtimes, and three of them directly contradict current module
  specification rules.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all five entry.terminal-only oversights for direct agents in the supervisor: 1. In
  service/core.rs::replay_created_session, compute terminal_missing using entry.direct (host_missing()) before falling
  back to entry.terminal, matching initial create and listing (R-KS6WW, R-NMG3V). 2. In
  service/ticker.rs::publish_held_for_ended, use service/status.rs::entry_evidence(entry) so live or unattributed direct
  agents are not treated as ended; in direct_agents_pass, publish held activity promptly when direct_work_starts is true
  or when direct state transitions to Idle/Waiting so R-88N50 is preserved alongside R-3YG7J and R-R1Z4Y. 3. Expose the
  bounded stderr excerpt (once core.exit is set, under the 5-line/500-byte R-J2H06 bound) from
  DirectAgentHandle/CoreStatus, quote it in service/launch_artifacts.rs::append_launch_excerpt for entry.direct
  (R-NB4RF, R-2SM19), and handle already-dead direct agents in service/handlers.rs StopSession (lines 1080-1125) for
  wrapper_failure_detail and excerpt quoting (R-HD3P3). 4. Populate Transition::SentinelError { address } in
  service/status.rs:821 and service/handlers.rs:1044,1111 from entry.direct's recorded socket name when entry.terminal
  is None (R-0HQSX). 5. Read exit_code from entry.direct (core.exit.code) as well as entry.terminal via a shared helper
  in service/sweep.rs::stop_live_agent and service/handlers.rs:1056,1097. Add focused regression tests for each of the
  five fixes. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-supervisor-tab-restart-lock-bugs.md

- Outcome: `fix code`.
- Assessment: All 3 of 3 sub-items exist in code on main (04a8d5a6), with one reachability nuance in sub-item 3: 1.
  (g15/f7) Confirmed: crates/farhelm-supervisor/src/service/core.rs:14691-14704 (open_tab) admits both Link::Connecting
  and Link::Connected for direct-agent entries. Because reload starts direct runtimes asynchronously in Link::Connecting
  (and connect_with / checkpoint adoption can take up to REFUSAL_WINDOW 3 s or CONNECT_DEADLINE 5 s), calling open_tab
  during that window opens a shell tab beside a gone (restart-gap) or unreadable direct-agent host, violating
  crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md R-HHQBD ("Opening a tab requires the agent's host
  (terminal host or agent host) to still run (its program or its final screen or transcript); an ended host is the
  restart gap and an unreadable one refuses the open"). Also confirmed minor wording nit at core.rs:14665 ("agent
  terminal host" for direct agents). Fix has a design choice: bounded brief wait for Link::Connecting to settle vs
  immediate refusal while unadopted. 2. (g16/f1) Confirmed:
  crates/farhelm-supervisor/src/service/core/direct_agents.rs:2161-2202 (reopen_previous_runtime) and 2210-2241
  (publish_ambiguous_direct_restart) check !self.hosts_stopping() and call start_direct_runtime BEFORE acquiring
  self.sessions.lock().await, unlike publishable_direct (lines 1001-1010) and checkpoint_hosts_for_exit_with_slots
  (which sets stopping = true under self.sessions.lock().await). Directly violates direct_agent/INTERNALS.md R-4TAK1
  ("The stop sets `stopping` under the session map's lock before it closes anything, so a create or Restart that
  publishes a runtime afterwards must close it at publication (`publishable_direct`)"). 3. (g17/f7) Partly confirmed /
  nuanced: - Confirmed: crates/farhelm-supervisor/src/agent_kind/mod.rs:2330-2338 (IntegrationSnapshot::restart_offer)
  short-circuits StreamKind::DirectAgent to Some(_) => RestartOffer::Resume without calling accepts_stored_conversation
  (contradicting agent_kind/INTERNALS.md R-V4QDG and R-HN4DH, and leaving AgentKind::AntigravityAcp at line 2400
  unreachable dead code). - Confirmed: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1716-1724
  (restart_direct_session) uses snapshot.captured_conversation and old_status.core.conversation without filtering
  through accepts_stored_conversation / accepts_reported_conversation, and acp.rs:893-898 (opened) stores raw
  result.session_id without calling adapter.accepts_conversation (unlike new_conversation_opened for /clear at
  acp.rs:1379, which does validate). - Nuance on reachability: in shipped callers (service/core.rs:13017-13067), if
  record_direct_conversation refused to store a raw ID and no prior capture exists, snapshot.restart_offer is
  NotCaptured and core.rs refuses plain Restart and unnamed Restart with BEFORE calling restart_direct_session (while
  named Restart with uses named.conversation, not old_status.core.conversation). Thus the unvalidated in-memory fallback
  is blocked by the caller's offer gate today, though invalid/reserved stored values bypass both restart_offer and
  restart_direct_session. None of the 3 sub-items is fixed on main, in BUGS.md, covered by FILTER.md, or covered by any
  unlanded plan in plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix code`: All three are small, clean guard fixes that bring the code
  into compliance with existing supervisor rules; waiting briefly when opening a tab on a still-connecting direct agent
  avoids spurious failures right after creating a session while still refusing gone or unreadable hosts.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: 1. In service/core.rs::open_tab (lines 14691-14704), do not admit Link::Connecting
  unconditionally (R-HHQBD): either wait briefly (bounded) on direct.subscribe_status() for Link::Connecting to resolve
  (refusing as unreadable if still connecting) or refuse Link::Connecting when unadopted; also fix the "agent terminal
  host" wording at line 14665 for direct agents. 2. In service/core/direct_agents.rs::reopen_previous_runtime (lines
  2161-2202) and publish_ambiguous_direct_restart (lines 2210-2241), check self.hosts_stopping() (or route through
  publishable_direct) while holding self.sessions.lock().await before inserting the runtime (R-4TAK1). 3. In
  agent_kind/mod.rs::IntegrationSnapshot::restart_offer (lines 2330-2338), validate captured with
  accepts_stored_conversation(self.kind, id) before returning RestartOffer::Resume (R-V4QDG, R-HN4DH), and in
  direct_agents.rs::restart_direct_session (lines 1716-1724) filter snapshot.captured_conversation with
  accepts_stored_conversation and old_status.core.conversation with accepts_reported_conversation. Add focused unit
  tests for all three guards. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-direct-agent-link-detection-and-disclosure-bugs.md

- Outcome: `fix spec+code`.
- Assessment: Bundled 5-sub-item finding (plus 3 overlapping follow-ups through f677bd92); verified against main
  (04a8d5a6): 4 of 5 sub-items fully confirmed, 1 sub-item partly confirmed (earlier narrowing on open-display hint
  refresh remains fixed). (1) Long-line scanning (`g19/f2`) — PARTLY CONFIRMED:
  `crates/gui/farhelm-grid-model/src/paths.rs:161-167` calls `crate::links::text_web_ranges(text)` unconditionally
  without any length cap and evaluates `text.encode_utf16().count() > MAX_TEXT_UNITS` (8192) without
  `.take(MAX_TEXT_UNITS + 1)`; `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:106,304` allows 2 MiB items (and
  even larger for the newest item) with no per-line cap. However, the secondary claim of full re-scans on every cursor
  blink, typing, hover, or scroll frame is refuted by `RowCache` in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2371-2407` (R-9AFFA), which skips rebuilding sentences unless
  `transcript.generation()` advances; only streaming deltas to a growing unwrapped line trigger repeated O(N) scans
  (O(N²) total). Spec tension: `crates/gui/farhelm-grid-model/CONTRACT.md` R-1A6GH says logical lines over 8192 UTF-16
  units are not linkified, while R-NGDBY detail exempts only paths. (2) Refused remote loopback disclosure reopens
  (`g20/f1`, `link/l25`) — CONFIRMED: `crates/gui/farhelm-gui/src/direct_agent/links.rs:346-354` checks
  `self.file_ready` (which gates on `self.refused.is_none()`) for `LinkTarget::File`, but calls `self.hint(url, cx)`
  without checking `self.refused.is_none()` for `LinkTarget::Web`, contradicting `self.refused`'s field comment
  (`links.rs:199`) and `terminal/attached.rs:2934-2936` (`!self.refusal_waits_for_hover`). (3) Missing `StatusShown`
  subscription (`g20/f2`) — CONFIRMED: `direct_agent/links.rs:224-225` only observes `files` and never subscribes to
  `files::StatusShown` (unlike `terminal/attached.rs:619-621,3248-3256`); `links.rs:512-522` lets `self.refusal` shadow
  `files.status_line(cx)`, and `links.rs:757-764` does not call `files.clear_status(cx)` on web refusal (unlike
  `attached.rs:2652`). (4) Terminal refusal parity gaps (`g20/f3`, `link/l15`, `link/l16`) — CONFIRMED: (a)
  `links.rs:571-583` keeps a clamped self-covering disclosure open over a stationary pointer rather than holding it back
  like `attached.rs:2271-2280,3006-3014` (documented in `direct_agent/INTERNALS.md` R-NFHM0 lines 450-451, conflicting
  with `CONTRACT/direct-agents.md` R-Z6HX9, `CONTRACT/file-links.md` R-FAJVX, `CONTRACT/terminal-links.md` R-5V0FF,
  `terminal/CONTRACT.md` R-8CCXS, `direct_agent/CONTRACT.md` R-99F5K); (b) `direct_agent/view.rs:3738-3752` renders link
  refusals only inline under overlays rather than raising via `layers::show_terminal_refusal` (`layers/CONTRACT.md`
  R-FV5SS, `attached.rs:3160-3228`), so an approval card can paint over the refusal (lower paint order confirmed; exact
  obscuration geometry unmeasured at runtime). (5) Hover not re-probed on scroll/tail-follow (`g20/f17`) — CONFIRMED:
  `direct_agent/view.rs:3754-3797` has no `on_scroll` or post-paint hover re-probe (unlike `attached.rs:2155-2158`), and
  `links.rs:262-284` checks only whether the row still holds the target, not whether the pointer still hits it (clicks
  remain safe because `capture_press`/`pressed` re-query `link_at`). Not covered by
  `plans/queue/link-and-tunnel-consent.md` (its PRs address cross-style link boundaries, unknown-vs-local gating, tab
  changes, normalized URL length, presentation timing, mixed gestures, and warning accessibility).
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: All five issues are real usability or terminal-parity
  defects in the direct-agent transcript, none require architectural redesign (terminal tabs already solve items 2–5
  cleanly), and aligning the two conflicting spec sentences removes ambiguity for future reviews.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: 1. In `crates/gui/farhelm-grid-model/src/paths.rs::text_links`, short-circuit the
  `MAX_TEXT_UNITS` (8192 UTF-16 units) check and skip both web-URL and path linkification past the limit (aligning
  `R-NGDBY` with `R-1A6GH`, with regression test). 2. In
  `crates/gui/farhelm-gui/src/direct_agent/links.rs::place_disclosure`, suppress web-link disclosures while
  `self.refused.is_some()` until the pointer moves to another link or leaves, matching file links and `AttachedTerminal`
  (with regression test for stationary repeat click). 3. In `TranscriptLinks::new` and `released`, subscribe to
  `files::StatusShown` to clear `self.refusal`/`self.refused` when a download or copy status updates, and clear `files`
  status when setting a web-link refusal (with regression test). 4. Bring `TranscriptLinks` into parity with
  `AttachedTerminal` for (a) holding back a clamped self-covering disclosure over a stationary pointer so clicks produce
  the "not visible" guidance, updating `direct_agent/INTERNALS.md` R-NFHM0 accordingly, and (b) raising the link refusal
  above approval cards via `layers::show_terminal_refusal` (with regression tests). 5. Re-probe or clear
  `TranscriptLinks` hover when the transcript scrolls or auto-follows new output so disclosures never stay pinned over
  scrolled-past rows (with regression test). If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-direct-agent-ime-and-escape-focus-bugs.md

- Outcome: `fix spec+code`.
- Assessment: Partly correct on main (04a8d5a6) — 4 of 5 bundled sub-issues still hold, while 1 of 5 is already fixed:
  (1) Stale IME composition blocks shortcuts (g20/f13, g22/f2, g23/f4) — CONFIRMED: DirectAgentView::composer_state()
  (view.rs:837-841) still returns Some even when self.inert || self.closed().is_some() hides the composer
  (view.rs:3075-3077), TextInputState::is_composing (components/text_input.rs:396-404) checks marked_text_range without
  checking focus (unlike AttachedTerminal::is_composing at attached.rs:795-797), and SessionPane::surface_is_composing
  (session_pane.rs:620-644) checks neither focus nor mounted state; focus/CONTRACT.md R-VDCN9 (lines 343-345) also omits
  "holds focus" for direct-agent editors. (2) Ended surface focus & dead scroll-stop keys (g20/f10 #1) — ALREADY FIXED
  in commit 9b2ddc5f8 (#5287): DirectAgentView::forward_focus (view.rs:2414-2430) now forwards focus to
  self.transcript_stop whenever self.closed().is_some(), and direct_agent/INTERNALS.md R-40VYY (lines 38-39, 258-260)
  was updated to match. (3) Mac Edit > Copy disabled outside composer (g20/f10 #2) — CONFIRMED: DirectAgentView::render
  (view.rs:3972-3983) only handles gpui_component::input::Copy and never actions::CopyTerminalSelection (dispatched by
  Mac Edit > Copy per text_input.rs:762), violating R-C65ZF and R-BKMZE when focus is on the Transcript scroll stop or a
  closed surface. (4) Idle Escape swallows tooltip/focus-help dismissal (g22/l1) — CONFIRMED: text_input.rs:1066-1077
  calls cx.stop_propagation() unconditionally when state.text(cx).is_empty(), so DirectAgentView::escape
  (view.rs:1605-1610) swallows Escape even when idle/disconnected, blocking actions::Dismiss and violating
  layers/CONTRACT.md R-MJM9P and R-X7RG1. (5) Invisible editor selection blocks Mac Copy after setup fails/exits
  (ready/r22) — CONFIRMED: view.rs:3974-3978 checks !composer.state.selection_empty(cx) even when the composer is hidden
  (self.closed().is_some()), blocking recopying selected transcript rows under R-NZ6AQ / R-Z6HX9.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: All four remaining bugs are straightforward, low-risk
  fixes with clear user-facing annoyance (especially stuck session shortcuts after an IME composition and dead macOS
  Copy on transcripts), and aligning the composition rule makes direct-agent editors consistent with terminals.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Address the 4 remaining sub-issues (ended-surface focus forwarding is already fixed in
  9b2ddc5f8): (1) return None from DirectAgentView::composer_state() when inert or closed, require focus in
  SessionPane::surface_is_composing / TextInputState::is_composing, and align focus/CONTRACT.md R-VDCN9 so direct-agent
  editors require focus plus marked text just like terminals; (2) handle actions::CopyTerminalSelection on
  DirectAgentView on macOS when focus is outside the composer so Edit > Copy works on selected transcript rows (R-C65ZF,
  R-BKMZE); (3) gate editor_selection precedence in Mac Copy on the composer actually being drawn and focused so a
  hidden editor selection cannot block transcript Copy; (4) make TextInput::on_escape_when_empty return bool and call
  cx.stop_propagation() only when DirectAgentView::escape actually drops a queued prompt or sends/arms an interrupt,
  letting idle Escape dismiss tooltips and focus help (R-MJM9P, R-X7RG1). Add regression tests for all 4 cases. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-composer-attachments-and-refusals.md

- Outcome: `fix code`.
- Assessment: All 4 remaining open sub-items in this file are confirmed on main (04a8d5a6) in
  crates/gui/farhelm-gui/src/direct_agent/view.rs (the two earlier parts narrowed out of this file — positional chip
  removal and attachment-cap refusal shadowing — remain fixed since bcc99b7af #5301): (1) Ask bar shortcuts past 9
  options (g20/f11 #2): ask_bar (view.rs:2957-2963) formats key hints as (index + 1) or alt_digit(index + 1) without
  capping at 9, displaying 10 / ⌥10 even though ask_key (view.rs:1735-1741) only accepts 1..=9 and ask_hint
  (view.rs:2583) caps at .min(9). (2) Stale self.unsent shadows non-attachment self.refusal (g20/f16): local_rows
  (view.rs:3430-3443) still gates rendering self.refusal on self.unsent.is_none(), while send_prompt (view.rs:1559-1583)
  and run_slash (view.rs:2045-2064) set self.refusal (TOO_LONG_TEXT, closed.line(), NOT_CONNECTED_TEXT, NOT_READY_TEXT)
  without clearing self.unsent, violating CONTRACT/global.md R-0GZCQ. (3) Dropped-prompt note hides /model or /effort
  not-ready retry guidance after Restart (ready/r43): same root cause in local_rows (view.rs:3430) when Unsent::Dropped
  persists across a same-pane Restart with and run_slash sets self.refusal = Some(note(NOT_READY_TEXT)) (view.rs:2049,
  2063), violating R-51AQN ("while it starts the note asks the user to try again once it is ready"). Note partial
  overlap: plans/queue/queued-prompt-delivery.md PR 04 (trailing-slash-recovery-notice.md) plans to render refusal and
  recovery notices independently beside the editor, which may subsume (2) and (3) if implemented for all self.refusal
  values, though its acceptance criteria only name slash refusals with a draft/scrolled transcript and it does not touch
  (1) or (4). (4) Unconfirmed prompt restoration drops attachment chips and mishandles attachments-only prompts
  (g20/l3): struct Sending (view.rs:428-435) stores only text (dropping attachments/chips when flush() pops Queued at
  view.rs:1466-1480), settle_stale (view.rs:1197-1223) matches only sending.text (so attachments-only text == "" can
  falsely match a previous empty prompt), and composer() (view.rs:3079-3089) checks only state.text(cx).is_empty()
  without self.chips.is_empty(), restoring no chips and showing UNSENT_TEXT over an empty editor for attachments-only
  prompts.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Restoring a prompt without its attached files can easily
  make a user resend an incomplete prompt, hiding "too long" or "still starting" refusals makes Enter look broken, and
  omitting shortcut badges past 9 is a one-line cleanup.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Fix the 4 remaining open sub-issues in crates/gui/farhelm-gui/src/direct_agent/view.rs: (1) omit
  the digit key hint on ask-bar option buttons when index >= 9 to match ask_key and ask_hint; (2) preserve attachment
  chips (display name + host path) on Queued, Sending, and restore, check state.text(cx).is_empty() &&
  self.chips.is_empty() before restoring into the editor, handle attachments-only prompts cleanly in settlement and
  Unsent::Named/Dropped/sending/queued rows; (3) ensure self.refusal (prompt too long, closed, not connected, not ready
  for /model or /effort) is never hidden by self.unsent (coordinating with plans/queue/queued-prompt-delivery.md PR 04
  if it has already separated refusal and recovery notices beside the editor). Add regression tests for each case. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-direct-agent-transcript-memory-and-drawer-bugs.md

- Outcome: `fix code`.
- Assessment: Bundled 5 sub-items in `crates/gui/farhelm-gui/src/direct_agent/view.rs` and `transcript.rs` against main
  `04a8d5a68`: 4 still hold, 1 is already fixed. 1. STILL HOLDS (`g20/f12`): `DirectAgentView::retire`
  (`view.rs:1386-1401`) clears `opener`, `handle`, `pump`, `restart`, `forget_faults`, `cancel_on_start`, `live`,
  `retired`, but omits `self.paste = None`, `self.clock = None`, and `self.spinner = None` (contrast `set_inert` at
  `view.rs:873` clearing `self.paste = None`). A completing clipboard read calls `view.offer(...)`, posting an
  attachment refusal on the retired view; `self.clock` and `self.spinner` keep running while the entity is held. 2.
  STILL HOLDS (`g21/f1`): `Transcript::seen_asks` (`transcript.rs:198, 452-453, 461`) calls
  `self.seen_asks.get(&request_id)` instead of `.remove(&request_id)` on `PermissionResolved`, and `Transcript::trim`
  (`transcript.rs:303-328`) never prunes `seen_asks` or `thoughts` (`transcript.rs:194`). Both grow without bound over a
  long-lived attachment, contrary to `R-9AFFA` and `R-SDPP7`. 3. STILL HOLDS (`g21/f3`): `diff_counts`
  (`transcript.rs:1114-1119`) and `body_lines` (`transcript.rs:1129-1145`, also used by `detail_rows` at
  `transcript.rs:1159` for the ask bar) pass `old_text` and `new_text` through `layout_lines`
  (`transcript.rs:1349-1354`) before `changed_region` (`transcript.rs:1097-1111`). Because `layout_lines` strips
  trailing `\n`, strips `\r` before `\n`, and expands `\t` to 8-column spaces, tab-vs-space, CRLF-vs-LF, and
  trailing-newline edits compare equal (`+0 −0` and zero diff rows in both drawers and ask bar, weakening `R-N40W8`).
  Also `layout_lines("")` returns `[""]`, so `old_text: Some("")` -> `"a\n"` renders a bogus `- ` line and `+1 −1`. 4.
  ALREADY FIXED (`g21/f6`): `Transcript::rebuild` (`transcript.rs:284-290`) now assigns `self.plan = snapshot.plan;` and
  `self.meta = snapshot.meta;` AFTER the `for event in snapshot.transcript` loop. Fixed in commit `9b2ddc5f8`
  (`feat: show when a direct agent is starting, ready or failed (#5287)`). 5. STILL HOLDS (`g21/f8`):
  `Transcript::toggle` (`transcript.rs:831-855`) derives target polarity from
  `self.items.iter().find(|item| fold_key(item).as_ref() == Some(key))` (the oldest matching item) instead of the
  clicked drawer. If a tool-call ID is reused after a finished read (`open == false`) for a newer running call
  (`open == true`), clicking the running call negates `false` to `true`, leaving it open while expanding the earlier
  finished read. (Not covered by `plans/queue/permission-request-integrity.md` PR 01, which targets overlapping carried
  commands rather than sequential reuse after completion.)
- Decision: Accepted Q2 per-item recommendation (`fix code`: All four remaining bugs are concrete and straightforward to
  fix in the desktop direct-agent module—especially unbounded memory growth over long attachments and hidden
  whitespace/line-ending diffs in the permission bar.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Fix the 4 remaining bugs in `crates/gui/farhelm-gui/src/direct_agent/view.rs` and
  `transcript.rs`: (1) clear `paste`, `clock`, and `spinner` in `DirectAgentView::retire`; (2) remove resolved entries
  from `seen_asks` and bound/prune `thoughts` in `Transcript`; (3) compare raw lines (preserving tabs, CR, trailing
  newlines, and empty-file zero-line handling) before display normalization in `diff_counts` and `body_lines` so
  whitespace/line-ending edits show up in drawers and the ask bar; (4) pass the clicked drawer's open state (or target
  state) into `Transcript::toggle` so reused tool IDs toggle from the clicked drawer. Add focused unit/GUI regression
  tests for each of the four fixes. (Sub-item 4 on `Transcript::rebuild` plan/meta overwrite is already fixed in
  `9b2ddc5f8`.). If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-experimental-label-rule.md

- Outcome: `fix spec`.
- Assessment: Confirmed (2 of 2 sub-items still hold on main 04a8d5a6; 0 fixed or covered). (1)
  CONTRACT/direct-agents.md:18-21 R-X7A0R summary says "an amber Experimental badge wherever the harness appears" with
  no pointer to detail, while lines 69-79 exempt post-selection labels (initial prompt placeholder/note, model field
  hint, More options, YOLO question, main action name) as carrying no badge and add accessible-name and
  non-focusable-note requirements, violating .agents/spec-compliance-review.md:226-228. (2)
  CONTRACT/direct-agents.md:72-74 explains omitting those post-selection badges "since the badge on the chip (or on the
  held agent) and the callout are on screen beside it", but
  crates/gui/farhelm-gui/src/launcher/view.rs:2093-2097,2121-2123,2947-2972,3200-3223, launcher/view/browse.rs:206-255,
  and components/dialog.rs:512-543 place the agent chips and callout in the scrolling body while pinning the footer
  (Launch button and notices) separately, so a tall form (such as an open folder listing of up to 200 entries) scrolls
  the chips and callout out of view while the footer stays visible. Spec wording issue only; no code defect claimed.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: A small, clear specification cleanup prevents future
  reviewers or agents from misapplying the summary line or relying on an untrue visibility assumption, with no code
  churn.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Update R-X7A0R in CONTRACT/direct-agents.md so its summary scopes the amber Experimental badge to
  places where the user chooses the agent (and the held agent in Restart with), notes the accessible-name and
  warning-callout requirements, and points to the detail for exclusions and wording; revise the detail rationale on
  lines 72-74 so it no longer claims the chip badge and callout are always simultaneously on screen beside the pinned
  footer (refer instead to marking the choice in the same form). Run python3 -B scripts/spec-for check. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-experimental-selected-color.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main 04a8d5a6. crates/gui/farhelm-gui/src/components/warn_badge.rs:17-26 switches to
  (palette.on_fill, theme::SELECTED_TEMPLATE_TAG_BORDER, theme::SELECTED_TEMPLATE_TAG_GROUND) — white text with
  translucent white border and wash (theme.rs:64-66) — whenever on_fill is true, bypassing palette.warn and
  palette.warn_badge_bg. Callers pass selected/highlighted as on_fill in components/radio_group.rs:1098-1103 (agent
  chips), launcher/view/search.rs:1117-1128,1224-1241 (narrow search results), launcher/view/search/start.rs:719,780
  (wide search and start-column templates), and launcher/view/model_field.rs:423-428 (model dropdown rows). Meanwhile
  CONTRACT/launcher-composer.md R-QXVGM requires "experimental-agent badges and callouts use yellow warning colors" and
  CONTRACT/direct-agents.md R-X7A0R requires "an amber Experimental badge", neither stating an exception for selected
  surfaces. However, warn_badge.rs:14-16 documents this as an intentional contrast choice ("amber cannot be read" on the
  accent selection fill). Source-verified only; no visual rendering checked.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: The white-on-accent styling was chosen deliberately for
  readability on the selection fill, matches other selected tags in the launcher, and sits right above the amber warning
  callout once selected; recording the exception in the spec resolves the discrepancy cleanly without visual churn.) on
  the 2026-12-12 triage page (submission 1).
- Completion criteria: Either (if fix spec) add an explicit selected-surface contrast exception to R-X7A0R in
  CONTRACT/direct-agents.md and R-QXVGM in CONTRACT/launcher-composer.md stating that Experimental badges on
  accent-filled selected chips or highlighted rows use inverse contrast styling instead of amber, and run python3 -B
  scripts/spec-for check; or (if fix code) give warn_badge an opaque amber/warning fill with contrasting ink on selected
  surfaces in both light and dark themes and refresh affected GUI goldens. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-experimental-template-layout.md

- Outcome: `discard`.
- Assessment: Confirmed as a spec-vs-code layout discrepancy on main 04a8d5a6; runtime performance impact is unmeasured.
  templates::rows (crates/gui/farhelm-gui/src/templates/rows.rs:118-142) returns all matching templates with no upper
  bound, as CONTRACT/launcher-composer.md R-7Y3X4 requires ("all templates"). Both wide typed search rows
  (launcher/view/search/start.rs:711-735) and start-column template rows (start.rs:775-789) pass text_width = None to
  components::command_row_content (components/command_surface.rs:97-106), selecting text.flex_1(), and the new
  experimental badge wrappers (start.rs:711-720, launcher/view/search.rs:1224-1241) also leave text flex-sized. This
  conflicts with components/CONTRACT.md:366-372 R-MH2DV ("A long list supplies a computed text width" to avoid shaping
  every label during layout probes) and crates/gui/farhelm-gui/INTERNALS.md:309-315 R-44AXK ("Repeated items with text
  get a computed width and flex_none(), not flex_1, wherever they are"). However, components/command_surface.rs:94-95
  deliberately treats launcher lists as "short lists", the outer flex behavior predated the experimental badge change,
  and no latency or frame-time regression was measured.
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; Most users have far
  fewer launch templates than sessions, no slowdown has been measured, and maintaining manual pixel-width arithmetic
  across optional badges, icons, and shortcut chips adds fragility for an unproven benefit.) on the 2026-12-12 triage
  page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-experimental-results-clipped.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main 04a8d5a6; no runtime rendering observed. In narrow launcher search popovers
  (crates/gui/farhelm-gui/src/launcher/view/search.rs:1117-1128,1224-1241), badged() returns words directly when
  !experimental, but for experimental rows wraps them in div().min_w_0().truncate() beside a non-shrinking warn_badge.
  GPUI's .truncate() disables wrapping and ellipsizes the tail (vendor/gpui-pre/src/styled.rs:137-141), whereas wide
  typed search uses middle truncation (.text_ellipsis_middle(), launcher/view/search/start.rs:705) and non-experimental
  narrow rows do not apply .truncate(). Because Row::words (launcher/search.rs:349-362) places the full template name
  (up to 128 bytes) or model ID (up to 256 bytes) before the trailing agent suffix and Row::help
  (launcher/search.rs:450-459) uses identical fixed hover text for all experimental templates or models, two long
  experimental names or model IDs differing only at the end can render identically and show identical tooltips in a
  narrow window (minimum 720px), and a long model ID can clip its "(Antigravity (ACP), past launch)" suffix. Accessible
  names remain distinct, and picking a row only edits the draft without launching. No spec rule forbids truncation here
  (CONTRACT/desktop-chrome-and-ui.md R-SXMET applies only to quick-switcher result counts).
- Decision: Accepted Q3 per-item recommendation (`fix code`: The wide search pane already preserves endings with middle
  truncation and wraps the experimental badge; bringing narrow rows into line (and/or naming the item in hover help) is
  a small, low-risk usability improvement that closes an unintended regression from adding the badge.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Make long experimental template and model search results distinguishable in narrow launcher
  windows—for example by using middle truncation (matching wide typed search) or wrapping the experimental badge below
  the text, and/or including the full escaped template name or model ID in the row's hover help—and add a
  real-text-layout test (per R-VE9DD) at minimum window width covering two long shared-prefix experimental names. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-claude-wait-prefix.md

- Outcome: `discard`.
- Assessment: Confirmed as a source-level discrepancy between `is_claude_working_line`
  (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:937-967`) and `R-SGKRV`
  (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md:380-393`) on main (04a8d5a6). Lines 946-961 intercept any line
  starting with `<glyph> Waiting for ` and return `false` unless it sits directly above the input box
  (`rows_below == 0`) and matches `Waiting for <digits> background <word> to finish`, preventing a hypothetical timed
  spinner whose verb begins with `"Waiting for "` from reaching the timed-spinner check at lines 962-966. `R-SGKRV`
  specifies no reserved prefix on timed spinners. However, no live Claude Code screen or captured fixture is known to
  emit a timed spinner starting with `"Waiting for "`, and `R-X67KB` (`CONTRACT/agent-integration.md:199-203`) scopes
  definite gaps to screens Claude draws in ordinary use.
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; No observed Claude
  Code screen triggers this path, so discarding avoids spending a PR cycle on a theoretical mismatch—though the code
  fallthrough fix is also tiny if you want the code and rule to match literally.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-codex-reviewer-drift-control.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a68) by source inspection; no live Codex drift run executed. In
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:350-366, codex_command_tree_probe builds a LaunchSelection
  for LaunchHarness::Codex with permissions: None, model: None, effort: None, workspace_trust: None, and
  AgentHooks::None, then compiles it via farhelm_helm::compile_agent_launch (drift/mod.rs:1648).
  crates/farhelm-helm/src/launches.rs:458-463 (normalize_selection) fills omitted permissions via
  LaunchHarness::Codex.omitted_permission() -> Some(LaunchPermission::Guarded)
  (crates/farhelm-proto/src/launch.rs:622-639, per R-MH24P/R-53A55), and launches.rs:596-604 appends
  LaunchHarness::Codex.guarded_flags() (launch.rs:713-728), which since commit 3edd3e9d7 (#5293, per R-ANTM3/R-50PZM) is
  &["-a", "on-request", "-s", "workspace-write", "-c", "approvals_reviewer=\"auto_review\""]. Meanwhile the supervisor
  expands {farhelm_args} to ["--no-daemon"] with hooks off (agent_kind/mod.rs:1738, per R-ZW5KV/R-07Q6M/R-RA9ED). When
  the probe checks the running child's /proc/<pid>/cmdline at drift/base.rs:380 via check_child_lacks_words(&terminal,
  &["-c", "--dangerously-bypass-hook-trust"]) (drift/mod.rs:1079-1095, whole NUL-separated word match), "-c" triggers an
  immediate deterministic error before probe_shell_tree (line 383) or the negative control (lines 397-431) runs. Both
  base.rs:328-332 and docs/harness-drift-tests.md:65-66 still state that the omitted-permission Guarded launch has no -c
  override. Unverified without a live run: whether Codex's shared background server would accept -c
  approvals_reviewer="auto_review" in the negative control if line 380 were merely removed
  (spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md:33-41 notes Codex rust-v0.163.0 excluded
  non-allowlisted -c overrides from daemon mode, without recording approvals_reviewer). Note also TODO.md (## Immediate,
  not ## Planned) has "Move Codex launches off the deprecated `-c` flag" using --approve-for-me for Guarded, which would
  independently remove -c from Guarded launches once planned and landed.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Fixing the probe is a small test-only change that
  immediately restores Codex's live process-isolation drift check and adds a fast unit check on the compiled probe
  launch so future launch-flag changes cannot silently break it again. Discarding is also reasonable if you plan to move
  Codex's Guarded mode off configuration overrides soon via the Immediate TODO item.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update `codex_command_tree_probe` in `crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs`
  to launch Codex with `LaunchPermission::Custom` and
  `permission_flags: Some(vec!["-a", "on-request", "-s", "workspace-write"])` (preserving the no-`-c` and
  no-`--dangerously-bypass-hook-trust` assertion and the negative control for R-RA9ED/R-ZW5KV), add a non-ignored unit
  test verifying that the probe's compiled `SessionLaunch` carries `{farhelm_args}` and contains neither `-c` nor
  `--dangerously-bypass-hook-trust`, update the probe doc comment in `drift/base.rs` and the corresponding paragraph in
  `docs/harness-drift-tests.md`, and remove `review_feedback_queue/trailing-codex-reviewer-drift-control.md` and its
  `INDEX.md` entry. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cursor-command-resume-rule.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). CONTRACT/harness-cursor.md:8-10 defines scope as "sessions and templates
  that selected Cursor or declared it on a command", while R-K14V2 (:24-25, :52-54) states "Cursor and OpenCode launches
  have no stored resume command and get no Restart with". Under CONTRACT/session-creation.md R-FZ2CQ and R-2XND9, a
  command launch declaring Cursor could store an explicit user-written resume command;
  crates/farhelm-proto/src/session_launch.rs:231-243 (CommandLaunch::validate_stored) still accepts it,
  crates/gui/farhelm-gui/src/launcher/draft.rs:741-742 preserves it in Clone/Replace with, and
  crates/farhelm-supervisor/src/agent_kind/mod.rs:2295,2316-2318 explicitly documents that an explicit resume template
  on a session with no integration is stored but never run. Restart and Restart with are still refused independently
  (R-HPYP7, crates/farhelm-helm/src/sessions.rs:2368-2392). No code defect; pure spec wording inaccuracy.
- Decision: Accepted Q4 per-item recommendation (`fix spec`: A one-sentence spec edit eliminates an internal
  contradiction inside the Cursor retirement rules so future reviewers do not re-raise it or assume declared commands
  cannot hold a resume command.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: In CONTRACT/harness-cursor.md R-K14V2 (summary and detail), narrow the statement that Cursor and
  OpenCode launches have no stored resume command to built-in agent launches, and note that a saved command launch
  declaring Cursor may still retain a user-written resume command that stays editable in Clone and Replace with and is
  never run because Restart and Restart with stay refused under R-HPYP7. Run `python3 -B scripts/spec-for check`. Remove
  the feedback file and its index entry.
- Execution: pending.

## trailing-spawn-relay-budget.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/SHARED/agent-relay.md, R-MT5QX (summary lines 96-99, detail lines
  484-489) says the supervisor relay checks only bounds on a create's launch flags (64 KiB), host name, template names,
  and spawn inheritance, and R-N51DP (summary lines 100-101, detail lines 499-500) says the 64 KiB create-field
  allowance covers "the flags' JSON" for an agent create. In crates/farhelm-supervisor/src/service/handlers.rs:3881-3917
  and 4123-4137 (validate_agent_verb / validate_create_fields), AgentVerb::Create actually: (1) rejects host.is_some()
  when spawn.is_some() (lines 3893-3897); (2) validates conversation via validate_named_conversation (lines 3899-3901);
  (3) sums serde_json::to_string(edits).len() + spawn.parent.len() and enforces CREATE_FIELD_CAP (64 KiB) on that
  combined total (lines 3905-3916, 4123-4129); and (4) bounds intent_key separately against INTENT_KEY_CAP and non-empty
  (lines 4130-4137). SpawnPlacement::parent is separate from edits on the wire
  (crates/farhelm-proto/src/lib.rs:2773-2774) and distinct from launch flags in crates/farhelm/src/agent/CONTRACT.md:72
  (R-25XFK). No runtime bug; this is a pure spec-accuracy discrepancy in crates/SHARED/agent-relay.md.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: It is a tiny, zero-risk spec-only edit that keeps the
  internal relay contract accurate so future reviews do not trip over the same mismatch.) on the 2026-12-12 triage page
  (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as much as possible so spec
  reviewers for remaining work see these fixes first.
- Completion criteria: Update R-MT5QX and R-N51DP (both summary and detail sections) in crates/SHARED/agent-relay.md so
  they accurately state all pre-relay checks on AgentVerb::Create (refusing --host on spawn, validating --conversation,
  bounding intent_key separately, and checking spawn inheritance) and clarify that the 64 KiB create-field cap sums the
  launch flags' JSON plus any spawn --parent length. Run `python3 -B scripts/spec-for check`. Remove the feedback file
  and its index entry.
- Execution: pending.

## trailing-cursor-clone-template-approvals.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6). LaunchHarness::Cursor.offers_permission(LaunchPermission::Custom) is true
  (crates/farhelm-proto/src/launch.rs:854-857), so LauncherDraft::restore_selection
  (crates/gui/farhelm-gui/src/launcher/draft.rs:668-697) restores explicit Custom permissions and permission_flags on
  Clone. In crates/gui/farhelm-gui/src/templates/save.rs:79-88, Candidate::from_draft populates fields.permissions and
  fields.permission_flags, then strips both for any field where !field.offered(&fields) over [Field::Permissions,
  Field::Prompt]. Field::offered (crates/gui/farhelm-gui/src/templates/fields.rs:200-226) returns false whenever
  fields.agent.is_some_and(LaunchHarness::is_retired) (affecting Cursor and retired Grok (old)), and Field::remove
  (:174-177) clears both permissions and permission_flags before the Save as template checklist is built. Meanwhile,
  model, effort, and wrapper_prefix are not stripped there, and an agent-less template with Custom + valid flags is
  accepted by helm/proto validation (crates/farhelm-proto/src/launcher.rs:656-659,1153-1164). Relevant rules:
  CONTRACT/templates.md R-MRGZF, R-VB8K5, R-RP52A; CONTRACT/harness-cursor.md R-WQSFF; CONTRACT/launch-agent-options.md
  R-P2C21 (Custom flags belong to the previous agent's CLI); crates/gui/farhelm-gui/src/templates/INTERNALS.md R-GESSP.
  Not covered by plans/queue/visible-control-actions.md or FILTER.md.
- Decision: Accepted Q4 per-item recommendation (`discard`, not worth engineering time at this time; Custom permission
  flags belong to Cursor's command-line syntax and usually cannot be reused verbatim on another agent, the omission is
  visible in the checklist before saving, and this only affects cloning pre-retirement sessions into agent-less
  templates.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-cursor-recovery-rule.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). Even after commit 65877eaec (#5306) edited
  CONTRACT/durability-and-upgrades.md:304-305 (R-2DFP2) to add old Grok, R-2DFP2 still reads: "The card offers Restart
  when the session can resume its conversation (R-3XDE5), and Replace... For a legacy session that cannot restart
  (R-C6P0Z) or a session that selected or declared Cursor (R-HPYP7) or old Grok, the card offers Replace with in place
  of Replace. An old Grok session can still offer Restart if resumable." This limits legacy Replace-with substitution to
  "a legacy session that cannot restart", contradicting CONTRACT/sessions-lifecycle.md:115-116 R-2RVX3 ("Replace is
  offered wherever Clone is offered, except that a legacy session (R-EY4Z6) or one that selected or declared Cursor
  (R-HPYP7) or old Grok offers only Replace with") and R-EY4Z6. Implementation in
  crates/gui/farhelm-gui/src/session_pane/card.rs:266-268,453-485 and
  crates/gui/farhelm-gui/src/session_list/replace.rs:273-279, and test
  crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1207-1221
  (a_resumable_legacy_session_offers_restart_but_only_edited_replacement) all correctly offer Restart + Replace with
  (and never plain Replace) for resumable legacy sessions. Pure spec inconsistency.
- Decision: Accepted Q4 per-item recommendation (`fix spec`: A one-sentence fix removes a direct contradiction between
  two product rules that remained even after the recent Grok Build 2.x update touched the same paragraph.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Update CONTRACT/durability-and-upgrades.md R-2DFP2 (detail, and summary if needed) so that every
  legacy session—whether or not it can also offer Restart—substitutes Replace with for plain Replace on the interrupted
  card, matching R-2RVX3, R-EY4Z6, and card_tests.rs, while retaining R-C6P0Z's narrower guarantee for non-resumable
  legacy sessions. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cursor-adoption-tests.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6); both sub-items (2 of 2) remain unaddressed in
  crates/farhelm/tests/e2e/agent_listing_real_stack.rs and crates/farhelm/tests/e2e/structured_launches.rs. Sub-item 1
  (drift/d2): launch_saved_cursor (structured_launches.rs:860-868) seeds a Cursor agent launch without
  selection.permissions and omit_saved_permission (agent_listing_real_stack.rs:624-638) deletes the null key on disk,
  whereas pre-retirement helms compiled Cursor launches with explicit permissions: "yolo" and schema migration 39
  (R-78B0E) also wrote explicit "yolo"; real-stack adoption/relay never tests a persisted Cursor agent row carrying
  explicit permissions: "yolo" (isolated store.rs and fake-supervisor agent_requests.rs tests do cover it). Sub-item 2
  (drift/d7): in retired_cursor_sessions_survive_adoption_without_permitting_new_launches
  (agent_listing_real_stack.rs:682-896), after supervisor restart the test verifies Idle status and fresh screen_yolo
  sampling (proving post-restart sampling per R-30RW7, not interactive attach) and live.status.is_live() for the adopted
  Cursor command, then runs observed_argv_in_state only on the adopted Cursor agent (:869) and the replacement (:891),
  never attaching to the adopted Cursor command for a post-adoption live terminal exchange (its only
  assert_live_exchange is pre-restart at :606). Neither sub-item establishes a product bug.
- Decision: Accepted Q7 per-item recommendation (`discard`, not worth engineering time at this time; Cursor is retired,
  no product failure is indicated, unit tests already cover explicit-YOLO persistence, and the existing end-to-end test
  already exercises live adoption and terminal attachment on the same shared terminal machinery.) on the 2026-12-12
  triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-cursor-test-real-program.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6), conditional on the test environment. In
  crates/farhelm/tests/e2e/agent_listing_real_stack.rs:704-710,
  retired_cursor_sessions_survive_adoption_without_permitting_new_launches starts the restarted supervisor overriding
  only HOME and SHELL (not clearing/overriding BASH_ENV), and at :875-882 replaces the Cursor command with bare
  `"cursor-agent --model 'user choice'"` through bash -c. Because
  crates/farhelm-supervisor/src/service/core/host_launch.rs:112-120,141-170 intentionally inherits BASH_ENV (per
  CONTRACT/session-creation.md R-C35HY) and supervisor launch prepends the farhelm binary directory to PATH (R-HV33S),
  an inherited BASH_ENV that prepends a vendor bin dir or a sibling `cursor-agent` in the target binary dir would
  resolve before the fixture's `.bash_profile` wrapper and launch the real executable instead of the fake. Notably,
  commit 65877eaec (#5306) added FakeHarness::grok_environment() (crates/farhelm/tests/e2e/structured_launches.rs:39-55)
  specifically to guard Grok tests against both BASH_ENV and a sibling binary, but did not update the Cursor test. Test
  isolation issue only; no product defect.
- Decision: Accepted Q7 per-item recommendation (`fix code`: It is a tiny, zero-risk test-isolation fix that brings the
  Cursor test up to the same bar the Grok Build 2.x test already uses and prevents accidental execution of a real CLI
  during local test runs.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity
  gate.
- Completion criteria: In crates/farhelm/tests/e2e/agent_listing_real_stack.rs
  (retired_cursor_sessions_survive_adoption_without_permitting_new_launches), prevent the plain replacement command from
  resolving a host-installed `cursor-agent`: either quote the fixture's absolute fake `cursor-agent` path (as
  `launch_saved_cursor` does) or sanitize `BASH_ENV` and assert no sibling `cursor-agent` exists next to `farhelm_bin()`
  (matching `FakeHarness::grok_environment()`), while preserving the plain-command basename and argv assertions. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-stale-viewer.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:1895-1906, sync_viewers replaces state.viewers with a new
  broadcast::channel on transcript replacement or nonempty discard, which causes DirectSender::stream
  (service/direct_stream.rs:149-155) to observe RecvError::Closed asynchronously after draining buffered events and
  after any park_while_paused wait (direct_stream.rs:180). Until DirectSender finishes and report_forwarder_end removes
  the attachment, route_input (direct_stream.rs:260-296) still delivers viewer inputs through DirectInput::send ->
  DirectAgentHandle::input (runtime.rs:1791-1805), which checks only Link::Connected and not the viewer broadcast
  generation. Thus a viewer still viewing the pre-clear transcript can send SetConfigOption, SetMode, or a second
  NewConversation that executes against the new conversation once ready. R-ZE9PQ (direct_agent/CONTRACT.md:582-588)
  requires detaching the viewer on replacement but does not specify synchronous input revocation; R-HCKBW covers
  takeover ownership only; R-QHC43 intentionally routes later prompts to whichever conversation the clear leaves, so a
  blanket rejection of all inputs on stale generation could break post-clear prompts (and refused prompts stick as
  sending... under R-A70GF until reattach). Not covered by plans/queue/clear-and-restart.md, BUGS.md, or FILTER.md.
  Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; In the single-UI
  desktop app this window is tiny (unless output is paused) and the worst effect is a redundant clear or a setting
  change you can switch back, whereas selectively gating inputs by attachment generation adds edge cases around prompts
  sent right after /clear.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-clear-setting-reply-lost.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2351-2379, viewer SetConfigOption and SetMode inputs push a
  PendingRequest (Call::SetConfig/Call::SetMode with startup: false) into state.requests, removed only when a matching
  response arrives in on_response (acp.rs:1708-1714) or on_end (acp.rs:2455). In AcpDriver::on_gap (acp.rs:2423-2437),
  Phase::Ready withdraws permissions and marks any open turn uncertain, but leaves state.requests untouched. Because
  new_conversation_refusal() (acp.rs:1239-1242) refuses to open a new conversation whenever
  !self.state.requests.is_empty() ("the agent has not answered earlier changes yet. Try /clear again after it answers"),
  an output gap that consumes a setting reply permanently disables opening a new conversation via /clear for the rest of
  the run (persisted across checkpoints in state.requests); subsequent /clear attempts still discard held prompts
  (acp.rs:1271-1283) and refuse to clear until session Restart. R-BWGME requires refusing while a setting change is
  unanswered, and R-2G0T3 covers gap recovery for permissions and turns without addressing orphaned setting requests.
  Not covered by plans/queue/clear-and-restart.md, BUGS.md, or FILTER.md (state persists in checkpoints until Restart,
  disqualifying the self-correcting glitch filter). Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Mirroring the existing gap recovery for permissions and
  turns is a tiny, safe fix (late replies are already ignored by ID) that eliminates a permanent stuck state until
  Restart.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In AcpDriver::on_gap (Phase::Ready), retire pending non-startup SetMode and SetConfig requests
  whose replies may have been lost in the gap (emitting a warning notice so the user knows the setting change outcome is
  uncertain), letting subsequent /clear requests proceed while on_response continues to ignore any late reply by ID. Add
  a unit test verifying /clear succeeds after a gap consumes a setting reply. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-settings-display.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:1387-1435 (new_conversation_opened), when the agent's session/new
  reply omits configOptions (result.config_options is None), self.state.meta.config_options retains the previous
  conversation's full option list including every option.current (even for ConfigCategory::Other options that clear
  never carries), and emits SessionMetaUpdated immediately (acp.rs:1413-1415). It schedules StartupStep::Carry {
  unknown: true }, but if session/set_config_option is refused (acp.rs:1867-1875) or cut short by an output gap
  (acp.rs:1495-1506), AcpDriver only emits a warning notice and leaves self.state.meta.config_options unchanged. Both
  the desktop status line (view.rs:3269-3270,3333-3346), the slash menu's "current" marker (slash.rs:299), and any
  subsequent /clear carry snapshot (acp.rs:1387-1396) then continue to show and treat the rejected/unconfirmed old
  values as current. Note architectural constraint: farhelm_proto::direct_agent::ConfigOption.current is a non-optional
  String (crates/farhelm-proto/src/direct_agent.rs:439-447), and AcpState's checkpoint format is frozen under
  R-AE47K/R-FTVTY, so keeping picker options available while marking current unknown requires either a stream/checkpoint
  change or dropping unconfirmed options from meta (which would hide /model and /effort choices until the agent sends
  config_option_update). R-A6JEC permits sending old choices when no new list is reported, but does not explicitly
  accept showing rejected settings as current. Not covered by queued plans, BUGS.md, or FILTER.md. Runtime execution not
  run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; The transcript
  already warns when the setting is refused or interrupted by a gap, the trigger requires an agent omitting its option
  list on /clear plus a refusal or gap, and keeping the picker usable while hiding only the current value would require
  stream and checkpoint format changes out of proportion to the cosmetic impact.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-clear-setting-assumption.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2808 (config_options), when an ACP config option includes
  choices but omits currentValue (or sets it to null), lines 2787-2789 silently substitute choices.first().id as
  option.current. On /clear, new_conversation_opened (acp.rs:1387-1396) reads that synthesized option.current as the
  value to carry, and carried_choice (acp.rs:2857-2875) compares option.current == value on the new conversation. Thus,
  with incomplete agent metadata lacking currentValue, /clear can either actively switch the new conversation to the
  first listed choice (which the old conversation never reported) or falsely conclude the new conversation already uses
  the carried choice and skip setting it. R-A6JEC (direct_agent/CONTRACT.md:429-430) states "A carried value is the
  choice ID the old conversation reported". Caveat: ACP specifies currentValue on config options, and no shipped agent
  is known to omit it. Not covered by queued plans, BUGS.md, or FILTER.md (Farhelm's own parser explicitly implements
  the fallback arm, so the code path is in shipped code, though vendor occurrence is unverified). Runtime execution not
  run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; No shipped agent is
  known to omit the active value on its configuration options, and representing an unknown active value while keeping
  the option pickable would require wire/checkpoint changes (though simply ignoring options without an active value is a
  tiny fix if you prefer strict parsing).) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-clear-overlong-line.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:186-269, Lines uses a single boolean skipping for both output
  gaps (Core::on_gap sets stdout.skipping = true at :629) and overlong lines (Lines::feed sets skipping = true and
  increments overlong at :256-259). Because Core::on_output passes whole_json = true for stdout (:557), after hitting
  MAX_PARTIAL (4 MiB) across 64 KiB Output chunks and emitting "ignored a message from the agent longer than 4 MiB"
  (:558-566), Lines::feed still accumulates the remaining suffix into self.partial (:263-264) and, upon newline
  (:230-241), accepts and dispatches it if is_whole_json_object(&line) is true (e.g., >4 MiB of leading whitespace
  before a valid JSON-RPC object, or a non-JSON overlong line ending in a JSON object—refuting the comment at :198-201
  that no proper suffix can be a JSON object). R-2G0T3 (direct_agent/CONTRACT.md:375-377) mandates salvaging a whole
  first line after an output gap, not after an overlong line. Architectural constraint: RuntimeV1Out/RuntimeV1In in
  checkpoint.rs:136,161 is frozen under R-AE47K and stores only a single stdout_skipping: bool, so preserving the
  gap-vs-overlong distinction across a checkpoint/reconnect would require checkpoint format 3 (with new golden
  fixtures), whereas fixing it in-memory only is tiny but falls back across checkpoints. Same agent already owns stdout,
  so no new trust boundary. Not covered by queued plans, BUGS.md, or FILTER.md. Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; No real agent is
  expected to send multi-megabyte messages whose trailing chunk parses as JSON, no trust boundary is crossed, and
  preserving the distinction across restarts would require bumping the permanent checkpoint format. (If you want the
  live code clean without touching checkpoints, an in-memory-only fix is tiny.)) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-clear-stale-capture.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:2019-2042, refresh() reads (core.status(), core.intents.len())
  under shared.state.lock(), drops the guard, and then publishes to shared.unwritten and shared.status watch channels
  outside the lock. DirectAgentHandle::input() (runtime.rs:1802) and the host task serve()
  (runtime.rs:2210,2227,2258,2268,2280) both call refresh() concurrently. If an input call reads an older status
  (conversation = old_id) while /clear is pending, gets preempted after releasing the lock, serve() applies session/new
  (conversation = new_id) and publishes it, and commit_direct_conversation() (service/core/direct_agents.rs:1550-1587)
  commits new_id to the store, then the preempted input thread can resume and overwrite shared.status back to old_id.
  Because first_commit_attempt() (runtime.rs:1722-1732) tracks only the single most recent string, a ticker round before
  serve() refreshes again will persist old_id back to the store and in-memory capture mirror. Mitigations verified in
  code: DirectAgentHandle::input immediately calls shared.wake.notify_one() (runtime.rs:1803), waking serve() to call
  refresh() again (runtime.rs:2258,2270) and heal shared.status; and while the core is live, restart_carry()
  (service/core/direct_agents.rs:389-399,1756-1761) checks carried_run() under the state lock and refuses an unnamed
  Restart with a retryable error rather than silently resuming old_id. Not covered_spec by R-BPTZ2 (which covers brief
  windows before Farhelm learns of a replacement, not regressing an already-committed capture) or FILTER.md (briefly
  writes stale ID durably to SQLite). Fix is trivial: call send_if_modified for shared.unwritten and shared.status
  before dropping guard in refresh() (both are synchronous non-blocking calls). Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Publishing the status channel inside the lock that already
  read the status is a trivial, zero-risk fix that permanently closes an entire class of out-of-order status updates.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/runtime.rs, publish shared.unwritten and
  shared.status inside the shared.state lock in refresh() (or reject stale publishes by monotonic sequence number) so
  concurrent callers can never publish an older CoreStatus over a newer one. Add a unit test verifying status
  publication cannot regress a newer conversation ID. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-clear-checkpoint-tests.md

- Outcome: `fix code`.
- Assessment: All 4 of 4 sub-items confirmed on main (04a8d5a6) by source inspection; none are fixed or covered by
  queued plans, BUGS.md, or FILTER.md: (1) restore/r1 —
  crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:236-264,681-722: all three format-1 negative test cases
  ("a clear setting up", "a clear opening", "a clear's message alone") retain an unwritten OutboundKind::NewConversation
  or ClearSetup in intents, so only_format_one (checkpoint.rs:326-341) rejects every one at the intent check (:327-336)
  and never reaches driver_state_in_format_one (:337 / acp.rs:2600-2621). (2) restore/r13 — checkpoint/tests.rs:336-347
  defines six format-2 golden blobs (initial, restart-carried, mid-turn, restart-plan, clear-opening,
  clear-configuring), but format_two_golden_checkpoints_are_adopted (runtime/tests.rs:2704-2784) adopts only three
  (initial, clear-opening, clear-configuring) against a real agent host, leaving mid-turn, restart-carried, and
  restart-plan decoded in memory only, contrary to R-AE47K ("The golden blobs are adopted by a real runtime against a
  real host, not only decoded"). (3) clear/l6 — a_restored_clear_finishes_where_the_saved_one_stood
  (acp/tests.rs:3405-3453) loops while agent.sent.last()["method"] == "session/set_config_option"; if both carried
  settings were skipped, the loop runs zero times and all final assertions still pass. (4) restore/r30 —
  runtime/tests.rs:2736-2755 (clear-opening golden adoption) waits only for SessionStatus::Idle and conversation ==
  Some("s1"), which becomes true immediately on session/new reply while still in Phase::Clearing (before Guarded mode
  and carried model/effort setup finishes), so it would pass even if setup got stuck and never accepted prompts. No live
  runtime bugs are alleged; test-only coverage gaps. Runtime execution not run.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Checkpoint compatibility across supervisor upgrades is a
  permanent contract, and all four fixes are clean, test-only improvements that close real blind spots (especially
  real-host adoption of all format-2 golden fixtures and actually reaching the format-1 driver check).) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all four test gaps in crates/farhelm-supervisor/src/direct_agent/: (1) in
  checkpoint/tests.rs, add format-1 refusal cases with empty intents so driver_state_in_format_one is actually exercised
  for Clearing, pending NewConversation, and Carry steps; (2) in runtime/tests.rs, adopt the remaining format-2 golden
  blobs (mid-turn, restart-carried, restart-plan) against a real agent host per R-AE47K; (3) in acp/tests.rs
  (a_restored_clear_finishes_where_the_saved_one_stood), assert the exact two carried model and effort
  session/set_config_option requests in order before Phase::Ready; (4) in runtime/tests.rs
  (format_two_golden_checkpoints_are_adopted clear-opening case), send a prompt after s1 appears and verify its turn
  completes in s1 so setup completion is proven. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file
  and its index entry.
- Execution: pending.

## trailing-clear-fake-resume.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-fixtures/src/fake_acp.rs:327-358 on main (04a8d5a6). session/load and
  session/resume assign self.session from params.sessionId without incrementing self.sessions_opened or avoiding
  already-used IDs. When a fresh fake-acp process resumes its configured --session-id after Restart, the first
  session/new (/clear) increments sessions_opened to 1 and returns self.options.session_id (the same ID) after resetting
  mode/model/thought to defaults. AcpDriver::new_conversation_opened
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:1366-1373) rejects a duplicate ID under R-BWGME.
  crates/farhelm/tests/e2e/direct_agents.rs:633-724 covers /clear then Restart only. Test-fixture-only bug (R-20YJ5
  keeps farhelm-fixtures out of shipped binaries); no runtime/vendor evidence needed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: It is a very small test-fixture fix that prevents a subtle
  trap whenever a future test exercises clearing a conversation after a Restart.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update crates/farhelm-fixtures/src/fake_acp.rs so session/new never returns the conversation ID
  already active from session/resume or session/load (advance sessions_opened or skip colliding IDs). Add end-to-end
  coverage in crates/farhelm/tests/e2e/direct_agents.rs for Restart followed by /clear. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-choice-comment.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:2835-2902 on main (04a8d5a6). Lines
  2835-2837 ('The option and value that set `category` to `wanted`, and whether it is already the current value. A value
  matches by ID, or by name ignoring case.') sit directly above enum CarriedChoice (2838-2847), contradicting
  carried_choice's docstring at 2849-2856 ('Matched by exact choice ID only') and R-A6JEC, while find_choice (2877-2902)
  lacks its docstring. Zero runtime effect.
- Decision: Accepted Q5 per-item recommendation (`fix code`: A wrong doc comment right above a type can mislead future
  readers about an exact-ID matching rule, and moving three lines is trivial.) on the 2026-12-12 triage page (submission
  1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of
  the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Move the misplaced three-line doc comment from CarriedChoice
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:2835-2837) onto find_choice (lines 2877-2902) so CarriedChoice
  documents exact-ID carried choices only and find_choice carries its matching-by-ID-or-label documentation per R-A6JEC.
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-warning-count.md

- Outcome: `fix spec`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:1254-1304,1409-1415 and
  crates/gui/farhelm-gui/src/direct_agent/view.rs:2069-2085 on main (04a8d5a6). Desktop always prints local discard
  counts on /clear dispatch even when 0. Supervisor only emits host discard counts when discarded.prompts != 0 (and
  returns an ordinary refusal when busy/blocked with an empty queue). CONTRACT/direct-agents.md R-QHC43 (lines 52-54,
  232-233) states 'each side reporting how many prompts and attachment references it discarded' without a nonempty
  qualifier, whereas supervisor CONTRACT.md R-BWGME (lines 203-204, 514-521) says 'on a nonempty discard, which is
  reported with counts' and 'With nothing discarded this is an ordinary refusal'. Neither rule explicitly states an
  accepted gap against R-QHC43 for idle empty opens. Not covered by clear-and-restart.md.
- Decision: Accepted Q2 per-item recommendation (`fix spec`: Suppressing a zero-count host warning keeps a freshly
  cleared conversation clean and matches the supervisor's existing module specification; clarifying the product wording
  resolves the mismatch cleanly.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify CONTRACT/direct-agents.md R-QHC43 (and align
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-BWGME detail) to state explicitly that the host reports
  discard counts only when it actually discarded waiting prompts (and an empty blocked clear is an ordinary refusal),
  while the desktop app reports its local count on dispatch. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cancelled-command-status.md

- Outcome: `discard`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:153,1654-1662,2131-2138 and
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs:412-449,539-550 on main (04a8d5a6). MAX_OPEN_TOOLS is 256.
  Superseded mid-turn prompts carry open_tools across turns (R-S4ME6). On the 257th simultaneous uncompleted tool call,
  start_tool silently pops the oldest ID from open_tools. If the turn is later cancelled (or agent exits) without
  explicit agent tool_call_update finished events for that evicted call, end_turn emits synthetic
  ToolCallFinished(Cancelled) only for the remaining <=256 calls, leaving the evicted row shown as running in the
  retained transcript (bounded to 8,192 items / 2 MiB by R-9AFFA) across reconnects until trimmed or cleared. Not
  covered by permission-request-integrity.md PR 01 (carried-tool-identity disambiguates reused IDs, not the 256 cap) or
  FILTER.md (wrong state persists across reconnects).
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Reaching 257
  simultaneously unfinished tool calls while the agent also omits explicit completion updates on cancel is
  extraordinarily unlikely in real sessions, so it is not worth code complexity or spec churn.) on the 2026-12-12 triage
  page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-legacy-mid-turn-wait.md

- Outcome: `discard`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:905-910,1397-1415,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-S4ME6:664-667, CONTRACT/harness-antigravity.md
  R-7SXR6:67-68,227-231, website/src/content/docs/docs/agents/antigravity.md:147-151, and
  website/src/content/docs/docs/using/work-in-a-session.mdx:234-239 on main (04a8d5a6). mid_turn_prompts is populated
  only in AcpDriver::opened() and preserved across /clear. Thus checkpoints saved after opening before the flag existed
  keep mid_turn_prompts=false until Restart (deliberately tested by
  a_session_restored_from_before_the_flag_keeps_queueing), whereas checkpoints still before opening set it to true on
  the opening reply. R-S4ME6 deliberately states the compatibility behavior but phrases it broadly as any pre-flag
  checkpoint, and R-7SXR6 plus user docs omit the pre-flag upgrade caveat. Does not fully match FILTER.md's
  upgrade+rare-condition filter because an already-open session hitting a background command needs no rare race/crash.
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; Antigravity (ACP)
  is experimental, the compatibility behavior is already intentional and tested, and adding a temporary upgrade-boundary
  caveat to user-facing docs adds clutter for minimal lasting value.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-checkpoint-inconsistent-turn.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:621-715,1080-1088,1580-1583,1805-1835 and
  runtime.rs:583-591,2165-2186 on main (04a8d5a6). AcpDriver::restore validates list lengths, byte budgets, and
  output/permission payloads, but not cross-field invariants between phase, turn, requests, and startup. A malformed
  checkpoint combining Configuring (or Clearing), an active turn with mid_turn_prompts=false, an outstanding startup
  SetMode/SetConfig RPC, and a StartupStep::Prompt passes restore inside spawn_blocking. A later matching stdout reply
  executes outside spawn_blocking under the state mutex, reaches send_prompt, and panics on
  debug_assert!(self.mid_turn_open()) in debug builds (poisoning the lock) or silently supersedes the non-mid-turn turn
  and sends the startup prompt in release builds. Similarly an inconsistent Clearing checkpoint with StartupStep::Prompt
  can replay a launch prompt. No legitimate Farhelm writer produces this state, but R-HADPJ
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:308-310) requires malformed or hostile blobs to be refused
  without a panic. Not clearly_settled because selecting exact cross-field invariants without risking rejection of valid
  format-1/format-2 states has multiple reasonable shapes.
- Decision: Accepted Q2 per-item recommendation (`fix code`: The supervisor's checkpoint contract explicitly treats
  saved blobs as untrusted and forbids panics; rejecting obviously impossible phase/turn/startup combinations during
  restore is a small, clean defensive fix.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Add cross-field invariant validation in AcpDriver::restore
  (crates/farhelm-supervisor/src/direct_agent/acp.rs) rejecting impossible combinations of phase, active turn, startup
  steps, and pending startup/clear requests (for example, StartupStep::Prompt in Clearing or an active turn while still
  Configuring/Initializing/Opening/NotStarted) so malformed checkpoints are refused cleanly as Unusable under R-HADPJ
  without breaking any valid format-1 or format-2 golden checkpoint (R-AE47K). Add regression tests covering adoption
  and subsequent stdout replies. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-cancelled-command-fixture.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-fixtures/src/fake_acp.rs:485-496,529-536,548-557 on main (04a8d5a6). When a
  slow or await turn is interrupted (Wait::Cancelled), run_turn sets stop = 'cancelled' and breaks, then lines 551-557
  unconditionally emit tool_call_update with status 'completed' for every call in self.running before replying
  {stopReason: 'cancelled'}. AcpDriver::update_tool (acp.rs:2145-2149) then marks those calls Completed and removes them
  from open_tools before end_turn (acp.rs:1654-1662) can emit Cancelled. Real Antigravity behavior (R-7SXR6) reports
  cancelled commands failed/ended, not completed. Existing driver unit test
  acp/tests.rs::cancelling_after_a_mid_turn_prompt_ends_the_carried_commands feeds the driver directly, bypassing
  fake_acp. Test-fixture-only issue (R-20YJ5 keeps farhelm-fixtures unshipped).
- Decision: Accepted Q7 per-item recommendation (`fix code`: It is a very small fixture fix that makes the fake agent
  match real Antigravity cancellation behavior so future end-to-end tests do not get misled.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update crates/farhelm-fixtures/src/fake_acp.rs so that when a turn ends with stop == 'cancelled',
  running/carried tool calls are reported failed (or left without a completed update for the driver's cancellation
  fallback) rather than completed. Add an end-to-end test exercising cancellation of carried commands. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-startup-prompt-order.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `crates/farhelm-proto/src/direct_agent/CONTRACT.md` `R-6A50T` states: "A
  prompt's `UserPrompt` comes when the prompt goes to the agent, directly followed by its turn's `TurnStarted`, with no
  event between them". `crates/farhelm-supervisor/src/direct_agent/acp.rs:1597-1601` emits `UserPrompt` and
  `TurnStarted` sequentially into `out.event`, and `runtime.rs:1879-1883` (`publish`) sends each event individually onto
  the broadcast channel. In `crates/farhelm-supervisor/src/service/direct_stream.rs:138-163`, `DirectSender::stream`
  runs an unbiased `tokio::select!` between `self.events.recv()` and `self.refusals.recv()` on every single message. A
  viewer refusal enqueued by `DirectInput::send` (`direct_stream.rs:241-250`, e.g., `/clear` or a refused setting right
  after a prompt) can therefore be delivered as `Notice { kind: Warning }` between `UserPrompt` and `TurnStarted`. In
  the desktop app, `transcript.rs:354, 382-384, 477-479` clears `settling` on any intervening event (so a startup held
  prompt fails to settle, leaving `held` non-empty and `can_send` blocked until reconnect), and `view.rs:1121-1122`
  consumes `cancel_on_start` on any intervening output (as required by `R-DBDAA`). During ready phase, ordinary desktop
  input (prompt followed by `/clear`) reaches the interleaving; during startup, desktop refuses built-ins locally
  (`view.rs:2062-2064`), so the startup stall/lost-interrupt consequence requires a rarer startup refusal (e.g.,
  answering a startup permission after exit or another client). Not covered by `plans/queue/queued-prompt-delivery.md`,
  `BUGS.md`, or `review_feedback_queue/FILTER.md`. Not `clearly_settled` because there are multiple reasonable fix
  shapes (publishing per-step batches or atomic prompt+turn pairs from the runtime vs. relaxing `R-6A50T`/`R-DBDAA` to
  ignore per-viewer warning notices).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Delivering each runtime step's events as a unit in the
  supervisor forwarder is a small, clean fix that directly upholds the existing wire contract without complicating the
  desktop client.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Keep per-viewer refusal warnings from being inserted between a prompt's `UserPrompt` and its
  `TurnStarted` in `crates/farhelm-supervisor/src/service/direct_stream.rs` (for example by delivering each runtime
  step's fresh events as one atomic unit to `DirectSender` so `refusals` is only selected between steps). Add a
  regression test exercising simultaneous buffered `UserPrompt`/`TurnStarted` and a pending refusal. Preserve `R-6A50T`
  and `R-1RGP7`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-prompt-echo-acknowledgment.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `crates/farhelm-supervisor/src/direct_agent/acp.rs:2221-2232` admits
  `session/update` whenever `sessionId` matches or is absent, regardless of whether a `session/load` is in progress, and
  `acp.rs:2027-2032` unconditionally maps `"user_message_chunk"` to
  `DirectAgentOutput::UserPrompt { text, attachments: Vec::new() }` with no paired `TurnStarted`. That contradicts
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` `R-6A50T` ("A prompt's `UserPrompt` comes when the prompt goes to
  the agent, directly followed by its turn's `TurnStarted`, with no event between them ... A `session/load` replay
  carries the conversation's earlier prompts as `UserPrompt` events too, with no `TurnStarted` after them, and runs only
  while the phase is starting"). In `crates/gui/farhelm-gui/src/direct_agent/view.rs:1126-1140`, receiving a
  `UserPrompt` while ready clears a matching `sending` prompt and sets `self.turn_pending = true` until the next
  `TurnStarted`, `TurnFinished`, `Exited`, or `Snapshot`. That suppresses the `Agent ready` cue, can hold a between-turn
  prompt queue (not current Antigravity, which sets `mid_turn_prompts`), and lets `view.rs:1649-1650` send `CancelTurn`
  on Escape/Ctrl+C in an idle session (a no-op at the agent per `R-HCKBW`, though counted as user attention under
  `R-KAMR0`). Unverified whether any real ACP agent emits `user_message_chunk` outside `session/load`, though the ACP
  driver is a protocol boundary over untrusted agent output (`R-BN9KY`, `R-GB1W8`). Not covered by `plans/queue/`,
  `BUGS.md`, or `review_feedback_queue/FILTER.md`. Not `clearly_settled` because handling unexpected
  `user_message_chunk` outside load has design choices (ignore vs. `unhandled` notice per `R-GB1W8` vs. separate
  non-acknowledging event).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Guarding the protocol parser so replay-only updates are
  only accepted during conversation load is a tiny, defensive fix at the untrusted agent boundary that keeps the wire
  invariant intact.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, emit `DirectAgentOutput::UserPrompt` for
  `user_message_chunk` only while a `session/load` replay is in progress (during startup); outside `session/load`, treat
  `user_message_chunk` as an unhandled update (`self.unhandled("user_message_chunk", out)` per `R-GB1W8`) or ignore it,
  so `R-6A50T` holds on the wire. Add a supervisor unit test verifying a ready-phase `user_message_chunk` produces no
  `UserPrompt`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-launch-prompt-same-text.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (`04a8d5a68`). In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:333-342`,
  `Transcript::settle_held` matches only `held.text == text` (ignoring attachments and not distinguishing the launch
  initial prompt from a supervisor-held prompt). When the launch prompt runs at the end of startup
  (`acp.rs:944-946, 1597-1601`) and a supervisor-held prompt has the same text (remaining queued behind a pending
  permission request or in a between-turn driver restored from a pre-mid-turn checkpoint), `UserPrompt` + `TurnStarted`
  removes the held prompt from `self.held`, hiding it from the UI (even if it carries different attachments) and letting
  `can_send()` (`view.rs:1418`) treat the supervisor's held queue as empty.
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-89Q4W` (lines 100-105) says "each leaves the held list when
  its `UserPrompt` comes" and contains NO accepted gap for this case — only a code comment at `transcript.rs:333-337`
  calls it an "Accepted gap". Note that the desktop app does not send prompts while `Starting` (`view.rs:1416`), and
  agent-to-agent prompt delivery (`R-D4659`) is dormant (`R-JWP00`), so reaching a held prompt during startup currently
  requires another client, an upgrade carrying a pre-`9b2ddc5f8` queue, or future activation of `R-D4659`. Also note
  `TODO.md` Immediate has "Reconsider where ACP prompts queue" (single helm queue), which is not in `Planned` or
  `plans/queue/`. Not covered by `BUGS.md` or `plans/queue/`.
- Decision: Accepted Q2 per-item recommendation (`fix spec`: The code already explicitly documents this as a deliberate
  tradeoff to avoid extra wire state, normal desktop use cannot trigger it today, and the dual-queue design is already
  queued for reconsideration—so recording the accepted gap in the spec (or discarding) avoids wasted wire work.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Document the existing accepted gap in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
  `R-89Q4W` (matching the rationale already in `transcript.rs:333-337`: a launch prompt with the exact text of a
  supervisor-held prompt settles the held entry early in the viewer, while every prompt still delivers once in order),
  or if `fix code` is chosen instead, distinguish launch-prompt delivery from held-prompt settlement and compare
  attachments. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-blank-send-notes.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`) for both sub-items (`ready/r6` and `queue/q12`). 1. `view.rs:1555-1558`
  (`send_prompt`) permits empty text when `attachments` is non-empty
  (`if text.trim().is_empty() && attachments.is_empty() { return; }`), matching `farhelm_proto::direct_agent` validation
  (`crates/farhelm-proto/src/direct_agent.rs:739-754`). 2. `view.rs:1233-1248` (`drop_unsendable`, invoked when the run
  exits, fails setup, or loses its connection) keeps only `text` from `restore`, `sending`, or `queued.front()`,
  dropping attachment paths, and stores `Unsent::Dropped(closed, text)`. `prompt_warnings` (`view.rs:3476-3479`) renders
  `closed.unsent()` followed by `first_line(text)`. 3. `view.rs:1466-1480` (`flush`) moves `attachments` into
  `DirectAgentInput::SendPrompt` and retains only `text` in `Sending`. In `settle_stale` (`view.rs:1210-1216`), an
  unaccounted-for send predating `/clear` formats `"Delivery uncertain for the prompt before /clear — "` +
  `first_line(&sending.text)`. 4. `first_line` (`view.rs:3655-3657`) returns
  `layout_lines(text).into_iter().next().unwrap_or_default()`, which is `""` for a file-only prompt (`""`) or a prompt
  starting with a blank line (`"\nfoo"`). Thus both warning paths (and `Unsent::Named` at `view.rs:3473-3475`, plus
  `sending`/`queued`/`held` rows at `view.rs:3395, 3409, 3423`) display a trailing blank after the colon or em-dash,
  failing to name the prompt as `CONTRACT/direct-agents.md` `R-ATSYP` and
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` `R-A70GF` require. (Note: the secondary remark in `queue/q12`
  about two file-only prompts colliding on text equality is already covered by `R-A70GF`'s accepted gap: "a lost prompt
  whose text equals the last prompt the agent did get reads as delivered", though carrying attachment metadata could
  optionally tighten that too.) Not covered by `plans/queue/queued-prompt-delivery.md` (PR 04 only separates refusal and
  recovery notices) or `prompt-history-drafts.md`. Not `clearly_settled` because choosing the fallback label format
  (first nonblank line, filename vs. attachment count, and whether to cover queued/sending rows too) is a minor UX
  choice.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Keeping a short fallback label (first nonblank line or
  attached filename/count) is a small, clean UI fix that makes the warning notices meaningful for file-only prompts,
  which the editor explicitly allows.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Retain attachment summary info (e.g., filenames or count) alongside prompt text on `Sending`,
  `Unsent`, and `uncertain_before_clear` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`, and use a shared escaped
  preview helper that picks the first nonblank line or falls back to the escaped attachment name/count (e.g.,
  `report.pdf` or `2 attachments`). Apply across `drop_unsendable`, `settle_stale` (`/clear` uncertainty and
  `Unsent::Named`), and queued/sending rows so no warning ends blank. Add regression tests for file-only and
  leading-blank-line prompts on both startup failure and `/clear` reattach. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-ready-order-comment.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). The inline comment in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1067-1069` (`Core::emit`) states: "the desktop app sends its
  own waiting prompts on `Ready` unless it knows of a running turn, and one sent then would only wait behind that turn
  here, out of the user's reach." That is accurate only for between-turn agents (`meta.mid_turn_prompts == false`). For
  mid-turn agents such as Antigravity (ACP), `crates/gui/farhelm-gui/src/direct_agent/view.rs:1450-1456`
  (`agent_takes_prompt`) admits queued prompts even while a turn is running (unless a permission request waits), and
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:1620-1646` delivers them immediately mid-turn (ending the open
  turn) rather than holding them behind that turn. Updating the comment to describe the supervisor's own sequencing
  obligation (`R-ZE9PQ`, `R-6A50T`) and cite `R-89Q4W` / `R-S4ME6` without overstating the GUI's gate aligns with
  `.agents/spec-compliance-review.md` ("Comment scope"). Pure comment inaccuracy; no runtime defect. Not covered by
  plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q5 per-item recommendation (`fix code`: It is a three-line comment fix in a subtle startup-ordering
  path where a misleading explanation could easily cause a future bug.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of the
  queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Revise the comment in `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1062-1072` so it
  explains the supervisor's sequencing contract (`R-ZE9PQ`, `R-6A50T`) accurately for both between-turn and mid-turn
  agents (citing `R-89Q4W` and `R-S4ME6`) rather than stating the between-turn desktop gate unconditionally. No behavior
  change. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-stale-restored-note.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6, including after #5301) in
  crates/gui/farhelm-gui/src/direct_agent/view.rs:312-313,1614-1633,1909-1918,2069-2099,3079-3089,3469-3486. When a
  reconnect restores an unconfirmed prompt into an empty editor, composer() sets self.unsent = Some(Unsent::Restored).
  Neither Ctrl+C (interrupt), user edits (composer_changed), nor dispatching /clear (run_slash, clear branch at
  2069-2090) clears or updates self.unsent, even though run_slash empties the editor (set_text('', ...)).
  prompt_warnings() (3469-3486) therefore continues displaying UNSENT_TEXT ('The connection dropped before this prompt
  was confirmed; it is back in the editor.') over the empty editor and into the cleared conversation until a new prompt
  or /model|/effort runs. Not covered by queued-prompt-delivery.md (PR 04 handles /model|/effort refusal hiding unsent)
  or clear-and-restart.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Saying a prompt is back in an empty editor right after
  clearing the conversation is directly contradictory, and retiring that note when the editor is emptied is a tiny, safe
  UI fix.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs, retire Unsent::Restored (or switch it to
  naming the earlier unconfirmed prompt without claiming it is still in the editor) when the restored draft is cleared
  by /clear, Ctrl+C, or edited away, while preserving Unsent::Named, Unsent::Dropped, and uncertain_before_clear
  independently. Add a GUI regression test covering reconnect restoration followed by clearing the draft and dispatching
  /clear. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-setting-identity.md

- Outcome: `discard`.
- Assessment: Bundled file with 6 sub-items; all 6 of 6 are confirmed on main (04a8d5a6) by source inspection (0 already
  fixed, 0 covered by plans/specs/bugs/filters); none observed from a real agent at runtime. (1) slash/l5: slash.rs:755
  row_id() formats Choice rows as "{MENU_ID}-choice-{id}", omitting option_id; if config_option_update
  (acp.rs:2074-2080, 2774-2807) replaces the category's first option with another option_id sharing the same choice id,
  view.rs:1949-1953 treats it as the same highlighted row and Enter sends the new option_id (slash.rs:445-448,
  acp.rs:2351-2365), contradicting R-51AQN ("the agent changing its rows never moves it to another") and R-SAMRN. (2)
  slash/l15: acp.rs:2822-2832 and transcript.rs:85-90 (wire_id) accept choice IDs with outer spaces; slash.rs:465
  completes verbatim, Escape drops highlighted (slash.rs:643-649), and closed-menu typed() (slash.rs:484-489, 502) trims
  whitespace before exact_choice(), so a padded choice ID can resolve to a different unpadded choice ID. (3) slash/l21:
  after Tab completes a choice (view.rs:2133-2136), if the agent withdraws that ID and another choice has that old ID as
  its display name or case-folded ID, view.rs:1949-1953 yields highlighted=None and submit() (view.rs:1508-1538, where
  the stale-pick guard only protects /clear) falls through to slash::typed() -> exact_choice() (slash.rs:343-373),
  selecting the substitute choice; note R-51AQN explicitly states the typed fallback on withdrawal while also saying
  "the choice Tab completed is the one sent" (and R-QH32R in scrolling context). (4) slash/l43: shares root cause with
  (1) — because row_id() omits option_id, a mouse press held across a config_option_update replacing option_id while
  keeping choice id reuses the same GPUI ElementId (option_row.rs:180) and invokes the new option's click closure on
  release. (5) slash/l61: acp.rs:2810-2833 flattens grouped choices without deduplicating choice.id; slash.rs:279-301
  deduplicates by first matching choice.id before default_highlight() (slash.rs:311-331) computes exact_rank(), so an
  exact match on a second alias label for an ID is dropped in the open menu (falling back to an active substring match),
  whereas closed-menu exact_choice() (slash.rs:364-373) scans all entries and selects the exact alias, contradicting
  R-51AQN's equal-precedence rule. (6) slash/l66: DirectAgentInput::SetConfigOption
  (crates/farhelm-proto/src/direct_agent.rs:712) carries only { option_id, value } with no category; acp.rs:2351-2365
  accepts any matching (option_id, value) regardless of ConfigCategory, so an in-transit config_option_update
  re-categorizing that pair to ConfigCategory::Other lets the supervisor forward a setting change the slash menu cannot
  undo; fixing (6) requires a wire/protocol change (R-BHMV9, R-62WE3, R-DRQ71).
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Every one of the
  six sub-items depends on contrived agent-supplied metadata (reusing value IDs across different settings, padding
  choice IDs with outer spaces, duplicating choice IDs under alias labels, or changing a setting's category in transit
  while keeping both IDs identical) that no real agent has been seen to emit, and the sixth requires a protocol change;
  discarding avoids disproportionate complexity, with fixing only the tiny desktop identity/ranking bugs as a light
  alternative.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-slash-unseen-file.md

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:2152-2165, uploaded() appends a completed upload to self.chips
  immediately and notifies the view. A slash row click (slash.rs:823-826) captures only the Entry and calls
  run_slash_entry() -> send_prompt() (view.rs:1991-2004, 1548-1596), which reads live self.chips (view.rs:1555) and
  attaches every completed chip to the outgoing DirectAgentInput::SendPrompt — the same behavior ordinary Enter already
  has. If an upload finishes in the single-frame window before the click is processed and before the frame showing the
  chip is presented, that file rides the clicked agent command. Tension between R-DT3YT/R-2TZ5M
  (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-180) and R-5NHH8/R-XRNS6
  (CONTRACT/helm-connection.md:83-90,321-341) + R-1S9PD (direct_agent/INTERNALS.md:395-396: "Submission takes the
  remaining chips' raw host paths as attachments and clears the chips, leaving outstanding uploads for the next draft").
  Not covered by any plan or FILTER.md (an already-sent prompt with attachment is not trivially self-correcting).
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; The user already
  initiated the upload for this exact session, ordinary Enter already behaves the same way, and gating attachments on
  frame presentation would add extra state tracking for a rare sub-frame race with minimal user impact.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-slash-editor-focus.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. direct_agent/tests.rs:4651-4670
  (tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript) establishes that Shift+Tab moves focus
  from the prompt editor to TRANSCRIPT_STOP_ID while leaving the slash menu open. SlashMenu is a never-focus popover
  (layers::Popover::floating, R-RWZ0K: "a press on it leaves focus where it was") of OptionRow controls
  (components/option_row.rs:206 calls window.prevent_default() on mouse down). Clicking a command row such as /model
  runs view.rs:1991-2004 -> run_slash(Run::Fill(text)) (view.rs:2032-2037), which calls state.set_text_at_end(text,
  window, cx) (components/text_input.rs:448-464, which never moves focus) and never calls focus::focus_control on the
  editor. Focus therefore stays on TRANSCRIPT_STOP_ID, so subsequent typing, Up/Down, Tab (complete_slash checks
  is_focused at view.rs:2113), and Enter go to the transcript instead of the editor. This conflicts with R-51AQN
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:291-292: "a click on a row leaves focus in the editor
  (R-1A6DV)"), which assumed focus was already in the editor under R-RWZ0K. Not covered by any plan or filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: If a user explicitly clicks /model or /effort in the slash
  menu while focus happens to be on the transcript, they clearly want to continue picking a choice or typing in the
  prompt editor; routing focus back to the editor on click is a small, clean fix that matches what the slash-menu rule
  already promises.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: When DirectAgentView::run_slash_entry handles a click on a slash-menu row, explicitly focus the
  prompt editor through focus::focus_control (using a fresh focus::Mark from the click) if the editor is not already
  focused, keeping never-focus popover behavior intact. Add a regression test: type `/mo`, Shift+Tab to the transcript,
  click `/model`, and verify the editor has focus so arrows/typing/Enter drive the choice list. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-long-options.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:783-822, each Entry::Choice row composes `<name> (<id>) · current`
  (or `<name> · current`) into a single HostSentence placed inside a fixed-width truncated div (`w(px(TEXT_WIDTH))` =
  430 px, `.truncate()`), with only generic hover help (`"Switch the agent to this model"` /
  `"Switch the agent to this effort"`). When names are long enough to exceed 430 px, both the distinguishing suffix /
  `(id)` and the `· current` badge are clipped off visually and cannot be seen on hover (only the accessible name
  retains the full string). Similarly, DirectAgentView::status_line_element (view.rs:3264-3318) joins mode, model,
  effort, and queued count into one truncated span, so a very long model name can clip the effort indicator. R-QHC43
  (CONTRACT/direct-agents.md:48-51) requires the status line to show active model and effort when advertised, and
  website/src/content/docs/docs/using/work-in-a-session.mdx:297 promises "the current one marked". R-MH2DV/R-44AXK
  require a computed width for long lists but do not require placing `· current` inside the truncated span. Not covered
  by any plan or FILTER.md (truncated text is not reachable by scrolling).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Keeping the "current" indicator unclipped and showing the
  full choice name in hover help is a small, clean UI improvement that preserves readability for verbose vendor model
  names without violating the fixed-width list layout rule.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/slash.rs, render the `· current` marker as a
  non-shrinking badge outside the truncated label span (keeping a computed width for the label per R-44AXK/R-MH2DV), and
  show the choice's full escaped name and ID in the row's hover help (via HostSentence, R-95RYK). Add a real-text-system
  layout test (R-VE9DD) verifying that long same-prefix choices keep `· current` visible and expose full details in
  hover help. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tunnel-failure-unmounted.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:429-473`,
  `Tunnels::send_open` calls `start` with a `WeakEntity<Tunnels>` callback into `settled()`, which writes refusals to
  `self.failures`. Switching sessions replaces `*mounted` in `crates/gui/farhelm-gui/src/session_pane.rs:507-517`,
  dropping the old `TerminalSet` and its `Tunnels` entity. On remount,
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:725-726` and
  `crates/gui/farhelm-gui/src/terminal/attached.rs:612-614` only reuse `Tunnels::while_closing` (`tunnels.rs:222-229`),
  which only retains entities during a close batch (`close_next` holds a strong `cx.entity()` at `tunnels.rs:533`). No
  GUI code reads settled refusals back from `OpKey::tunnels` in `operations.rs`. Also confirmed in
  `crates/farhelm-helm/src/tunnels.rs:447-474`: the listener is inserted into `state.tunnels.listeners` before spawning
  the native browser opener, so a browser launch failure leaves the listener active while its failure notice is lost on
  switch-away. Contradicts `CONTRACT/open-url-and-tunnels.md` R-14Z7Z ("Tunnel read, open and close failures show in a
  dismissible notice below the top row, even with no pill") and `CONTRACT/helm-connection.md` R-97RYH ("An action the
  user started is never lost silently"). `approvals/INTERNALS.md` R-CJBKS governs retiring before the open is sent after
  consent save, not an already-sent open. Not covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or
  `review_feedback_queue/FILTER.md` (switching sessions while an open runs is ordinary user behavior and the failure is
  permanently lost, not self-correcting).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Farhelm already retains tunnel-close state across session
  switches so close notices aren't lost; doing the same for an in-flight tunnel open (and carrying an undismissed
  refusal back on remount) is small and keeps the error-reporting promise consistent.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Preserve pending tunnel-open state and undismissed tunnel-open (and close) failure notices across
  session switches within the same UI session (e.g., by retaining per-session tunnel failure state or keeping the
  session's `Tunnels` entity alive while an open is in flight and carrying undismissed refusals into a remounted view
  until dismissed or a new UI session begins). Add regression coverage for a Cmd-click tunnel open failing while another
  session is selected and appearing when returning to the original session. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tunnel-approval-failure.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). `CONTRACT/open-url-and-tunnels.md` R-14Z7Z (lines 94-95, 357-364) states
  without qualification: "Tunnel read, open and close failures show in a dismissible notice below the top row, even with
  no pill; refreshing the list does not dismiss an open or close failure." In the helm,
  `crates/farhelm-helm/src/approvals.rs:582-585` sends the approval receipt (`receipt.send(())`) immediately before
  `crates/farhelm-helm/src/browser.rs:162-163` calls `crate::tunnels::open_agent_url(...)`; any bind/rewrite/opener
  failure from `crates/farhelm-helm/src/tunnels.rs:469-474` is returned to the requesting agent CLI
  (`farhelm agent open-url`, per R-WD0ER). On the GUI side, `crates/gui/farhelm-gui/src/approvals/tunnel.rs:148-161`
  only observes the approval answer receipt and calls `tunnels::opened_elsewhere(&session, cx)`, triggering
  `GET /api/sessions/{id}/tunnels`, whose response (`TunnelList` in `crates/farhelm-helm/src/tunnels.rs:479-484`) has no
  failure field. Thus desktop notices never learn about post-approval tunnel open failures. Crucially,
  `spec-lore/HISTORY.md:1116-1121` records that on 2026-12-11 R-14Z7Z was widened to name open failures specifically to
  match existing terminal/transcript behavior ("no behavior changed"), not to change the approval-card protocol. Not
  covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: The spec history confirms the recent wording edit was
  intended only to describe existing terminal and transcript behavior with no protocol change; scoping the rule is tiny
  and avoids adding new helm-to-GUI error plumbing just to duplicate errors the requesting CLI already receives.) on the
  2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as
  much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Narrow `CONTRACT/open-url-and-tunnels.md` R-14Z7Z (summary and detail) so it clearly scopes the
  desktop tunnel notice's open failures to tunnel opens started from the desktop app (terminal or direct-agent
  transcript), noting that an approval card's Tunnel and open reports post-approval tunnel or browser opener failures
  back to the requesting `open-url` caller per R-WD0ER. Run `python3 -B scripts/spec-for check`. Remove the feedback
  file and its index entry.
- Execution: pending.

## trailing-tunnel-gesture-summary.md

- Outcome: `fix spec`.
- Assessment: Bundled 2-sub-item spec finding; both sub-items (2 of 2) confirmed on main (04a8d5a6): (1) `link/l10`: In
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:69-70`, R-NFHM0's summary describes only recognition, drawn-text
  layout, and file-link routing, leaving drag/jitter/inert cancellation obligations solely in its detail (lines
  451-455), while lines 456-464 open with an unqualified "A web address opens on click as printed" and enumerate
  concrete helper names already documented in `direct_agent/links.rs` (`tunnels::follow_loopback_hover`,
  `Tunnels::hint`, `place_disclosure`, `tunnels::is_open_gesture`, `Tunnels::open`, `cx.open_url`,
  `tunnels::notice_line`). Similarly, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:72-75` R-99F5K's summary
  omits that a click without a visible hover is refused with the terminal's explanation (stated only in detail lines
  213-214). Both violate `.agents/spec-compliance-review.md:226-230` (conservative standalone summaries; no helper
  inventory in spec rules). (2) `link/l17`: `CONTRACT/open-url-and-tunnels.md` R-6D18Q (lines 49-50, 228-229) and
  R-EAST9 (lines 54-56, 236-238) state without qualification that plain clicks on terminal/transcript links open
  directly from the app and that remote terminal loopback links offer Cmd-click tunnels, omitting the terminal's
  pass-clicks-to-program-only setting (`CONTRACT/terminal-links.md` R-VSRPH, R-MMYJW, R-8W33D; implemented in
  `terminal/attached.rs:2639-2641,2849-2852` and `terminal/tunnels.rs:377-379`, whereas `direct_agent/links.rs:255-256`
  passes `false`). Note `CONTRACT/global.md` R-765KA says general statements need not repeat narrow exceptions
  everywhere, so whether sub-item 2 needs qualification is a judgment call. Not covered by
  `plans/queue/link-and-tunnel-consent.md` (its PR 01 edit to R-NFHM0 only updates the style-boundary sentence in
  detail, not the summaries or R-6D18Q/R-EAST9).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Spec summaries are meant to be safe to follow on their own
  during reviews and edits; tightening these two summary lines and adding a brief pointer to the terminal link setting
  is a tiny, zero-risk cleanup.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue
  this plan at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: 1. Update the summary lines of R-NFHM0 (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)
  and R-99F5K (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) so they mention drag/inert cancellation and the
  visible-disclosure refusal explanation (or point explicitly to detail), qualify R-NFHM0's opening sentence for web
  addresses, and trim redundant helper-function inventory from R-NFHM0's detail while keeping invariants intact. 2. In
  `CONTRACT/open-url-and-tunnels.md`, qualify R-6D18Q and R-EAST9 (summaries and details) to note that terminal web
  clicks follow the terminal link-handling choice (R-VSRPH), while direct-agent transcripts always handle clicks
  directly (R-Z6HX9, R-99F5K). 3. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-tunnel-overlay.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) for missing occlusion check on display-only overlays; exact pixel obscuration
  not measured at runtime. `crates/gui/farhelm-gui/src/direct_agent/links.rs:634-656` checks disclosure visibility via
  `disclosure::visibility` -> `layers::pointer_covers`, which checks only mouse-blocking hitboxes
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md` R-PKRA3). Display-only overlays—specifically the quick-launch
  sequence pill (`templates/armed.rs:231-266,365-378`), the launch pill, and keyboard-focus tooltips—paint above
  floating popovers without a mouse-blocking hitbox, and `templates/armed.rs:369-373` ends an armed sequence on
  capture-phase mouse down without blocking the press or preventing the previously obscured frame from admitting the
  click. Crucially, `layers/CONTRACT.md:419-427` R-3EVZS records this as a **known gap** (NOT an accepted gap): "Known
  gap against R-7RPY1 and R-M5XPE (a cover from another Farhelm surface refuses the click; the product rules are the
  intended behavior, R-STXSN): a display-only surface over the disclosure (the quick-launch sequence pill, the launch
  pill, a keyboard-focus tooltip) does not refuse the click." `CONTRACT/terminal-links.md` R-7RPY1 and
  `CONTRACT/file-links.md` R-M5XPE cite R-3EVZS as a known gap too. Because R-3EVZS marks this as unfixed against
  intended product behavior rather than accepting it with rationale, it does NOT qualify for `covered_spec`.
  `plans/queue/link-and-tunnel-consent.md:415-416` explicitly keeps R-3EVZS intact ("subject to the named display-only
  gap"), so it is NOT `covered_plan`. Not in `BUGS.md` or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: The product spec already says the cover check is the
  intended behavior, and tracking the painted rectangles of the three display-only overlay slots in the layer manager is
  straightforward and closes the gap uniformly for both terminals and direct-agent transcripts.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Track the painted bounds of display-only surfaces drawn above floating popovers (quick-launch
  sequence pill, launch pill, keyboard-focus tooltip) in the layer manager and include them in `layers::pointer_covers`
  (or the disclosure visibility check) so any display-only overlay covering a terminal or direct-agent link/file
  disclosure refuses the click with the standard "not visible" explanation. Remove the known-gap caveats from
  `layers/CONTRACT.md` R-3EVZS, `CONTRACT/terminal-links.md` R-7RPY1, and `CONTRACT/file-links.md` R-M5XPE, and add
  regression coverage for a sequence pill overlapping a remote loopback disclosure in a direct-agent transcript. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-mode-test.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:236-263,
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1878-1904, and runtime.rs:1259-1274 on main (04a8d5a6).
  clearing_core(true) leaves the initial ClearSetup mode-switch intent (id 6) assigned at 8192 in core.intents. In
  a_clears_setup_is_told_apart_from_other_protocol_messages, the discarded subcase appends a later Protocol
  (method-not-found) intent, assigns it at 16384, and calls acknowledged(end, InputOutcome::Discarded).
  runtime.rs:1266-1271 removes only that Protocol intent, leaving the earlier ClearSetup mode-switch intent at
  intents.back(). Feeding the id=6 mode reply and asserting intents.back().map(|i| i.kind) ==
  Some(OutboundKind::ClearSetup) therefore passes even if the carried model step was never queued at all, and
  acknowledging a later intent while an earlier one is unacknowledged also violates the host's in-order acknowledgment
  contract. Test-only flaw.
- Decision: Accepted Q7 per-item recommendation (`fix code`: A test whose assertion can pass even when the behavior
  under test is completely broken gives false confidence, and fixing it is a few lines in one unit test.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clears_setup_is_told_apart_from_other_protocol_messages,
  acknowledge the initial ClearSetup mode-switch intent as Written before discarding the later Protocol intent, then
  assert that the mode reply appends a new ClearSetup intent carrying the expected session/set_config_option model
  payload. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-discarded-wait.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) in crates/farhelm-supervisor/src/direct_agent/acp.rs:1537-1563,2479-2488,
  runtime.rs:976-1001,1173-1209,1266-1271,1341-1356,1895-1906,
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs:290,357-388,498-518, and view.rs:1412-1421,3388-3401. If a
  prompt is held at the supervisor during /clear (e.g., viewer reattaches after new_conversation_opened detaches viewers
  during setup and gets a snapshot listing queued_prompts) and the agent closes stdin while keeping stdout/process
  alive, InputOutcome::Discarded on ClearSetup/NewConversation calls clear_undelivered(), which drops self.state.queued
  with warnings and returns Phase::Ready without setting discarded_prompts or fresh_transcript. runtime.rs therefore
  broadcasts only warnings without detaching/refreshing viewers (reset_viewers stays false). In the GUI, notices never
  clear transcript.held, so the dropped prompt stays shown as 'queued at the agent' and view.rs can_send()
  (!transcript.held().is_empty()) stays blocked until reconnect or agent exit (even another /clear sees an empty host
  queue and does not refresh). Not covered by clear-and-restart.md or FILTER.md (wrong state persists and blocks local
  dispatch, not merely inaccurate status history).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Showing a prompt as still queued at the agent right next to
  a warning that it was dropped is confusing and leaves the desktop queue stuck; triggering a viewer refresh on a
  nonempty drop is a small, clean fix consistent with how other held-queue drops already work.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: When AcpDriver::clear_undelivered drops a nonempty held prompt queue in
  crates/farhelm-supervisor/src/direct_agent/acp.rs, signal the runtime to refresh attached viewers (resetting the
  viewer channel so they reattach with an empty held list) without setting the user-/clear-specific unrecorded_discard
  marker. Add a regression test verifying an attached viewer holding a snapshot with queued prompts gets refreshed when
  a live clear write is discarded. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-clear-reconnected-warning.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6, including after #5301) in
  crates/gui/farhelm-gui/src/direct_agent/view.rs:308-309,1168-1175,1268-1289,2056-2060,2837-2846,3351-3368,3895-3902.
  The prompt editor stays enabled while connecting/reconnecting (composer() hides only when inert or closed). Submitting
  /clear while !is_live() sets clear_refusal = Some(NOT_CONNECTED_TEXT) (and /model or /effort sets refusal =
  Some(note(NOT_CONNECTED_TEXT))). On catch-up/going live, output() clears only NOT_READY_TEXT (1168-1175), went_live()
  clears only attachments' not-connected refusal (1273-1275) without clearing clear_refusal or refusal, and render()
  clears only PICK_GONE_TEXT (3895-3902). Thus NOT_CONNECTED_TEXT stays rendered beside the 'Agent ready' row and '●
  ready' header until the user edits the draft or runs another command. Not covered by any queued plan, spec exception,
  BUGS.md, or FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Clearing the 'not connected right now' refusal when the
  attachment goes live is a few lines right alongside the existing attachment reconnect cleanup, and removes an obvious
  contradiction right next to the ready indicator.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs::went_live, clear NOT_CONNECTED_TEXT from
  clear_refusal (and from refusal, for /model and /effort) when the attachment goes live, without clearing
  stale-selection warnings, discard counts, or other notices. Add a GUI regression test covering submitting /clear
  during initial catch-up followed by a Ready snapshot. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-clear-checkpoint-incomplete.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) for 2/2 sub-items; neither has an established route in shipped
  writers. 1. clear/l24: crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:311-318,344-425 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:621-715 (AcpDriver::restore) check list bounds, queued-prompt
  validation, and pending-permission validation, but do not check cross-field phase invariants. A format-2 blob with
  Phase::Clearing and empty requests/startup is accepted; phase() returns DriverPhase::Ready (acp.rs:2496),
  takes_prompt_now() returns false (acp.rs:1634) so prompts queue forever, new_conversation_refusal() rejects another
  clear as already in progress (acp.rs:1230), and on_response ignores replies (acp.rs:1708-1714). 2. clear/l34:
  AcpDriver::restore does not reject StartupStep::Prompt when state.phase == Phase::Clearing (normal clear only pushes
  SetMode and Carry at acp.rs:1417-1434). If a crafted format-2 blob has Phase::Clearing with a pending step followed by
  StartupStep::Prompt, next_startup_step (acp.rs:1080-1088) sets Phase::Ready and dispatches that prompt directly,
  bypassing the end-of-clear Guarded check at acp.rs:1061-1070. No ordinary Farhelm writer emits either state, and
  checkpoints live only in memory inside agent-host under the same Unix user account (CONTRACT/global.md R-0T985).
  R-HADPJ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:304-310) treats restored blobs as untrusted (citing
  R-N3SAM, R-VTYRT, R-4QTDA), requiring malformed/hostile blobs to be refused without a panic, unbounded memory, or
  unbounded work; neither sub-item causes a panic or unbounded work, and R-HADPJ does not explicitly mandate cross-field
  state-machine invariant checks. Not covered_plan (plans/queue/clear-and-restart.md addresses live clear
  recovery/restart, not forged checkpoint invariants). Borderline under FILTER.md 'Harm whose route is not established
  in shipped code' because R-HADPJ explicitly defines untrusted checkpoint blobs as a defensive boundary, so per
  FILTER.md ('When it is unclear whether a finding matches, it does not match') it stays needs_decision.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; No normal Farhelm
  code path can produce either inconsistent checkpoint, checkpoints live only in memory within the user's own Unix
  account, and the restore path already prevents panics or unbounded work; spending a PR on synthetic cross-field
  invariant checks is low value unless you want strict defensive validation for hand-crafted checkpoints.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-checkpoint-reserve-test.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). Production code in
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:100,801-805 correctly reserves INTENT_HEADROOM (64) slots below
  checkpoint::MAX_INTENTS (4096) when admitting viewer/agent input
  (`self.intents.len() + INTENT_HEADROOM > MAX_INTENTS`). However, its enforcing test cited by R-PS4ZX
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:326-335),
  `input_is_refused_before_unwritten_messages_outgrow_a_checkpoint` at
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:305-325, only asserts `taken > 16`, refusal string
  equality, `core.intents.len() <= checkpoint::MAX_INTENTS`, and that the checkpoint decodes. Removing
  `+ INTENT_HEADROOM` from runtime.rs:802 would still pass every assertion in the test. Not covered_plan:
  plans/queue/agent-launch-and-mode.md PR 04 (`trailing-direct-agent-unbounded-intents-brick-checkpoint.md`) addresses
  bounding automatic replies and released batches across producers, not specifically pinning the 64-slot viewer
  admission threshold in this test. Production behavior complies with R-PS4ZX, so not clearly_settled.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The test is explicitly cited as enforcing the reserve rule,
  and pinning the exact headroom threshold is a tiny, low-risk test edit that prevents silent regressions (though
  discarding is also reasonable if you prefer not to spend a PR on a test-only tightening).) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Tighten `input_is_refused_before_unwritten_messages_outgrow_a_checkpoint` in
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs so it asserts the exact INTENT_HEADROOM (64) reserve
  boundary (admitting while `intents.len() + INTENT_HEADROOM <= MAX_INTENTS`, refusing once fewer than 64 slots remain)
  in addition to checkpoint decodability. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-template-switch-custom-flags.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/templates/editor/rows.rs:440-446, changing the
  Agent type in the Templates editor updates only fields.agent and fields.custom_agent, leaving fields.permissions and
  fields.permission_flags untouched. When switching from one Custom-capable agent to another (including repairing a
  retired Cursor or Old Grok template to Codex, Claude, Grok Build 2.x, Antigravity TUI, Muse, or OMP),
  Field::Permissions::refusal (crates/gui/farhelm-gui/src/templates/fields.rs:301-310) accepts the unchanged Custom mode
  because the new agent also offers Custom, rows.rs:634-655 redraws the Custom flags editor with the new agent's label
  and the old agent's flags still intact, and Save stores them verbatim. Applying that saved template in the launcher
  (crates/farhelm-proto/src/launcher.rs:1153-1164) applies the new agent first and then sets the old Custom flags on top
  of it. By contrast, changing agent type inside the launcher itself clears Custom and its flags. Spec tension:
  CONTRACT/launch-agent-options.md R-P2C21 states without qualification "Changing agent type clears Custom and its
  words, even when the new agent type also offers Custom... Why: the words belong to the previous agent type's command
  line." Meanwhile CONTRACT/templates.md R-BKGDB and crates/gui/farhelm-gui/src/templates/INTERNALS.md R-72V1B embody
  the template editor's general policy of keeping existing fields intact when switching agent type (blocking Save only
  if incompatible) rather than auto-clearing them. Not clearly_settled because resolving the tension between R-P2C21 and
  R-BKGDB/R-72V1B in the template editor is a product choice.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: The Templates editor deliberately preserves every other
  field (model, effort, permissions) when you switch the agent dropdown so an accidental pick never wipes your template,
  and the Custom flags box stays visible right in the editor before you click Save. Scoping the auto-clear rule in the
  spec to the launcher matches that design with zero code risk—though clearing Custom flags on switch is also a small,
  clean option if you prefer preventing cross-agent flag carryover automatically.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Clarify CONTRACT/launch-agent-options.md R-P2C21 to state explicitly whether auto-clearing Custom
  and its words on an agent-type change applies only in the launcher (while the Templates editor preserves fields for
  explicit review before Save per R-BKGDB), OR update crates/gui/farhelm-gui/src/templates/editor/rows.rs to clear
  Custom and its flags (or require re-selection/edit before Save) when changing agent type in the Templates editor, with
  regression tests covering a Custom-to-Custom agent switch (including retired Cursor/old Grok repair). Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-cursor-custom-edit-rule.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). CONTRACT/launch-agent-options.md:57-58,296-303 R-P2C21 states
  unconditionally that "Clone, Replace with and Restart with allow editing them" (Custom permission words), while
  CONTRACT/harness-cursor.md:20-23 R-HPYP7 says "Clone and Replace with keep the saved launch editable and require
  changing or clearing the Cursor choice." In crates/gui/farhelm-gui/src/launcher/view.rs:2098-2118, when the selected
  harness is retired (Cursor or Grok (old)), the launcher intentionally renders a read-only saved-launch summary
  (including Custom words) and returns early before line 2181 would render the editable Custom flags field; switching to
  an offered agent clears the Custom words as required (crates/gui/farhelm-gui/src/launcher/draft.rs:874-883). Code
  behavior is deliberate and sensible; only R-P2C21 lacks a retired-agent qualification.
- Decision: Accepted Q4 per-item recommendation (`fix spec`: A single-sentence spec clarification matches the
  intentional launcher design for both Cursor and old Grok and stops future reviews from flagging the read-only summary
  as a spec violation.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: In CONTRACT/launch-agent-options.md R-P2C21 (summary and detail), qualify the Clone/Replace with
  editing promise for retired agents: their saved Custom words are shown read-only in the saved-launch summary and
  cleared when switching to an offered agent, keeping the launch refusal and cross-agent clearing unchanged. Run
  `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-experimental-show-all-index.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main 04a8d5a6; no runtime check performed.
  crates/gui/farhelm-gui/src/launcher/view/model_field.rs stores the keyboard highlight as a raw numeric index in
  FieldList.highlighted (Option<usize>, field_list.rs:81), rather than a ModelOption identity. In New with an agent
  chosen while the async catalog read (launcher/view.rs:506-530) is still pending, model_rows(cx)
  (model_field.rs:89-100, model.rs:104-129) yields [HarnessDefault, ShowAll] (indices 0 and 1). Pressing Up sets
  highlighted = Some(1) (ShowAll). When read_catalog installs launcher.catalog = Some(catalog) (view.rs:511) and calls
  cx.notify() (whose comment on line 514 mistakenly assumes "Any explicit keyboard target still follows its row"),
  model_field.list.highlighted is never remapped. Now model_rows(cx) inserts catalog models before ShowAll, so index 1
  becomes the first catalog model. Both draw_model_rows (model_field.rs:357-360,384-386,417-427) and model_enter
  (model_field.rs:180-189, model.rs:181-187) resolve index 1 against the new list, painting the model as selected and
  applying it (closing the list, and potentially switching agents when show_all is already true) instead of toggling
  ShowAll. Not covered by R-WRWWN/R-5NHH8 (the shifted highlight persists after redraw) or FILTER.md (does not require a
  sub-second user race once shifted). Not clearly_settled because R-95K17 covers highlight-vs-typed precedence and
  R-DTNEW covers the command pane's setups/templates, not the model field specifically.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Tracking the highlighted option by identity is a small,
  self-contained fix in one file and matches both how the launcher's search pane already behaves and what the catalog
  loader's own comment assumed.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Track the Model field's explicit keyboard highlight by option identity (ModelOption) rather than
  a raw numeric index in crates/gui/farhelm-gui/src/launcher/view/model_field.rs so arriving catalog rows keep the
  highlight on ShowAll (or the chosen model) across updates and redraws; add a regression test covering Up onto ShowAll
  before the catalog reply arrives followed by catalog arrival and Enter. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-setting-list.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) for 2/2 sub-items; vendor occurrence unverified for both. 1.
  clear/l25: crates/farhelm-supervisor/src/direct_agent/transcript.rs:55 defines `MAX_KEPT_LIST = 64`. `config_options`
  and `collect_choices` in crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2833 truncate advertised config
  options and their choices to 64 entries (while wire validation in crates/farhelm-proto/src/direct_agent.rs:72 allows
  up to 512). `new_conversation_opened` (acp.rs:1405-1408) and `on_response` for `Call::SetConfig` (acp.rs:1849) project
  through `config_options(&options)` before `carried_choice` (acp.rs:2857-2875) checks whether the previously selected
  model/effort ID is offered. If the new conversation still offers that ID past index 64 under a different default,
  `carried_choice` returns `CarriedChoice::NotOffered` and emits a spurious warning (acp.rs:1098-1107). 2. clear/l26:
  Both the desktop slash menu (`option_for` at crates/gui/farhelm-gui/src/direct_agent/slash.rs:232-238) and
  `new_conversation_opened` (acp.rs:1387-1396) pick the FIRST `ConfigOption` matching `category` (`Model` or `Effort`).
  However, `carried_choice` (acp.rs:2863-2874) checks `options.clone().any(|option| option.current == value)` across ALL
  options of that category, and falls back to `options.find(...)` across all of them. If an agent advertises two options
  sharing the same category (permitted by crates/farhelm-proto/src/direct_agent.rs:637-648), a secondary option already
  at `value` suppresses restoring the primary option without warning (or a secondary option offering `value` gets
  updated instead of the primary). Neither sub-item is covered by any plan in plans/queue/ or BUGS.md, nor explicitly
  accepted by R-A6JEC/R-BWGME/R-ZE9PQ (R-ZE9PQ only describes shedding choices to fit viewer snapshots). Not
  clearly_settled because MAX_KEPT_LIST=64 is a deliberate truncation bound (transcript.rs:51-55) and repeated-category
  behavior is unspecified in R-A6JEC. No evidence that Antigravity (ACP) currently advertises >64 choices or multiple
  options per category.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Neither edge case
  has been seen from Antigravity (ACP), and the worst outcome is a wrong fallback model/effort after `/clear` (which the
  status line still shows). Discarding avoids spending a PR on speculative agent schemas, though fixing the
  repeated-category inconsistency alone is tiny if you prefer tidiness.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-gap-final-message.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6); vendor occurrence unverified. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:620-635, `on_gap` resets `self.stdout` and `self.stderr` to
  `Lines { partial: Vec::new(), skipping: true }` regardless of which pipe lost bytes. `Lines::feed`
  (runtime.rs:228-268) checks `whole_json && line.len() + head.len() <= max` and `is_whole_json_object(&line)` when a
  newline arrives while `skipping` is true, and buffers bytes into `self.partial` while `skipping && whole_json`
  (runtime.rs:263-265). However, `Lines::finish` (runtime.rs:272-276), called by `on_stream_closed` on stdout EOF
  (runtime.rs:695-697), unconditionally returns `None` whenever `self.skipping` is true
  (`(!skipping && !line.is_empty()).then_some(line)`), whereas without a prior gap `finish()` forwards a final stdout
  message lacking a trailing newline. R-2G0T3 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:375-377) says "A
  whole message that is the first line after lost output is still read", while ACP is newline-delimited JSON
  (acp.rs:1-2), so whether an EOF-terminated message without `\n` is required is not clearly settled by spec wording
  alone. No real vendor has been shown to emit a final ACP JSON-RPC reply without a trailing newline (so
  wrong-conversation resume on Restart is unestablished). Not covered_plan or covered_bug; because `Lines::finish`
  explicitly handles non-newline EOF messages on stdout outside gaps, FILTER.md 'Harm whose route is not established in
  shipped code' is unclear and does not apply per FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Because ACP
  messages are newline-delimited, no real agent is known to send a final protocol reply without a newline right after an
  output gap, making this very unlikely to matter in practice—though fixing it is also tiny (~5 lines) if you want the
  two paths to stay consistent.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-slash-stale-withdrawal.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. On a `/` draft with the agent's
  own /clear picked and then withdrawn, Enter sets self.clear_refusal = Some(PICK_GONE_TEXT)
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:1519-1535). If the user then clicks an enabled /model or /effort row
  whose category the agent does not offer, OptionRow::on_click invokes DirectAgentView::run_slash_entry
  (view.rs:1991-2004) -> entry.run(meta) returning Run::Refuse(Refusal::NoOption(..)) -> run_slash (view.rs:2024-2029),
  which sets self.refusal and returns without clearing self.clear_refusal or updating self.slash.highlighted (same for
  non-clear NOT_READY_TEXT/NOT_CONNECTED_TEXT refusals at view.rs:2045-2064). Unlike arrow navigation
  (view.rs:1827-1833), this leaves self.slash.highlighted pointing at the withdrawn agent /clear and leaves
  self.clear_refusal = Some(PICK_GONE_TEXT) pinned beside the editor, and render() (view.rs:3895-3902) cannot retire it
  because the withdrawn row is still absent. Contradicts R-51AQN (direct_agent/INTERNALS.md:316-317: "The refusal ends
  when the pick is shown again or the user edits, chooses another row or dismisses the menu"). Note: resetting
  self.slash.highlighted to None on `/` would select row 0 (Farhelm's destructive /clear), so the fix must update
  self.slash.highlighted to the clicked row (Some(slash::row_id(entry))) and clear self.clear_refusal = None. Not
  covered by any plan or filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Updating the highlight to the clicked row and clearing the
  stale warning is a tiny, self-contained fix that aligns clicking with arrow navigation under the existing slash-menu
  rule while safely avoiding falling back to Farhelm's clear command.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs (run_slash_entry), when the user clicks
  another row in the open slash menu, clear self.clear_refusal if it holds PICK_GONE_TEXT and move
  self.slash.highlighted to Some(slash::row_id(entry)) before running the entry (so a refused click never falls back to
  default highlight 0, Farhelm's /clear, on a `/` draft). Add a regression test verifying that after a withdrawn-pick
  refusal on `/`, clicking an unavailable `/model` or `/effort` clears the withdrawn-pick warning and does not highlight
  `/clear`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-mac-tunnel-click-test.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection (no live macOS run).
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs:3963-4016`
  (`cmd_with_another_modifier_opens_the_address_as_printed`) injects synthetic `MouseButton::Left` down/up with
  `Modifiers { control: true, platform: true, .. }` and asserts that Cmd+Control-click opens the URL as printed on a
  Mac. However, `vendor/gpui-pre-macos/src/window.rs:2908-2926,2945-2961` translates any Control+Left mouse down and up
  on macOS into `MouseButton::Right` with `control: false`. Because
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2665-2685` only listens for `MouseButton::Left`, a real Mac delivers
  a secondary click that leaves the link inert rather than opening it locally. `direct_agent/CONTRACT.md` R-99F5K (lines
  74, 212-213) also says "any other click opens it as printed", without qualifying primary clicks. Not covered by
  `plans/queue/link-and-tunnel-consent.md` (PR 06 handles Control changing mid-click across separate gestures, not this
  test's Cmd+Control assertion or R-99F5K wording), `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Fixing the test takes only a few lines and stops the suite
  from documenting false macOS behavior, while Farhelm's general spec-reading principle already makes "click" mean
  primary click without needing a spec edit.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs::cmd_with_another_modifier_opens_the_address_as_printed` so it tests
  realistic Mac primary modifier clicks (Cmd+Shift, Cmd+Option, Cmd+fn) opening as printed, tests a macOS-translated
  secondary click (Right button) staying inert, and covers `tunnels::is_open_gesture` rejecting `control: true` as a
  direct unit assertion instead of claiming Cmd+Control-click opens locally on a Mac. Optionally clarify "any other
  primary click" in `direct_agent/CONTRACT.md` R-99F5K if chosen. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-experimental-model-accessibility.md

- Outcome: `fix spec`.
- Assessment: Confirmed in source on main 04a8d5a6; no screen-reader runtime check performed.
  crates/gui/farhelm-gui/src/launcher/INTERNALS.md:89-90 R-JE7NV states "Model rows are not tab stops: Arrow and Enter
  reach them through the input's active descendant, and Tab leaves the field" (migrated from the legacy WebKit combobox,
  spec-lore/ledger/old-index.jsonl:1230). In current GPUI code, zero call sites in crates/gui/farhelm-gui/src/ call
  aria_active_descendant. OptionRow (components/option_row.rs:183-185) sets Role::ListBoxOption, aria_label (including "
  · Experimental"), and aria_selected(selected), inside a separate non-focusing floating popover
  (launcher/view/field_list.rs:128-149). Vendored GPUI's A11yNodeBuilder
  (vendor/gpui-pre/src/window/a11y.rs:381-385,564-576) only honors active_descendant when an ancestor of the node is
  focused, so adding the call inside the separate popover layer alone would not wire the relationship without patching
  vendored GPUI or changing how popover layers attach to the accessibility tree. Arrow/Enter navigation, Tab leaving the
  field, and each row's accessible name all work. Not clearly_settled because fixing it in code requires a non-trivial
  cross-layer GPUI/accessibility design (or vendored GPUI patch) affecting all OptionRow popovers, while R-JE7NV's
  active-descendant phrasing reflects legacy DOM mechanics.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Supporting active-descendant across a separate overlay
  layer requires patching the vendored UI toolkit and touches every floating dropdown in the app, whereas the rule's
  wording is a leftover from the old web-based launcher; documenting the limitation aligns the rule with reality without
  taking on a vendored toolkit patch right now.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: If fix spec: revise R-JE7NV in crates/gui/farhelm-gui/src/launcher/INTERNALS.md to remove the
  legacy active-descendant claim and align with R-1A6DV / R-EC8PY (non-focusing floating OptionRow list exposing
  aria_selected and accessible names while focus stays in the input), explicitly documenting the GPUI cross-layer
  active-descendant limitation as an accepted gap (citing vendor/gpui-pre's focused-ancestor constraint), and run
  python3 -B scripts/spec-for check. If fix code: patch vendored GPUI (with its patch file per vendor/README.md) and the
  layer/OptionRow plumbing so a focused field can designate an active descendant in its floating popover, and verify the
  resulting accessibility tree on arrow navigation. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-launch-settings-description.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (`04a8d5a68`). `CONTRACT/session-status-row.md` `R-SEM24` (lines 28-29, 235-236) and
  `R-X68AF` (lines 53-54, 330-331) say the agent mark, permission hovers, and details-bar command field name the model,
  effort, and mode "Farhelm applied at launch" / "that Farhelm applied through the agent's protocol at launch". In the
  GUI, `crates/gui/farhelm-gui/src/permission.rs:49-61` (`ProtocolSettings::of`) reads only the requested launch
  `selection` from `SessionLaunch::Agent`, and `crates/gui/farhelm-gui/src/session_list/row_marks.rs:226` ("Set through
  the agent's protocol: model ...") and `crates/gui/farhelm-gui/src/session_pane/details.rs:507` ("Set through the
  agent's protocol, not this command: model ...") present those requested choices as set. However, in
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:921-943`, if the agent does not offer the requested model or effort
  (or refuses it), Farhelm emits a warning ("the agent does not offer {what} ...; it keeps its own") and continues to
  `Ready` per `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-ZE9PQ` (lines 591-592). (Note: Guarded
  permission mode DOES fail the run if not applied per `R-3CZP5`, so the inaccuracy is specifically for model and
  effort.) Not covered by queued plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`. Note `TODO.md` "Plan decisions
  to revisit" has an unrelated entry about `/model` and `/effort` slash changes not updating these launch hovers; this
  finding is about launch-time fallback before any slash command.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Changing the spec and two hover phrases from
  "applied"/"Set" to "requested" is tiny, truthful, and avoids adding new protocol/storage state just to echo what the
  live status line already displays.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Reword `CONTRACT/session-status-row.md` (`R-SEM24` and `R-X68AF`) and the corresponding GUI hover
  text in `crates/gui/farhelm-gui/src/session_list/row_marks.rs` and
  `crates/gui/farhelm-gui/src/session_pane/details.rs` so they describe the stored launch choices as
  requested/configured at launch (e.g., "Requested through the agent's protocol" / "Launch settings sent through the
  agent's protocol") rather than promising they were applied, and update the associated unit tests. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-completion-undo.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection (including pinned gpui-base 0.9.1 source); no runtime
  execution. In crates/gui/farhelm-gui/src/direct_agent/view.rs:2124 (complete_slash) and view.rs:2033 (run_slash
  Run::Fill), completion calls state.set_text_at_end(...). crates/gui/farhelm-gui/src/components/text_input.rs:433-464
  calls state.set_value(...) unconditionally. In gpui-base 0.9.1 (src/input/base/state.rs:1281-1303),
  InputState::set_value unconditionally calls self.undo_manager.clear() at line 1301, erasing all prior undo history
  even when the replacement text is identical to the current text (e.g. typing `/clear` and pressing Tab). gpui-base
  0.9.1 offers InputState::replace_all (state.rs:1314-1326) which preserves undo history (though it emits Change, so an
  undo-preserving completion helper in text_input.rs must suppress or distinguish programmatic Change events to preserve
  R-51AQN's rule that completion is not a user edit). R-51AQN (direct_agent/INTERNALS.md:307-309) specifies completion
  and caret placement without mentioning undo. Not covered by any plan or filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: If a user replaces a longer draft with a slash prefix,
  presses Tab, and then hits Undo to get their earlier text back, losing the entire undo history is surprising;
  preserving it (including short-circuiting identical text) is a small, localized improvement in the text-input
  wrapper.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add an undo-preserving text replacement path on TextInputState (short-circuiting identical text
  while still moving the caret to the end, and preserving undo history without firing a spurious user-edit
  TextInputEvent::Changed when completion modifies text) and use it for slash completion (complete_slash and Run::Fill).
  Add a regression test verifying Cmd+Z/Ctrl+Z works after Tab completion (both when text is unchanged and when Tab
  expands a prefix) while keeping R-51AQN's rule that completion never reopens a dismissed menu as a user edit. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-replay-startup-notices.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:1010-1025, when `session/load` begins (`Rehydrate::Begin`),
  `current_run_checkout_notices(&carried)` are pushed to the oldest end (front) of the replacement `self.transcript`,
  and replayed history messages are appended after them (`acp.rs:2017-2033` -> `runtime.rs:1077`). When `session/load`
  finishes (`Rehydrate::Done`), `self.set_aside` is dropped, and `opened()` may then fail Guarded setup (transitioning
  to `Phase::Failed`). When any viewer attaches or reattaches, `transcript::snapshot`
  (crates/farhelm-supervisor/src/direct_agent/transcript.rs:404-450) iterates `transcript.events().rev()` (newest first)
  up to `DIRECT_AGENT_MAX_OUTPUT_MESSAGE - SNAPSHOT_SLACK` (~1 MiB) or `DIRECT_AGENT_MAX_SNAPSHOT_EVENTS` (4096) —
  smaller than `Transcript`'s 2 MiB / 8192-event retention (and a replay over 2 MiB also trims the front of `Transcript`
  itself). Thus a long replay pushes the current run's `NoticeKind::CheckoutPrep` notices out of the snapshot during
  `Starting` and `Failed` phases. Existing test `a_load_keeps_the_runs_own_checkout_notices_ahead_of_its_replay`
  (runtime/tests.rs:698-798) only replays one message and checks `transcript_events()` rather than `snapshot()`. Note on
  practical scope: under R-TNJT3 (CONTRACT/checkouts.md:902), Restart after a completed checkout skips cloning and the
  post-clone hook, so the `CheckoutPrep` notices on a Restart come from pre-handshake startup stderr (login shell /
  `agy acp` startup output, R-8SQ2T), and the setup failure error notice itself is emitted at the newest end of the
  transcript so it stays visible. Governing rules: R-20EX4 (CONTRACT/checkouts.md:677-680) and R-A6JEC
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:405-407) require current-run notices to stay while starting
  and on failure including during replay, while R-VVYHG and R-ZE9PQ bound the transcript and snapshot without explicitly
  accepting omission of current startup notices. Not clearly_settled because preserving a bounded prefix of startup
  notices in Starting/Failed snapshots (and potentially across 2 MiB transcript trims) requires choosing a budget/policy
  and may clarify R-ZE9PQ. Not covered_plan or covered_filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Because Restart skips checkout cloning and hooks, the
  notices that can be pushed out are only pre-handshake stderr lines, while the actual setup failure message sits at the
  end of the transcript and remains visible. Still, pinning a small bounded prefix of startup notices in Starting/Failed
  snapshots is straightforward if you want the rule to hold strictly for long conversations.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/transcript.rs (`snapshot`) and `runtime.rs` (if
  protecting against 2 MiB transcript trim during load), reserve a bounded prefix for the current run's
  `NoticeKind::CheckoutPrep` notices ahead of the newest-suffix replayed history while the phase is `Starting` or
  `Failed`, keeping the snapshot within R-7KWMV / R-ZE9PQ bounds. Add a regression test in `runtime/tests.rs` verifying
  that `snapshot()` retains current-run startup notices after a >1 MiB `session/load` replay and a subsequent Guarded
  setup failure. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-experimental-slot-tooltip.md

- Outcome: `fix code`.
- Assessment: Confirmed (2 of 2 sub-items still hold on main 04a8d5a6; 0 fixed or covered). In
  crates/gui/farhelm-gui/src/launcher/view/search.rs:1068-1144, each typed search result row is given a position-based
  ID format!("launcher-search-option-{index}"), contradicting crates/gui/farhelm-gui/INTERNALS.md:180-185 R-SAMRN
  ("Element ids are (component, domain id) pairs. Ids from indices go wrong: the same id with a different state type
  panics, and an index id follows the position, not the thing"). Two confirmed effects follow when a background
  catalog/template push removes the template at slot index and shifts another template into that slot while the pointer
  stays still: (1) badge22: OptionRow (components/option_row.rs:213, components/mod.rs:386-410) keys TooltipOwner by
  that slot ID, so GPUI keeps the same TooltipOwner entity and hover_listener_state
  (vendor/gpui-pre/src/elements/div.rs:3228-3258); layers::help_drawn (layers/tooltip.rs:568-600, implementing R-KYSGE)
  preserves a waiting or showing tooltip for the same owner, leaving the removed experimental template's tooltip over
  its ordinary replacement (or vice versa) until the pointer moves away. (2) badge23: GPUI stores pending_mouse_down
  under the element's global ID (vendor/gpui-pre/src/elements/div.rs:3178-3225); if a template is removed and the list
  redraws between mouse-down and mouse-up while the pointer stays in that slot, release fires the replacement row's
  on_click closure (capturing SearchChoice::new(replacement)), so take_drawn_search_row (view/search.rs:366-379) sees
  the replacement exists and applies it to the draft (clearing the query) instead of refusing the vanished choice per
  CONTRACT/launcher-composer.md R-WHFSN. Note: existing tests rely on launcher-search-option-{index} debug selectors
  (e.g., goldens/launcher.rs, view_tests.rs, environment_*_tests.rs), so test selectors must remain distinct or be
  updated, and fixing badge23 also requires deciding whether mid-click removal silently cancels the press (via
  choice-keyed ID alone) or preserves the pressed choice to show R-WHFSN's stale-choice banner. Source-verified only; no
  runtime observation.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Keying search rows by choice identity fixes both the stale
  Experimental tooltip and the wrong-row click transfer in one clean change that aligns with the app's own rule against
  position-based element identifiers.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Key launcher search OptionRow element and tooltip-owner identity by stable choice identity
  (rather than slot index) in crates/gui/farhelm-gui/src/launcher/view/search.rs per R-SAMRN, while preserving or
  cleanly updating test selector lookups (launcher-search-option-*) used by existing tests. Decide and test whether
  removing a row between mouse-down and mouse-up silently drops the press or reports R-WHFSN's stale-choice refusal, and
  add regression tests for both a template removal under a stationary pointer (clearing/updating the Experimental
  tooltip) and a template removal between press and release (never applying the replacement). If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-setting-fallback.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6) for 2/2 sub-items; vendor occurrence of non-error fallback replies
  is unverified. 1. clear/l30: When `session/new` omits `configOptions` (acp.rs:1405-1408,1424-1434),
  `new_conversation_opened` queues `StartupStep::Carry { setting, value, unknown: true }` and `next_startup_step` sends
  `session/set_config_option` (`Call::SetConfig { option_id, value, startup: true }`, acp.rs:1089-1097,1140-1157). In
  `on_response` (acp.rs:1837-1880), an `Ok(result)` carrying `Some(options)` calls
  `self.reported_config_options(config_options(&options))`, emits `SessionMetaUpdated`, and advances to
  `next_startup_step` without checking whether `option_id` actually took `value` (or even offers it). If the agent
  silently fell back in a non-error reply, no warning is emitted despite R-BWGME
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:532-533: "a model or effort the new conversation does not
  offer is a warning, leaving the agent's own"). 2. slash/l44: For a user-initiated `/model` or `/effort` command
  (`view.rs:2040-2104` -> `acp.rs:2351-2365`, `startup: false`), `view.rs` clears the draft on dispatch, and
  `acp.rs:1844-1876` shares the same `Call::SetConfig` response handler: it warns only on JSON-RPC `Err`, silently
  accepting a non-error `Ok` reply whose `configOptions` explicitly report `option_id` still at its previous value. The
  status line updates to the reported value with no explanation that the requested change was not applied (R-QHC43,
  CONTRACT/global.md R-0GZCQ). Not covered_plan (none of the queued plans touch `Call::SetConfig` response validation)
  and not clearly_settled (handling concurrent/superseding in-flight `SetConfig` requests and distinguishing
  partial/omitted metadata from explicit refusal is a small design choice, and whether any real agent returns `Ok`
  instead of an RPC error on a rejected setting is unverified).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Checking the returned setting value in the single shared
  reply handler is a small, self-contained fix (~15–20 lines plus tests) that closes both `/clear` and manual
  `/model`/`/effort` silent fallbacks cleanly, though discarding is also reasonable if you expect agents to report
  rejections as protocol errors.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/acp.rs (`on_response` for `Call::SetConfig`), when
  an `Ok` reply includes `configOptions` and no later `Call::SetConfig` for the same `option_id` is still in flight,
  check whether the returned option reflects the requested `value`; if the returned `configOptions` explicitly show a
  different active value (or no longer offer `value`), emit a `NoticeKind::Warning` (distinguishing carried-setting
  fallback during `/clear` per R-BWGME from a manual `/model`/`/effort` mismatch per R-0GZCQ/R-QHC43) while keeping the
  agent's actual reported metadata. Add unit tests in `acp/tests.rs` covering both carried clear fallback and manual
  setting mismatch (plus a superseded-request test so an earlier superseded change does not falsely warn). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-interrupt-wait-contract.md

- Outcome: `fix spec`.
- Assessment: Confirmed in specs and code on main (04a8d5a6). CONTRACT/direct-agents.md R-ATSYP (lines 36-40,163-164)
  defers "when such a prompt still waits" for mid-turn agents to CONTRACT/harness-antigravity.md R-7SXR6. R-7SXR6 (lines
  67-68,227-231) states only the pending-permission wait ("While a permission request is pending, a prompt waits as for
  any agent") and omits that a prompt also waits after the user cancels/interrupts the open turn—even though R-7SXR6's
  own `enforced_by` list (line 235) cites `prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent`. Meanwhile,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-S4ME6 (lines 225-228,675-677) explicitly requires "Nothing
  goes after a cancel was sent on the turn either: the turn must end as cancelled when the agent says so, not as
  finished under a newer prompt; held prompts go when it has",
  crates/farhelm-supervisor/src/direct_agent/acp.rs:1620-1628 enforces `!turn.cancel_sent`, and
  website/src/content/docs/docs/using/work-in-a-session.mdx:241-243 already documents this wait to users. Not
  covered_plan: plans/queue/queued-prompt-delivery.md PR 01 updates R-ATSYP for stale Escape retractions, not R-7SXR6
  for post-cancel waits. Spec-only omission -> needs_decision (clearly_settled applies only to fix code with no spec
  change).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Adding one sentence to the Antigravity product rule is a
  tiny spec-only clarification that removes an internal contradiction between the product spec and the test it already
  cites.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the head of
  the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update R-7SXR6 in CONTRACT/harness-antigravity.md (detail section, and summary plural 'exceptions
  in detail' if appropriate) to state that after a cancel/interrupt is sent on the open turn, a follow-up prompt also
  waits until that cancelled turn finishes, matching R-S4ME6 and the already-cited test
  `prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent`. Run `python3 -B scripts/spec-for check`. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-checkout-hook-output.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `CONTRACT/checkouts.md` `R-20EX4` (lines 676-679) states: "their output
  reaches the session's surface as notices before the agent takes over the pipes. The notices show while the agent
  starts and stay when a stage or the agent's own setup fails, since they then say what went wrong".
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-8SQ2T` (lines 275-276) likewise promises stderr lines show
  as checkout-preparation notices while starting. However, in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:89, 608-615`, `Core::on_stderr_line` caps startup notices at
  `STARTUP_STDERR_NOTICES = 40` nonblank lines and silently stops emitting `NoticeKind::CheckoutPrep` notices past line
  40 (with no omission indicator). Lines past 40 still feed `self.stderr_tail`, which is excerpted (at most 500 bytes)
  into the session list's `Error` status string (`runtime.rs:1290-1297`), but `on_exited` (`runtime.rs:648-684`) never
  emits the trailing stderr excerpt to the transcript. Thus, when a managed checkout's post-clone hook outputs more than
  40 lines before failing, the transcript keeps only the first 40 progress lines and omits the failure message itself.
  Not covered by queued plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`. Not `clearly_settled` because
  `STARTUP_STDERR_NOTICES = 40` is a deliberate bound in code and there are multiple reasonable solutions (emitting an
  omission notice + trailing excerpt on startup failure, switching to a bounded rolling tail of notices, documenting the
  40-line cap in `R-20EX4`/`R-8SQ2T`, or discarding).
- Decision: Accepted Q2 per-item recommendation (`fix code`: The supervisor already keeps the trailing error lines in
  memory for the session list's error excerpt; appending an omission note and that tail to the transcript on startup
  failure is a small change that makes the transcript actually show why the hook failed.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: When a direct-agent run fails or ends before opening after hitting `STARTUP_STDERR_NOTICES` (40
  lines) in `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, emit an omission notice and the bounded trailing
  stderr lines (`stderr_tail`) into the transcript so the failure reason appears on the session surface as `R-20EX4`
  promises (without removing the bounded startup notice cap). Add a regression test for a verbose (>40 line) failing
  startup/post-clone output. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

## trailing-ready-scroll-position.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (`04a8d5a68`). In `crates/farhelm-supervisor/src/direct_agent/acp.rs:2108-2130`, a
  replayed completed `Read` (or `Search`/`Fetch`/`Think`) during `session/load` emits `ToolCallStarted` (open by
  default) immediately followed by `ToolCallFinished` (which folds it), and when load finishes with no remaining setup
  steps, `PhaseChanged { phase: Ready }` can arrive in the same GUI delivery batch (`view.rs:1060-1097`). In
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:539-580` (`update_tool`), even when the completed read is the
  newest item appended _since the last draw_ (`watched == false`), folding it yields `folded != 0`, and line 577
  (`if folded != 0 || (watched && rows_before != rows_after)`) unconditionally clears `self.since_draw = None`. When
  `PhaseChanged { Ready }` then hides startup notices above a scrolled-up reader (`transcript.rs:373-374`),
  `self.left(shown)` becomes a no-op and `view.rs:3545-3554` falls back to trim-only compensation (zero shift), so
  surviving rows jump upward by the height of the hidden startup notices.
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-Q76YA` (lines 195-207) explicitly accepts the same
  scroll-jump consequence for a `session/load` tool update in the same frame as `Ready`, but its wording assumes that
  takes "a call that is not the newest item" (`watched == true`). Thus it is NOT strictly `covered_spec`, and does not
  match `review_feedback_queue/FILTER.md`'s "Rare, self-correcting glitches" because the displaced scroll position does
  not self-correct on refresh. Needs maintainer decision: either widen `R-Q76YA`'s accepted gap by half a sentence to
  include a newly appended read finishing in that same frame, fix line 577 in `transcript.rs` not to clear `since_draw`
  for an item added since the last draw, or discard.
- Decision: Accepted Q2 per-item recommendation (`fix spec`: The scroll rule already explicitly accepts this exact
  one-time scroll jump for other same-frame conversation-load updates; noting the newly appended read case in that same
  sentence avoids extra tracking state for a tiny single-frame glitch.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Update `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-Q76YA` so its existing accepted
  gap for a same-frame `session/load` + `Ready` scroll jump also notes a newly appended read finishing and folding in
  that frame (or, if `fix code` is chosen, preserve `since_draw` in `transcript.rs:577` when `folded != 0` happens on an
  item appended after `mark_drawn` and add a regression test). Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cursor-clone-replacement.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/agent_requests.rs:4235-4238, ordinary
  `agent clone` calls crate::sessions::mode_from_source(&source, "the user can start a copy with Clone or Replace with,
  which choose a launch"), which crates/farhelm-helm/src/sessions.rs:2382-2392,2404-2417 formats into
  `"Cursor is no longer offered. Instead, the user can start a copy with Clone or Replace with, which choose a launch."`
  (and the same for legacy and old Grok sessions). Contrast this with environment clone right below at
  agent_requests.rs:4684-4687, which already passes `"the user can start a copy with Clone, which chooses a launch"`.
  CONTRACT/sessions-lifecycle.md R-33S1Z says Clone leaves the source untouched, whereas R-FZD2N says Replace with
  creates then deletes the source. No automatic deletion occurs because Replace with requires a separate user action and
  explicit source-deletion confirmation (R-2PHC8). Existing assertions in agent_requests.rs and
  agent_listing_real_stack.rs:786 expect "Replace with" in that refusal string and would need updating if changed.
- Decision: Accepted Q4 per-item recommendation (`fix code`: It is a one-line fix that removes an inaccuracy already
  fixed in the sibling environment-clone refusal right below it and avoids agents recommending a destructive action when
  asked to copy a session.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity
  gate.
- Completion criteria: In crates/farhelm-helm/src/agent_requests.rs:4235-4238, update the ordinary `agent clone` refusal
  remedy so it no longer describes Replace with as starting a copy—either recommend Clone alone (matching environment
  clone at :4684-4687) or explicitly state that Clone makes a copy while Replace with replaces and deletes the original.
  Update the matching refusal assertions in crates/farhelm-helm/src/agent_requests.rs and
  crates/farhelm/tests/e2e/agent_listing_real_stack.rs. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-cursor-repair-permissions.md

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/templates/editor/rows.rs:439-445, switching a
  template's agent in the Templates editor updates only fields.agent and fields.custom_agent, leaving an explicit
  fields.permissions = Some(Some(LaunchPermission::Yolo)) intact because Codex/Claude offer YOLO
  (templates/fields.rs:301-310,389-402). Likewise, in crates/farhelm-helm/src/agent_requests.rs:3992-4010,
  `merge_template_fields` keeps existing.permissions when `--permissions` is omitted (required by
  CONTRACT/agent-cli-launch.md R-FVC4K and R-WVMVV, and shown on the approval card). Applying that repaired template
  later sets explicit YOLO (templates/apply.rs:618-629), which after a successful user launch becomes the helm-wide
  remembered permission under CONTRACT/launch-agent-options.md R-RMC2Y. The ambiguity is in
  CONTRACT/launch-agent-options.md:81,381-385 R-8RFZD ("Replacing a harness clears incompatible choices and a permission
  equal to the previous harness's default"), which does not explicitly limit itself to launcher drafts even though
  crates/farhelm-proto/src/launch/CONTRACT.md:278-285 R-05AM3 scopes that boundary to the launcher and
  CONTRACT/templates.md R-BKGDB / templates/INTERNALS.md R-1V9GY treat editor fields as explicit wire fields shown to
  the user before Save. Explicit YOLO stays visible in the editor and approval card, requires Save/approval, and still
  hits the host's YOLO confirmation gate (R-NDFEJ).
- Decision: Accepted Q4 per-item recommendation (`fix spec`: The Templates editor deliberately treats every row as an
  explicit stored setting that stays visible until you remove or change it (never silently mutating other rows on agent
  switch), and agent template edits must preserve omitted fields by design. Clarifying the rule as launcher-only matches
  how both surfaces actually work.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: If fixing spec: in CONTRACT/launch-agent-options.md R-8RFZD (summary and detail), clarify that
  clearing a permission equal to the previous harness's default applies to switching agents in a launcher draft
  (matching R-05AM3), whereas the Templates editor keeps explicit saved fields visible until the user changes or removes
  them and `agent template edit` preserves unspecified fields (R-FVC4K, R-WVMVV). Run
  `python3 -B scripts/spec-for check`. If fixing code instead: in crates/gui/farhelm-gui/src/templates/editor/rows.rs,
  clear or reset an explicit permission equal to the previous harness's default when switching agents in the Templates
  editor, and add a regression test. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-empty-settings.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2833,
  config_options() produces a ConfigOption with choices: Vec::new() when currentValue is valid and options is empty or
  every choice ID is filtered by wire_id. crates/farhelm-proto/src/direct_agent.rs:637-647,860-865 validates
  choices.len() <= DIRECT_AGENT_MAX_LIST and accepts empty choices. In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:233-238,440-443,496-508, option_for() returns Some(option) regardless
  of whether option.choices is empty. Consequently: (1) picking /model or /effort from the menu or pressing Enter on
  bare /model or /effort returns Run::Fill("/model "), after which DirectAgentView::run_slash (view.rs:2032-2038) calls
  follow_slash(false) (view.rs:1976-1987), which sees entries().is_empty() and silently closes the menu with no refusal;
  (2) typing /model <value> hits Refusal::NoChoice (slash.rs:424-431), displaying "This agent offers no model called
  <value>. Type /model to see its choices." even though /model cannot show any choices. Actual vendor frequency of
  empty-choices options is unverified. Relates to CONTRACT/global.md R-0GZCQ, CONTRACT/direct-agents.md R-QHC43, and
  direct_agent/INTERNALS.md R-51AQN.
- Decision: Accepted Q2 per-item recommendation (`fix code`: It is a small, localized fix that removes a silent no-op
  and directly contradictory error text for valid metadata Farhelm already accepts.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/slash.rs (Entry::run, typed, and Refusal), handle an
  advertised ConfigOption whose choices list is empty so that selecting or submitting bare /model or /effort refuses
  with a clear note explaining that the agent offers no choices for that setting instead of silently closing the menu,
  and submitting a value omits the impossible "Type /<cmd> to see its choices." retry hint. Add regression tests in
  crates/gui/farhelm-gui/src/direct_agent/tests.rs covering ready sessions with an advertised setting that has zero
  choices for both bare/menu selection and typed-value submission. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cursor-standalone-repair.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/agent_requests.rs:3521-3529, refusing a retired
  agent in a template write says:
  `"{agent} is no longer offered. Choose another --agent for an Agent template. For a command, omit --agent on create or remove the saved agent type in the Templates dialog."`
  Removing only the agent type in the Templates dialog (crates/gui/farhelm-gui/src/templates/fields.rs:168-171) lets the
  template save because CONTRACT/templates.md R-1EEKC and crates/farhelm-helm/src/launches/CONTRACT.md R-MDN9D defer
  assembled-launch placeholder checks to launch (so partial stacked templates can still save). However, a formerly
  standalone Cursor or old Grok command template still carries `{farhelm_args}` (required by
  CONTRACT/session-creation.md R-4Y697) and possibly a resume command (R-2XND9), both of which
  crates/farhelm-proto/src/session_launch.rs:220-243 refuses at launch when no agent type is declared (with clear
  field-specific messages). Applies to retired old Grok command templates too. Not covered by FILTER.md (deterministic
  CLI refusal).
- Decision: Accepted Q4 per-item recommendation (`fix code`: Adding one short phrase to the refusal text saves a
  frustrating two-step repair loop for both Cursor and old Grok command templates at essentially zero cost.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-helm/src/agent_requests.rs:3524-3528, extend the retired-agent template refusal
  hint to note that if a command template will run on its own without a declared agent type, you should also remove
  `{farhelm_args}` and any resume command (preserving partial templates meant for stacking). Update any affected
  refusal-text tests. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-close-busy.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection (timing of zero-frame vs mid-display erasure not
  measured at runtime). In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:481-495`, `Tunnels::close` sets
  `self.closing = true` and starts a close batch on `OpKey::tunnels(&self.session)`. The tunnel list only disables close
  buttons (`tunnels.rs:1086,1103`), leaving link gestures active in both terminals and direct-agent transcripts
  (`direct_agent/links.rs:768-772`, `terminal/attached.rs:2659-2664`). A Cmd-click during the close hits `Tunnels::open`
  -> `send_open` -> `start` (`tunnels.rs:446-463`), where `operations.start` returns `Err(NotStarted::Busy(_))` and line
  460 writes `self.failures = vec![BUSY]`. When the close batch finishes (`tunnels.rs:504-510`), `close_next`
  unconditionally executes `self.failures = failures;` (empty on success, or containing an earlier close error),
  overwriting the busy refusal. Contradicts `CONTRACT/open-url-and-tunnels.md` R-14Z7Z, `CONTRACT/helm-connection.md`
  R-97RYH, and `CONTRACT/global.md` R-0GZCQ. Not covered by `plans/queue/link-and-tunnel-consent.md` or `BUGS.md`. Not
  marked `covered_filter` under "Rare, self-correcting glitches and imprecise diagnostics" because the independent check
  (DR30) noted the window spans the full close batch (including multi-tunnel `Close all`) and an already-visible notice
  can vanish mid-view, and `review_feedback_queue/FILTER.md` states that unclear matches do not match.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The fix is only a few lines in one file, cleanly satisfies
  the rule that tunnel failures stay visible until dismissed, and avoids confusing silent no-ops during a multi-tunnel
  Close all.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent a finishing tunnel close batch in
  `crates/gui/farhelm-gui/src/terminal/tunnels.rs::close_next` from discarding a busy refusal recorded while the close
  was in flight (e.g., keep busy/open refusals separate from the batch's accumulated close failures, or append rather
  than replacing `self.failures` when a later busy notice was recorded). Add a regression test verifying that a
  Cmd-click refused as busy during a pending close keeps its refusal notice visible after the close succeeds until
  dismissed or a newer tunnel action starts. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-approval-replay-caption.md

- Outcome: `fix code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/transcript.rs:272-298,456-472,499-509 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:457,1956-1968,2342-2345. On Restart with session/resume (R-TK73X),
  the supervisor carries the prior transcript separated by RESTART_SEPARATOR while starting a fresh AcpDriver whose
  next_permission resets to 0, so both runs assign request_id "p0" and option_id "o0". When the bounded snapshot
  (crates/farhelm-supervisor/src/direct_agent/transcript.rs:435-449) trims the prior run's PermissionRequested("p0")
  while retaining its PermissionResolved("p0", Selected { option_id: "o0" }), and the new run's "p0" is pending on
  reattach, GUI Transcript::rebuild() seeds self.seen_asks from snapshot.pending_permissions at lines 272-275 before
  replaying snapshot.transcript at lines 284-286 (whereas plan, meta, held, turn, and asks are applied after replay at
  lines 288-297), and RESTART_SEPARATOR at lines 504-509 does not clear seen_asks. Replaying the earlier
  PermissionResolved therefore looks up the new pending "p0" and renders an Item::Permission row above the Restart
  separator with the new question's title and option label. Does not affect live approval dispatch or
  plans/queue/permission-request-integrity.md PR 09 (which scopes live tool-detail lookup, not historical
  PermissionResolved labels). R-F20D9 requires one record line per answered permission request without prescribing
  fallback text when the original request was trimmed.
- Decision: Accepted Q2 per-item recommendation (`fix code`: The fix is tiny and directly matches how the rest of
  snapshot replay already installs current-run state only after replaying history, preventing confusing false history
  lines without any wire or spec change.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/transcript.rs, clear seen_asks at RESTART_SEPARATOR
  and seed seen_asks from snapshot.pending_permissions only after replaying snapshot.transcript (so live resolutions of
  trimmed current-run requests still resolve their labels without relabelling prior-run resolutions). Add a regression
  test for a snapshot containing a clipped prior-run PermissionResolved("p0", "o0"), a RESTART_SEPARATOR, and a pending
  current-run PermissionRequest("p0") with different title/option labels. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-discard-covered.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6), including after commit bcc99b7af (#5301, `acp-attachment-limit`).
  In crates/gui/farhelm-gui/src/direct_agent/view.rs:3754-3797,4003-4020, the transcript scroller has no bottom
  clearance, and `strip` (`self.attachments.read(cx).strip(cx)`) is drawn as an
  `.absolute().right_0().bottom_0().max_w(relative(0.8))` opaque overlay
  (crates/gui/farhelm-gui/src/terminal/attachments.rs:283-328) directly over the bottom-right corner of the transcript
  container, with no dismiss control on upload failures. Local `/clear` discard counts (`self.discard`) are rendered in
  `prompt_area` below the transcript container (view.rs:3889-3891,3912-3918) and are therefore protected from `strip`
  (verified by `clear_counts_and_an_uncertain_send_stay_visible_beside_an_upload_failure` at
  direct_agent/tests.rs:5027-5067, which attaches an empty snapshot). However, host-side discard warnings ("Discarded N
  queued prompt(s) at the agent (M attachment(s))..." from acp.rs:582-594,1274-1282) are emitted as
  `DirectAgentOutput::Notice` inside the transcript itself. When a long transcript is NOT replaced (e.g., `/clear`
  discards prompts queued at the agent while a turn or another clear is in progress, or `session/new` fails) and an
  upload failure persists in `strip`, that host discard warning is the bottom row of the transcript, directly beneath
  the opaque bottom-right overlay—and scrolling up only moves that last row down out of the viewport, so the obscured
  right 80% (attachment counts and reason the conversation stayed open) cannot be scrolled into view until more output
  arrives or another upload clears the strip. Note: `attachments.rs:286-290` explains the overlay exists for PTY
  terminals so adding a line does not resize/reflow the terminal grid—a constraint that does not apply to a direct-agent
  transcript. Governing rules: R-QHC43 (CONTRACT/direct-agents.md:232-233) and R-F20D9
  (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:242-243: "Report discard counts separately from warnings about
  uploads and uncertain sends"). Not covered_plan (queued-prompt-delivery.md PR 04 covers refusal vs unsent notes beside
  the editor, not the upload strip over the transcript), not covered_filter (reachable in ordinary long sessions, cannot
  be scrolled into view), and not clearly_settled (multiple reasonable UI fixes: adding bottom clearance to the
  direct-agent scroller when `strip` is shown vs placing the direct-agent upload strip outside the transcript overlay).
- Decision: Accepted Q2 per-item recommendation (`fix code`: The overlay only exists to avoid resizing a PTY terminal
  grid, which does not apply to the direct-agent transcript; giving the direct-agent surface non-overlapping upload
  status (or bottom scroll clearance) is a small, clean fix that prevents unreadable bottom lines during upload errors.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Ensure host-side `/clear` discard notices at the bottom of a long direct-agent transcript cannot
  be covered by the upload status strip in crates/gui/farhelm-gui/src/direct_agent/view.rs (either by rendering the
  direct-agent upload strip in flow outside the transcript scroller, or by reserving matching bottom clearance inside
  the transcript scroller while the strip is visible). Add a real-layout regression test in
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs` with a long transcript, a trailing host discard warning, and a
  persistent upload failure verifying their bounds do not overlap. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-gap-test.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). Production code in
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:230-241 properly filters out cut post-gap fragments using
  `is_whole_json_object(&line)` so they never reach `driver.on_line`. However, the enforcing test cited by R-2G0T3
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:375-377,391), `a_whole_message_right_after_a_gap_is_kept` at
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1765-1805, asserts in its docstring that "The rest of a
  line the gap did cut must still never reach the driver" but only asserts
  `cut.status().conversation.as_deref() == Some("s1")` after feeding the cut fragment and `Some("s2")` after the
  subsequent valid answer. If `runtime.rs:238` stopped filtering and forwarded the cut fragment to `AcpDriver::on_line`
  (acp.rs:2194-2213), `acp.rs` would fail JSON parsing, emit a noise warning notice, leave the conversation at `s1`, and
  still switch to `s2` on the next answer—so the test would still pass. Pure test-coverage gap; production code already
  obeys R-2G0T3, so not clearly_settled; no filter covers test gaps.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The test is explicitly cited as enforcing post-gap message
  handling and its docstring already promises to test that cut fragments never reach the driver; adding a 2-line
  assertion closes the hole cleanly (though discarding is also fine if you don't want a test-only PR).) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In `a_whole_message_right_after_a_gap_is_kept`
  (crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs), drain `cut.take_fresh()` right after feeding the cut
  fragment (before feeding the valid `s2` reply) and assert that no warning/noise notice was emitted, proving the cut
  fragment was dropped before reaching the driver. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-clear-unlisted-effort.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). `acp/tests.rs:3195-3237`
  (`a_carried_setting_matches_choice_ids_only`) explicitly tests and supports an agent advertising a `ConfigOption`
  whose `currentValue` (`"high"`) is not listed in its `options` array (`["hi", "lo"]`); `config_options`
  (acp.rs:2774-2807) and wire validation (crates/farhelm-proto/src/direct_agent.rs:638-647) retain that state. If the
  user then runs a SECOND `/clear` and the agent's `session/new` reply omits `configOptions`
  (`result.config_options == None`): - `new_conversation_opened` (acp.rs:1387-1408,1424-1434) keeps the old
  `meta.config_options` (where `option.current == "high"`, `choices == [hi, lo]`) and queues
  `StartupStep::Carry { setting: Effort, value: "high", unknown: true }`. - `next_startup_step` calls
  `carried_choice(&self.state.meta, ConfigCategory::Effort, "high", true)` (acp.rs:1093,2857-2875). - Because
  `unknown == true`, `carried_choice` skips the `if !unknown && ...` branch and runs
  `options.find(|option| option.choices.iter().any(|choice| choice.id == value))` against the OLD options' `choices`
  list. Since `"high"` was only in `option.current` and not in `option.choices`, it returns `CarriedChoice::NotOffered`.
  - `acp.rs:1098-1107` then skips sending `session/set_config_option` and emits a false warning:
    `"the new conversation does not offer effort high; it keeps the agent's own"`—even though the new conversation
    reported no options at all. Governing rules: R-A6JEC
    (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:425-430) and R-BWGME:532-533. Not clearly_settled because
    there are two implementation shapes (matching `option.current == value` in `carried_choice` when `unknown == true`
    without changing checkpoint format v2, vs carrying `option_id` in `StartupStep::Carry` which would touch frozen
    format v2 under R-AE47K) and it is a narrow edge case the maintainer may choose to discard. Not covered_plan or
    covered_filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Fixing this in the setting lookup is a tiny (~3-line)
  change that requires no checkpoint format change and eliminates a clear logic bug and misleading warning, though
  discarding is also reasonable given the unusual sequence of agent replies required.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/acp.rs (`carried_choice`), when `unknown` is true
  (the new conversation reported no `configOptions` yet so `meta.config_options` holds the previous conversation's
  options), match an option of the category if `option.current == value` as well as if `value` appears in
  `option.choices`, without changing the frozen checkpoint format 2 (`StartupStep::Carry`, R-AE47K). Extend the test
  coverage in `acp/tests.rs` (alongside `a_carried_setting_matches_choice_ids_only`) to run a second `/clear` whose
  `session/new` omits `configOptions` and verify `session/set_config_option` is sent with no false warning. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-conflicting-guarded-mode.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6); vendor occurrence of a conflicting mode ID/name is unverified. In
  crates/farhelm-supervisor/src/direct_agent/antigravity.rs:84,105-116: - `is_guarded_mode(mode_id)` checks ONLY
  `mode_id` against `["auto", "default"]` (case-insensitive). - `is_unrestricted_mode(mode)` checks
  `format!("{} {}", mode.id, mode.name)` for `["yolo", "bypass", "skip", "dangerous"]`. If an agent advertises a mode
  with ID `"auto"` or `"default"` whose name contains one of those unrestricted words (e.g.
  `{ id: "auto", name: "Bypass permissions" }`):
  1. `mode_changed` (acp.rs:1203-1211) sees `is_unrestricted_mode(mode) == true` and latches `self.state.yolo = true`.
  2. During a Guarded `/clear`, both `next_startup_step` (acp.rs:1061-1070) and `clear_cut_short` (acp.rs:1485-1494)
     check `self.current_mode_is_unrestricted()` -> `true`, and call `self.guard_not_applied(...)`
     (acp.rs:1019-1040). 3. `guard_not_applied` immediately checks `if self.current_mode_is_guarded() { return false; }`
     (acp.rs:1020-1022), which returns `true` by ID alone, vetoing the failure and releasing held prompts into the new
     conversation on the very same mode report that just latched YOLO! Also `guarded_mode(&modes)`
     (antigravity.rs:96-103) picks `"auto"`/`"default"` without excluding modes that `is_unrestricted_mode` flags. Not
     covered_plan: plans/queue/agent-launch-and-mode.md PR 03 (`trailing-direct-agent-mode-update-bypasses-guarded.md`)
     fixes checking Guarded across startup/clear updates, not the `is_guarded_mode` vs `is_unrestricted_mode`
     contradiction in `antigravity.rs`. Not clearly_settled: R-3CZP5
     (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:482-496) names `auto`/`default` as Guarded without
     specifying precedence when a mode's name contradicts its ID, so fail-closed vs ID-precedence is a small design
     choice. Bucket remains `other` (`could_be_highest: false`) per review_feedback_queue/AGENTS.md: actual unguarded
     execution requires a real agent both advertising an `auto`/`default` mode named like YOLO/bypass and skipping
     approvals in it, which has no evidence in shipped code or vendor observations.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Making the Guarded check refuse any mode that the adapter
  itself classifies as unrestricted is a tiny, fail-closed consistency fix (~5 lines plus a test) that eliminates an
  obvious self-contradiction in the safety check, even though no vendor is currently known to send such a mode.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Resolve the `is_guarded_mode` vs `is_unrestricted_mode` contradiction in
  crates/farhelm-supervisor/src/direct_agent/antigravity.rs and `acp.rs` so a listed mode classified as unrestricted is
  never selected by `guarded_mode` or accepted by `current_mode_is_guarded` (fail closed when ID and name conflict),
  keeping live clear setup and gap-recovery branches consistent. Add a unit test in `acp/tests.rs` (alongside
  `a_guarded_clear_that_turns_unrestricted_during_setup_fails_the_run`) covering both normal completion and gap recovery
  with a conflicting mode ID/name. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-replay-marker-comment.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6). crates/farhelm-proto/src/lib.rs:4714-4719
  (`ControlMsg::ReplayComplete`) states: "Consumers must not branch anything but PRESENTATION on this message: it drives
  exactly one transition — a terminal's catch-up phase ending — and no session, lifecycle, or other client behavior may
  key off it (PLAN_M5.md's scope explicitly rules this out)." That same marker is used by direct-agent streams
  (crates/farhelm-proto/src/direct_agent.rs:112), and the desktop direct-agent surface sets `self.live = true` on
  `StreamEvent::ReplayComplete` (crates/gui/farhelm-gui/src/direct_agent/view.rs:1089,1269) — with an idle fallback
  (R-48NJ4) — and gates prompt dispatch, permission answers, interrupts, and slash commands on `self.is_live()`
  (view.rs:1413,1643,1659,1708,2057,2181). `a_ready_reattach_sends_the_queue_once_its_replay_ends`
  (crates/gui/farhelm-gui/src/direct_agent/tests.rs:6888-6920), cited by R-89Q4W and R-A70GF, explicitly requires
  waiting for `replay_complete()` after a `Ready` snapshot before sending queued prompts. This is a stale code-comment
  discrepancy only (the comment predates direct-agent streams); production behavior matches R-89Q4W
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:12-15) and R-48NJ4
  (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:131-138). Not clearly_settled (no behavioral violation, optional
  doc-comment cleanup) and not covered_plan or covered_filter.
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; It is a pure
  internal doc-comment mismatch with no user-visible impact; discarding avoids a standalone comment-only PR, though
  updating the comment is also trivial if you want the protocol docs strictly accurate for future readers.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-slash-label-handling.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/gui/farhelm-gui/src/direct_agent/slash.rs:212-230,
  Entry::Agent { name, description } and Entry::Choice { option_id, id, name, .. } store plain String values copied from
  farhelm_proto::direct_agent::SessionMeta, and only wrap them in HostText::from_host(...) during rendering in
  slash::row() (slash.rs:770-808). Similarly, DirectAgentView::current_mode and current_setting (view.rs:3322-3346) read
  raw String fields from self.transcript.meta() (proto SessionMeta stored in Transcript) and wrap them in
  HostText::from_host(...) at status-line render time. All existing display paths in slash.rs and view.rs do escape and
  isolate through HostText/HostSentence (and escaped() for Tab completion), so there is no current unescaped-display
  vulnerability. However, this departs from crates/gui/farhelm-gui/src/components/CONTRACT.md R-7KPFS ("Host-supplied
  text is its own type (HostText) from the moment the GUI decodes it.") and the guidance in
  crates/gui/farhelm-gui/src/host_text.rs:75-81,95-100 ("Call this where the GUI first reads a host-authored field (a
  session title, a host name, a model name, an error message relayed from a supervisor), not later at drawing time.").
- Decision: Accepted Q2 per-item recommendation (`fix code`: Wrapping the slash row fields at construction is a very
  small change in one file that brings the new menu projection in line with the desktop app's host-text type discipline
  and prevents future regressions.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Wrap agent-supplied display fields on slash::Entry (name and description in Entry::Agent; id and
  name in Entry::Choice) in HostText at construction in crates/gui/farhelm-gui/src/direct_agent/slash.rs (using
  HostText::raw() explicitly where raw values are needed for matching, row IDs, or dispatch, and reusing HostText in
  slash::row()), aligning Entry with R-7KPFS and R-3K9DF. (Optionally extend to a GUI-side HostText projection of
  SessionMeta if the maintainer prefers covering view.rs status lookups too.) Add/update unit checks covering the typed
  projection alongside existing escaping tests. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file
  and its index entry.
- Execution: pending.

## trailing-repeated-hover.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  `crates/gui/farhelm-gui/src/direct_agent/links.rs:134-148`, `Hover` identifies a link by `(row, link, target)`,
  whereas `Disclosure` (`links.rs:169-182`) stores only `link: LinkTarget` and `hint: Option<HostSentence>`, omitting
  `row` and `link` ordinal. Unlike `LinkTarget::File(LinkRange::Span { row, range, path })`, `LinkTarget::Web(String)`
  carries only the URL string. Consequently, in `place_disclosure` (`links.rs:346-375`), `current` evaluates
  `wanted.as_ref().map(|(link, _, hint)| (link, hint.as_ref())) == Some((&shown.link, shown.hint.as_ref()))`. When the
  pointer moves directly between two occurrences of the same remote loopback URL without an intervening empty-hover
  frame: (1) the disclosure keeps the first copy's anchor position (`shown.at`); and (2) if the first copy's disclosure
  was dismissed without a press (e.g., Escape reaching `focus.rs` while focus is outside the empty prompt editor,
  setting `shown.dismissed = true`), the second copy inherits `dismissed == true`, shows no preview, and clicking it is
  refused as `Hidden::NotVisible` (`links.rs:645-655,757-763`). By contrast, `terminal/attached.rs:2938-2958` keys
  `TerminalLink` by cell ranges and `dismissed_at` by grid cell. Relates to `direct_agent/INTERNALS.md` R-NFHM0 (line
  445: "A hover is the row, the link's number in the row and what it does") and `direct_agent/CONTRACT.md` R-99F5K. Not
  covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or `review_feedback_queue/FILTER.md` (DR34 noted
  moving between adjacent links needs no race).
- Decision: Accepted Q3 per-item recommendation (`fix code`: File links and terminal tabs already key disclosures to the
  exact link occurrence; adding the row and link index to web disclosures is a tiny, clean fix that eliminates an
  awkward stale-dismissal refusal.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Key `Disclosure` in `crates/gui/farhelm-gui/src/direct_agent/links.rs` by the hovered occurrence
  `(row, link)` in addition to `target` and `hint` (matching `Hover::same_link` and `FileLinks`), so moving directly
  between two identical remote loopback links repositions the disclosure at the new copy and clears any prior Escape
  dismissal. Add regression tests for moving directly between adjacent identical remote loopback links both with and
  without prior dismissal. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-key-hints.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/gui/farhelm-gui/src/direct_agent/view.rs:3264-3301,
  DirectAgentView::status_line_element() emits fallback key hints ("Enter sends · Shift+Enter new line · Esc cancels the
  turn" during a turn, or "Enter sends · Shift+Enter new line" when idle) whenever mode, model, effort, and local queue
  are all empty and the surface is not closed. It does not check whether the slash menu is open and drawn
  (self.slash_shown_open(window, cx)). Similarly, the prompt editor's HoverHelp tooltip at view.rs:3102-3104
  unconditionally says "Type a prompt for the agent: Enter sends it, Shift+Enter starts a new line". An unguarded launch
  with no advertised modes or config options can reach ready
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:893-925,1059-1074), and the menu still offers built-ins (/clear,
  /model, /effort) even with empty metadata (slash.rs:250-258) or while starting. While the menu is open, Enter runs the
  highlighted row (view.rs:1508-1512) and Escape closes the menu without cancelling the turn (R-QHC43, R-51AQN). R-P8XKC
  (direct_agent/CONTRACT.md:171-183) mentions "The hint under the editor says Enter sends, which holds either way"
  (referring to immediate send vs queueing) and describes the alternate Enter meanings, but neither requires nor exempts
  keeping the prompt hint while the slash menu is open.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Switching the fallback hint while the menu is open is a
  tiny change and avoids telling the user that Escape cancels a turn or Enter sends a prompt when those keys actually
  close the menu or run a built-in command.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update DirectAgentView::status_line_element
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:3264-3301) so that when the fallback key hint is shown while the
  slash-command menu is open and drawn (slash_shown_open), it shows hints matching the open menu's keys (e.g., Enter
  runs the highlighted command/choice, Tab completes, Esc closes the menu) instead of claiming Enter sends and Esc
  cancels the turn. Add regression tests in crates/gui/farhelm-gui/src/direct_agent/tests.rs covering both idle and
  active turns with empty advertised metadata while the menu is open and after it closes. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-startup-completed-upload.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:2152-2165,2175-2179,3075-3077,3130 and
  crates/gui/farhelm-gui/src/terminal/attachments.rs:770-797. DirectAgentView::offer() admits files while starting
  (self.closed() is None). If setup fails, the agent exits, or the protocol session is lost before the upload finishes,
  composer() returns None at line 3075 (hiding chip_list() at line 3130). When the upload then succeeds,
  Attachments::finished() clears self.running (hiding the progress strip) and emits Uploaded with no strip line, and
  DirectAgentView::uploaded() adds the chip and persists it via keep_draft() without checking self.closed() or calling
  Attachments::not_typed(). Neither a chip nor a completion notice is drawn while the closed surface remains open, even
  though the file landed on the host and remains attached to the session's kept draft for a future restart.
  CONTRACT/attachments.md R-FSQB0 states "the chip appears when it completes" and R-EDBS2 states "an attachment must
  never disappear silently"; GUI INTERNALS.md R-1S9PD explicitly covers refusing new offers on a closed surface (noting
  in view.rs:2171-2172 that chips are gone so nobody could see or remove them), but does not specify what happens to an
  already-admitted upload completing after closure. Not covered by plans/queue/prompt-history-drafts.md PR 04 (which
  only prevents a late upload during a history walk from overwriting the underlying draft text).
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Attachments should not silently vanish when an upload
  finishes right after startup fails or the agent exits, and picking between a landed-path notice and showing removable
  chips on a closed surface belongs in the attachment rule alongside the code fix.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Specify in crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-1S9PD) what happens when an
  already-admitted upload completes after the direct-agent surface closes (either showing a completion notice with the
  host path and whether it remains on the draft, or keeping removable chips visible beside the closed line), implement
  that behavior in crates/gui/farhelm-gui/src/direct_agent/view.rs, and add a regression test with a drop before setup
  failure and upload completion afterward. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-cursor-bulk-refusal.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/bulk.rs:554-555,1215-1227, bulk
  Restart/Replace evaluates the environment state (`deleting_reason` or `ENVIRONMENT_FROZEN`: "not started, its
  environment is suspended, stopped or changing. Resume it, then try again.") before checking `target.how`. When a
  stopped Cursor, old Grok, or legacy session (`Err(CannotStart::NeedsEdit(reason))` from replace.rs:273-279) sits in a
  suspended/stopped/changing environment and is marked alongside an eligible row, the batch reports
  `ENVIRONMENT_FROZEN`, telling the user to resume and try again even though bulk Restart/Replace will still refuse that
  row with `NeedsEdit` after resuming (whereas Replace with is already available to prepare a new launch for a resumable
  environment). Not covered by plans/queue/safe-session-replacement.md PR 04 (`trailing-bulk-held-back-replace.md`),
  which keeps displayed environment exclusions across a reconnect rather than changing the wording when a `NeedsEdit`
  row is in a frozen environment. CONTRACT/session-list.md R-QJK5S requires noting the frozen environment state, and
  CONTRACT/harness-cursor.md R-HPYP7 requires Replace with for Cursor. Not covered by FILTER.md (deterministic UI
  state).
- Decision: Accepted Q4 per-item recommendation (`fix code`: A small, self-contained message tweak avoids sending users
  on a wasted resume-and-retry round trip for Cursor, old Grok, and legacy sessions in suspended environments.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/session_list/bulk.rs:1215-1227, when a row in bulk Restart/Replace
  has both a frozen (suspended, stopped, or changing) environment and `CannotStart::NeedsEdit(reason)`, keep the
  environment-state explanation required by R-QJK5S and direct the user to Replace with instead of advising "Resume it,
  then try again." Leave deleting-environment precedence intact, and add a regression test in bulk_start_tests.rs
  covering a Cursor row in a suspended environment marked alongside an eligible row. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-thought-after-restart.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed in
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs:122-125,194,257-298,401-410,504-509,819-855 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:459. FoldKey::Thought { turn: Option<u64>, ordinal: usize } and
  Transcript::thoughts do not separate runs across Restart, while AcpState::new() restarts turn numbering at 1
  (next_turn: 1) and RESTART_SEPARATOR resets turn/last_turn without distinguishing runs. When a resumed run carries a
  prior run's turn 1 with one thought (ordinal 0), the new run's turn 1 thoughts receive ordinals 1, 2, etc. Opening the
  new run's first thought stores FoldKey::Thought { turn: Some(1), ordinal: 1 } => true. Once the earlier run's turn 1
  ages out of the bounded snapshot (crates/farhelm-supervisor/src/direct_agent/transcript.rs:435-449) and the desktop
  reconnects, rebuild() assigns the new run's turn 1 thoughts ordinals 0 and 1, collapsing the first thought and opening
  the second. R-W4Y0S (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:160-165) currently states thoughts are keyed
  by "a thought's turn and place" while promising "a snapshot's rebuild carries it over, so the defaults never undo a
  choice." Fixing requires choosing a run-stable key (e.g., including TurnStarted's started_at_ms alongside turn and
  ordinal, which avoids a wire change, vs. carrying a run ID) and updating R-W4Y0S accordingly.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Using the turn's existing start timestamp alongside
  turn number and ordinal is a small, wire-compatible fix that keeps the promise that reconnects never undo a user's
  fold choice, and only needs a brief update to the internal fold rule.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Update FoldKey::Thought and turn tracking in
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs so thought fold keys distinguish runs stably even after earlier
  runs and the Restart separator age out of a snapshot (for example by pairing turn number with TurnStarted's
  started_at_ms, or an equivalent run-stable key), update R-W4Y0S in
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md to describe the key, and add a regression test rebuilding from a
  suffix snapshot after a Restart with repeated turn numbers. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## trailing-ready-after-closure.md

- Outcome: `fix code`.
- Assessment: Confirmed in
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:529-531,687-702,797-800,1055-1058,1326-1333 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:893-921,1060-1073. In Core::on_stream_closed(Stream::Stdout), line
  693 sets self.stdout_closed = true — making self.ended() return true so Core::on_input() immediately refuses every
  input with "the agent is no longer running" (lines 798-800) — before flushing an unterminated final stdout line at
  lines 695-696. If that final line completes startup with no further step or launch prompt, the driver transitions to
  DriverPhase::Ready while self.error remains None during the 5-second CLOSED_OUTPUT_GRACE_MS window (R-8SQ2T), so
  direct_agent_phase() returns DirectAgentPhase::Ready and publishes PhaseChanged { Ready }. The desktop app then shows
  green ready and sends its oldest locally queued prompt, which the supervisor immediately refuses (leaving it showing
  sending… under R-A70GF's accepted gap until Exited or the 5-second grace expires and closes the pane, dropping the
  queue and naming that first prompt). Whether any installed ACP agent emits an unterminated final opening JSON-RPC line
  before closing stdout is unverified. R-0STE1 states ready shows "once it takes prompts", while R-8SQ2T and R-ZE9PQ
  keep an already-ready session in Ready during the 5-second grace.
- Decision: Accepted Q2 per-item recommendation (`fix code`: A tiny guard in the supervisor prevents falsely flashing
  Ready and releasing a queued prompt into an immediate refusal while preserving the five-second grace for sessions that
  had already opened normally.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/runtime.rs, prevent a run that has not yet become
  Ready from announcing DirectAgentPhase::Ready once self.stdout_closed is already true (keeping an already-Ready run's
  5-second grace behavior under R-8SQ2T/R-ZE9PQ intact). Add a runtime unit test feeding a final unterminated opening
  response at Stdout StreamClosed while the process stays alive through the grace period, verifying no Ready phase
  change is published. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-cursor-hidden-template-prompt.md

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6), affecting both Cursor and retired Grok (old). In
  crates/gui/farhelm-gui/src/launcher/view.rs:2098-2118, while a retired harness is selected (e.g., Clone or Replace
  with of a Cursor or old Grok session), the launcher renders a read-only summary and returns early before drawing the
  Initial prompt box, escaped invisible-formatting notice, or Clear button (:2133-2180). Applying a prompt-only template
  (sets fields.prompt without fields.agent) calls farhelm_proto::launcher::apply_template
  (crates/farhelm-proto/src/launcher.rs:1003-1021), which checks only `harness.supports_initial_prompt(false)`—still
  `true` for Cursor and Grok (crates/farhelm-proto/src/launch.rs:351-368)—and therefore accepts and installs the prompt
  into draft.prompt (crates/gui/farhelm-gui/src/templates/apply.rs:233-238), even though launcher/request.rs:542-549
  treats prompt as inactive for retired harnesses and templates/fields.rs:201-214 marks Field::Prompt unoffered for
  retired harnesses. Then focusing a supported replacement agent chip and pressing Enter runs `choose(index)` (retaining
  draft.prompt) and `on_enter` (`launcher.press`) synchronously in one key event
  (crates/gui/farhelm-gui/src/components/radio_group.rs:583-593, launcher/view/choices.rs:385-391,466-482), sending
  `active_prompt()` on the newly selected agent with no intervening frame ever showing the prompt or R-C4JRZ's escaped
  read-only warning for invisible formatting. Not covered by plans/queue/visible-control-actions.md PR 05
  (`trailing-replace-before-repair-shown.md`, which preserves deliberate Enter on a choice button under R-YPHS5) or
  FILTER.md. Could plausibly be raised to `highest` only if bypassing R-C4JRZ's invisible-formatting disclosure before
  sending a prompt to an agent is judged a security concern; left in `other` because the user must deliberately apply a
  saved template and press Enter on a replacement chip, and YOLO/Guarded gates still apply.
- Decision: Accepted Q4 per-item recommendation (`fix code`: Refusing an initial prompt when the resulting selected
  agent is retired is a small, clean fix that aligns template application with the launcher's own prompt-support checks,
  protects both Cursor and old Grok clones, and ensures an initial prompt (including invisible formatting) is never sent
  unseen.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-proto/src/launcher.rs (`apply_template`), refuse `fields.prompt` atomically
  naming "initial prompt" when the resulting selected harness is retired (`harness.is_retired()`), matching R-94924,
  `active_prompt()`, and `Field::Prompt.offered()` (while still allowing a template that switches to a live agent in the
  same template to set a prompt). Add regression tests in crates/farhelm-proto/src/launcher.rs and
  crates/gui/farhelm-gui/src/templates/apply_tests.rs covering prompt-only template application onto a retired
  Cursor/old-Grok Clone draft alongside a template that both replaces the retired agent and supplies a prompt. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-clear-mode-comment.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:2543-2546,
  the doc comment on `AcpDriver::after_supervisor_restart` still states: "A later switch latches it again only once the
  agent's modes are known: a dropped meta leaves none listed, and only a session/new, load or resume reply lists them,
  so that run cannot latch again." That last clause ("so that run cannot latch again") is now false because `/clear`
  sends `session/new` within the same running agent process, and `new_conversation_opened` (acp.rs:1402-1404) restores
  `self.state.meta.modes` from `result.modes`, allowing a subsequent `current_mode_update` (`acp.rs:2064-2072` ->
  `mode_changed`, `acp.rs:1203-1211`) to latch YOLO again. Note that R-3CZP5
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:478-480) already has the accurate wording ("a checkpoint whose
  meta this build cannot read leaves none until the agent's next session/new, load or resume reply lists them"). Pure
  stale code comment; production behavior already matches R-3CZP5, so not clearly_settled; not covered_plan or
  covered_filter.
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; It is a pure
  two-line stale internal comment with no runtime bug and the module spec is already accurate; discarding avoids
  spending a PR on a trivial comment edit, though fixing it is also tiny.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-tunnel-consent-save.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) as a real spec-vs-spec conflict and code behavior. In
  `crates/gui/farhelm-gui/src/terminal/tunnels.rs:414-421` (`Tunnels::open`) and `745-752` (`ask_consent_about` for
  Settings and approval cards), the "Allow tunnels from remote sessions?" dialog uses `prompt::ask`
  (`prompt.rs:1462-1498`, `Action::Once`), which closes the dialog immediately on Allow before `save_consent`
  (`PUT /api/preferences` with `{"tunnel_consent": true}`, `tunnels.rs:677-710`) settles. If the preferences save fails
  (helm store error or `NotStarted::Busy`), `allow_then_open` (`tunnels.rs:713-720`) reports the error to `Tunnels::say`
  (shown in the tunnel notice over the terminal/transcript) rather than inside the dialog, with no in-dialog retry.
  Contract conflict: (1) `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` R-GYPW2 (lines 359-363) requires that "An
  answer whose action can fail keeps its question open, every answer frozen, until the action reports how it went:
  success closes the question as any answer does, and failure shows the reason inside it and arms the answers again"
  (with R-VMEW7 focus rules and R-X70QV `ask_fallible` + `keeps_focus_on_empty_click`), and `CONTRACT/global.md` R-0GZCQ
  states "a dialog never closes as though a failed operation succeeded"; (2) however,
  `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` R-CJBKS (lines 109-115) explicitly states "The warning's Allow
  closes it before the consent save comes back", and `crates/gui/farhelm-gui/src/terminal/attached/tests.rs:6506-6530`
  (`a_second_allow_while_consent_is_still_saving_says_so`) pins that close-before-save flow—without justifying an
  exception to R-GYPW2 or R-0GZCQ. Not covered by `plans/queue/link-and-tunnel-consent.md` (its "Must honor" lists
  R-CJBKS unchanged), `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: The app already has a standard fallible-dialog
  mechanism built for exactly this kind of preference-saving confirmation (like the YOLO and host-removal dialogs);
  using it here resolves the spec conflict, gives in-dialog retry on failure, and naturally prevents overlapping
  warnings while a save is in flight.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: If `fix spec+code`: convert the shared tunnel consent dialog
  (`terminal/tunnels.rs::consent_question`, `open`, `ask_consent_about`) to a fallible centered prompt
  (`keeps_focus_on_empty_click` + `prompt::ask_fallible`) so it stays open with frozen answers while
  `PUT /api/preferences` is in flight, shows save failures inside the dialog with retry (per R-GYPW2, R-VMEW7, R-X70QV),
  closes on save success (leaving any subsequent tunnel-open failure to the session's tunnel notice per R-14Z7Z),
  updates `approvals/INTERNALS.md` R-CJBKS and the busy-consent test accordingly, and adds regression coverage for a
  failed consent save and retry on the transcript path. If `fix spec`: document the deliberate close-before-save
  exception and its rationale in `prompt/CONTRACT.md` R-GYPW2 and `approvals/INTERNALS.md` R-CJBKS, noting where each
  caller surfaces a failed consent save. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

## trailing-slash-empty-name.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:2828-2831,
  collect_choices sets ConfigChoice.name via option.get("name").and_then(Value::as_str).unwrap_or(value), which defaults
  only a missing or non-string name to the ID, preserving "" or whitespace-only strings.
  crates/farhelm-proto/src/direct_agent.rs:643-646,835-843 only checks max byte length on choice names. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:3333-3346, DirectAgentView::current_setting falls back to
  option.current only when no choice matches option.current; when a choice matches, it unconditionally returns
  HostText::from_host(choice.name.as_str()). Since farhelm_proto::text::escaped("") == "" (and spaces stay spaces),
  status_line_element (view.rs:3264-3283) renders "model " or "effort " followed by blank text both visually and in its
  accessible name, even though the slash menu (slash.rs:790-798) still displays the choice's ID in parentheses. (Note:
  current_mode at view.rs:3322-3329 has the same pattern if a mode's name is blank.) Relates to
  CONTRACT/direct-agents.md R-QHC43 ("the status line shows the active model and effort alongside the mode when
  advertised") and direct_agent/CONTRACT.md R-67S0N. Actual vendor emission of blank choice names is unverified.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Falling back to the active choice's identifier when the
  display label is blank is a few lines of code and ensures the status line always shows the active setting instead of a
  dangling label.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs (current_setting, and optionally current_mode
  for consistency), when a matched choice's escaped display text is empty or whitespace-only (checking after escaping so
  visible escaped control/invisible characters still display as themselves), fall back to
  HostText::from_host(option.current.as_str()), preserving R-67S0N escaping. Add a regression test in
  crates/gui/farhelm-gui/src/direct_agent/tests.rs checking both the rendered status line text and its accessible name
  when the active model or effort choice has a short ID and an empty or space-only name. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-caret-scroll.md

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) and pinned gpui-base 0.9.1. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:2124, complete_slash calls TextInputState::set_text_at_end
  (crates/gui/farhelm-gui/src/components/text_input.rs:448-464), which calls set_text -> TextareaState::set_value
  (gpui-base-0.9.1/src/input/base/state.rs:1297-1302,1412-1420), resetting scroll to (0, 0) while scroll_size and
  input_bounds still hold the previous short draft's layout. It then immediately calls set_selected_range(end..end)
  (state.rs:3613-3617) -> move_to -> scroll_to -> scroll_to_with_padding (state.rs:3076-3168), which clamps
  scroll_offset.y to (-self.scroll_size.height + self.input_bounds.size.height).min(0) == 0 and stores
  deferred_scroll_offset = Some((0, 0)). On the next prepaint
  (gpui-base-0.9.1/src/input/base/element.rs:981-1015,1057-1059,3737-3745), layout_cursors computes the correct offset
  to reveal the caret for the new wrapped layout, but element.rs:1057-1059 overwrites it with the stale
  deferred_scroll_offset ((0, 0)) and then saves last_selected_range = Some(selected_range) and clears
  deferred_scroll_offset, leaving subsequent frames with selection_changed == false and the caret scrolled out of view.
  Trigger requires the completed command/ID (up to 256 raw bytes per farhelm-proto/src/direct_agent.rs:822, longer when
  escaped) to wrap past the composer's row cap (up to 12 rows, or fewer in a short pane via fit_composer at
  view.rs:3171-3178). Relates to direct_agent/INTERNALS.md R-51AQN ("plain Tab completes the highlighted row with the
  caret after it"). No runtime execution was performed.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Triggering this
  requires a single slash command name or choice ID long enough to wrap past all visible rows of the editor, the bug
  lives inside an unvendored third-party text input library whose deferred scroll field is private, and the very next
  keystroke reveals the caret anyway.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

## trailing-slash-tab-setting.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6).
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2768 and
  crates/farhelm-proto/src/direct_agent.rs:648-654,818-832 admit agent command names containing spaces (e.g. "model
  pro"). When the user selects that Entry::Agent row and presses Tab: (1) Entry::completion (slash.rs:459-467) checks
  Builtin::named(name) which is None for "model pro", so it inserts "/model pro "; (2) complete_slash
  (view.rs:2124-2137) records self.slash.highlighted = Some("direct-agent-slash-command-model pro") and calls
  follow_slash(false); (3) slash::query("/model pro ") (slash.rs:186-198) splits on the first space into ("model",
  "pro") and returns Query::Choices { command: Model, filter: "pro" }; (4) if "pro" matches an offered model choice,
  slash::entries returns non-empty Choice rows, so follow_slash keeps the menu open showing model choices, while
  slash_shown (view.rs:1949-1954) finds no row matching the stored agent row ID, leaving highlighted = None; (5)
  pressing Enter hits DirectAgentView::submit (view.rs:1508-1538) with selected = None, falls through to
  slash::typed("/model pro ", meta) -> Run::SetConfig, and the guard at view.rs:1519-1535 protects only Builtin::Clear,
  so DirectAgentInput::SetConfigOption is sent instead of a prompt. Partial overlap with unlanded plan
  plans/queue/slash-command-selection.md PR 01 (trailing-slash-tab-clear.md): PR 01 updates R-51AQN to keep a completed
  agent command's identity across Tab and Enter until edited or another row is explicitly chosen, which may prevent the
  wrong SetConfig dispatch if implemented generally, but PR 01's R-P8XKC wording and tests target only closed-menu
  trailing-whitespace "/clear " and do not cover slash::query flipping the open menu into Query::Choices with no
  highlight for "/model <choice>" or "/effort <choice>". Actual vendor use of such multiword command names is
  unverified.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Because a queued plan is already adding completion identity
  tracking for a closely related Tab-then-Enter bug, covering multiword model/effort collisions alongside or right after
  it is straightforward and keeps Tab-then-Enter consistent with clicking the row.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Build on (or coordinate with) plans/queue/slash-command-selection.md PR 01 so that Tab-completing
  an Entry::Agent command whose name starts with "model " or "effort " (matching a built-in value command and choice)
  preserves its completed agent-command identity across Tab and Enter until edited or another row is explicitly chosen,
  does not leave a spurious Query::Choices menu open with no highlighted row, and sends the same prompt on Tab then
  Enter as clicking that row does. Add a regression test in crates/gui/farhelm-gui/src/direct_agent/tests.rs comparing
  Tab+Enter against clicking a multiword agent command colliding with /model <choice> or /effort <choice> under
  unchanged metadata. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## trailing-slash-old-setting-note.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). When a ready agent does not yet advertise an effort or model
  ConfigOption, running /effort or /model sets self.refusal = Some(refusal.sentence(NOTE_ID)) in
  DirectAgentView::run_slash (crates/gui/farhelm-gui/src/direct_agent/view.rs:2024-2029), storing only a formatted
  HostSentence ("This agent offers no effort setting, so /effort has nothing to change.") at view.rs:651. When the agent
  later sends config_option_update -> DirectAgentOutput::SessionMetaUpdated
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2081), DirectAgentView::output (view.rs:1155-1175) updates
  self.transcript's metadata but retires self.refusal only when it equals note(NOT_READY_TEXT) (and view.rs:1273 retires
  NOT_CONNECTED_TEXT on reconnect). Neither closing/dismissing the slash menu (slash.rs:643-650), editing the draft
  (composer_changed, view.rs:1909-1918), nor drilling down into /effort (Run::Fill, view.rs:2032-2038) clears
  self.refusal. Consequently, status_line_element (view.rs:3264-3283,3333-3346) shows the newly advertised value (e.g.,
  "effort high") at the same time local_rows() (view.rs:3430-3443) continues displaying "This agent offers no effort
  setting, so /effort has nothing to change." Relates to CONTRACT/global.md R-0GZCQ and CONTRACT/direct-agents.md
  R-QHC43.
- Decision: Accepted Q2 per-item recommendation (`fix code`: The view already retires stale "still starting" and "not
  connected" warnings for the exact same reason—so they don't contradict the live status beside them—and doing the same
  for a newly advertised setting is a tiny, self-contained fix.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: Track the reason/kind of command refusals stored in DirectAgentView::refusal
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:651) — or match the specific Refusal variant — so that when
  SessionMetaUpdated (or a snapshot) advertises the previously missing setting category (or when Run::Fill drills into
  it), the stale NoOption refusal (and any resolved NoChoice refusal, if desired) is cleared while unrelated warnings
  remain intact. Add a regression test in crates/gui/farhelm-gui/src/direct_agent/tests.rs checking that after a
  missing-setting refusal, advertising that setting retires the refusal note with the menu dismissed and the transcript
  at the bottom, without clearing other warnings. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## trailing-clear-identical-agent-row.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2768, available_commands_update accepts an
  agent-advertised command named "clear" with arbitrary description (clamped to 1 KiB). In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:128-134,253-270,762-826, entries() lists
  Entry::Builtin(Builtin::Clear) followed by Entry::Agent { name: "clear", description }. Both rows are formatted
  identically as "/<name> — <description>" with no origin label or badge, and both pass words.accessible_name() to
  OptionRow::new(..., label, ...) -> .aria_label(label) (components/option_row.rs:184). HostSentence escapes/isolates
  host text but adds no origin tag to plain ASCII words. Thus an agent advertising /clear with description "Discard
  queued prompts and start a new conversation if idle" produces two rows with identical visible text and identical
  accessible names (only order and hover tooltip differ), while Entry::Builtin(Clear) discards waiting prompts and keeps
  editor attachment chips (view.rs:2069-2098) and Entry::Agent { name: "clear" } submits "/clear" as a prompt carrying
  the editor's attached files while leaving queued prompts intact (slash.rs:444, view.rs:2001). R-QHC43
  (CONTRACT/direct-agents.md), R-51AQN (gui direct_agent/INTERNALS.md), R-569FE and R-BN9KY (CONTRACT/global.md) treat
  agent output as untrusted, but no rule currently specifies an origin prefix/label. Not covered by
  plans/queue/slash-command-selection.md, BUGS.md, or FILTER.md. No evidence shipped Antigravity advertises such a
  colliding description. Runtime/GUI execution not run.
- Decision: Keep agent-advertised ACP slash commands in the menu, distinguish Farhelm built-ins from agent-advertised
  commands with both a clear visual mark (Farhelm's mark vs. the session's harness mark) and brief self-explanatory text
  in the menu (section headers plus truncation-safe origin pills and screen-reader origin prefixes), and guarantee
  deterministic precedence so Farhelm's built-in command always ranks first and wins when typing a duplicate name such
  as `/clear` and pressing Enter. Mockup shared at https://snippets.scode.org/s/farhelm-acp-slash-origin-mockup/. The
  maintainer requires an actual-complexity gate.
- Completion criteria: Update R-QHC43 (`CONTRACT/direct-agents.md`) and R-51AQN
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) to specify both (1) visible and accessible origin distinction
  between Farhelm built-ins and agent-advertised commands (using Farhelm's mark vs. the harness mark via the exhaustive
  harness UI map, quiet section headers, and truncation-safe origin labels/aria prefixes) and (2) deterministic built-in
  precedence so duplicate names (such as `/clear`) always list Farhelm's built-in first and run it on plain `/clear` +
  Enter (menu open or closed). Implement in `crates/gui/farhelm-gui/src/direct_agent/slash.rs` with tests covering
  identical spoofed descriptions, 460 px truncation, accessible labels, and deterministic `/clear` + Enter precedence.
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.
