# TODO

A running list of things the maintainer wants fixed or built. This is intent, not history: an entry is REMOVED in the
same PR that addresses it, so the file only ever describes what is still wanted. It is not a roadmap and carries no
priorities unless an entry says so itself.

Sixteen buckets, assigned by the maintainer: "definite simplification" is complexity the maintainer has decided to
remove — the decision is made, only the work remains; "planned" holds accepted work to implement later and suppresses
duplicate review triage within each item's stated scope; "plan decisions to revisit" holds the calls made while a plan
ran or landed, often on the maintainer's behalf when a plan blocked, each recording the alternative; "immediate" is what
should be planned right away, ahead of everything in "near term", and the todo planning flow selects its entries by
default; "plan follow-ups" holds the entries that came out of plans (follow-ups asked for in review, leftovers from
reports and landing notes), kept apart from the rest of the work; "near term" is what should be picked up next after
those; "linux support" holds Linux desktop app installation, packaging, and Linux-specific feature work; "tensorlake"
holds Tensorlake sandbox work, split into "v1" (the first non-experimental release) and "v2" (later); "mid term" is
wanted after the near-term work, sooner than "maybe later"; "doc todo" holds documentation work; "tricky bugs" retains
unresolved bug reports and their investigation findings; "deflake" gathers test and harness reliability work, including
CI execution and restoring gates; "broken tests" records tests that fail deterministically, with the failure and the
evidence that it predates any in-flight work; "code cleanup" holds structural code smells from a whole-codebase
assessment, grouped by kind with a suggested order; "maybe later" is wanted but not soon, and may never happen;
"unbucketized" is everything not yet sorted, which carries no implication either way. Within a bucket, no order unless
the bucket explicitly says so.

Known product fixes stay in their product bucket. "Difficult deflake" retains unresolved failures and their
investigation evidence within "Deflake"; that placement does not establish that the cause is test-only. Move a diagnosed
product fix out of "Deflake" rather than changing user-visible behavior as a test correction.

## Definite simplification

## Planned

## Plan decisions to revisit

- **Revisit accepting that of two quick Wayland pastes into an agent's prompt box the earlier one may land.** On
  2026-12-15 the landing monitor answered the `direct-agent-surface-and-composer` plan's landing block on your behalf.
  The prompt box of a directly integrated agent now reads the clipboard files first, then images, then text; on Wayland
  another program's text arrives a moment later, and your triage asked that it be dropped if you paste again before it
  arrives. When the plain text has already been handed to the text-input library's own paste (which keeps one line per
  cursor with several cursors), a second quick paste is dropped and the first lands, so with a clipboard that changed in
  between you get the older text. Every other text field behaves the same way. The monitor accepted it and asked for the
  pasting rule (R-5W6NH) to say so. The alternative was making a second paste always win, by bringing back the
  multi-cursor paste bug or writing paste handling the library does not provide. Plan:
  `plans/queue/direct-agent-surface-and-composer.md`.

- **Revisit accepting that two kinds of Codex launch silently run without Farhelm's profile.** On 2026-12-13 the landing
  monitor answered the `codex-profile-launches` plan's landing block on your behalf. Farhelm now hands Codex its
  per-launch settings (conversation hooks, effort, trust, custom endpoint, Guarded's settings for later conversations)
  in a profile file written into Codex's folder. A wrapper that runs Codex in a container or sandbox with its own Codex
  folder, and a custom command that sets `CODEX_HOME` inline or runs another program with a different folder, get none
  of it and no warning; the container case worked before. The monitor accepted both gaps, documented in the docs and the
  release note. The alternatives were warning when a session's conversation hooks never report, or keeping the
  deprecated `-c` overrides for every wrapped and custom command launch until Codex removes them. Plan:
  `plans/queue/codex-profile-launches.md`.

- **Revisit letting an automatic update whose sign-in you just answered run beside another host's automatic update.** On
  2026-12-13 the landing monitor answered the `host-provisioning-and-creds-ui` plan's block on your behalf. Automatic
  updates now run one host at a time in a slot of their own, so a host whose sign-in (password or second factor) you
  answer while another host updates could wait until its answer lapsed and ask you again. The monitor chose to start
  that host's update right away, beside the running one and still outside the four slots shared with work you start,
  which adds an exception to the one-at-a-time rule (R-R4XDT). The alternatives were keeping strictly one at a time and
  accepting a repeat sign-in, or holding the signed-in connection open until the slot frees. Plan:
  `plans/queue/host-provisioning-and-creds-ui.md`.

- **Revisit letting an automatic update start early when its sign-in check succeeds without asking you.** On 2026-12-14
  the landing monitor answered the `host-provisioning-and-creds-ui` plan's landing block on your behalf. The earlier
  exception lets a host's automatic update start beside another host's running update once you answer its sign-in. The
  code also takes that path when the sign-in check succeeds without asking (a key that became usable meanwhile), so
  updates can overlap once per such check. The monitor accepted that and had the rules reworded to match (R-R4XDT). The
  alternative was changing the code so an unanswered success waits its turn, at the risk of its connection lapsing and
  you being asked to sign in. Plan: `plans/queue/host-provisioning-and-creds-ui.md`.

- **Revisit accepting that an Antigravity drawer's fold choice can reset or move to another call after lost output.** On
  2026-12-13 the landing monitor answered the `permission-request-integrity` plan's landing block on your behalf. A tool
  call's drawer you folded or opened can go back to its default, or pass its state to another call, when the process
  that keeps the agent running discarded output while nothing was attached and the supervisor then stopped twice within
  about two seconds. The monitor accepted it as a known limitation (R-W4Y0S, R-Q76YA); approvals are unaffected. The
  alternative was sending the plan back to number calls by their position in the agent's output. Plan:
  `plans/queue/permission-request-integrity.md`.

- **Revisit accepting a one-time jump under a scrolled-up reader when a replayed Antigravity conversation becomes
  ready.** On 2026-12-13 the landing monitor answered the `permission-request-integrity` plan's landing block on your
  behalf. When Restart or starting a saved conversation by name replays one that ends with a read, search, fetch or
  thinking step the earlier run left running, Farhelm reports it cancelled and folds its drawer in the step that makes
  the agent ready, so the rows under a reader scrolled up above it move up once. The monitor accepted it as a known
  limitation (R-Q76YA). The alternative was making the scroll anchoring account for that fold, or reporting the
  cancellation as a separate update. Plan: `plans/queue/permission-request-integrity.md`.

- **Revisit accepting that calls in an Antigravity session saved by an older build can lose their link to the agent's
  later messages.** On 2026-12-13 the landing monitor answered the `permission-request-integrity` plan's landing block
  on your behalf. After an update, a call still running whose real agent ID happens to look like the made-up IDs older
  builds used (`id-` and 24 hex digits) no longer matches the agent's later messages, and a permission request about it
  is turned down with a warning; a call that had already ended ignores late messages. The monitor accepted it as a known
  limitation (R-AE47K). The alternative was a different matching rule for sessions saved by older builds. Plan:
  `plans/queue/permission-request-integrity.md`.

- **Revisit recording no seen-mark time while a session's host is unreachable.** On 2026-12-13 the landing monitor
  answered the `notifications-and-activity-status` plan's block on your behalf. The approved fix for the unseen dot
  turning on for already-seen output stamps every seen mark with the helm's clock time, but the helm has not seen a
  host's newest activity during an outage or just after it reconnects. The monitor chose that a mark taken then (opening
  the session, Mark read, leaving it, or a mute ending) records no new mark time, so after an outage a session already
  looked at may show the unseen dot again; R-S6QD9 and R-ZYMSN gain that accepted gap, and the "Read the session list"
  docs page's sentence about mutes gets the caveat. The alternative was always recording the mark time, which can leave
  hours of output the user never saw marked as seen. Plan: `plans/queue/notifications-and-activity-status.md`.

- **Revisit limiting Antigravity conversation IDs to 128 bytes.** On 2026-12-12 the landing monitor answered the
  `agent-launch-and-mode` plan's block on your behalf. Farhelm repeats an Antigravity (ACP) session's conversation ID in
  every prompt, so a very long ID (which the agent may return at startup or Restart, though none has been seen in
  practice) can make a batch of held prompts too large to send, leaving a session that cannot be reopened after a
  disconnect or supervisor restart. The monitor chose to apply the 128-byte limit `/clear` already uses when opening or
  resuming a conversation: setup fails visibly on a longer ID, older saved sessions stay readable with their
  transcripts, and a saved session already over the limit refuses further work and shows which prompts remain unsent.
  The alternative was sending held prompts in smaller batches, which keeps such sessions working but needs new rules for
  prompt order, cancellation and `/clear` while part of a batch waits. Plan: `plans/queue/agent-launch-and-mode.md`.

- **Revisit approving the Grok Build 2.x Restart evidence rules.** On 2026-12-12 the landing monitor answered the
  `grok-build` plan's block on your behalf. To reopen a Grok Build 2.x session's own conversation on Restart, Farhelm
  must verify the saved conversation and the process that reported it before stopping the agent, and 2.x saves and
  reports differently from 1.x. The monitor approved the executor's proposed product rule changes (R-MJ1HM, R-BJG3D,
  R-ZWC3B): Farhelm may check two saved session records (metadata and the session database) found relative to the exact
  transcript path the hook reports, and a report counts only when the reporting backend's private `--listen` socket is
  bound to the Grok invocation that started it and that invocation carries `--no-leader`. Restart stays refused when
  either check fails, which also happens whenever Grok changes that layout until Farhelm catches up. The alternative was
  deferring the switch to 2.x, which drops Restart. Plan: `plans/queue/grok-build.md`.

- **Revisit accepting the Grok lookup failure exception to Restart.** On 2026-12-12 the landing monitor answered the
  `grok-build` plan's third block on your behalf. When Farhelm asks Grok Build 2.x to reopen a verified conversation by
  its exact ID and Grok cannot find it (a different data directory, or a lookup timeout), Grok shows an error and opens
  a new conversation itself. The monitor accepted the executor's proposed product rules: a new "Grok lookup failure"
  exception, named beside R-KFY26 in R-75ND8, R-3XDE5, R-KFY26, R-3VMY2 and R-NWSAY, under which Farhelm follows that
  new conversation's report as usual (so the next Restart follows it if the user carries on there) while never itself
  running a fresh command or another target; and timing wording for the missing-report warning and Restart's explanation
  (R-S249S, R-TPNTJ) that tells Grok 2.x's ID report apart from its saved records. The alternative was deferring the
  switch to 2.x until Grok has an option that exits on a failed lookup, which it does not have today. Plan:
  `plans/queue/grok-build.md`.

- **Revisit letting the `Agent ready` row come back after a reconnect.** On 2026-12-11 the landing monitor answered the
  `acp-agent-ready-cue` plan's block on your behalf. The plan adds an `Agent ready` row that stands in a direct-agent
  session (Antigravity) until the first turn begins, a rule you approved word for word (R-0STE1). The executor added an
  accepted gap you had not approved: reconnecting to a running session whose turns have all aged out of the transcript
  Farhelm keeps shows the row again, because the desktop app counts turns from what it holds. The monitor accepted the
  gap as written, with the history saying so. The alternative was closing it now with a "this run has had a turn" flag
  in the attach catch-up, in the same protocol bump the plan already makes, at the cost of another build and review
  round. Plan: `plans/queue/acp-agent-ready-cue.md`.

- **Revisit closing the stale SSH credential delivery race before `ssh-host-credentials` lands.** On 2026-12-10 the
  landing monitor answered the plan's block on your behalf. The plan delivers saved credentials to ordinary SSH hosts,
  and its executor found that a delivery stuck unread on a dropped connection could be applied after a newer save, so a
  token the user removed would come back on the host, be used by new sessions, and show as removed in Host settings with
  nothing reported. The monitor had the plan close it now: the helm numbers each delivery per host and file, and the
  supervisor refuses one older than the last it applied. That costs the plan another round of building and review. The
  alternatives were the executor's recommendation, accepting the gap in the removal rule (R-42X20) with a follow-up to
  close it later, or resending both credential files on every SSH connect, which heals a stale file only at the next
  reconnect. Plan: `plans/queue/ssh-host-credentials.md`.

- **Revisit fixing three screen-reading rules inside `drift-status-dialog-detection`.** On 2026-12-10 the landing
  monitor answered the plan's block on your behalf. The plan adds live drift tests for session status and trust-question
  detection, and its live run found three rules that no longer match current agents: Claude's model picker now shows the
  session as waiting, Codex's trust question is no longer flagged, and Antigravity's trust question is sometimes missed.
  The plan had ruled out product changes, but the monitor had it add a fix PR that widens the three rules to accept both
  the old and the new screens, tested on hand-written screens, before the captured agent screens are refreshed. The
  alternatives were delivering the tests failing and filing the three fixes as Immediate TODO entries, or re-capturing
  the agent screens first and fixing the rules in a separate change before landing the plan. Plan:
  `plans/queue/drift-status-dialog-detection.md`.

