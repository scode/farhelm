# Use Claude Code in the Farhelm agent pane

## Outcome

Implement the Immediate TODO from the direct agent effort. Finish with a selectable experimental Claude (Farhelm) on
trusted ordinary hosts, using the user's installed Claude Code with the official TypeScript SDK. The user can have a
conversation and come back to it. Tests, a prototype or a hidden driver alone do not complete this plan. Preserve
terminal Claude and existing Codex and Antigravity behavior. No SQLite history work here.

Read the effort's Direct Claude design, its Planning boundary and Investigation for claude-host-proof. The reset and the
decisions below take priority over earlier proposals. Do not resurrect the routing investigation. No subscription
preflight, login management, credential inspection, API-key veto, billing promise or independent network destination
check. Claude handles the user's existing configuration. Honor a deliberately selected Farhelm Claude endpoint exactly
as terminal Claude does. Otherwise add none. Never select a fallback or move a desktop login. Keep secrets out of
records, diagnostics and state.

## Delivery order and acceptance

Use reviewable PRs in this order, splitting where necessary. Follow the current prompt-setting work if landed, without
depending on unmerged code. Recheck current agent-kind dispatch map, typed launch, protocol numbers, checkpoint
versions, installer inventory, CLI help and direct driver creation and adoption before implementation. Coordinate with
prompt-setting-help on overlapping files. Maintain the same usable state between steps with the new choice unavailable
until ready.

1. **Run Claude through the real host.** Start with working production code. Use an external Node runtime on the session
   host. Have the user install the official SDK alongside Node as a host prerequisite for the experiment. Resolve the
   SDK from the host's global npm installation outside the project, never from project dependencies or a runtime
   download. Pass the installed Claude binary explicitly. Embed only Farhelm's small adapter as source in the single
   host artifact and materialize it like the Pi reporter with private, versioned ownership. No JS in the desktop
   runtime, new service, vendored SDK or redistributed Claude binary. Use the current public query API and a documented
   minimum SDK/CLI capability set, with the study's 0.3.354 and 2.1.354 pair as test baseline. Verify before declaring
   support, give exact platform-specific installer links, copyable commands and a retry preserving the draft on first
   use, refuse unsupported behavior and permit compatible updates. Never break running helpers during an upgrade.

   Use one live Query per host child, a bounded versioned stdio protocol with a small explicit operation set and
   separate diagnostics. Keep policy in Rust. Feed the host's existing driver and checkpoint system. No private CLI
   protocol. Add a distinct claude-direct identity without changing old defaults or serialized terminal Claude launches.
   Use exhaustive dispatch, explicit capability refusals and required protocol bumps. Keep all older checkpoints
   readable. In a real host integration test exercise two streamed prompts, a tool, Stop and replacement of the
   supervisor while the helper stays alive. No second process or repeated prompt on adoption.
2. **Run the conversation.** Apply the actual directory, trusted user/project/local settings, managed policy, Claude
   Code system preset and one ordered Farhelm append at launch and resume with snapshot: false. Test removal on Restart.
   Retain user-configured MCP and hooks subject to existing trust. Exclude changes that would invalidate permission
   policy or the bound worktree. Keep each prompt literal, including slash-like or mention text unless an existing
   Farhelm command consumes it. Map dispatch IDs to unique SDK input UUIDs. Handle duplicate text, partial versus final
   replacements, a result naming several inputs or none, hook suppression and child events without guessing delivery or
   ending a root turn on a child completion. Use the shared queue with Wait behavior on a busy turn and retractable
   pending inputs. No mid-turn sending. Escape interrupts once, preserving uncertainty, Stop ends the whole owned tree.
   Include error, cancelled and background states, tools, exit codes when supplied, shortened diffs, thinking summaries,
   and separate child attribution using existing rows and warnings. Child work protects against premature idle. Keep
   pending requests visible, typed, exact and independently addressable across ordinary reconnects. Only allow one-shot
   decisions and supported forms. Deny unrepresentable actions. Test cancellation, repeated answers, overlapping
   questions, unrelated children, late events, a helper dying mid-answer, gap retirement and journal overflow. Use
   existing input positions and bounded replay. Never automatically resubmit unknown operations or regenerate authority
   from a transcript.
3. **Come back to it.** Keep the reported Claude session ID with its host and canonical directory, distinct from the
   terminal locator. Implement Restart through explicit SDK resume of that same conversation. No guessed latest
   conversation or prompt replay. Refuse missing, expired, inconsistent or unsupported resume with a visible explanation
   and preserve recovery options. Keep previous history on failure. Carry no old callbacks across cold starts. Use
   Claude's documented in-session /clear and conversation_reset, never a replacement process or second Query. Only
   dispatch the explicit built-in through a verified command path. Keep pasted text literal. Match user_message_uuid
   when supplied, accept the reported new_conversation_id even for unexpected resets, distinguish it from the SDK
   session locator and fence old events and requests. Preserve launch credentials and background work under the shared
   warning contract. Verify this on the real pair including a background task, a reconnect during clear and a cold
   Restart before and after another prompt. Never reopen the old conversation on a race. Block on concrete
   incompatibility instead of silently stopping work. Test failed clear, cold resume after Stop, matching first ID,
   duplicate writers, interrupted startup and continuity through an actual supervisor replacement. Verify orderly
   shutdown including descendants.
4. **Make it usable.** Wire Claude (Farhelm) through the usual experimental launch choices, Settings, templates, Clone,
   Replace, Restart with, approvals and CLI, including explicit refusal on unsupported paths. Existing raw Claude stays
   primary. Ordinary local and SSH only. No recipe, disposable, container, command-template or agent-prompt shortcut.
   Show the existing experimental badge, warning, Agent tab and prompt strip. Use a text label without a new licensed
   mark. Offer launch model and effort consistent with installed Claude. Use terminal Claude’s launch catalog. Display
   only supported or reported choices and permissions. Defer usage reporting, mark uncertainty honestly. Defer live
   switches, native image content, voice, rich roster and optional commands. No dead controls. Keep shell tabs ordinary.

   Guarded requests native auto without bypass. Check that the selected model supports auto and that setPermissionMode
   accepts it before the first prompt. Preserve unsent text and explain how to select a compatible model on refusal.
   Fail visibly if unavailable, never fall back silently. YOLO requests explicit bypass only via established
   confirmation. Treat unknown risk conservatively. Preserve risk across adoption and clear. Use the destination Claude
   trust opt-in to permit trusted directories only, excluding home and ancestors. Do not edit Claude's trust file for
   direct mode. Explain the direct implication in Settings and at launch. No project code or query before trust. Use one
   global setting as the effort requires. Offer the disclosure on first interactive use. Refuse unattended starts while
   off with the precise path to enable it. No per-launch account card. Never let an agent or settings import enable it.
   Keep trust, YOLO and account consent separate. Do not expand this into a new account system. The maintainer approves
   offering this experimental option once tested with the notice below, subject to applicable terms.

