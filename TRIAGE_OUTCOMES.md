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