- **Revisit leaving the stale Claude "Waiting for background agent" bug out of `drift-subagent-report-rejection`.** On
  2026-12-10 the landing monitor answered the plan's block on your behalf. The plan adds live drift tests that a
  subagent or nested agent cannot take over a session's conversation, and its Claude case found that Claude Code 2.1.341
  leaves a finished "Waiting for 1 background agent to finish" line on screen, so a Claude session that ran a subagent
  stays listed as Running while Claude waits for the user. The monitor had the plan file the bug in "Immediate" and
  deliver with that Claude case failing, so the fix gets its own plan and a review focused on Claude's status reading,
  away from `drift-status-dialog-detection`, which is changing the same reader. The alternatives were fixing it inside
  this test plan (a product change and a release note it had ruled out), or also keeping the old standalone Claude check
  until the fix lands. Plan: `plans/queue/drift-subagent-report-rejection.md`.

- **Revisit the Restart reason wording for Antigravity (ACP) sessions.** On 2026-12-10 the landing monitor answered
  `directly-integrated-harnesses-acp`'s block on your behalf. When Antigravity (ACP)'s agent cannot continue a
  conversation, the Restart reason the rules required ("Restart becomes available as soon as it starts", or "never
  captured") would be false, possibly for every such session if `agy` supports neither resume nor load. The monitor
  approved rewording two product rules: R-1DHJ0, so a directly integrated agent's reason says Farhelm has no
  conversation it can resume, points to Restart with…, and still invites feedback; and R-C34JG, so its refusal names the
  conversation the session kept. The app and the CLI say the same, with no protocol change. The alternatives were
  shipping the false wording with a follow-up to fix it, or adding a separate restart-offer reason to the protocol.
  Plan: `plans/queue/directly-integrated-harnesses-acp.md`.

- **Revisit delivering `drift-bracketed-paste-delivery` with Claude's busy-prompt case failing.** On 2026-12-10 the
  landing monitor answered the plan's block on your behalf. The plan adds live drift tests for the dormant feature that
  lets one agent send a follow-up prompt into another session. They found that Claude Code 2.1.341 folds a prompt sent
  while it is working into the running turn, where it can replace that turn's reply. Codex waits for the turn to end.
  The monitor kept the check strict and had the plan deliver with Claude's busy case failing. The plan files the open
  question in "Plan follow-ups", to settle before the feature is switched on, and marks the failure as known in the
  drift-test docs so drift runs do not refile it. The alternatives were making Claude's behavior its expected outcome
  (new per-agent matching and more live runs), loosening the check for both agents, or changing how Farhelm delivers
  prompts to a busy Claude inside this plan. Plan: `plans/queue/drift-bracketed-paste-delivery.md`.

- **Revisit the text size rule for Antigravity (ACP) sessions.** On 2026-12-10 the landing monitor answered
  `directly-integrated-harnesses-acp`'s second block on your behalf. The plan makes an Antigravity (ACP) session's
  transcript and prompt editor follow the terminal text size, and lets the text size shortcut work there with no shell
  tab open, but R-7V91N and R-WQ1JJ say only terminal text changes and only an open terminal counts. The monitor
  approved a new rule in the directly integrated agents' product part saying their transcript and editor draw at the
  terminal text size and count as an open terminal for the shortcut, plus a pointer to it in the summary lines of
  R-7V91N and R-WQ1JJ. The alternatives were rewording the two text size rules themselves, or keeping them as written
  and leaving the transcript at a fixed size. Plan: `plans/queue/directly-integrated-harnesses-acp.md`.

- **Revisit pinning New terminal at the right end of the session's tab area.** On 2026-11-27 the landing monitor,
  landing `terminal-tab-hover-close` (#5096), blocked it because pressing `+` (New terminal) twice without moving the
  pointer pressed the new tab's close button the second time (the new tab's left slot lands where `+` was), and answered
  the block on your behalf: `+` stays at the right end of the space the tabs can use, just left of the tunnel pill, so
  adding a tab never moves it. With few tabs open it sits away from them, with empty space between. The alternatives
  were putting `+` left of the shell tabs (beside the first tab's close slot), disarming a new tab's close button until
  the pointer leaves it, or landing as built. Plan: `plans/queue/terminal-tab-hover-close.md`.

- **Revisit asking the YOLO question on hosts whose supervisor reports no installation identity.** On 2026-11-26 the
  landing monitor, landing `launcher-consent-and-custom-agent-fixes` (#4999, #5003, #5029, #5037), blocked it because
  its YOLO fix stopped the launcher from asking the YOLO question at all on such hosts, and answered the block on your
  behalf: the launcher asks as before while the one-time answer goes straight back to the connection that refused the
  launch, and requires a verified installation only when the answer would outlive that connection (a host wake, or a
  reconnect before the launch is sent). The alternative was to keep the plan as built, so those hosts could not use the
  one-time answer at all and their users would have to turn off asking before YOLO. Plan:
  `plans/queue/launcher-consent-and-custom-agent-fixes.md`.

- **Revisit Clone and Replace with starting old no-permission sessions as YOLO.** On 2026-11-23 the landing monitor,
  landing `remove-own-setting-permission` (#4669, #4672, #4673, fix #4685), accepted a consequence of migrating old
  agent sessions that never chose a permission to YOLO: Clone, Replace with and Restart with of such a session now
  preselect YOLO and pass the agent's bypass flags, where before they composed a Guarded launch for agents that offer
  it, and a Clone of one makes YOLO the remembered default. Hosts that ask before YOLO launches still ask and offer to
  start guarded instead; hosts set to start YOLO without asking start it silently. The release-notes draft says so. The
  alternative was to leave those sessions' stored permission empty and rely on the rule that already counts an empty
  permission as YOLO for confirmation, which keeps Clone and Replace with composing Guarded but departs from the
  decision to migrate them to YOLO. Plan: `plans/queue/remove-own-setting-permission.md`.

- **Revisit giving each repository cache its own directory path.** On 2026-11-23 the landing monitor answered
  `repo-cache-lock-redesign`'s block on the maintainer's behalf: recovery from a stuck repository cache gives each new
  cache its own directory, with a small Farhelm-owned record selecting the current one, plus a migration of existing
  caches and cleanup of an interrupted rebuild. The executor found that a Git process surviving an interrupted cleanup
  can reopen the cache's original absolute path, so recovering in place could let it touch the replacement. The
  alternative was to keep the current layout and defer checkout recovery, leaving sessions on an affected cache able to
  fail at checkout. Plan: `plans/queue/repo-cache-lock-redesign.md`.

- **Revisit keeping custom agents saved under a word that later became a built-in agent type.** On 2026-12-10 the
  landing monitor answered `directly-integrated-harnesses-acp`'s third block on your behalf. Adding Antigravity (ACP)
  reserves the agent-type word `antigravity-acp`, and a user may already have a custom agent saved under that ID. The
  monitor approved an exception in R-8TTK1, with pointers in R-4R0NA, R-WF3TF and R-ZZXEG: such a saved agent keeps
  loading, launching from the app and being editable, but `--agent antigravity-acp` then names the built-in type, and
  the agents listing shows both. The alternatives were refusing such saved IDs wherever they are read, which would stop
  the supervisor loading any of that user's sessions, or adding a CLI spelling that reaches the custom agent (such as
  `custom:<ID>`), a new CLI surface outside the plan. Plan: `plans/queue/directly-integrated-harnesses-acp.md`.

- **Revisit where focus goes home in an Antigravity (ACP) session.** On 2026-12-10 the landing monitor answered
  `directly-integrated-harnesses-acp`'s third block on your behalf. An Antigravity (ACP) session has no main terminal,
  so when nothing holds focus it goes to the agent's transcript and prompt editor instead. The monitor approved that
  sentence in R-S0XCJ's detail and a pointer to it in R-S0XCJ's summary, which the other focus rules that say "the
  terminal" follow. The alternatives were the detail sentence alone, leaving the summary incomplete for these sessions,
  or rejecting it, which would send focus to a shell tab when one is open. Plan:
  `plans/queue/directly-integrated-harnesses-acp.md`.

- **Revisit the product rule for Take over removing credential files on the local host.** On 2026-12-10 the landing
  monitor answered `ssh-host-credentials`' landing block on your behalf. The plan delivers saved credentials to ordinary
  SSH hosts, and its Take over of the local host removes the GitHub token and API endpoint files another Farhelm
  installation delivered to this machine, so its tokens stop reaching this helm's local sessions unseen. Only a module
  rule said so. The monitor approved a new product rule next to R-42X20 stating it, with a pointer from R-T95MM and a
  docs sentence, and also approved a detail sentence in R-42X20 saying a host Farhelm no longer reaches keeps the
  delivered files until a helm connects again. The alternative was dropping the local-host removal, so those files would
  keep reaching local sessions with nothing in this helm showing them. Plan: `plans/queue/ssh-host-credentials.md`.

- **Revisit the wording of how a managed checkout clone gets the GitHub token.** On 2026-12-10 the landing monitor
  answered `ssh-host-credentials`' block on your behalf. The plan delivers saved credentials to ordinary SSH hosts, and
  the checkouts rule R-TJCEE said Farhelm manages no credentials for a managed checkout's clone, which was already
  untrue. The monitor approved the plan's rewrite: Farhelm adds no credentials to the clone's URL or Git's
  configuration, and a Farhelm-managed GitHub token reaches the clone only as `GH_TOKEN`, on environment recipe hosts
  through the gh credential helper. On an ordinary SSH host the token is then used only where the host's own Git is set
  up to use `gh`. The alternative was keeping the old, untrue text. Plan: `plans/queue/ssh-host-credentials.md`.

- **Revisit the silent failure of removing another Farhelm's credential files at Take over of the local host.** On
  2026-12-10 the landing monitor answered `ssh-host-credentials`' block on your behalf. When Take over of this machine's
  local host fails to remove the token files another Farhelm installation delivered there, the helm only logs it,
  nothing retries, and that installation's tokens keep reaching sessions on this machine until someone deletes the files
  by hand. The monitor approved writing that down in R-QXX9C's detail, with no code change. The alternative was showing
  the failure as a **Credentials not delivered** warning on the local host, which changes the attention list rule
  R-JPHQX and needs another round of building. Plan: `plans/queue/ssh-host-credentials.md`.

- **Revisit the wording of when an Antigravity (ACP) session's blocked mark clears.** On 2026-12-10 the landing monitor
  answered `directly-integrated-harnesses-acp`'s block on your behalf. These sessions have no terminal, and as you
  approved at planning, sending a prompt, answering a permission question or cancelling the turn clears the blocked
  mark. The monitor approved saying so in R-KAMR0's detail and in its summary line, following the alerts rule R-8XZ82.
  The alternatives were the detail sentence alone, or changing the app so that only switching to the session clears the
  mark, which would make the blocked mark and the alerts rule disagree about the same act. Plan:
  `plans/queue/directly-integrated-harnesses-acp.md`.

- **Revisit showing Error for an Antigravity (ACP) session whose agent started but whose protocol session failed.** On
  2026-12-10 the landing monitor answered `directly-integrated-harnesses-acp`'s landing block on your behalf. Farhelm
  starts `agy acp` and then opens a conversation with it over the protocol; when that fails (a broken opening exchange,
  a conversation a Restart cannot continue, a Guarded launch the agent cannot guard) or the agent stops answering, the
  session shows Error naming the cause, and keeps it after the process ends. The status rules R-NDD3T and R-158VX
  defined Error as a process that could not be started at all, so the monitor approved widening both to cover these
  failures, with no code change. The alternative was keeping the rules' wording and changing the code, so that such a
  session shows Idle while its idle agent process stays and Exited once it ends, with the cause no longer visible in the
  session list. Plan: `plans/queue/directly-integrated-harnesses-acp.md`.

- **Revisit keeping a `/model` or `/effort` choice only for an Antigravity (ACP) agent's run.** On 2026-12-11 the
  landing monitor answered `acp-slash-commands`'s block on your behalf. The plan adds `/model` and `/effort` to these
  sessions, and no rule said how long a choice lasts. The monitor kept the behavior as built: a choice lasts for the
  agent's run and survives `/clear`, while Restart, and Restart with's defaults, go back to the model and effort the
  session was launched with. The row's hovers, the details bar and the agent mark's full launch command keep naming the
  launch's settings (R-X68AF, R-SEM24), and only the status line shows the live ones. The alternative was carrying the
  last choice across Restart and showing it in the row and details bar, which is likely what a user who switched models
  expects, but needs the session's recorded launch settings to change during a run and is better as its own follow-up
  plan. Plan: `plans/queue/acp-slash-commands.md`.

## Immediate

- **Fix session restarts with OMP.** Seen on 0.47.0 with an OMP session (running DeepSeek V4.1 Flash) that had already
  answered several prompts, each turn ending with its time, token and cost summary: Restart stays greyed out, and
  hovering it shows "Restart unavailable — for OMP sessions, Restart becomes available after the agent's first reply,
  once the conversation is saved; until then, Replace starts the session over. (If Restart doesn't become available,
  please send feedback from the Help (?) menu.)" Replace is the only option offered, even though the agent has replied
  many times.
- **Let an explicit request not to notify override the blocked-work notify instruction.** We need to add whatever
  wording at some point to not give an agent an excuse to refuse an explicit request by the user to not notify. Seen in
  a session: told to ignore the Farhelm notification system for that particular case, the agent answered that it could
  skip the release script's notification but "can't override the separate Farhelm requirement if I stop with work
  blocked", and when pushed, that the instruction "comes from the developer configuration for this session" and "a chat
  message can't override it for me".

## Plan follow-ups

- **Retire a direct-agent prompt box's put-back banner when `/model` or `/effort` empties it.** When a returned prompt
  is showing its `"…; it is back in the editor."` banner and you select all, replace it with `/model` or `/effort`, and
  press Enter (leaving the prompt box empty), the banner stays on screen claiming a prompt the prompt box no longer
  holds because `R-A70GF` currently keeps unsent-prompt notes across setting changes. Retire the put-back banner when a
  `/model` or `/effort` change empties the prompt box (and check the related select-all-and-type-over and
  paste-over-recalled-prompt paths that can also leave the banner behind after the returned prompt is gone). (From
  `direct-agent-surface-and-composer` review, 2026-12-15.)

- **Return focus on cancel for Checkout Trash's "Delete all" confirmation.** Cancelling the global "Delete all"
  confirmation in Checkout Trash currently always moves focus to the "Delete all" button (even after a macOS click that
  never focused it), instead of returning focus to where it was before like every other confirmation (R-DK175, R-SD38R).
  Make it restore prior focus on cancel. (From `settings-dialogs-and-focus` review, 2026-12-15.)

- **Fix Codex profile launching for custom commands and wrappers.** After `codex-profile-launches` (#5402, #5406, #5411)
  started probing plain `codex` on the login shell's `PATH` via `app-server` to locate Codex's config directory, custom
  commands declared as Codex sessions fail to launch when Codex is invoked by full path or through a runner like `npx`
  (for example `/opt/codex/bin/codex {farhelm_args}`) without a plain `codex` on `PATH`. Also revisit wrapped launches
  (containers/sandboxes with their own Codex folder) and inline `CODEX_HOME` custom commands that silently run without
  Farhelm's profile (see the matching entry under "Plan decisions to revisit"). (From `codex-profile-launches` review,
  2026-12-15.)

- **Keep an unsent direct-agent draft in prompt history when leaving a history walk.** Pressing Up in a directly
  integrated agent's prompt box and then leaving the history walk any way other than pressing Down — sending a recalled
  prompt, running a recalled `/model` or `/clear`, or pressing Ctrl+C — currently discards the draft typed before
  walking history. Keep that set-aside draft in prompt history instead, matching what Ctrl+C already does for an
  ordinary draft. (From `prompt-history-drafts` review, 2026-12-15.)

- **Review the two-lane desktop channel before moving more commands.** Check how the shared queue limit, per-lane
  watchdog and operation keys interact, and verify the boundaries in `Work::lane()`. Connecting N hosts and opening
  Checkout Trash can send up to 2N reads in quick succession. Revisit the choice to wait for the pushed epoch after a
  delete times out. If a post-delete read reports that removal is finished, another read is pending when the old delete
  reply arrives, and that pending read fails, the can shows removal that already ended for one more recheck interval
  (three seconds). If the first refresh fails before the delete reply arrives, Trash may show the read failure without
  showing the accepted removal.

- **Show an Antigravity (ACP) turn held only by background commands as idle.** Once the
  `antigravity-acp-mid-turn-prompts` plan lands, prompts reach Antigravity while a background command holds its turn
  open, but the session still shows the turn as working and Running, and no turn-finished sound or alert fires, until
  every such command exits. The maintainer accepted that gap for the plan and asked for this entry (2026-12-10). Probed
  against live `agy acp` 1.5.30 and checked against T3 Code (`pingdotgg/t3code`, MIT, clean-room architectural review)
  on 2026-12-13, and **deferred for now** to wait for ACP v2 (`state_update` + `background` list; see the Mid term entry
  "Adopt ACP v2's prompt lifecycle and background work once harnesses ship it"):
  - What already works: persistent daemons (`run_command` with `IsDaemon: true`) already return `stopReason: "end_turn"`
    immediately in `agy acp` 1.5.30 (~48 ms after `usage_update`, well before the daemon exits), so they already go Idle
    without holding the turn open. `IsDaemon` is therefore not a signal for the remaining problem.
  - What does not work in ACP v1: `agy acp` 1.5.30 still negotiates `protocolVersion: 1`. Non-daemon background tasks
    (`IsDaemon: false`, e.g., backgrounded `run_command`s, subagents, `schedule` timers) hold `session/prompt` open
    until they exit and Antigravity wakes up to report their result. `usage_update` fires at the end of every
    intermediate LLM step (5–18 ms before each `tool_call`), not only at end-of-reply, so `usage_update` alone cannot
    distinguish idle from a multi-step tool loop. A pure ACP v1 timing heuristic (`agent_message_chunk` + `usage_update`
    - quiet window) would be non-deterministic across supervisor restarts, fragile on slow tool launches or silent
      turns, and still force protocol/GUI/`/clear`/Restart-consent churn that ACP v2 replaces.
  - T3 Code precedent: T3 Code hit the same ACP v1 wall and had to build a five-layer workaround — per-reply
    `usage_update` tracking, tool classification (`IsDaemon` / `schedule`), a ~10 s post-reply grace followed by reading
    Antigravity's private on-disk session files/inbox to confirm no pending tools or unread wake messages, detaching
    background commands while pinning the `agy` process, and four overlapping watchdogs (3 s / 10 s / 2 min / 15 min /
    30 min) — and still has residual parallel-wake races, private disk-format fragility, and stuck-running bugs.

## Near term

- **Redesign the host settings dialog.** Redesign the host settings dialog, which is now a very long scrollable thing
  that's annoying. It needs to be much more structured. Details are TBD during planning.

- **Decide the testing bar for `agent-host` wire compatibility.** Running `agent-host` processes outlive Farhelm
  upgrades just like `terminal-host` (`R-1JM4B` in `crates/agent-host/INTERNALS.md`). Decide whether `agent-host` should
  adopt `terminal-host`'s full bar (at least 95% line coverage, mutation testing, and running in the focused macOS CI
  job), a protocol-only bar (recommended in the `directly-integrated-harnesses-acp` report), or stay at its current
  unit, binary, property, and golden wire-fixture tests.

- **Make the main agent tab closeable like any other terminal tab.** Allow closing the main agent tab on its own while
  keeping the session and any open shell tabs alive, with Restart/Replace recreating the agent tab and its only special
  status being that it always sits left-most when present. Deferred from `terminal-tab-shortcuts` because it spans the
  protocol, supervisor, helm, desktop UI, and product spec and needs decisions on two design tensions: Replace currently
  deletes the session (killing all shell tabs) while Restart is only available for resumable conversations, and closing
  the last tab needs clear session-deletion vs. recovery-card semantics (including managed checkouts and disposable
  sandboxes).

- **Let an agent that adds a host start YOLO sessions on it.** We need to make it practical for an agent that adds a
  host to be granted permissions to then start YOLO sessions on it. Details TBD. Circumstances that prompted this: an
  agent was asked to add four new worker hosts and start a Claude Code session in YOLO mode, with a fresh checkout of
  the Farhelm repository, on each. It added the first host (Farhelm accepted it through the host-add dialog, installed
  it, and the agent waited for it to connect), then tried to create the session. Farhelm refused the YOLO launch and
  started nothing: the new host "asks before YOLO launches, so an agent may not start a YOLO launch … To let agents do
  this, turn on 'Start YOLO sessions without asking' in [the host]'s settings". The agent noted this is a per-host
  setting it cannot override, so it had to stop and ask the user to turn the setting on for that host and then tell it
  to retry, and to do the same for each of the other three hosts once added, or it would hit the same refusal on each.
  Its only other option was guarded mode (Claude's auto mode), which it can start without the setting, but the user had
  asked for YOLO and the existing executors run that way, so it waited.

- **Run plan executors and the landing monitor on other hosts.** Phase 1 of the design in
  https://snippets.scode.org/s/farhelm-records-on-artifacts-sketch/ is done: the agents' records live in the
  `agent-records` Artifacts repo behind `cargo xtask records` (`.agents/agent-records.md`). What remains is phase 2:
  provision one VM per executor slot (its config with one slot, a repo token, the ntfy topic file, a GitHub login and a
  checkout), bring up one remote executor and let it claim a plan, then move the landing monitor.

- **A slow host still delays ordered desktop actions.** The desktop app keeps live updates flowing during host waits.
  Session Stop and Delete, environment Suspend, Resume, Stop and suspend, Delete and Retry-delete, and Checkout Trash
  listing and deletion now run independently of ordered commands. Credential replacement is the next candidate. It waits
  at most 20 seconds total for delivery across hosts, with up to four deliveries in parallel. The remaining ordered work
  includes launcher reads and Launch, session Rename, Restart, Replace, tabs and tunnels, and host management and
  settings, including Delete sandbox or container from the Hosts panel. Review the two-lane channel and the operation
  boundaries before converting more of them. Plan: `plans/queue/slow-host-async-actions.md`.

- **Idle CPU of the GPUI desktop app.** Accepted for now on 2026-11-16: an idle window with one running session uses
  about 3.05-3.09% CPU on the test Mac (Apple silicon), against 1.61-1.62% for the last browser-UI build in the same
  session. Frames are back to the old app's rate (3.0 changed frames a second, after the cursor blink was aligned with
  the running pulse); the whole gap is cost per frame, about 4.4 ms against 1.8 ms, spread over the session list (+0.86
  ms), the session header and tabs (+0.76 ms), whole-tree layout (+0.74 ms) and the shared buttons. Most of it is GPUI's
  own per-element work. Levers looked at and not taken: lighter Button and IconButton (about 1% of a frame), repainting
  only the pulsing dot (a vendored GPUI patch; helps only pulse frames), and caching the session list and header behind
  the cache wrapper, the one large lever, which drops a cached view's screen-reader information unless GPUI is patched
  to replay it. Look into caching with that patch, or another way to cut per-element cost.

- **Recognize Muse Code questions and approvals.** Detect questions and approval dialogs during a conversation from real
  Muse screens. These can currently look idle while Muse waits for an answer. Capturing them needs an authenticated test
  provider or a documented provider fixture protocol that can ask a real question. Plan:
  `plans/queue/muse-session-tracking.md`.

- **Run the desktop app's own supervisor as the same launchd job remote Macs get.** Asked for by the maintainer on
  2026-11-08 while planning remote macOS hosts: once that plan has landed and remote Macs are validated as stable, move
  the local Mac's supervisor from being started detached by the desktop app to the same per-user launchd job, so every
  Mac uses one consistent mechanism. Related: "Let the Mac's supervisor outlive the desktop app" under Maybe later.

- **Outbound tunnels for ordinary SSH hosts.** Extend recipe outbound tunnels so ordinary SSH hosts can expose local
  services into remote sessions too. Asked for by the maintainer while planning `ssh-host-credentials` (which scopes
  ordinary SSH host settings to credentials only).

- **Cut the new desktop app's idle CPU with a large running fleet.** The helm's part is done (#5111 to #5120): a running
  fleet used to make the embedded helm refresh a host and recompute everything the window shows about once a second, and
  now does so about once every ten seconds. Measured on 2026-11-26 on the shared test Mac's VM, with 500 sessions on one
  remote host, before and after that stack (VM numbers, not comparable with the older figures from the physical test
  Mac): running fleet, window in front, 6.7% to 5.3%; running, window in the background, 4.1% to 2.5%; idle fleet in
  front, 3.7% to 3.1%; idle in the background, 1.1% to 0.7%. With the fleet running and the window in the background,
  the helm went from about 64% of the app's samples to about 9%. Nearly all of what is left is whole-window redraws:
  about one frame a second in the background (the open session's terminal kept printing), about 3.5 a second in front
  with a running fleet (the running pulse) and about 3 with an idle one (the cursor blink). A frame costs about the same
  at any fleet size, except the session list's per-frame pass over every session, which the investigation measured at
  about 1.75 ms per frame with 12 sessions and 3 ms with 500. With nothing drawn, most of what remains was GPUI's
  display link waking the app on every display refresh. `lore/2026-11-26-desktop-idle-cpu.md` has the investigation's
  measurements and ranks the remaining fixes; the Maybe later entry "Revisit the desktop app idle CPU findings" tracks
  the same fixes, and cheaper frames overlap with "Idle CPU of the GPUI desktop app". Asked for on 2026-11-14; narrowed
  to what remains on 2026-11-26.

- **Remove the "Remove the bundled tmux" step from Add and Update.** Since tmux-drop-from-install (#3371 to #3374),
  every Add and Update plan for a remote Linux host includes a step that deletes the tmux copy earlier releases
  installed beside Farhelm. It is needed while Update can reach a host still carrying that copy: any release from 0.23.0
  (the current upgrade floor) up to the one before tmux was dropped may have installed it. Remove the step, its
  explanation, docs and tests once the upgrade floor passes the release that dropped tmux, or together with "phase 3"
  (Mid term), whichever comes first; a host updated after the step is gone keeps an unused copy, which is harmless.
  Decide the timing when this is picked up. Recorded by the maintainer on 2026-11-18 from the plan's review.

- **Finish the tmux cleanup: the known leftovers and one final sweep.** tmux-drop-from-docs (#3381 to #3385) audited
  every remaining tmux and xterm.js mention and left these, each with the plan's recommendation:
  - The 65-second "agent has not reported its identity" notice skips Enters inside a paste by scanning typed input for
    xterm.js-style paste markers. The desktop app sends pastes as separate messages, so the scan probably never matches
    now; confirm and remove it.
  - Delete runs an extra scan of every process on the host for every session that was ever restarted, because an earlier
    release's Restart could leave tmux tabs nothing lists; its cost was never measured. Goes with "phase 3".
  - The per-session terminal-kind tracking and the paths that read it, test fixtures that still create old-kind rows by
    default, and about 3,000 lines of test tooling for real tmux servers that now serves only the startup step's four
    tests. Goes with "phase 3".
  - Test-only: a half-second pause before an agent exits in the session lifecycle tests, and an extra error an
    Attach-racing-Delete test still accepts; both existed for tmux, and nobody has checked whether terminal hosts need
    them. Check and remove with "phase 3".
  - Renames when the code is next touched: the "pane" vocabulary across the supervisor and tests,
    `PRIVATE_TMUX_ENV_VARS` (now about the user's own tmux), and test names saying "new terminals" or "never in tmux".
  - Left as they are by the plan: status detection's 16-screen read budget per round and the 10-second prompt delivery
    timeout, both sized for tmux; revisit only if a better value appears.

  Then sweep the repository once more for tmux, xterm.js, pane and old-terminal mentions and remove or reword whatever
  is left that does not belong to "phase 3". Recorded by the maintainer on 2026-11-18 from the plan's review.

- **Reconsider how desktop app settings are stored (consider a separate SQLite database).** Right now, desktop-app-level
  settings outside the helm live in JSON files (`desktop-client.json`, `desktop-window.json`) largely for historical
  reasons rather than a deliberate design choice. Reassess moving desktop-app-level settings into a dedicated SQLite
  database of their own — keeping it separate from `helm.db` so settings that logically belong only to the desktop app
  (such as automatic updates and window state) are not forced into the helm's database — and decide whether any of them
  should later participate in configuration export and import.

- **Improve cross-version schema compatibility for configuration export and import.** The initial `config-export-import`
  plan guarantees imports only between the exact same Farhelm version (cross-version imports warn of undefined behavior
  and run `apply_schema` on a temporary copy if the user clicks through). Making cross-version export and import
  genuinely supported is non-trivial for three main reasons:
  - Exported `helm.db` copies are scrubbed (identity and runtime tables such as `registry_namespace`,
    `helm_creation_build`, and `session_cache` are empty, and `Local.host_identity` is `NULL`), whereas `apply_schema`
    migrations are written and tested against live `helm.db` files. Promising older-to-newer upgrades requires keeping
    every future migration scrubbed-bundle-safe and maintaining historical scrubbed-bundle fixtures to test migrations
    against.
  - Semantic drift inside JSON columns (`launch_templates.fields_json`, `tensorlake_recipes.spec_json`,
    `custom_agents.spec_json`, `ntfy_alerts.config`, `hosts.credentials_json`) can silently misread or drop settings
    across two Farhelm releases that share the same `SCHEMA_VERSION`, without triggering any SQLite migration error.
  - SQLite `apply_schema` upgrades are one-way, so importing a bundle from a newer Farhelm into an older one is never
    supported by schema migration alone and would require an explicit interchange format or forward-compatible
    versioning if downgrades are ever wanted.

### Drift test feature coverage

- **Drift tests: environment and recipe credential delivery.** Using isolated Claude (`CLAUDE_CONFIG_DIR`) and Codex
  (`CODEX_HOME`) directories and a local loopback stub HTTP endpoint (zero API cost), verify real Claude and Codex CLIs
  still honor Farhelm's generated credential configuration and send requests to the configured `base_url` with the
  expected auth header.

- **Drift tests: wrapper prefixes and declared command launches.** Verify shell (`bash -c`) and `env` wrapper prefixes
  and declared command launches (`{farhelm_args}`, `{cwd}`, `{codex:trusted-cwd}`) end to end across agents,
  specifically proving conversation capture and Restart survive `exec`-based wrappers on Grok and OMP and resident
  wrappers on Claude, Codex, Muse, and Antigravity.

- **Drift tests for directly integrated (ACP) agents.** A drift-test-style system, runnable at any time, that checks
  each supported ACP harness against the real agent: whether the per-harness protocol capabilities Farhelm relies on
  still work. Different ACP harnesses support different things, and this keeps coming up. The first such capability is
  Antigravity accepting a `session/prompt` while one is still open (R-7SXR6); a check would hold a turn open with a
  background command, send a second prompt, and expect the first to end `end_turn` while the command keeps running.
  Today the drift categories under `crates/farhelm/tests/e2e/real_agent_capture/drift/` skip `AntigravityAcp` and
  nothing exercises ACP.

- **Drift tests: remote `BROWSER` opener integration.** Verify how real agent CLIs on Linux — especially Codex and
  Claude Code, which differ in whether they accept a command template or only a single executable path — invoke
  Farhelm's remote `BROWSER` opener.

- **Address why a wrapped long link gets the "differs from where it goes" warning.** An agent printed a bullet of the
  form `Unsubscribe from <list> (<https URL>) — 16 emails`, where "Unsubscribe from <list>" is a link and the URL in
  parentheses (a mailing list's unsubscribe link, about 600 characters with a long `unsubscribedata=` query) is also
  shown as underlined link text, wrapped across five rows of the terminal. Hovering the first rows shows the red warning
  "The link text mentions an address that differs from where it goes". Under "Text mentions:" it shows only the URL up
  to the end of the second wrapped row; under "Actually goes to:" it shows the host in bold and then the full URL, with
  the part after the end of the second row (rows three to five) highlighted as the difference. The host is the same in
  both. Hovering the third row instead shows the normal link tooltip (host in bold, full URL) with no warning. The
  status bar shows "5 warnings · f2 to view". In full, the link text and the target are the same address.

## Linux support

- **Tunnels from remote sessions on Linux.** The desktop app opens Cmd/Ctrl-click tunnels (and approval cards' Tunnel
  and open) only in the Mac app; on Linux the pill, the consent switch and the card's Tunnel and open are not offered.
  Port them to the Linux desktop app: the tunnel consent switch in Settings → Terminal, Ctrl-click to tunnel a loopback
  link, the tunnel pill, and the approval card's Tunnel and open, with the same consent and refusal rules as the Mac.

- **Linux installation and updates for the desktop app.** The GPUI desktop app runs on Linux but has no install story:
  no package (tarball, .deb, AppImage or Flatpak not chosen), no desktop entry or icon install beyond what a build
  provides, and no auto-update (the updater runs only in the installed Mac app, so Linux shows no update UI). Decide the
  package form and architectures, how updates arrive (a self-updater, the package manager, or manual), and write the
  install docs and SPEC "Installation and updates"' Linux sentences to match. Known Linux issues to settle with it:
  - No desktop entry or icon is installed, so there is no menu launcher. The app id the entry must match is
    `org.scode.farhelm.desktop`, the Mac bundle id, reused on Linux until decided otherwise. A second launch brings the
    open window forward by forwarding its `XDG_ACTIVATION_TOKEN`, so the launcher must pass one for the compositor to
    allow focus.
  - A launch without a Wayland display refuses with a line on stderr only (Linux has no native alert on that path), so a
    launch from a desktop menu in an X11-only session shows nothing. X11 is not supported at all.
  - No updater and no update UI on Linux: the updater runs only in the installed Mac bundle.
  - The local supervisor is started detached and outlives the app, as on the Mac; whether an installed Linux app should
    run it some other way (a systemd user unit, say) is open. SPEC "Topology"'s Linux NOTE says how the Linux app runs
    and keeps its local supervisor is not specified yet; it needs replacing once this is decided.
  - Under KDE (KWin draws the title bar) the app is untested: no drawn bar, no GPUI Kit frame margin, the 722 by 596
    minimum, and drag, resize and close by KWin's own bar.
  - In a real GNOME session the drawn title bar's drag, double-click maximize and Minimize are untested (headless Mutter
    has no pointer drag and no visible minimize), and a close the compositor asks for (Alt+F4) reaches the app by
    another path than the drawn Close button, also untested.

## Tensorlake

### v1

#### Wave 0 — No-UX-design fixes

- **Investigate Tensorlake's ssh gateway leaving forwarded channels open, and report it if it is a bug.** Through the
  gateway, an ssh client holding a remote-forwarded connection never learned that the sandbox side was gone: the sandbox
  side was torn down within half a second, but the local ssh and its connection to the local service were still up 185
  seconds later, with keep-alives on or off, while an ordinary OpenSSH server ended the same setup in about 1.3 seconds
  and the gateway did end a connection with no forwarded channel open. Confirm what the gateway does (including whether
  it relays a forwarded channel's close in the ordinary case where only the sandbox-side client hangs up), and if it is
  a gateway bug, send Tensorlake a report with the minimal reproduction. Everything known so far, measured and inferred
  kept apart, is in `lore/2026-11-07-tensorlake-gateway-forwarded-channels.md`.

#### Wave 1 — Running, stopping, and billing safety

- **Replace plain Stop on per-session sandboxes with Stop and suspend.** Plain Stop currently stops the agent
  immediately with no warning when no extra terminal tabs are open, leaving the sandbox running and billing. Plain Stop
  on a per-session sandbox is mostly confusing; drop it in favor of only offering Stop and suspend.

- **Auto-suspend forgotten sandbox sessions.** A sandbox session bills its CPU and memory for as long as its sandbox
  runs. While the helm is connected, Tensorlake's idle timeout never fires, because the helm's connection counts as
  activity. A session the user forgot about therefore keeps billing until they suspend or delete it. The maintainer
  accepted that for the first version on 2026-11-08 and wants an automatic suspend for v1, for example after the agent
  has been idle for a while. The rule and its default are to be decided when this is picked up.

- **At-a-glance visibility into running/billing per-session sandboxes and Hosts panel polish.** Per-session sandboxes
  are omitted from the host rail, leaving no quick count or indicator in the main window of running/billing sandboxes
  without opening Hosts. Inside Hosts, replace or clean up raw `farhelm-sess-…` names and the generic
  `Settings: Edit this host's connection` menu entry.

- **Bulk Suspend, Resume, and Stop and suspend in the session list.** Support bulk Suspend, Resume, and Stop and suspend
  for sandbox sessions in the session list.

#### Wave 2 — Recipes, snapshots, and host-vs-session unification

- **Unify standalone sandbox hosts (`Add host`) and per-session sandboxes (`New sandbox`).** Reconcile the subtle
  differences between the two Tensorlake flows (auto-build vs. refuse-if-unbuilt, 24 h vs. 30 min idle timeout, rail
  icon vs. hidden, five-step creation plan vs. inline confirmation).

- **Handle unbuilt recipes in the session launcher.** Saving a recipe does not build a snapshot, and the launcher then
  disables it as `No snapshot yet` with no inline Build button or link to Recipes (whereas
  `Add host → Tensorlake sandbox` accepts an unbuilt recipe and builds and prepares it automatically).

- **Eliminate or surface the two-stage Build + hidden 1-minute Prepare stall.** Even after clicking `Build snapshot`,
  the first launch (and every 24 h or after a Farhelm update) stalls for about a minute on `Prepare snapshot`, with no
  combined Build + Prepare or explicit "Prepare now" action.

- **Align launcher agent selection with sandbox recipes.** Managed Ubuntu currently installs only Claude Code and Codex
  while the launcher presents all ten built-in agents as selectable. Design the UX for recipe-dependent harnesses —
  likely supporting installing the harness the user picks on demand.

- **Recipe maintenance friction.** Address immutable recipe names, deletion blocked by suspended sandboxes, and disk
  shrinks below the existing snapshot size failing until a manual snapshot rebuild.

#### Wave 3 — Session launcher polish

- **Remove the permanent SSH key registration command block from the session launcher.** Push SSH key registration
  exclusively into Tensorlake setup in Settings and/or the setup wizard, and make it easy to jump there from the
  launcher instead of repeating the full `tl sbx ssh keys add` block on every launch (which currently pushes the Agent
  section below the fold when Managed checkout is selected).

- **Save as template from a sandbox launch.** Restore `Save as template` in the launcher footer for sandbox launches
  (currently omitted, forcing manual rebuild in the Templates dialog).

- **Discoverability of Tensorlake sandboxes in the session launcher before setup.** The session launcher currently hides
  `New sandbox` entirely until a Tensorlake API key is saved. Surface Tensorlake as a clear option before setup is
  complete, linking into the Wave 4 setup flow.

#### Wave 4 — Holistic Settings tabs, setup wizard, and exiting Experimental

- **Holistic Tensorlake onboarding, Settings structure, and setup wizard.** Rework setup, onboarding, and Settings
  together rather than patching individual forms: consider a separate top-level tab system in Settings (with Tensorlake
  on its own tab and most existing settings under a General tab) and/or a Tensorlake setup wizard. Cover the six-stop
  first-time setup flow (Settings → Tensorlake → external `tl sbx ssh keys add` → Credentials → Recipes → Build snapshot
  → New session), starter recipe and inline credential creation in the recipe editor, fixing the crowded Settings →
  Tensorlake viewport (where the experimental banner and plaintext storage box hide the SSH key card below the fold, and
  removing/replacing the experimental warning for v1), removing the duplicated Tensorlake API key form from the top of
  Settings → Credentials, and updating the welcome card so Tensorlake sandboxes are discoverable from first launch.

#### Wave 5 — Credentials (completes v1)

- **API forwarding and tunnel setup for sandbox agents (and broader sandbox credentials).** Farhelm no longer ships
  OAuth or subscription credentials onto hosts, so the only automatic agent authentication it sets up is a recipe API
  endpoint, typically reaching a proxy or load balancer on the helm's side through a recipe tunnel. Today the user wires
  that up by hand in the recipe editor: the agent's base URL, a named endpoint token from Credentials, and a matching
  row under Tunnels to your side. Make that path straightforward to set up for recipes shared by many concurrent
  sandboxes. Keep in v1 as the final wave (credentials are a separate track; Waves 0–4 focus on sandboxes working
  smoothly with an API endpoint / load balancer).

### v2

- **Agent-requested Tensorlake hosts.** Let an agent request a host by naming an existing recipe, behind the user's
  approval.

- **Live resize of Tensorlake hosts.** A host is created at its recipe's size, and a recipe's size change affects only
  hosts created afterwards. Tensorlake can resize a running sandbox in place (CAS image format only): it takes one to
  two seconds and keeps processes running; CPUs go up and down, but memory never shrinks below what the sandbox booted
  with, so a sandbox meant to flex has to boot small. Let the user resize a Tensorlake host (or apply its recipe's
  current size) without recreating it. Phase 1 left this out deliberately.

- **Live resize for sandbox sessions.** Let a session's sandbox boot small and grow on demand, preserving its running
  processes. Build on "Live resize of Tensorlake hosts" above; expose it from the session's controls. The first version
  launches at the recipe's size and offers no resize control.

- **Per-repository warm snapshots for sandbox sessions.** Build on a recipe's prepared snapshot, then refresh each
  checkout with an incremental `git fetch` when a session starts. Decide how these snapshots are refreshed. Keep using
  the recipe's GitHub token delivery to each sandbox for private repositories. Design records:
  `lore/2026-11-03-tensorlake-sandbox-hosts-design.md` ("Phase 2, as far as it was thought through", plus the measured
  platform facts) and `lore/2026-09-29-per-session-sandboxes-as-the-remote-host-goal.md`.

- **Possibly: shared scratch volumes for sandbox sessions.** Explore Tensorlake cloud volumes as scratch space shared by
  sandbox sessions.

- **Possibly: fork a warm sandbox session.** Explore a memory checkpoint or live copy that preserves running processes.
  A copied supervisor retains its identity and the sandbox's boot ID, so an independent fork needs an explicit answer to
  that ownership problem. Ordinary Clone starts a fresh sandbox from the recipe instead.

## Mid term

- **Adopt ACP v2's prompt lifecycle and background work once harnesses ship it.** ACP v1, which Farhelm and every
  integrated agent speak today, ends a turn only when the agent answers `session/prompt` and leaves a prompt sent
  mid-turn undefined, which is why Antigravity's mid-turn prompts (R-7SXR6) are per harness. ACP v2 fixes this in the
  protocol. Its prompt lifecycle (https://agentclientprotocol.com/rfds/v2/prompt.md) lets a client send `session/prompt`
  while the agent works, answers it once the message is inserted rather than when the turn ends, and reports `running` /
  `requires_action` / `idle` (with the stop reason) as a `state_update`. Its background work
  (https://agentclientprotocol.com/rfds/v2/background-work.md) says `idle` means ready for a new prompt even while
  background terminals, tool calls and subagents run, listed in a `background` field. Both moved to Preview on
  2026-11-20, behind the `unstable_protocol_v2` feature, and can only stabilize in protocol version 2; explicit queueing
  and steering are left to a later RFD. As of 2026-11-18, `claude-agent-acp` and `codex-acp` implemented the prompt
  lifecycle and `claude-agent-acp` and Zed the background list. To check a harness: send `initialize` with
  `protocolVersion: 2` and see which version it answers (`agy acp` 1.5.28 answered 1 on 2026-12-10), then look for
  `state_update` and `background` in its session updates. Once an integrated harness speaks v2, implement v2 in
  Farhelm's ACP client and drop that harness's v1 per-harness workaround.

- **Configure `gh` Git credential helper on ordinary SSH hosts.** Support opting into configuring `gh` as the Git
  credential helper on ordinary SSH hosts (beyond `ssh-host-credentials`'s `GH_TOKEN`-only delivery), taking care not to
  clobber user-owned `~/.gitconfig` unexpectedly. Asked for by the maintainer while planning `ssh-host-credentials`.

- **Select-all key for Linux text fields.** Since the emacs-text-field-keys plan, Ctrl+A in a Linux text field moves to
  the start of the line, as on macOS, so Linux text fields have no select-all key (no Edit menu, and fields have no
  context menu). Decide how and whether to have one.

- **Built-in questions tool.** A built-in questions tool in the style of the interactive artifacts: how an agent asks
  the user a structured question (multiple choice, say), presented like those artifacts rather than as plain text.

- Initial version of agent2agent comms.

- **Remove the startup shutdown of the old private tmux server ("phase 3").** The tmux removal plans
  (`tmux-end-old-terminals` and its followers) keep one piece of tmux on purpose: a supervisor that finds the private
  tmux server an older release left running turns it off at startup, marks the sessions that ran in it as interrupted
  and tells the user. Once no installation can still hold such a server, remove that step and what exists only for it:
  the startup code and its tests, the stored terminal-kind column and its reads (a schema change), the old-terminal
  notification kinds, the scrub of `FARHELM_TMUX` from session environments, and the test fixtures that build a server
  in the old layout. Asked for by the maintainer on 2026-11-11 while planning the removal. When that is safe (a release
  count, or the upgrade floor passing the release that ended old terminals) is to be decided when this is picked up.

- **Re-assess letting agents prompt running sessions.** `farhelm agent prompt` (an agent sending a message into another
  session's running Claude or Codex agent) landed and was turned off before any release: the helm refuses every such
  request, and the command is hidden from agents. One gap remains where a delivered message could do something the user
  never agreed to. The "is it waiting on a question?" check uses a status reading up to about two seconds old, so a
  permission or trust question that appears in that window, or right after the agent starts, can receive the message and
  its Enter as its answer. Re-enabling means fixing that gap or deciding to accept it, then setting
  `AGENT_PROMPTS_ENABLED` in `crates/farhelm-helm/src/agent_requests.rs` to true, unhiding the CLI verb, restoring its
  agent instructions and docs, un-ignoring the end-to-end delivery tests, and writing a new changelog fragment. The
  design is kept as history in `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md` (R-FYSVC).

- **Support Kimi Code.** Add Moonshot's Kimi Code CLI as an agent type: terminal launches with guarded and YOLO
  permission flags, model, effort and prompt choices once their command-line contracts are verified, a harness mark and
  docs page, then session tracking — per-launch hooks/instructions, conversation capture for resume, and waiting/status
  recognition.

- **Support DeepSeek's coding agent.** DeepSeek publishes models, but no clearly official terminal coding agent was
  found on 2026-10-28; the DeepSeek CLIs that turn up are third-party. Confirm the product and its binary first, then
  add it the way Kimi Code is to be added.

- **Consider auto-scaling the transfer window.** Uploads, downloads and tunnel relays between the helm and a supervisor
  each have a fixed 4 MiB credit window, so one stream's throughput is capped near 4 MiB per round trip whatever the
  link can carry. Asked for by the maintainer on 2026-11-08 while planning the chunk-size change
  (`plans/queue/mux-chunk-size.md`): consider sizing the window automatically from bandwidth and round-trip time,
  bearing in mind that on remote hosts ssh's own channel window, shared by every stream, may be the real cap.

- **Cap the Mac app's own localhost tunnels.** Recipe tunnels are capped at 64 tunneled connections per host, but the
  relays the helm opens for the desktop app's localhost tunnels take no permit, so their number is unbounded
  (`crates/farhelm-supervisor/src/service/tcp_relays.rs`, around the relay start). Asked for by the maintainer on
  2026-11-08 while planning the chunk-size change.

- **Search sessions by content or action.** Let the user find a session by what happened in it — which session ran a
  certain task, command, or produced a given output — rather than only by name. What gets indexed and how the search is
  exposed are TBD.

- **Make auto-tunneling safe.** Figure out how to make auto-tunneling properly safe: can we use some hostname trick so
  the service does not present as localhost? TBD. Pinggy? TBD.

- **Restore automatic recovery from a withdrawn waiting update.** On 2026-10-14 the signed release advisories plan was
  narrowed to warning about a withdrawn running version and refusing to install a withdrawn release; a withdrawn release
  that is already installed and waiting for a restart now needs manual recovery, and an ordinary relaunch may still open
  it. The plan, with the blocked question and the decision, is
  https://github.com/scode/farhelm/blob/d8f02862ce4014255d02d4383910999b61c85dbb/plans/queue/release-advisories.md.
  Automatic replacement was blocked by what execution found about supervisor startup: a supervisor claims its state and
  migrates its session database before it checks tmux and before it records its running version. If startup fails or
  stops in that window, the database is newer than the record says (or there is no record), so an update check that
  trusts the record could install an older release that then refuses the database. The ordering exists in shipped
  releases (v0.28.2 included) and was reproduced with a migration from schema 30 to 31 followed by a tmux refusal while
  the record still named 0.23.0. The follow-up: have a supervisor durably record the version it is about to run before
  it can migrate any state, handle compatibility conservatively when it cannot be established (existing installations
  and interrupted startups included, without treating old records as trustworthy retroactively), check how commands
  inside sessions select a binary under the new meaning of the record, and then restore the automatic replacement. Start
  with a focused review of supervisor startup and interruption before implementing.

- **Release stable from the approved RC without rebuilding.** When an RC has been built and declared correct, releasing
  stable should default to promoting that RC's artifacts, not rebuilding everything for the stable tag. Today a stable
  is cut from main and the tag-triggered workflow builds every target afresh, so stable binaries differ from the
  approved RC's even when nothing changed. First find out what prevents reusing the RC builds: whether cargo-dist (the
  generated `release.yml`, driven by `dist-workspace.toml`) can publish the RC's artifacts under the stable version, and
  what the release commit, version settlement, curated notes and the maintainer's signing of the six payloads demand of
  the build.

- **Scroll the grid terminal entirely from a back buffer it keeps itself, instead of history sent by the supervisor.**
  The page already keeps the scrollback it shows and scrolling sends nothing
  (`crates/farhelm-ui/assets/grid-terminal.js`, "Scrollback"), but that history arrives as `history` messages from the
  supervisor's emulator, one message per line that scrolled off, each line at the width it was written
  (`crates/farhelm-proto/src/grid.rs`, "History"), and a `history_reset` rebuilds it whenever the emulator resizes.
  Consider dropping that half of the stream: the grid client appends the rows a `frame.shift` pushed off the top to a
  back buffer of its own, keeping each line at the size it was shown at (the terminal's current size, not reflowed by a
  later resize), so scrolling never depends on the supervisor re-reading its emulator. Two constraints decide whether
  that works. Flow control skips screen frames while a client is behind but still sends every line that scrolled off as
  history, which is how it never loses output (R-4RN86), so a buffer fed only by the frames the client saw would have
  gaps; and a client attaching to a terminal that already has output has no local history to show. Both need an answer
  before the shape is settled. Related to, but not the same as, the grid stream's binary encoding (grid-binary-stream,
  landed 2026-11-09), which kept the split and changed how the same lines are encoded.

- **Look into the GPUI frame-source patch further.** The new desktop app carries a patch to its vendored GPUI that keeps
  GPUI's older macOS frame source (`CVDisplayLink`) on macOS 14 and later, instead of the `CAMetalDisplayLink` GPUI uses
  there by default. Without it, a key press took about 55 ms to reach the screen on the test Mac VM, against about 35 ms
  in the old app and about 30 ms with the patch, because the newer source presents a frame about three refreshes after
  it was drawn. The patch costs idle CPU (about 0.4% instead of 0.1%) and gives up macOS choosing the frame rate
  (ProMotion displays, low-power mode). Kept on 2026-11-13; look into whether Apple or GPUI may eventually drop the
  older path, whether the newer source can be made as fast (setting its frame latency to 1 made no difference on the
  VM), and how it behaves on real hardware with a ProMotion display.

- **Revisit drawing inactive windows at full frame rate.** The new desktop app draws a window at full rate even when
  another app is in front, matching the old app, instead of GPUI's default cap of 30 frames a second. That keeps output
  scrolling smoothly in a window you are watching but not using, at the cost of more drawing (and battery) while output
  scrolls in a background window, which is common while agents work. Decided on 2026-11-13 to match today; revisit the
  tradeoff.

- **Revisit the KDE-blur dependency decision.** GPUI's Linux backend pulls in `wayland-protocols-plasma`, a crate
  declared MIT that bundles KDE Wayland protocol XML files licensed LGPL-2.1-or-later, which are compiled into generated
  bindings in the Linux desktop app. GPUI uses it only as a fallback for blurring a window's background on older KDE
  Plasma, and Farhelm never asks for a blurred window. Decided on 2026-11-13: remove it with a small patch to the
  vendored GPUI if that needs no horrible hacks, otherwise accept it as protocol definitions rather than code. Revisit
  whichever was done, and whether the license check should catch GPL-family files bundled inside a crate whose declared
  license is permissive.

- **Command and control drop-down on Command-backtick.** command and control bound to `` command-` `` (drops down)

- **Agent-operable config through command and control.** agent operable config through command and control

- **A UI activity log that feedback can include.** Keep a timestamped log of what the UI did (dialogs, focus, shortcuts,
  requests to the helm and how long they took), and add an "Include application logs" checkbox to Send feedback. The
  point is general: whenever "I did X and something odd happened" or "I did X and it took about 5 seconds" comes up, the
  maintainer files feedback right after noticing, and the log says what actually happened and where the time went,
  instead of an agent guessing from code. The motivating example: a launch typed as `gh:owner/repo` sometimes ended up
  as a session named exactly that in the wrong repository, and code reading could only speculate that the "Rename
  session" prompt after a quick launch took the typing. A log reading "shortcut ⌘P → quick launch; dialog opened: Rename
  session (after quick launch); focus → rename field; typed 11 characters; Enter → submitted" would have settled it in
  one report.

  What to log: semantic events, not raw input. Which shortcut matched and which action it dispatched; dialogs opening
  and closing, with their kind and why they opened where that differs (the post-quick-launch naming prompt versus an
  ordinary Rename); focus moving between named controls; submit, cancel and Escape; launches and other operations
  starting and completing; and every request to the helm with its start, end, outcome and duration. Timing is a
  first-class requirement, not a nicety: every event carries a monotonic timestamp with millisecond resolution (not only
  wall clock), and anything with a duration logs both ends, so "it took like 5 seconds" can be broken down into which
  request, wait or render was slow. Ideally the helm logs the same requests with its own timing under a request id the
  UI log also records, so a slow step can be split into UI, network, helm and host time; how far that correlation goes
  is a design question.

  Privacy, by construction rather than by care: never log typed characters, only counts ("typed 11 characters into
  Name"), since fields hold prompts, paths, repository and host names, and secrets such as API keys. Model events as a
  closed set of typed kinds rather than free-form strings, so a later edit cannot leak a session title or path by
  accident, and name controls by Farhelm's own labels, never by page content or peer-supplied values. Requests are
  logged by route shape, not by the ids, paths or names inside them. The checkbox reveals the exact log text that will
  be sent before Send, keeping the dialog's existing contract that what it shows is the whole submission. An update to
  the feedback rules (`CONTRACT/feedback-announcements-help.md`) has to state this promise.

  Shape: an in-memory ring buffer per window (last few hundred events or about 10 to 15 minutes, to be tuned), never
  written to disk and never sent anywhere until the box is ticked. This covers the "only noticed afterwards" case as
  long as feedback is filed soon after. Most events can come from a few shared places rather than per-call-site logging:
  the shared modal dialog component, the shortcut dispatcher, one page-wide focus listener, and the API client for
  request timing.

  Caveats:
  - Size. Feedback is capped today at a 4000-character message (shared by the UI, the helm and the farhelm.io endpoint)
    and a 64 KiB request body (the helm and the endpoint); the maintainer plans to raise those limits. Compress the log
    in the client before sending. The dialog still shows the uncompressed text.
  - Where the log lands. The endpoint files each submission as an issue in a private GitHub repository, and an issue
    body is limited to roughly 65,000 characters and is not a place for a compressed blob. The endpoint will need to
    decompress and split the log across comments, or store it elsewhere and link it; decide before building the client
    half.
  - Who can read it. Whoever can see that private repository can read every included log, which is one more reason the
    privacy rules above must hold without exception.
  - The helm side has no file logging yet (stderr only, per R-AC1JV and R-R9AQJ), so helm-side timing for a report would
    have to come from an in-memory buffer as well, or wait for file logging.

## Doc todo

- Tell users that a working-copy (checkout) root must be a location only they can write: Farhelm is not designed for
  roots shared with or writable by other local accounts, and does not check. R-DAM8Y states the rule.
- Tell users that closing, exiting, or deleting a terminal tab also stops services the tab shell's startup files started
  there first (an `ssh-agent`, an editor daemon, a detached tmux server), and that services the agent's launch started
  first are not affected. A tmux autostart guarded by `TMUX` fires during the agent's launch, and one that execs tmux
  keeps the agent from starting. Likewise, a personal tmux server or an ssh ControlMaster that the agent is the first to
  start ends with Stop, Restart, Replace or Delete, and one a command in a tab is the first to start ends when the tab
  closes or the session is deleted, each with everything the user later ran in it or through it, including from outside
  Farhelm. R-1S92G and R-XEDC6 state the rules.
- Tell users what Stop, Restart, Delete and closing a tab can and cannot kill on a Mac, and on a Linux host whose
  supervisor runs without a usable systemd user manager. There, a background process that has detached from the
  session's terminal is found only through an environment marker, so one that hides or overwrites its environment
  survives: non-dumpable and setuid programs, and daemons that rewrite their process title, such as nginx with default
  settings or Postgres started through `pg_ctl`. Servers kept in the foreground under the agent are still stopped. Point
  Mac users at running such servers in the foreground, or stopping them themselves. R-EWWP0 states the rule.
- Tell users that bash and zsh are the supported login shells on every host: agents and terminal tabs start through the
  login shell, and other shells, csh and tcsh included, may fail to launch them. R-3EAYV states the rule.

## Tricky bugs

## Deflake

- **Wait for the terminal-host helper to restore stdout in the descendant PTY test.**
  `the_exit_is_reported_while_a_descendant_holds_the_pty` in `crates/terminal-host/tests/host_lifecycle.rs` failed in
  the v0.44.1 Linux release gate when it sampled stdout during the helper's readiness FIFO write. Failure evidence
  `0363fbf7-7a8f-4f6d-b2cb-b627e371d917`. The isolated retry `f1492329-18dc-4d14-a6c6-6610282d20f5` and hosted retry job
  `137328954707` passed the test. The fixture should make the descriptor restoration observable before asserting that
  the descendant still owns a PTY.

### Difficult deflake

## Broken tests

## Code cleanup

### Turning rules into structure

A 2026-10-19 assessment of about 530 recent product fixes found that most were an agent missing a rule, written as prose
or per-call-site discipline, at one place when a sibling path already followed it. The five refactors chosen from it
landed on 2026-10-21. A second assessment that day found that recurring fixes had since moved mostly to UI state and
interaction. After an adversarial review, the maintainer chose the five behavior-preserving refactors below, each of
which makes one such rule something a type, a single owner or a default enforces. A behavior change aligned with the
problem a refactor targets (making drifted copies consistent, say) is allowed in its own `fix:` PR; unrelated changes
are not.

## Maybe later

- **Decide how terminal snapshots are supposed to work.** Every checkpoint of a terminal in a terminal host encodes the
  whole terminal (screen, up to 12,000 lines of scrollback, modes) into one self-contained blob, even though most of the
  scrollback has not changed since the previous snapshot. That repeated work is what makes typing pause during a
  checkpoint and what makes the burst at an orderly supervisor stop expensive. The plans `faster-snapshot-encoder` and
  `stop-checkpoint-burst` only make today's whole-terminal encode cheaper and rarer. The maintainer takes a position
  first, in particular on whether snapshots should be maintained incrementally, and implementation follows. Two shapes
  came up while planning those plans: incremental on the host (a base snapshot plus a chain of changes, which needs a
  new snapshot format and a protocol change for hosts that outlive every release), or incremental in the supervisor
  (cache the encoded bytes of history rows and re-encode only the screen and new rows, producing the same v1 blob as
  today). The repository records no reason for the original choice of whole snapshots.

- **Revisit the desktop app idle CPU findings.** `lore/2026-11-26-desktop-idle-cpu.md` records where the desktop app's
  idle CPU goes and how it grows with the number of running sessions, with fixes ranked by improvement per unit of added
  complexity. The first two were taken up at once; revisit the rest (pausing GPUI's display link when nothing needs
  drawing, fewer or cheaper frames in front, and the ones not recommended then) and whether the numbers still hold.

- **Reconsider terminal-native as a style for the app.** Direction 8 in
  [the dialog directions mockup](https://snippets.scode.org/s/farhelm-dialog-directions/) (everything in the terminal
  font, a prompt and block caret, fzf-style counts, dashed rules) was well liked, but the launcher's look won for the
  Cmd+K, Cmd+J and Cmd+L dialogs because it is consistent with what the launcher and Settings already have. Reconsider
  it as a general style.

- **Park the docs-shot pointer on a quiet point when no element qualifies.** Before each docs screenshot, the pointer is
  parked on an element with an id that nothing reacts to. A redesign that removes the last such element (as the
  launcher's title row went) breaks every shot of that surface until each gets its own park target. Fall back to a point
  in a dialog's padding, a gap between controls or the window margin, clear of every hover and tooltip area and of
  popovers. That needs the vendored GUI bridge (`vendor/gpui-agent`, changed together with its patch file) to hover at a
  coordinate, and on a Mac, where the real pointer moves, the point park has to work too.

- **Restore deleted sessions.** Support undeleting a session that is in the trash. Consider supporting undelete for
  sessions without a managed checkout too, by retaining their metadata. Don't forget name recycling: we probably want
  some kind of quarantine on names so that they aren't immediately recycled, so that restoring a session can be done
  without changing the absolute path to its checkout.

- **Protect the repository against force pushes and similar, while agents can still merge.** Guard main and the release
  tags against force pushes, deletion and other history rewrites in a way that also binds agents, while still letting
  them open, publish and merge PRs as they do today. Main's branch protection already disallows force pushes and
  deletion, but it does not apply to administrators, and agents work through the maintainer's own GitHub account, so it
  does not stop them. Tags have no protection at all (the repository has no rulesets), though the release procedure says
  a tag is never deleted or reused. Work out what GitHub rulesets, bypass lists or a separate agent identity can enforce
  without blocking the PR flow.

- **Reduce the peak memory of snapshots made mostly of cell fixups.** The terminal snapshot encoder still builds cell
  fixups in their own buffer and copies them after the stream, so a fixup-heavy snapshot peaks near twice its size.
  Painting those bytes in place too needs a separate design; the ordinary stream-heavy case already reuses its final
  blob's allocation.

- **Crappy model warning.** Let the user pick a list of models they never want to run. Warn when an agent's TUI
  indicates that one of those models is being used anyway.

- **Input-method typing in grid terminals.** Terminals that run in a terminal host are drawn by the grid terminal
  client, which does not show an input method's composition at the cursor or place the candidate window there: composed
  text reaches the program once committed, but the composing itself happens out of sight. Doing it the way xterm.js does
  means porting its composition helper (a preview element and an input element kept at the cursor on every render, plus
  Chrome and Korean input that arrives outside composition events), which failed the complexity gate of the
  terminal-host work. Verifying it needs real input methods, not only synthetic composition events.

- **Let an agent delete its own session.** `farhelm agent delete` refuses a session's own id (plan
  `agent-delete-and-prompt`), because the request holds a lock keyed by the asking session that the delete would wait
  on, and the session's credential is revoked mid-request; R-RAFEN declines `farhelm agent replace` for the same reason.
  Allowing it needs a shape where the helm answers first and deletes afterwards. Decided 2026-10-16 while planning agent
  deletion.

- **Reconsider an ordered WebSocket channel between the GUI and the helm.** On 2026-10-15 the maintainer chose ordering
  in the GUI instead (a request waits only for this GUI's unanswered saves; plan `ordered-gui-helm-requests`), after a
  planning deep dive. The deep dive found that the helm could replay WebSocket frames into its existing routes
  unchanged, but estimated about 5,000 to 8,000 lines over 7 to 10 PRs. The largest single cost is migrating the browser
  tests, which intercept API calls over HTTP in 461 places that would not see WebSocket frames. It also leaves lasting
  complexity: plain HTTP must stay for tabs left open across a helm upgrade, every new route needs an ordered-or-not
  decision, middleware must be kept in step across two ways into the helm, requests disappear from browser devtools as
  separate entries, and one stalled socket stalls every request. Its one gain over GUI-side ordering is fewer
  connections over a high-latency tunnel. Large transfers (attachments, downloads), terminals and the event feed would
  stay off the channel. Revisit if remote browser use over slow links becomes common, or if GUI-side ordering proves
  insufficient.

- **Further harden the release and update trust chain.** The chain is already hardened: installs and updates come from
  get.farhelm.io with signed checksums, and CI no longer signs. Further steps would raise the bar: a Vercel user that
  holds only the get.farhelm.io project; disconnect the docs project from Git (its automatic deploys are off only by a
  setting in agent-writable `website/vercel.json`); tag rulesets and GitHub immutable releases; lock down the DNS,
  registrar and email accounts; and review the source diff before signing, since the signature proves who published a
  release, not that its code is sound.

- **Experiment: a different allocator for the release binaries.** EXPERIMENT ONLY; nothing changes without a measured
  win. The release binaries are static musl, whose allocator hands memory back to the OS eagerly; about a quarter of the
  supervisor's CPU was the kernel's cross-CPU interrupts from those `munmap` calls, though most of the churn came from
  polling that has since been removed (#1738, #1766). Profile the supervisor again, try mimalloc or jemalloc, and keep
  it only if a before/after measurement on the same workload shows a clear CPU win worth building a C allocator for
  every release target. Baseline numbers and method: `lore/2026-10-08-supervisor-idle-cpu.md`.

- **Install Claude and Codex on a host for the user.** Offer to install Claude Code and Codex (only those two) on a host
  on the user's behalf, always through each vendor's one-line curl installer, and optionally copy the user's credentials
  for them over to the host. Choosing to copy credentials must come with a warning that it is the user's call, including
  the risk that a provider bans the account for use across hosts. Offer it in two places: as an action in the host's
  pop-up menu, and as an opt-in option (off by default) when adding a host. Relatedly, adding a host should probe it
  once Farhelm's own installation there is complete.

- **Guard the website's install command against a rogue change.** Add automated protection so that an agent cannot
  replace the `curl … | sh` install command on the docs website without the maintainer noticing. The command is what new
  users paste into a shell unread, and it appears in three places (the site header, the Install page, and the README)
  that nothing checks today. Agents land changes to main without the maintainer reviewing each one (the plans monitor
  does, for one) and can trigger a website deploy, so a changed command could reach the live site unseen. What the
  protection checks, and where (the website build, a check against the live site, an alert to the maintainer), is to be
  decided when the entry is planned.

- **Brick test a release before signing it.** Today the brick test can only run after the maintainer has signed the
  release and published it at its version path on get.farhelm.io (it does not need `/latest` moved). The signature is
  about security, not about the release being free of bugs, so needing it first is not a bug in itself. But it ties the
  two steps together, and ideally the brick test would not need a signature, so the maintainer could brick test a
  release separately from signing it. Several parts of the test lean on the signature. The installer and the helm only
  fetch releases from get.farhelm.io, which only serves signed ones. The helm checks the signature on the remote-host
  payloads it downloads. The old app's in-app updater checks it against the keys compiled into that old release. And the
  brick test's first check verifies the candidate against the previous release's keys. The trade-off is realism: every
  way around the signature (a mirror, a test-only key, skipping verification) makes the brick test exercise something
  other than what a user's upgrade actually does.

- **Require a systemd user manager on Linux, with no fallback.** Decided 2026-10-02: on Linux, a usable `systemd --user`
  is simply required, and Farhelm has no fallback for working without one; macOS has no systemd and keeps the portable
  process sweep. A Linux host whose user manager is missing, hung or broken is a broken host, like one with an I/O error
  or a full disk, not a mode Farhelm adapts to. What is left is the implementation, not the decision.

  Today there are two fallbacks. A Linux supervisor that finds no usable user manager uses the same sweep macOS uses,
  with the weaker cleanup guarantee R-VWAAM and R-EWWP0 describe; a definite "no usable manager" answer is cached for
  the supervisor's lifetime, while a probe that times out is retried a minute later. And since #1279, a launch that
  meets a slow user manager still starts, just without a scope, so that session relies on the sweep for good while later
  launches check again. Both go. A launch or tab open on Linux that cannot get its scope fails visibly instead of
  starting unscoped, and a supervisor that once found the manager unusable checks again rather than keeping that
  verdict. The code saving is small, since the sweep itself is shared with macOS and only the `/proc` reader is
  Linux-specific. The real gain is that a Linux host stops flip-flopping between systemd and no systemd: scope use is
  decided per launch and per tab against a cached verdict, so one session can mix scoped and unscoped processes, and a
  stale "no usable manager" verdict can make cleanup skip a scope that does exist. That mixing breeds edge cases like
  these two, found in review-feedback triage on 2026-10-02 and folded into this entry rather than fixed separately:
  - Delete skips a tab's scope (`delete-skips-scoped-tab-on-stale-verdict.md`). An agent launched without a scope
    because systemd was briefly unreachable, a terminal tab later opened inside one, and a supervisor whose first
    systemd check after a restart failed: Delete then never checks the tab's scope and reports success, and a process
    the sweep cannot see (such as an `ssh-agent` started by the tab's shell startup files) outlives the session with
    nothing left that can find it.
  - A failed create orphans its scope (`create-rollback-orphans-unconfirmed-scope.md`). When a create fails after the
    agent started and systemd does not confirm the scope's kill, the rollback still removes the half-created session if
    the sweep came up clean, so a daemon the sweep cannot see keeps running with no session to Delete. Dropping the
    fallback does not change this by itself, because the trigger is a hung manager at rollback time. Make the rollback
    behave like every other cleanup Farhelm cannot confirm: the create fails visibly and the session is kept, so a later
    Delete can retry once the host is healthy.

  A related case was folded into this entry on 2026-10-11 for the shared rollback site and remedy, rather than scoped
  and unscoped process mixing:
  - A failed database confirmation discards cleanup ownership
    (`failed-confirmation-discard-session-despite-failed-process.md`). When a create's database confirmation fails and
    its process sweep also fails, a confirmed end of the session's terminal host still drops the session record. A
    surviving detached process then keeps running with no session left to Delete. The trigger is a local storage
    failure. Keep the session when cleanup cannot be confirmed, so a later Delete can retry.

  When executing, check that all three cases are actually gone.

  Once the fallback is gone, also assess what the process sweep still has to do on Linux (to look into, not decided,
  2026-10-05). With every launch and tab in a scope, the walk from the process numbers of a session's terminals (their
  hosts' children) has no Linux reason left, since its stated purpose is hosts without tab scopes, and dropping it there
  removes the short process-number reuse race R-AZJV7 currently accepts as an interim measure. Whether the
  environment-marker sweep should stay as a backstop, for processes that left the scope but kept the session marker (an
  agent running `systemd-run --user --scope`, say), is part of the assessment.

- **Decide what process cleanup promises on macOS.** macOS offers Farhelm no equivalent of a cgroup scope. launchd
  tracks a job by its process group, which `setsid` escapes, and the kernel's coalitions, the closest analogue, are as
  far as we know private API (not verified). So Stop and Delete there rely on the walk down from the terminal's process
  and the environment marker, with the residuals R-VWAAM and R-EWWP0 list. Work out what Farhelm should promise and do
  on macOS, and how much of that machinery earns its keep: for example whether the walk from the terminals' process
  numbers is worth it, and whether the short process-number reuse races R-AZJV7 accepted on 2026-10-05 as an interim
  measure should stay accepted for good.

- **Goose foreground ownership.** Keep the basic Goose reporter for now; it does not distinguish a native or shelled-out
  child that inherits the reporter from the foreground conversation. The stricter database-backed implementation is
  preserved at the `goose-capture-complex-2026-09-23` tag for comparison. The research and proposed smaller replacement
  are recorded in [the Goose session-tracking assessment](lore/2026-09-23-goose-session-tracking.md). Revisit only if
  reliable child isolation becomes a product requirement or Goose exposes a direct root/subagent role signal.

- **Pi foreground ownership.** Assess whether native or shelled-out Pi children can replace or withdraw the foreground
  conversation's restart target, then define the smallest admission check that preserves legitimate foreground
  transitions. This is an assessment task, not a claim that every vendor path has been reproduced.

- **OMP foreground ownership.** Assess whether native or shelled-out OMP children can replace or withdraw the foreground
  conversation's restart target beyond the checks now landed in #814, and define any remaining smallest admission check.
  Preserve legitimate foreground transitions and avoid extending the reporter's scope without evidence. The earlier
  cross-harness evidence for this and the Pi entry is preserved in
  [the historical ownership assessment](lore/2026-09-20-harness-conversation-ownership.md).

- Reconsider the first-use configuration experience for `gh:` launches when no working-copy root is configured. The
  first version refuses the launch and points to the CLI command; consider an inline GUI flow on initial use or another
  improvement that makes setup easier. Keep the general preference for CLI configuration of rarely changed settings.

- Reconsider agent parent/child relationships: either remove them or make them useful. Current parent tracking is
  optional, and fleet `agent create`/`clone` do not record the asking session, so the parent filter cannot reliably
  answer which sessions an agent created. This is largely unused complexity today; assess whether useful tracking is
  worth keeping before extending it. The current limitation is explicitly accepted in R-TD0NZ.

- Close the read side of what attached hosts can learn about the fleet. Acting across hosts already needs the user's
  approval (or the requesting host's "run farhelm commands without asking" setting), but any attached host can still
  read the fleet-wide session and host listings and, through an approved spawn that applies a template, any template's
  full contents including command lines, and through an approved clone any session's command line; R-18NTD and R-R09QX
  accept that only until this lands. The end state: only explicitly trusted environments may interrogate other hosts'
  session and template data. Preserve the eventual ability for agents to orchestrate sessions across hosts through an
  explicitly authorized launch policy, potentially trusted templates, without a card for every step.

- Make agent hook installation an explicit step surfaced to the user: tell them which hooks Farhelm installs for which
  agents, and have them accept specific hooks, so Codex launches no longer need `--dangerously-bypass-hook-trust` and
  its `-c` overrides. Today that bypass lets unreviewed hooks in the user's Codex config home and in a trusted
  workspace's `.codex/` run; R-TNYV2 accepts it only until this step exists.

- Use the per-host yolo safe / sensitive setting (from the Near term entry "Guard against yolo launches on sensitive
  hosts") to decide which hosts appear red in the session list. The launch warnings this entry originally also proposed
  moved into that Near term entry.

- Support agents' native voice modes by piping audio through the helm to the supervisor and onward to the agent. Assess
  feasibility later, including how agents accept audio and what transport or audio-device integration would be needed;
  this entry does not commit to a design.

- Take a pre-upgrade backup of the on-disk state so a release can be rolled back. Rerunning the installer pinned to an
  older `FARHELM_VERSION` swaps the binaries back cleanly, but it does not make a downgrade work: both stores refuse to
  open a database whose `user_version` is above what the binary understands (deliberately — misreading is worse than
  refusing), so any release that bumps a schema (0.3.0 takes both the helm and the supervisor from 14 to 15) leaves the
  older binary unable to open the state it finds. Today the only rollback is a state-directory backup taken by hand
  before upgrading (the 2026-08-31 upgrade kept one next to the old binary), and remote hosts updated by the helm have
  the same problem for their own supervisor state with nobody taking a backup at all. Wanted: the upgrade paths — the
  installer for the local machine, and the helm's host update for remote ones — snapshot the state directory (a copy, or
  SQLite's backup API, taken while the old version is stopped) before the new version first opens it, keep a bounded
  number of such snapshots, and document the restore. Noted 2026-09-03 while cutting 0.3.0-rc.1.

- Consider dropping the race-proofing around host identity, keeping the identity itself. To be clear about what stays:
  the per-install identity the supervisor mints on first run and stores in its own database, independent of hostname and
  address, so a retargeted row or a state directory moved to another machine is recognized as the same install; "never
  silently merge" as a user-visible rule; and the mismatch surfaced with both identities and an adopt choice. What goes
  is the machinery that closes millisecond windows in RECORDING it: the empty-slot-only compare-and-swap in
  `record_first_contact`, the dialed-configuration check inside the same transaction (a retarget straddling a
  handshake), the separate adopt CAS with in-transaction cache purge, the never-reused connection tokens that every
  session-cache and mutation write carries, and the split of one "something is off" situation into three connection
  states (`identity-mismatch`, `duplicate`, `identity-unverified`) each with its own remedy text and re-probe policy —
  about 1,500 lines of helm implementation plus ~2,000 of tests across `store.rs`, `manager.rs`, and `hosts.rs`. The
  replacement is check-and-ask: on connect, compare the reported identity with the stored one; equal or empty means
  record and proceed, different means freeze and ask. The races it stops defending against need a retarget or a second
  first-contact to land within one handshake of another, and even then the consequence is a wrong identity the next
  connect flags as a mismatch, not a merge nobody sees. R-W3F3H ("structurally impossible at the storage layer") and
  R-PHTF0 ("a schema invariant") would be rewritten to say the check is a check. Write-up:
  https://claude.ai/code/artifact/c3d3a74b-ae55-45c7-b3ca-fe30f9f97432

- Replace `install.sh`'s park/journal/rollback with plain idempotency. The floor to keep: re-running the installer from
  ANY intermediate state converges to a correct install, and no single binary is ever torn — download and extract into a
  staging directory inside `$INSTALL_DIR`, verify, then `mv` each binary into place, which is an atomic rename on one
  filesystem. Keep the outer brace group too; it is two lines and is what makes a truncated `curl | sh` execute nothing.
  What goes is the transactional layer built on top of that: the `mkdir` lock with ownership checks, the
  `PARK`/`INSTALL`/`UNDONE` journal, `rollback_from_journal`, the two rollback branches in the replacement loop, the
  `.old` parking files and the refuse-unless helpers around them — about 220 of the script's 527 logic lines (the other
  ~570 lines of the file are comments). Be honest about the size: the ~300 logic lines that remain are things any
  correct installer needs — target detection with the Rosetta case, prerequisite probing, latest-version discovery,
  `SHA256SUMS` handling, tar member validation, the `--version` cross-check, PATH advice, the closing messages — and
  `test-install-sh.sh` mostly tests THOSE (404, checksum mismatch, malformed archives, versions, prerequisites, the
  closing-message contract, the nothing-outside-`$INSTALL_DIR` diff); only the forced-failure rollback leg goes. Given
  up: a kill between the two macOS binaries' renames leaves one new and one old until the next run (the desktop shell
  finds its sibling by path, so a mismatch shows as a refusal, not silence), and a failure after placement no longer
  restores the previous binaries — re-run instead. A modest cut, worth taking when someone is in the file anyway rather
  than on its own.

- Fly.io Sprites as a host kind: a session backed by a per-second-billed microVM that freezes when idle, with "pause
  this host" in the UI meaning "stop paying for it". Assessed 2026-08-30 against a real sprite; the findings, the code
  mapping (a `HostKind::Sprite` over the existing ssh transport via the sprite CLI's ProxyCommand emulation, a
  provisioning flavor for a host with no systemd and no sftp, a `Paused` host state), the SPEC conflicts to surface, and
  a build order are in `lore/2026-08-30-fly-sprites-as-a-host-kind.md`. The same entry sizes the related "native app
  attaches to a remote helm" mode and the cheaper installed-web-app alternative.

- **Pluggable host creation.** Let users plug in their own scripts that spawn and destroy hosts for sessions to run on,
  rather than Farhelm knowing each provider itself. Related to Tensorlake hosts and the Sprites host-kind entry above,
  which build specific providers in.

- Sandboxed agents with scoped GitLab credentials, especially on Tensorlake hosts and the proposed Fly.io Sprites hosts:
  give an agent a token that reaches only the repositories it works on, minted per sandbox. GitLab rather than GitHub
  because GitLab lets the token creation be automated, while GitHub's scoped tokens have to be created by hand in a
  browser.

- Extend container sessions to macOS container hosts, help users prepare or obtain images, and consider stronger
  isolation beyond the experimental Linux rootless Podman support.

- **"Learn more" links from the GUI to the docs.** Once the official documentation lives at a stable URL, add direct
  "Learn more…" style links in various places in the GUI that point at the relevant documentation page. Which places get
  one is to be decided when this is picked up.

- **In-app intro guide.** Build an introductory guide into the app itself, so a new user can learn Farhelm's core
  concepts and first steps without leaving it. Form and content are to be decided when this is picked up.

- **Consider allowing exactly one UI attached to the helm.** A single GUI attached to the helm is the supported user
  surface, and several concurrent GUIs (browser tabs, the desktop app, other devices) are best effort. Consider going
  further and refusing a second concurrent UI outright, for simplicity: races between clients would stop being possible
  rather than merely unsupported. Part of deciding is what replaces today's multi-client machinery that
  `CONTRACT/terminal-core.md` specifies (one attached client per session, takeover with a displaced snapshot and
  take-control action), including how moving between devices would work, and that agents acting through fleet operations
  are not a UI and would still act concurrently. Came up in review-feedback triage on 2026-10-01.

- **Inject commands into agents from the UI.** A button such as "stop all work and restart" could send a message to a
  running agent. `farhelm agent prompt` holds the delivery path for Claude and Codex but is turned off for now (see
  "Re-assess letting agents prompt running sessions", Mid term); a UI button and delivery to other agents remain
  separate work. See R-JWP00, and the design kept in `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`
  (R-FYSVC).

- **Make copying work out of the box with Codex.** Since Codex 0.157 its fullscreen interface captures the mouse, so a
  plain drag in its prompt box highlights text without copying it; the drag-copy hint plan only explains this to the
  user. Consider a launcher option to turn Codex's fullscreen mode off (`-c tui.fullscreen_transcript=false`, the
  setting `/tui` → Scrollback saves), or another way to make copying work without the user having to know Codex's copy
  key. Decided 2026-10-02 while planning the hint.

- **Whole-app zoom.** The font size plan covers terminal text only. Consider a zoom for the whole UI as well: the
  desktop app's webview has a native zoom Farhelm never uses (Cmd/Ctrl +/− do nothing there today), while on the web the
  browser's own page zoom already works but cannot be driven from a button. The rest of the UI uses about 110 hard-coded
  pixel sizes, so a CSS-based scale would be a refactor. Deferred 2026-10-02 as more work than the terminal control.

- **Fix Mac window restoration across display scales.** On a Mac whose displays use different scaling (for example a
  Retina laptop and a non-Retina monitor), the desktop app can reopen at the wrong size or position and save that wrong
  geometry again on close. The saved size is converted with the new window's scale and the position through the current
  scale (`crates/farhelm-ui/src/desktop/window_state.rs`). The desktop window-persistence rules
  (`crates/farhelm-desktop/INTERNALS.md`, R-YG515 and R-19MF7) do not yet cover mixed-scale displays. This needs work
  and verification on a real Mac with mixed-scale displays; do not fix it blind. Deferred in review-feedback triage on
  2026-10-11 (`window-restoration-uses-wrong-display-scale-macos.md`).

- **Let the Mac's supervisor outlive the desktop app.** The local supervisor now keeps running after the app quits, but
  the helm lives in the app, so until the app is reopened the agents' `farhelm` commands that need it (`farhelm spawn`,
  and the `farhelm agent` verbs) fail inside those sessions, and nothing restarts a supervisor that crashes while the
  app is closed or starts one at login. Consider a launchd agent like the Linux systemd units, so that those commands,
  and the skills and command-line features built on them, keep working with the app closed. Deferred 2026-10-04 while
  planning `plans/queue/hook-report-files.md`, which keeps conversation tracking working without a supervisor and states
  this gap in the spec as expected for now.

- **Keep a nested Grok from erasing the session's conversation switch.** A `grok` started inside a Grok session can make
  Restart resume the wrong conversation. Here's the sequence. You are in conversation A in a Grok session and run
  `/new`, which starts conversation B, and Grok's hook saves a report saying "this session is now in B". Before Farhelm
  reads that report, the session's Grok starts another `grok` (through its shell tool, say). That second `grok` runs
  your configured Farhelm hooks too, because Grok's hooks live in its configuration rather than on the launch's command
  line, and its hook saves a report for the same session that replaces the first one. Farhelm then reads the second
  report, sees that it comes from a `grok` nested below the session's own, and refuses it, which is correct, but B's
  report is already gone. The session stays on A, and Restart resumes A although you were in B. In a brand-new session
  whose first report was the one replaced, nothing is recorded, and Restart stays unavailable. Farhelm never records the
  nested `grok`'s conversation; the failure is a stale or missing conversation, never a wrong one.

  The window is short while the supervisor runs, since it reads reports every two seconds, but covers the whole outage
  while it does not (on the Mac, while the app is closed). It exists because each session keeps only its newest unread
  report (Grok keeps two: the one naming the conversation and the newest per-prompt one), and the check that refuses a
  nested report runs when Farhelm reads the file, not when the hook writes it. Reporting over the supervisor's socket,
  before #1594, checked each report as it arrived, so a refused report could never displace a good one. Claude, Codex,
  Pi and OMP are not affected: Farhelm adds their reporter to the one launch it builds, so a copy of them started inside
  a session reports nothing. Unverified: whether B's later per-prompt reports correct the session on their own; they
  only add detail to a conversation already named, so the session may stay on A until the next `/new` or a restart.
  Possible fixes: keep every report as its own file and apply them in order, so a refused report never replaces another
  (the plan ruled out only a capped queue, which would evict reports during a long outage); keep a slot per reporting
  process; or have the hook check its own process chain before writing. The accepted gap is recorded in R-H7ARM. Found
  2026-10-05 reviewing the `hook-report-files` plan's report.

- **Investigate harness-native notifications.** Claude Code and Codex can raise desktop notifications themselves, by
  writing terminal escape codes that a supporting terminal turns into a system notification. Claude Code picks the
  channel with its `preferredNotifChannel` setting (in `/config`; values such as `iterm2`, `ghostty`, `kitty` or
  `terminal_bell`) and fires when it needs the user: a permission prompt, or sitting idle waiting for input. Codex does
  it with `notifications = true` under `[tui]` in `~/.codex/config.toml`, and fires when a turn finishes and on approval
  requests. Inside Farhelm those codes reach the supervisor's own terminal emulator, which does nothing with them, so
  they end in Farhelm's terminal rather than a native terminal app. Investigate what Farhelm could do with them: surface
  them as client notifications, use them as a status signal, or nothing. Related to the ntfy.sh entry under Near term.

- **"Phone home" supervisors.** Allow supervisors to come up and register themselves with the helm, instead of being set
  up or pushed from the helm, so hosts show up dynamically as they come and go.

- **Tagging/capabilities for hosts and sessions.** Add tagging/capabilities so an agent can say "do X on a session on a
  host with capabilities Y" rather than naming specific hosts or sessions.

- **Trust zones.** A trust zone is scoped to a project and carries certain credentials; a session in a trust zone may
  spawn other sessions in the same zone, on hosts that allow that zone.

- **Consider a "project" concept that is not a session or a repo.** A project would be an object that lives across
  sessions and can span repositories, owning things that belong to the work rather than to any one session or checkout:
  its own identity, context, skills, a favicon, memory, and similar. Whether Farhelm has such a concept, what it owns,
  and how it is created and selected are all TBD.

- **Make the session list scale past its 500-session ceiling.** Each host lists at most 500 sessions and the helm's list
  across hosts at most 500, by design (R-H5R6G, R-39S32), and the `session-limit-notice` plan only tells the user
  through the rail bell when a ceiling is hit. If people do run that many sessions, make the list scale instead.
  Recorded by the maintainer on 2026-11-18 while planning that notice.

## Unbucketized