## Settled choices

R-AXJCJ. Add a fourth exception for installing Node.js and the Claude Agent SDK globally with npm on the session host
for experimental Claude (Farhelm). Farhelm names missing prerequisites, the host and how to install them. It installs
neither. R-QDBET. Farhelm is written in Rust throughout, async on tokio, in one cargo workspace, except for small assets
handed to another program's runtime on the session host, the Pi and OMP reporters and the Claude (Farhelm) adapter. The
adapter translates the official SDK only. Policy, saved state and display stay in Rust. R-5HAG9. The GPUI desktop app
runs no non-Rust code and bundles no runtime. The assets named in R-QDBET travel as data for the host's own runtime.

R-83Q6H. The best-effort trust edit applies to terminal Claude only. Claude (Farhelm) requires the same switch to be on
at launch and resume, including for users who already enabled it. Farhelm makes no trust edit for Claude (Farhelm).
R-3WWNF, R-ZASES, R-0HJQN and R-FEC0R. Read the current destination policy, pin the resolved folder through approval and
launch, and refuse before project code runs if trust is off or uncertain or the folder is home or its ancestor. Explain
in Settings and at launch that project hooks, commands and servers may run without asking. Never reuse a saved launch as
permission. R-84Y3C and R-CF5ZA. Terminal Claude may still ask and its trust edit remains best effort. Claude (Farhelm)
cannot ask. An existing Claude trust entry alone does not enable it.

New Claude rule. Allow Claude (Farhelm) is a single helm-wide setting, initially off. Only the user can enable it in
Settings or by accepting the same disclosure at first interactive start. Explain the SDK, host configuration, possible
charges, subscription uncertainty and user responsibility. Default to Cancel and keep the draft. Never infer consent
from an agent request, import, template or other setting. While disabled, refuse unattended launches and resumes with
directions to Settings before stopping anything. Turning it off leaves running sessions and reattachment alone. Once
enabled, ordinary launch and restart checks apply. No repeated account warning, no new bulk restart exception and no
account approval card. Keep existing restart and destructive consent rules.

R-ANTM3 and R-3CZP5. Claude (Farhelm) Guarded requests auto without bypass. Before sending any input on launch or
resume, require the SDK to report auto support for the selected model and accept setPermissionMode('auto'). This does
not prove every action is reviewed. If unavailable, explain and refuse. If Claude later reports a conflicting mode, halt
further prompts and approvals, interrupt once and warn that work may continue. Treat unknown risk as YOLO for display.
Latch YOLO on reported bypass. Only an explicitly authorized YOLO launch requests bypassPermissions. R-2G0T3 and R-FW5K0
have no Claude rule. Show the exact live request, folder, tool, complete input and requesting child. Allow once returns
unchanged input with no saved grants. Deny incomplete requests. Withdraw on cancellation, lost output or exit. Accept
only supported root AskUserQuestion forms with unique question texts, never a generic Allow.

The existing trust switch applies to all starts. Keep launch and resume pinned to the approved destination. Existing
agent-request approval rules otherwise stand. No new per-launch account approval. Verify the global setting on the helm
before destructive steps. Refuse unattended and bulk attempts while disabled, before stopping anything. Revalidate stale
approvals. Use Settings → Agents → Claude Code → Allow Claude (Farhelm). On first interactive launch show:

> Enable Claude (Farhelm)?
>
> There’s been confusion about what Anthropic’s terms allow when using a Claude subscription through another app. Out of
> caution, we ask you to take responsibility for any risk under those terms if you use a subscription.
>
> Farhelm uses Anthropic’s official Agent SDK to run your installed Claude Code on the session host. Claude handles
> sign-in and uses that host’s account settings. Usage charges may apply.
>
> Farhelm doesn’t provide an account, modify your Claude installation or check whether your subscription covers this
> use.
>
> Read Anthropic’s guidance
>
> Cancel
>
> I accept the risk and enable Claude (Farhelm)

Link to https://code.claude.com/docs/en/legal-and-compliance. Default to Cancel. Offer no preselected acceptance.
Preserve the draft.

Keep the common initial prompt and host path attachments. Defer native image blocks and disable recording. Preserve
existing unavailable-setting explanations, live child rows and overflow. Refuse arbitrary named conversations on every
launch surface. Restart and Restart with use only this session's accepted Claude report. Never trust an ID generated
solely by Farhelm. Keep model-only launches on terminal Claude. Preserve the wrapper around the effective host command,
display its exact nonsecret invocation and protocol-resume note. Use ordinary local or persistent SSH destinations only.
Refuse recipe-backed launches.

## Evidence

Update product and module rules, manifests, tests and changelog with each change. Use a scripted peer for deterministic
failure cases and the production launch path through helper, host, supervisor, helm and pane. Test the hello rejection
of mismatched protocol versions, saved launches, selected endpoint parity with fake values and absent overrides. Include
desktop interaction and narrow/wide golden evidence. Test terminal Claude plus direct ACP and Codex for regressions.
Exercise local Linux, macOS and Linux over SSH with no personal installation or account. Record unavailable platform
evidence and do not enable an unverified platform. For any real SDK fixture run, follow the project's opt-in rules.
Never spend a paid prompt or touch a live install. Do not re-run routing experiments. Prove the shipped path works with
the real SDK against a local scripted provider in isolation, two turns and one reconnect denial, using the study
controls with the maintainer's explicit approval for the isolated test and pinned downloads. If a platform, public API
or release decision prevents delivery, report the concrete limitation after independent work. Do not declare success for
fixtures alone.

## Running this plan

First confirm the nearest Git worktree (including a .git file) or jj workspace containing the session belongs to
`scode/farhelm`. All project paths start there. On mismatch stop without writing even a log or trying an outer checkout.
The goal must start inside the project. Resolve the absolute path to log.md in the directory printed by
`cargo xtask records path plan/claude-conversation` and immediately invoke `agent-resumeable` on it. Start fresh only if
absent. Otherwise read it all, reconcile with the claim, open PRs, checkout and latest decisions and resume where work
stopped. Follow `plans/.agents/executing.md`, "Executing one plan", including the independent resume check.

### Resources

Immediately after resume and before delegating, start your own resource monitors. Resolve the scode-build-goal skill's
scripts/watchdog with realpath. Put farhelm-plan-claude-conversation-watchdog.json in the executing checkout's parent
directory outside the record. Sample every 60 seconds with a --path each for checkout, home, system temporary directory,
status directory and session scratch. Restart with added worktrees and build paths on other filesystems. Use default
alerts for free disk below 5 GiB (a quarter on volumes below 20 GiB) or below both 10% and 20 GiB, and available memory
including cgroups below both 10% and 4 GiB. Expect another alert per further quarter lost and one on recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

### Scope and review

Work directly in no-workhorse mode. Never activate, load or follow scode-galaxy-brain or scode-model-routing. Stop any
active routing under the required planning override. No lower model or effort for implementation. Same-model,
same-effort helpers are fine where useful, with separate workspaces for concurrent writers. The resume, blocked question
and report readers, spec and wording reviews required by `plans/AGENTS.md`, "Sub-agents this file requires", and the
designated PR reviewer are exempt. Use scode-harness-shellout for unavailable native models.

Before a substantial departure or repeated repairs, have a fresh reader at your own model and effort reassess the need.
Give them the request, decisions, outline, diff, proposed change, motivation, simpler alternative ruled out and a
private findings path. Apply this charter.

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

Keep delegates within the outline. Return unapproved dependencies unimplemented with checks and gaps at handoff. Log
consequential choices and alternatives as DECISION. Remove unnecessary machinery while meeting the goal. Never ask in
conversation, even for optional work. Decide routine forks and log them. For expanded scope, weakened guarantees,
missing required evidence without an agreed fallback or a required authorization, continue independent work then block
under step 10. Reviews and log entries grant no permission. Put context and follow-ups in the report.

Use jjstack for a linear stack of small drafts on main@origin or this plan's own resumed PRs per step 6. Use
`plan/claude-conversation/<nn>-<short-name>`. Keep that base through delivery. Correct the owning PR even on resume.
Follow step 9 before each push. Never edit plans, website docs or screenshot scenarios, mark ready or merge. Apply root
AGENTS.md "Tests and validation", "Conventional Commits" and "Changelog fragments".

Before finishing each PR, require one fresh-context Opus High reviewer. Give the checkout root, range, acceptance
criteria, private findings file and verbatim test-authoring checklist where applicable. Review correctness, missed
cases, invariants, design fit, simplicity and idiomatic code. Report in descending severity with file, quoted code,
problem and smallest fix. Change nothing else or VCS state. Resolve findings before moving on.

Finish when all drafts together satisfy the evidence requirements and latest Decisions and pass review. Then follow step
11 for the whole stack and delivery. Reassess the effort in the report with a recommendation to proceed, narrow or stop.
Do not edit the effort brief. Leave Status, direction, prior decisions, Review of claude-conversation and new TODOs to
plan review.

Report what a user can actually launch and on which hosts. Identify missing platform evidence. Stop at delivery. Leave
shared conversation history for subsequent planning.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- Keep documented, intended interfaces and local sign-in (R-K9N6P, R-RCF9H, R-7GQP7). Redact errors and keep credentials
  out of arguments, storage, frames and logs (R-BN9KY, R-MQEMM, R-GGTZ5). Preserve launch credentials through an
  in-place clear. Preserve agent confinement, ordinary command and YOLO approval rules and destructive checks. Keep
  trust, account and permission checks independent. A stale click, repeated create or a second viewer must never grant
  fresh authority.
- Keep exhaustive harness dispatch (R-48XTJ), launch checks at both ends, one source of defaults and conservative risk
  (R-Q190K, R-4W7XQ, R-MH24P, R-NW17G, R-2NW45). Preserve old fingerprints, words and defaults including collisions with
  custom agent IDs (R-1JE66, R-KXF2K, R-8TTK1, R-JF35D). Use existing launch composition, wrapper and private argv rules
  (R-CWSC0, R-9GVWJ, R-NQHRB). Resolve prerequisites through the host launch environment away from the project. No new
  shell probe.
- Bump affected protocols together and supply message fixtures (R-GHG95, R-62WE3, R-BHMV9, R-BXCXR). Refuse mismatched
  hello versions, never decode old wire traffic (R-5V0X2). Keep host lifetimes, input positions, checkpoint budgets,
  immutable files and compatibility with running sessions (R-5519D, R-4EKRW, R-7NVTN, R-CH45P). Stop must also reap
  descendants over SSH.
- Keep prompt identity private and separate from harness IDs (R-5B6V2, R-QEZRK). Preserve cancellation, status and
  background evidence (R-SCEC9, R-8F034, R-S6GA7). Keep tool inputs complete and inert, refuse oversized forms or
  requests, never shorten approval diffs (R-77XBE, R-7KWMV, R-BGGMT, R-TVR0D). Use the existing pane, failed-send
  recovery, Wait queue, draft and viewport preservation, explicit gaps, slash-command ordering and reconnect behavior
  (R-QHC43, R-BWGME, R-A70GF, R-ATSYP). No fabricated usage, mode or title.
- Keep the existing global warning exceptions and one-click interrupted Restart after enablement (R-HXPNJ, R-W0R12,
  R-ZHVGQ, R-CH7N8, R-M429Y). Ordinary card and host permissions still apply (R-M77NW, R-050NV, R-0HEFD, R-5V5T8,
  R-Q6W9B). Agent starts cannot enable the feature. Keep parallel prompts and all other integrations working.

### Must change

Make the following edits to the owning product and module rules in the PR that changes behavior. Record the confirmed
choices in spec history. The text under Settled choices controls the confirmed edits. Apply matching details, examples,
manifests and enforcement links in the same change. Give new rules fresh IDs.

#### Confirmed by the maintainer

Current excerpts follow. Apply the approved wording in Settled choices above to the corresponding IDs in steps 1
(runtime), 2 (tool decisions) and 4 (setup, trust, account and permissions). The global enablement rule is new in
harness-claude and settings-and-preferences.

- R-AXJCJ — “Standard operation never requires SSH or a separate command line, except three v1 carve-outs: transport,
  bringing up the helm's own machine, and recovery from a release below the upgrade floor.”
- R-QDBET — “Farhelm is written in Rust throughout, async on tokio, in one cargo workspace.”
- R-5HAG9 — “The GPUI desktop app has no non-Rust runtime code.”
- R-83Q6H — “Settings → Agents → Claude Code has an off-by-default switch to answer Claude's trust question for
  structured Claude launches in any directory outside the home checks; the edit is best effort and can be…”
- R-3WWNF — “Codex, Muse and Pi workspace trust comes from the destination policy and off-by-default Settings switches;
  there is no per-launch trust choice, and the old remembered trust value is ignored.”
- R-ZASES — “Each agent's Settings folder-trust help states that the switch applies to agent launches (not Command
  launches) on local hosts, SSH hosts and persistent Add-host sandboxes—covering New, Clone, Restart…”
- R-0HJQN — “`LaunchSelection.workspace_trust` stays on the wire and in stored selections, and selection JSON without it
  still decodes.”
- R-FEC0R — “With automatic workspace trust on an agent create, spawn or clone into an existing directory, the card and
  launch use one canonical target-host directory; retargeting the alias cannot redirect it.”
- R-84Y3C — “Without an override, Codex, Muse and Claude may still ask for directory trust.”
- R-CF5ZA — “The Claude trust help leads with the mechanism: Claude has no supported switch, so Farhelm edits Claude's
  settings file (normally ~/.claude.json), which also holds sign-in and state.”
- R-ANTM3 — “Guarded uses flags or a protocol mode.”
- R-3CZP5 — “Switching to an unrestricted mode latches YOLO for the run (kept across `/clear`); a Guarded launch that
  cannot be guarded, or a Guarded clear that loses output after its new conversation opened and…”
- R-2G0T3 — “Pending permission requests survive viewer disconnects and supervisor restarts with their fixed arrival
  action and options independent of trimmed history.”
- R-FW5K0 — “Codex root forms require explicit submission and can be nonblocking.”

#### Companion changes required by those decisions

The following groups give current excerpts followed by the planned amendment. Keep unrelated clauses.

- R-A2BX8 — “A newer `farhelm` must accept everything a running or resumable session was handed and will hand back;
  these values are a compatibility surface held to wire-format care (the surfaces are listed in detail).”
- R-KGEXY — “Every path a session holds (hook program, reporter variables, PATH entry, `-e` asset, supervisor socket)
  must keep naming a working `farhelm` or file; nothing may move or remove one while a session can…”
- R-TA0BV — “The Pi and OMP reporter invocations, the JSON their assets write to the hook, and the materialized asset
  files are frozen; a new asset version is published beside the old ones, never over them.”
- R-A9FF3 — “The supervisor's state-directory entries are inventoried in detail (each owned by its module), with
  `<state_dir>/hosts/` and `<state_dir>/agents/` at mode 0700 and each `<state_dir>/launch/` spec and…”

**Step 1.** Add the materialized Claude adapter to the state inventory and running-session list. Publish each version
beside the old one. Every later supervisor must drive all shipped stdio versions. Keep golden fixtures for each. No
startup sweep.

- R-AE47K — “Every checkpoint format, a launch's initial one included, stays readable by every later supervisor.”
- R-PS4ZX — “Checkpoints stay under the 16 MiB slot (shedding oldest transcript past 2 MiB / 8192 events, retaining a
  bounded current-run startup-notice prefix while starting or failed, and fitting tool events before…”
- R-CR9TC — “Only `agent_kind::direct_driver` selects the protocol driver and any adapter.”

**Step 1.** Use the next free checkpoint format for Claude. Keep every old reader, extend the Codex range and reject
Claude fields in older formats. Bound the adapter version, requested and reported mode, session and confirmation state,
input UUIDs, child runs and callbacks under the existing slot budget. Register Claude at direct_driver.

- R-CDEEH — “No client supplies the structured launch snapshot as compiler input; the supervisor reads the stored
  selection wherever its own work needs it.”
- R-50PZM — “`LaunchHarness::guarded_flags` is the single source for both the compiled Guarded argv and the launcher's
  help text; a directly integrated agent's Guarded is a protocol mode with no flags.”
- R-TZYXB — “Model changes drop unsupported efforts; on an agent-type change a matching catalog entry keeps the model,
  else the old type's custom model clears; a borrowed catalog is read but never owned, and a model…”
- R-01MKA — “Offer Fable, Opus, Sonnet and custom IDs (`--model`), always five efforts (`--effort`).”

**Step 1.** Claude (Farhelm) shares terminal Claude's model and effort catalog. It sends model, effort and permissions
via the SDK. Its Guarded flag slice is empty. The supervisor checks structured choices.

- R-ACCKR — “Prompts the agent cannot take yet wait in one queue in arrival order (steers go first during their turn, up
  to 16 prompts and 128 KiB, refusing past either).”
- R-650Q4 — “Prompts, permission answers, question responses, cancels and conversation clears are checkpointed with
  their input position before sending, replaying only what the host never accepted.”
- R-S4ME6 — “A steer joins the turn the viewer saw, keeping its clock, or comes back without starting a turn.”
- R-6A50T — “Attach sends one snapshot, then the whole prompt record and undelivered list through `last`, then
  `ReplayComplete`, then live events.”
- R-N0Z5E — “Status comes from the runtime (Waiting, Running, Idle, Exited, Error on setup/protocol/guard failure even
  after exit; provisional Unknown while an open runtime cannot tell whether the agent runs, a…”

**Step 2.** Save a unique input UUID before each write. Echo UserPrompt before TurnStarted. Only root input evidence
naming that UUID proves pickup. Never retry on timeout. Advertise Wait. An autonomous turn starts its own clock without
consuming a queued prompt. Count reported background tasks. Child completion never closes the root.

- R-ANJE2 — “A hook prints one line pointing the agent to `farhelm agent`, plus the blocked instruction when enabled
  (exceptions R-035YF, R-B7TTN).”
- R-WZ1M0 — “While Ask agents to notify when blocked is on, sessions started or restarted afterwards get the
  blocked-agent instruction wherever the pointer is delivered, after it (Claude, both Codex launches, Muse,…”
- R-0QJFB — “**Blocked agents** has **Ask agents to notify when blocked**, naming those agents, and an optional **What
  counts as blocked** field with Farhelm's wording shown read-only while empty and Reset to default.”
- R-E8CAF — “Deliver extra instructions only beside the pointer at conversation start or resume (including a direct
  agent's `/clear`).”

**Step 2.** Name both Claude integrations. Append instructions to the Claude Code system preset for direct Claude at
start and resume, retaining them on clear. Include notification and extra instructions in their established order. No
terminal hook for direct Claude.

- R-P2FZ3 — “The surface is local and terminal-styled: flat monospace rows in the terminal palette, a conversation
  shorter than the pane standing right above the prompt with the spare space above it (gone once it…”
- R-MQ6EB — “A prompt's attachments are at most 32 absolute host paths of at most 4096 bytes without control characters
  and never file contents.”
- R-27FD6 — “For a directly integrated agent, check the attachment limit before recording.”
- R-E7RV8 — “Only Claude, Codex, Codex (Farhelm), Muse and Antigravity (Farhelm) report Waiting generally (Muse layout
  limits in R-WY0MX).”

**Step 2.** Show only supplied reasoning summaries and use the existing pinned roster. Claude (Farhelm) can report
Waiting. Pass attachments as approved host paths only. Refuse dictation before recording and explain why.

- R-BPTZ2 — “After a session or its conversation is replaced, Restart may resume the previous conversation within a
  brief window, and Farhelm may then keep following it (accepted).”
- R-S249S — “A launch with no accepted report has no captured identity and refuses Restart (pointing to Replace /
  Replace with, R-2RVX3), including after a fresh Claude start clears capture (R-XV9Y4, Grok/Antigravity…”
- R-3XDE5 — “Restart is offered only when Farhelm knows the agent type, has captured the conversation and can resume it;
  otherwise Restart is unavailable, never a fresh start or another command (only R-KFY26 runs a…”
- R-W5NN8 — “Before showing a fresh Codex (Farhelm) root, including on `/clear` or adoption, require its checkpoint and
  withdraw any capture and provenance together for that session and launch generation at FULL sync…”
- R-F9K19 — “`RestartOffer` is `resume` when captured conversation fills the resume command (plus old-Grok R-SMPC8) or,
  for a direct agent, its protocol confirmed a captured conversation and its run can continue…”
- R-K32D7 — “Ticker and Restart commit protocol-reported conversations and settled mid-session model/effort overrides
  under the capture claim.”

**Step 3.** Apply the Codex durable withdrawal rule to direct Claude. Before showing a new conversation, including after
clear or adoption, checkpoint it and withdraw the previous capture atomically. A racing Restart may never reopen the
retired chat. Keep Restart unavailable until a checkpoint has the expected root session report for a real user turn in
this conversation.

- R-H4XZZ — “Farhelm identifies an agent's conversation only from the harness's own explicit, accepted report, never by
  scanning vendor state or inference.”
- R-BQ832 — “Restart (and Restart with) refuses unsafe runs.”
- R-K9YVJ — “For harnesses that report a named start through the ordinary path (detail), a named Restart with keeps the
  old capture until an accepted report replaces it, unless R-7ST9B clears it (accepted gap in…”
- R-0B625 — “An agent launch with a stored resume command, or a protocol-resumable direct launch, offers Restart with
  even without a captured conversation, then requiring a conversation (registration rules in detail).”
- R-1DHJ0 — “When missing capture blocks resume after a known tracking skip, Restart and Restart with… name the agent
  and the launch's cause even after reopening, without timing or a feedback invitation.”
- R-AVXBQ — “Restart with identifies directly integrated agents by stream kind.”
- R-EKYNT — “Farhelm passes the selector literally as one argument without a shell, except for the quoted wrapper path
  and the explicit OpenCode model guard, which both preserve it as one literal argument.”

**Step 3.** Only an explicit matching root report counts. Verify the saved conversation on the same host in the bound
folder before stopping. Check the first session-bearing event on resume. Restart with can use only that capture. Explain
missing capture and offer recovery.

- R-KFY26 — “When the session's Claude conversation has no recorded finished turn and its reported transcript file is
  missing after stop, Restart runs the start command, clears the capture (R-XV9Y4) and notifies,…”
- R-8DKG3 — “Claude's transcript check applies only without a recorded finished turn (R-KFY26), only tests whether the
  file exists and never refuses or withdraws; a missing file makes Restart run the start command and…”
- R-4JAN2 — “Conversation-identity integration is required for Claude Code, Codex, Goose, Pi, Muse, Grok, Antigravity
  (TUI) and the directly integrated harnesses (Antigravity (Farhelm) and Codex (Farhelm)), subject to…”
- R-75ND8 — “Restart relaunches the agent in the same working directory and resumes the session's own conversation; it
  always preserves the conversation, except R-KFY26's missing Claude transcript and R-X7AK4…”
- R-JB9SF — “Plain Restart resumes the session's own conversation (exceptions in detail); the agent relay has no
  selector for a different conversation.”

**Step 3.** Name all three direct integrations. Restrict terminal Claude transcript probes and fresh-start exceptions to
terminal Claude. Claude (Farhelm) never starts fresh on Restart.

- R-GGZXH — “Agent launches for the eleven built-in agent types (list in detail, two experimental) carry the agent type
  plus supported model, effort and permission choices and an optional wrapper prefix.”
- R-X7A0R — “Directly integrated agents are experimental and marked so: prominently in the launcher (an Experimental
  badge — amber at rest, inverse contrast on accent-filled selected chips or highlighted rows —…”
- R-AP3N5 — “The rail's gear opens Settings, whose sidebar has General, Where sessions run, Agents and Custom agents
  groups (list in detail).”

**Step 4.** Add Claude (Farhelm) as the twelfth built-in and third experimental integration. Extend the direct-agents
introduction and scope to harness-claude. Mark the choice experimental and explain host prerequisites and folder trust
in Settings → Agents → Claude Code.

- R-ND4KD — “Farhelm offers Claude's trust hint for a structured Claude launch.”
- R-F6ZGS — “Protected `GET`/`PUT /api/checkout-agent-trust/{harness}` exposes one harness's switch and its dismissal;
  the Codex variants share both.”
- R-FTYYM — “`GET /api/checkout-claude-trust` returns `enabled` and `hint_dismissed`; its PUT takes only an `enabled`
  bool.”
- R-A2G8C — “The stored workspace-trust choice is applied to Claude launches by the supervisor's launch shim, as a
  best-effort settings edit.”
- R-A1G8J — “The Claude trust edit is skipped, with a terminal notice giving the reason, when `HOME` is unusable or a
  nonempty `CLAUDE_CONFIG_DIR` is relative; the launch continues.”
- R-P8B0C — “The Codex, Muse, Pi and Antigravity (TUI) trust switches are independent checkout settings that default off
  and leave the path-preview revision unchanged.”
- R-X4VC4 — “The helm derives workspace trust when composing: disposable destinations enable it where the harness
  supports it, other destinations use the agent's Settings switch.”
- R-HMFAM — “Workspace trust has its own Trusted workspace or Not trusted chip.”

**Step 4.** Use the existing Claude trust route for both agents. Restrict the hint, shim edit and best-effort notices to
terminal Claude. For direct Claude show the actual pinned folder and trust implications in launch help and on approval
cards. Missing trust refuses launch.

- R-RH61W — “`--permissions` has a closed set of values; `--agent` accepts built-in agent names (the experimental
  `antigravity-acp` and `codex-direct` included) and registered custom-agent IDs (except one a built-in…”
- R-7XYR0 — “A listed session's `agent` is its agent type's word (including `codex-direct` and `antigravity-acp`) or
  `custom`, never a profile name.”
- R-DHX8N — “The helm composes an agent start command with `{farhelm_args}` last and, for agent types with conversation
  reporting, a resume command of the start choices, the resume selector, then `{farhelm_args}`; in…”
- R-26DT9 — “Initial prompts work for Claude, Antigravity (TUI), Antigravity (Farhelm), Codex, Codex (Farhelm), Grok,
  Muse, OMP and OpenCode.”
- R-Q5K2X — “An agent launch's resume command is composed from its start command's choices plus a per-harness resume
  selector (list in detail); a directly integrated agent has none and resumes over its protocol.”

**Step 4.** Add claude-direct to accepted words and listed agent types. Accept a literal initial prompt after launch
checks. Show the effective wrapped adapter start command and protocol resume explanation. No selectable command or
resume placeholder.

- R-HQ0R3 — “`agent create` and ordinary `spawn` take `--conversation <ID>` for a one-time named start; commands,
  managed checkouts and inherited spawns refuse it.”
- R-8P0EV — “New, Clone and Replace with offer an optional one-time conversation selector under More options for agent
  launches; empty means a fresh start.”
- R-ANCKG — “A launch to a new managed checkout and any command launch refuse a conversation selector.”
- R-QD59H — “The selector's label is per harness (conversation id, session id or session file, list in detail).”

**Step 4.** Hide the named selector for Claude (Farhelm) and refuse --conversation on all paths. A Clone starts a new
conversation.

- R-CYK8Y — “A known model ID with a single owner supplies the agent type when none is chosen (current and older catalog
  models); a variant borrowing another agent type's catalog is not an owner (detail).”
- R-T25SQ — “Model-only templates and CLI flag edits fold against the whole catalog: a foreign latest model reserves its
  spelling, a foreign older one stays usable as a custom spelling; a borrowed catalog is folded as…”
- R-QTED7 — “Custom (for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP) takes user permission flags, split into
  literal previewed words with no expansion.”

**Step 4.** An inferred Claude model selects terminal Claude. Require explicit selection for direct Claude. Custom flags
remain terminal-only.

- R-8SJ0X — “On managed Claude Code launches and restarts with a delivered API endpoint, Farhelm sets the base URL and
  token from the same selection after login shell startup, immediately before launching the…”
- R-06JRG — “A session process behaves as if the user had SSHed in and typed the command in their interactive shell
  (PATH, rc-file variables, locale); that test settles sourcing disputes.”
- R-6FCWV — “From an environment, `farhelm agent agents` lists the same launch choices as for an ordinary session.”
- R-BZABV — “Claude Code and terminal Codex get recipe API endpoint authentication through Farhelm-launched processes.”
- R-WCNA4 — “Structured launches in a session's own sandbox or container trust the workspace automatically where Claude
  Code, either Codex agent, Muse, Pi or Antigravity (TUI) support it.”
- R-DAWVX — “Local hosts, SSH hosts and persistent hosts created with Add host follow Settings for workspace trust.”
- R-JWW47 — “The template editor offers placement through Runs on without checking readiness; only a recipe whose base
  the provider cannot run is disabled, and a new environment cannot be saved without a recipe…”

**Step 4.** For eligible hosts give the adapter and its Claude child the explicitly selected endpoint pair through the
launch environment. No implicit override. Describe the adapter in launch exceptions. The destination determines
eligibility even from a template or agent request. No Claude (Farhelm) on recipes, containers or disposable hosts.

- R-G2CDR — “A failed or questioned launch waiting for the user comes back, with its draft and error, through its notice
  or, whenever that action is available, through the same action on the same session (New, Clone,…”

**Step 4.** Keep the draft when the first-use notice or setup instructions are dismissed. Reopening reads the actual
global setting. Never replay consent.

- R-YDKKK — “An export is a `.tar.gz` of `manifest.json` and a scrubbed, compacted `helm.db` copy without installation
  identity, runtime state or environment hosts.”
- R-7D4YH — “Trust-revoking writes, including identity adoption, every save of an ordinary SSH host's credential choices
  or outbound tunnels and every configuration bundle import, and the environment seal run at FULL…”

**Step 4.** Leave the Claude (Farhelm) choice out of exports. Import preserves this installation's choice. Save
revocation at the same durability as other trust revocations. Test both directions on upgrade and import.

- R-F2SRF — “An agent-requested fresh checkout keeps the trust choice shown on its approval card through dispatch and
  any environment startup.”
- R-9XRNS — “While its retry record is retained, a keyed retry is matched by the request as sent (key, host, templates,
  flags and more), not by what it resolved to; the agent YOLO rule can still refuse it (R-ND66R,…”
- R-ND66R — “For managed-checkout creates, an approved first attempt is reconciled before any new preview or card; the
  YOLO rule still checks today's launch.”

**Step 4.** For Claude (Farhelm), recheck current trust and enablement on every start, delayed Allow, restart and keyed
retry. Rechecking may only refuse, never upgrade the shown choice or run a second launch. A Restart card describes
current policy. Preserve successful idempotency.

- R-WTKZZ — “Ordinary SSH hosts (not local or recipe-backed hosts) offer a Host settings Credentials section (GitHub
  token and Claude/Codex None or API endpoint) with explicit Save, 20 s supervisor push,…”
- R-4GJDX — “Each agent's recipe credential choice is None or API endpoint (base URL plus optional named endpoint
  token).”

**Step 4.** On eligible SSH hosts deliver the selected endpoint pair to direct Claude with the same guarantees as
terminal Claude. Never enable the integration for recipes.

- R-WN0VK — “Precondition failures (nonexistent directory, unknown template, unreachable host) fail the create with a
  visible error and no session.”
- R-9GVWJ — “Only `LaunchSpec.argv` and two probes for wrapped launches use `["bash", "-c", line]`.”

**Step 1.** Check prerequisites on the session host before create or stopping a session, under the authorized launch
wrapper after login shell setup. Reuse the actual launch command in a readiness phase. No new general-purpose shell
invocation, project package search or project load before trust. Report missing or outdated components in the form.
Later runtime failures surface on the session.

- R-A6JEC — “Codex checks the gateway, provider, instructions and effective permissions before accepting a root.”
- R-GB1W8 — “Codex keeps client and server IDs separate and fails on ambiguous messages or unanswered setup requests.”
- R-X4A5H — “Terminal Codex, Grok and OMP require ownership version 1 for exact Resume through one per-kind predicate
  every surface consults (Codex exception: R-ZFRHN); Claude, Muse, Antigravity (TUI) and custom…”

**Step 1.** Identify the root through SDK reports, never terminal hooks or process attribution. Version and bound every
message. Keep identifiers distinct. Show unknown informational events as a bounded notice. Refuse unknown requests and
fail visibly on lost protocol integrity. Keep diagnostics separate and redact them.

- R-035YF — “The instructions pointer is on by default.”
- R-EM332 — “Anything Farhelm attaches to a launch is invisible inside the session whether it works or fails: no
  terminal output, no non-zero exit, no agent-visible error (exceptions in detail, including the Claude…”

**Step 2.** Disabling instructions removes the append on next Restart. Verify exactly one enabled block even after
reset. Use an agent startup notice for optional integration warnings. Never continue past a required check.

- R-BWGME — “`/clear` opens a fresh conversation (resetting the transcript and detaching viewers to attach again) only
  on a ready run with an idle root and no held prompt, never resending the initial prompt.”
- R-HCKBW — “Hold the attachments lock from ownership check through delivery, and refuse input from an attachment made
  before the runtime last rebuilt its state from a checkpoint or a clear last opened a conversation…”
- R-ZE9PQ — “Take the snapshot, prompt record and undelivered list under the attachments lock that replaces the old
  viewer.”

**Step 3.** A reset in the live query is authoritative even after timeout or interruption. Fence events by query and
conversation. Stop dispatch during uncertainty. Persist withdrawal before a reset can invalidate the saved target. On
definite failure retain the unchanged chat. On lost output or indeterminate result show the gap and keep Restart
unavailable until continuity is established. After a reset retire old requests and surface waiting messages as
undelivered for recall, without replay. Warn on unexpected reset. Test each race with a queued prompt. A child
permission request alone still allows manual root input.

- R-JVJKA — “The Claude saved-transcript check assumes the supervisor sees Claude's filesystem; behind a home-remapping
  wrapper, Restart without a recorded finished turn starts fresh, with a notification (known gap;…”
- R-FKKYZ — “Before admission a named start's agent-only eligibility, raw selector and bounded executable argv are
  validated, with no unfilled conversation slot and no placeholder program.”
- R-RG0ME — “Named Restart with requires a stored resume command (a directly integrated agent's protocol stands in for
  one) and bypasses only the captured-target offer, the active failed-read report retry refusal…”
- R-VE4WN — “The replacement launch is validated as create does, then, before destructive work, checked against the
  stored launch and the current `Resume` offer (what named Restart with bypasses is R-RG0ME; for a…”
- R-09ZDC — “`unsaved_conversation` is an additive wire string, omitted when absent.”
- R-XF9CS — “Restart with opens the launcher in restart mode, editing only launch settings and the conversation before
  resuming.”

**Step 3.** Use getSessionInfo(id, { dir }) in the same configuration and verify the bound directory separately. Hide
manual ID entry. When saved and live targets disagree, show the discrepancy and offer an explicit new session while
keeping the old history. Never advise entering an ID. Explain possible continued work and charges in Restart help and
existing confirmations. No additional question.

- R-JRBR8 — “Plain Restart and Replace answers that reuse the saved command keep the stored trust choice; Replace as
  guarded instead uses Replace with's policy.”
- R-Q301Y — “An accepted fresh-checkout retry keeps its original trust choice; an ordinary keyed retry whose resolved
  launch changes may refuse the reused key (accepted gap in detail).”
- R-58387 — “A managed-checkout create retried under a known intent key reconciles its original snapshot before reading
  current configuration or compiling the launch, except that an agent's retry is checked first…”
- R-M0BRM — “Checkout configuration changes affect new attempts only, not an already accepted attempt or its retries.”

**Step 4.** For direct Claude, a retry keeps the original checkout snapshot but must still pass current destination
trust and enablement. Refuse a revoked start, including plain Restart and Replace. Explain unreadable policy separately
from a disabled switch.

- R-40REP — “The launch-time edit never adds trust for the session's home or its parents (root included); if the exact
  home is already trusted, a launch there needs no edit or warning.”
- R-AMEWY — “Farhelm skips the Claude trust edit when the login shell gives no usable absolute home or a relative
  `CLAUDE_CONFIG_DIR`; the session still starts and Claude may ask.”
- R-TG45F — “Trust added on a new managed checkout's initial Claude launch is removed, best effort, at archive or
  missing-retirement; other trust edits stay.”
- R-GBBY9 — “A structured Claude launch that creates a fresh checkout and applies trust records the trust entry for
  removal at archive.”
- R-R9Z44 — “A structured Claude launch freezes its trust choice in the launch selection; the shim gets a default-off
  trust flag derived from it.”

**Step 4.** Limit Claude trust edits, exemptions, records and cleanup to terminal Claude. Direct launch checks the
folder even if previously trusted. Never allow home or an ancestor.

- R-QJB3P — “Guarded requests a check that can refuse or escalate (classifier, AI reviewer, sandbox or asking).”
- R-X3YRS — “A definite no-checks status reading for Claude, Grok, Muse or Cursor, or a direct agent's reported switch
  to unrestricted access, escalates non-YOLO shields to YOLO.”
- R-FFRWB — “A definite YOLO footer or a direct agent's switch to unrestricted permissions latches `screen_yolo`,
  including a Guarded Codex (Farhelm) run that fails over that switch.”
- R-XK5ZE — “Beyond R-X3YRS, the shield's escalation reads the supervisor's run-scoped `screen_yolo` latch, and ahead of
  the existing hover and screen-reader description goes the vendor's observed-mode wording, or for…”
- R-30RW7 — “Rename keeps the latch.”
- R-P951M — “Observed YOLO latches for the rest of the agent run and never makes a shield safer.”
- R-X68AF — “A guarded hover names the mode and its meaning, shows the stored command under Launched with, and lists
  what can loosen it (list in detail); a directly integrated agent's permission hovers and details-bar…”

**Step 4.** Offer only Guarded (default) and YOLO. Show uncertainty with YOLO caution and explain why without claiming a
reported switch or permanently latching uncertainty. Latch actual bypass. Recheck Guarded after every reset just as at
startup. On failure show Error and withhold input and approvals. Keep the confirmed conflict response above.

- R-GTD84 — “Configuration export and import run only through the desktop UI over loopback, never through supervisors or
  the agent CLI.”
- R-2743Q — “Switches outside forms, the Voice shortcut and microphone choice and the Hosts idle auto-suspend picker
  save at once (presets, default and exact custom durations in detail).”
- R-8WHZV — “Codex (Farhelm) links to the shared folder trust switch on the Codex page.”

**Step 4.** Exclude enablement from configuration transfers. Provide a searchable Claude (Farhelm) settings page linking
to the shared controls. Give the switch a short clickable label. Hold conflicting actions in that dialog until the save
finishes.

- R-P8XKC — “In the editor Enter sends the prompt (completed attachments alone count) or runs a picked row or a typed
  built-in.”
- R-QHC43 — “Typing `/` at the start of a single-line prompt opens a non-focusing menu above the editor and ask bar with
  built-ins (`/model`, `/effort`, `/clear`) and agent commands (excluded names, Escape, fragment…”

**Step 4.** Gate live choices by capability. Omit unavailable /model and /effort rows for Claude. Explain Restart with…
on typed attempts and send nothing. Refuse voice before recording. Keep other agents’ hints and commands intact.

#### Settings and first use (step 4)

Add a rule in the helm preferences contract and harness-claude where none exists today. Store a single shared nullable
boolean in the helm preferences row. Only true enables Claude (Farhelm). Existing and new installations start disabled.
Use a single-field patch and the existing push to open windows. Include the protocol preference type, helm
preferences.rs, store.rs and store/config_bundle.rs. Keep the app's own Claude (Farhelm) Settings page useful with links
to the consent and folder controls on Claude Code's page.

Keep consent local to this helm (R-6R5W6, R-FF3JB, R-A39SS, R-MX3GK, R-YQD2C, R-CC2S1, R-3F6RH). Cover search, switch
targets and import exclusion while saving (R-JTDBW, R-2KR14, R-2743Q, R-NR1D5, R-56SP9, R-818J3). On interactive Restart
after disablement, show the same notice before any stop. Commit consent successfully before starting, surface a failed
save, revert and do not retry automatically. Test superseded saves and a concurrent unrelated preference edit (R-ZAXXN,
R-9VCZC, R-FN7TM, R-EJJ1R, R-ZV6NH). Every refusal names the setting (R-9BKQW).

#### Launch command and consent checks (steps 1 and 4)

Add the missing direct Claude composition rule beside R-ZH1FF. Use a deterministic wrapped Node adapter command. Only
the supervisor fills whole-argument placeholders for host-owned paths, with exact validated values. Use the same command
for Guarded and YOLO. The typed selection carries policy, model and effort. Preview the compiled command, including
placeholders and wrapper, before dispatch and distinguish host resolution from user-supplied arguments. Never put
initial input, login or a resume command in that preview. Preserve exact recomposition and card agreement (R-NZB2S,
R-XAPXM, R-6HYAQ, R-6CE4M, R-XC261, R-VRPSF, R-QK3AE, R-PQBQ7, R-H87KX).

Add the missing command refusal rule in agent-cli-launch. Create, inherited spawn, clone and restart recheck the actual
destination and current global choice before asking, after Allow and before acting. Plain Restart and reused Replace
must also recheck folder trust. Tell the user what to enable before stopping anything. Decline unsupported targets
before any card (R-TQM8X). Keep initial prompts single-use (R-EA1D2), prevent agent writes to consent (R-TV26A) and
preserve existing command permissions and inheritance (R-RS4TZ, R-BEJTJ, R-N1E3P, R-CRBR1, R-B9YFG, R-N7W3Q, R-89YGK,
R-P3M2C). Test blocked and waiting notifications and failure recovery (R-8XZ82, R-X79PX, R-PR742, R-DCCV6). Preserve
redaction and test isolation (R-AC1JV, R-YNDD0, R-J8PDG).

A successful interactive acceptance continues the original launch through normal checks, including YOLO. Recheck target
and form revision first. When trust is off, refuse and point to the existing switch. Before creating, provisioning,
billing or stopping anything, check the resolved target on every route including recents, quick launch and template
application. Only local and ordinary SSH hosts qualify. Exclude persistent Add-host sandboxes as well as session-owned
environments. Preserve the draft and name supported hosts.

#### Boundaries across steps

Clarify both the exception count and detail in R-AXJCJ. R-5HAG9 here concerns running the JavaScript adapter in the
desktop. Leave existing linked libraries alone. Keep Claude hooks, terminal screen reading and transcript checks scoped
to terminal Claude. Include harness-claude in the direct driver manifest and update its summary. Check the installer,
update and uninstall participants against the versioned adapter lifetime. Test adoption of the oldest shipped adapter.

Follow the effort's tool exclusions for cron, scheduled wakeups, remote triggers, workflows and push notifications.
Still handle unsolicited events and inherited work. Keep the current mode evidence separate from launch intent.

### Concern checks

- Supervisor wire (R-3BX7G), yes. Read the proto, grid, direct-agent and launch contracts, shared agent relay and
  credentials, helm sessions, GUI direct-agent contract and internals and durability-and-upgrades. Use typed launch and
  capability fields. No PTY grid change.
- Host protocol (R-6D400) and running sessions (R-QMPWJ), yes. Read terminal and agent host contracts, supervisor hosts
  and direct-agent contracts, terminal emulator, running-sessions and durability-and-upgrades. Keep existing host frames
  and kinds. Cover helper versions, checkpoint restore and the upgrade with a pending answer.
- Persisted state (R-ZM4W8), yes. Read both store contracts, settings-and-preferences and durability-and-upgrades. Cover
  old profiles with no setting, import, stored launches, session identity, replacement and old checkpoints. Keep the
  setting off by default. An imported file cannot grant acceptance.
- Installer layout and web release (R-C5698, R-RDJKN), no. Embed only source data and materialize it on the session
  host. No new desktop runtime, downloads at launch or release infrastructure.
- CLI, settings, identity, approvals, credentials and trust, yes. Read agent-cli-launch, agent-cli-approvals,
  harness-claude, agent-integration, launch-agent-options, session-creation, launcher-flow, sessions-restart and
  environments-credentials. The user supplies Claude. No new Farhelm service or connection. No per-harness condition
  outside the dispatch map.
- Short UI operations, yes. Follow the GUI launcher, settings, components, approvals and agent pane contracts. Keep the
  initiating action pending across a save or launch, reject stale releases and duplicate input, keep Cancel safe,
  preserve focus and draft on failure and show progress and recovery without blocking other sessions. Test double-click,
  switch, disconnect and changed destination while an answer is open.
- Recheck routing for the paths actually edited. Add harness-claude coverage to the supervisor driver, launch and agent
  kind, proto, helm launches and GUI owners as applicable. Check shared participants, dependencies, narrow rule claims
  and ownership of adapter source and fixtures. Update command help, compatibility tables, modules and comments
  together. Leave the website alone. Keep current terminal defaults.

Run the whole-stack review once per `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. An unlisted rule change needing maintainer approval is a
block. Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

## Release note

No release note needed.
