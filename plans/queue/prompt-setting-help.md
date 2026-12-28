# Choose settings above the agent prompt

## Goal

Choose Model, Effort and Permissions in the Farhelm prompt strip. Use the running agent’s native settings and show
Farhelm’s risk assessment separately. Keep the draft, keyboard access and honest timing and confirmation cues. Offer the
same permission changes through `/permission`.

Follow [Codex](https://snippets.scode.org/s/farhelm-prompt-hovers/) and
[Antigravity](https://snippets.scode.org/s/farhelm-prompt-hovers/#antigravity) for layout and grouping. Use the
acceptance matrix below. Also use the [Codex command](https://snippets.scode.org/s/farhelm-prompt-hovers/#permission)
and [Antigravity command](https://snippets.scode.org/s/farhelm-prompt-hovers/#antigravity-permission) examples (snippet
revision 1c60f5e). Four linear PRs. Terminal agents and the launcher remain unchanged.

## Definition of done — reproduce the reviewed interaction

The maintainer requires “these specific visualized behaviors as part of the definition of done”. Functionality alone
fails acceptance. Use the single interactive
[prompt settings reference](https://snippets.scode.org/s/farhelm-prompt-hovers/) at revision
`1c60f5e9c358f522b68b448c4b4d58df23c54899`, file `snippets/farhelm-prompt-hovers/index.html`, SHA-256
`87a6cfb58ac3996a510152131d21a150756a6efd97a1b8d6536e35d0995bb3b5`. Verify the source before comparing. If deployment
has changed, use that exact revision of scode/snippets in private scratch. If unavailable, block the visual sign-off.
Never silently adopt a later design.

Before implementing, exercise the following states in the reference. For each applicable PR reproduce them with real
desktop events and deterministic fixtures, capture the app and reference at matching pane dimensions, then inspect side
by side. Use 1050 × 920 and 390 × 980 as baseline panes and add minimum height and a scrolled long list. Keep
comparisons in private evidence. Record reference state, dimensions, app capture, checks and any unavoidable differences
in the working log and delivery report. Add desktop goldens for representative states and interaction assertions for the
transitions. Give each reviewer both captures and these steps. Require explicit visual and interaction verdicts. Never
bless a new golden just because its test passes.

1. Base Codex with a draft, and [Antigravity](https://snippets.scode.org/s/farhelm-prompt-hovers/#antigravity). No demo
   controls. Preserve the attached green prompt, inert harness and existing strip. Hover each whole label/value. A mint
   top edge singles out its owner without shifting text. One compact anchored surface replaces the previous one. Compare
   the pause, subtle entrance, gap crossing, row hover, click, keyboard focus and dismissal. The editor retains its
   draft. No extra strip row or detached Next turn segment.
2. Match the reference’s dark raised panel, quiet border, 8 px corners, roughly 12 px inset, widths near 298/252/390 px
   for Model/Effort/Permissions, viewport clamping, font hierarchy and spacing. Use native tokens and light equivalents.
   Model header names harness, effort header names model. Preserve case. Check and text distinguish current from the
   arrow and pending label. Compare an incompatible effort, reverting a pick and the per-field muted timing cue.
   Preserve production fit and accessibility rules.
3. Permissions places the check on the left, native name and plain explanation together, shield and risk text right,
   then a divider, separately attributed evidence, scope and keyboard hints. Compare
   [bypass](https://snippets.scode.org/s/farhelm-prompt-hovers/#antigravity-bypass) before and after changing mode. Keep
   Default and YOLO simultaneously visible. Compare
   [uncertainty](https://snippets.scode.org/s/farhelm-prompt-hovers/#codex-unknown) for genuinely lost evidence only. A
   successful Codex override without an optional update is an accepted setting. One selection, no second dialog. The
   risk warning must be visible before activation.
4. Run both linked command examples. The editor retains focus. Compare the same row grouping, icon alignment, warning,
   evidence, placement and footer with the mouse view. Type `Ful`, Tab, Enter in Codex and `Accept edits` in
   Antigravity. Also use arrows and click a filtered row. Check no-match feedback, Escape with text intact and re-entry.
   Verify the resulting strip and the absence of any chat message. Test wrapped descriptions, visible selection and
   unclipped keyboard scrolling.
5. The mock defines appearance and interactions. Its example catalogs, placeholder transcript, simulated timing and lack
   of a real server do not define protocol behavior. Exercise pending, refusal, delayed response, stale and disabled
   states in production fixtures. Fix unexplained visual or interaction discrepancies before delivery. A material
   departure requires a decision under the block rule.

## PR 1. Model and Effort

- Make the label and value one target on both wide and stacked layouts including clipped values. Keep the harness name
  and decorative logo inert. A muted inline “next turn” belongs only to changed values during work. Compare stable IDs
  with confirmed values in the same snapshot. If uncertain keep a single pair status. Never infer the last field
  clicked. Checking, Pending and Unconfirmed describe the pair once inside its last visible segment. No idle note for a
  known next pick. Preserve fit priorities and the full accessible status even where notes yield. No height change on
  hover.
- Reuse slash.rs Catalog::new projection, option_for, choice_words, current suppression and paired Selection. Preserve
  IDs, first per ID, original order and casing. Distinguish duplicate labels. Source only the running session's /model
  and /effort choices, never launch catalog. No discovery on hover. Unknown or absent options get an honest unavailable
  explanation if the setting exists. Keep absent settings absent. Show current separately if outside offered choices.
  Match actual slash handling for incompatible efforts, retries and reverting, never guess a default. Show current and
  next marks separately, no inferred check on unconfirmed choices. Avoid attributing effort choices to a rerouted model.
  Explain steering retains current settings, a queued prompt takes the pick when its new turn starts and unsent picks
  expire as today. For ACP use Selected on acceptance, no timing promise. Give slash keyboard hints for an empty prompt
  when usable.
- Share run_slash's typed SetConfigOption path (readiness, closed and connected checks, action note, last refusal and
  send). Keep slash-specific cleanup with slash including draft, history, completion and voice state. Suppress hover
  during competing menus or drag. Never send text or change a draft, chips, caret, selection, history walk, editor
  scroll, pending recording or synthesize attention just by picking. Preserve normal interaction signals. Re-read live
  offers and eligibility against session, run and presented control, option and choice IDs. Reject stale presses and
  duplicate activates. Refuse removed IDs via normal editor feedback. Follow actual host acceptance and phase readback
  only.
- One anchored row model. Normal dwell around 300 ms then Popover::floating without focusable children. Pointer can pick
  directly. Highlight just the active pair, bridge the gap and allow diagonal travel with 300 ms leave grace. Switch
  immediately to another setting while previewing. Anchor above protected controls as in slash, clamp inside pane,
  follow reflow and never cover Stop, Answer, editor or requests. Suppress where insufficient room. Keep reachable long
  lists scrollable, show selected row. Passive preview doesn't change editor key behavior including Escape (withdraw
  preview only when Escape reaches it). For pointer actions require stable, visible rows and the slash pointer guard,
  reject trailing double-clicks. Do not reopen until pointer leaves after explicit dismissal. Click target to promote to
  Popover::menu or toggle closed. One Tab stop before Transcript, left/right between present settings. Preserve editor
  Shift+Tab and answer priority. Enter opens at picked/current, first enabled or named scroll stop. Arrows reveal the
  selection. Only Model and Effort allow Enter on a scrolled-away arrow selection (R-P2EH0). For Permissions reveal
  first and require fresh Enter. Escape closes focused menu only. Use actual platform hints, no assumed count of Tab
  presses. Close under R-DK175 and R-60DWB. Escape returns to the setting if it had focus before opening, or to the
  editor if a mouse click opened the menu from there. A successful pick focuses the editor as part of the user action,
  never on a late reply. Preserve modal priority. Follow macOS conventions and test keyboard reach even with keyboard
  navigation off.
- Keep stable row identities and order through status refresh. Update marks and notes in place without reordering under
  a pointer. Preserve open menu for unrelated renders. No opening or covering a permission request or blocking form,
  including its arrival frame. On losing subject, anchor, session, run, usable space or eligibility, or a protected
  request arriving, close in that frame. Use existing close_auto guard on focused automatic closures returning to a
  session only, including held presses. No new guard for hover, reset or deliberate dismissal. No change to other menus.
  Respect modal priority. Update keyboard-focus and layers. Preserve launcher-flow R-PZA4M.
- Tests with real GUI events on both adapters. Include wide, stacked, long and hostile labels, reflow, light/dark,
  missing options, collisions, reroutes, waiting plus earlier checking, stale press and reconnect, refusal and retry,
  hover and key paths, Tab neighbors, no repeated activation, Escape with queue or turn, arriving requests, held Enter,
  focus return and editor preservation.

## PR 2. Authorize a native choice and explain the shield

The maintainer wants “literally changing the actual mode”, with no parallel Farhelm mode switch. Guarded and YOLO are
launch shortcuts and a separate risk assessment. Keep launch history distinct from what a running agent reports. Do not
treat a badge as an authorization decision. No launcher change, inferred grant, permission catalog in the desktop, new
agent integration, billing call or transcript mining.

No [Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) behavior changes. Do not infer a live mode
list or bypass eligibility from a Claude launch flag. A future adapter would have to establish its own supported
choices, timing and evidence before advertising this capability. The Codex app-server path is PR 4.

- Extend the existing direct-agent protocol, snapshot, supervisor runtime and checkpoint, helm command routing, session
  listing and desktop projection together. Use the normal protocol bump, compatibility gates and existing checkpoint
  migration process (read format 13 and earlier, write the next free version). Refuse unreadable newer checkpoints and
  leave the host untouched (R-HADPJ). Mixed-version tests stop at hello (R-5V0X2). Never offer a live write without
  compatible ends. Unknown or restored records alone cannot authorize anything. Preserve the old interpretation for old
  pending requests without presenting synthesized values as fresh observations.
- Publish the bounded offer with opaque identities and revision, selection, pending request, evidence source and
  eligibility in the direct stream. Summaries need only the risk and source needed for the session list. Publish changes
  even when the ordinary status stays constant. Keep marks, accessible help and the session shield in sync. Escape
  control and directional text, cap labels without obscuring differences, validate the complete list before trimming or
  deduplicating. Missing or contradictory IDs disable the affected selection. Never use a displayed label as a wire ID.
  Disclose the full actual target and risks before any activation. If that cannot fit, allow scrolling and withhold
  activation until visible.
- Reuse authenticated command routing and viewer ownership. The separate permission operation is necessary because the
  helm cannot inspect the direct stream. No second viewer. Validate the same offer at the helm boundary and again at the
  supervisor using opaque binding and authoritative live data. No generic mode/config write, old client, replay, second
  viewer, or stale click may circumvent this path. Carry correlation through bounded refusals and snapshots. Serialize
  acceptance with prompt admission, clear, stop and replacement. Hold incompatible controls only through acceptance or
  refusal. Stop remains available. Reject double activation, stale eligibility, intervening work and expired identities
  with an actionable inline reason. Never repurpose launch consent or change saved launch arguments.
- Reuse queue retraction durability. Persist intent, replacement, cancellation and dispatch boundary before exposing
  success. Bind dispatch to one live conversation. On adoption reconcile durable request IDs and observed state. Before
  dispatch an invalidated choice expires visibly. After ambiguous dispatch recover from matching authoritative evidence
  or show uncertainty, withhold unsafe work and never resend on a guess. Keep irreversible evidence of unrestricted root
  access across adoption and clear. An accepted Full access turn counts as known unrestricted use for the warning,
  recorded as an accepted choice rather than a harness report. A pending elevation needs amber immediately but does not
  prove it ran. Preserve possible bypass on a lost answer. Distinguish actual, inferred and unknown causes even on an
  originally YOLO launch. No weakening terminal or legacy rules.
- A current-format checkpoint bound to the same running process and conversation with uninterrupted journal continuity
  is live evidence. Adoption alone leaves verified choices and their shield intact. Test continuity, gaps, mismatched
  identities and legacy records separately. Never restore an unsent Codex choice. Its viewer authority ends on
  detachment or runtime rebuild. Show its expiry, even if durable staging had succeeded. Recover only dispatched
  requests, accepted policy and risk evidence.

Build one Permissions row projection and action from the same source for mouse, keyboard and slash. Add each adapter’s
choices only when its end-to-end path works. Each row shows native label, check or pending mark, short intent and
Farhelm risk estimate. Below, separately attribute only evidence actually received, keep launch details on the shield
and include keyboard hints. Unknown risk gets the dangerous mark. No second click dialog. No automatic restart. Keep
settings changes out of transcript, history and the prompt queue.

### Command behavior

Add Farhelm’s /permission alongside /model and /effort wherever native permissions are supported. A bare command opens
the shared permission menu. Use the entire trimmed remainder as a single display name, including interior spaces,
without shell quoting or flag parsing. Filter as the user types. Only an exact unambiguous label (ASCII case
insensitive) or an explicit row selection may apply a change, using the same shown risk, scope, single authorization and
availability checks as a click. Never activate a partial match by default. Tab completes without applying. Preserve the
exact native identity for an explicitly picked row, including disambiguated names. Refuse ambiguous, invisible, stale
and unsupported choices, preserving draft and attachments. Enter without a visible current offer first reveals choices.
Never queue or send a Farhelm permission command as a prompt. Preserve deliberate agent command selection, returned
message and dictation rules. Keep existing Escape, stale selection and presentation guards.

Extend slash.rs Query, Catalog, Entry and picked identity plus run_slash and their existing editor lifecycle. Offer the
built-in before any agent command of the same name. Keep a selected agent command distinct. No new shell parser. Use
plain words like `/permission Full access` and `/permission Accept edits`. Preserve punctuation. No quote stripping,
alias guessing or numeric shortcuts. A unique substring filters but cannot apply on Enter without navigation. Arrows
explicitly highlight, Tab can complete the only remaining row, Escape preserves the draft. Revalidate on every
activation. Require the same visible offer after a paste, close, reconnect or changed evidence. Consume only the
accepted built-in draft, keeping file chips. Retain ordinary text for hover picks. A click in the command list is a
command pick. Never let stale completed text silently target a different row.

## PR 3. Antigravity

Use the running session’s advertised permission option and supplied order. Map only documented meanings from
[Google’s ACP guide](https://antigravity.google/docs/ide/extensions/acp/) and
[permission rules](https://antigravity.google/docs/permissions/). Check version and applicability before enabling.
Default and Auto can qualify for Guarded only with current positive evidence and no known override such as the skip flag
or an unrestricted mode. Do not infer or inspect private permission rules. Say “Your permission rules still apply”
(R-SGT28). Accept edits and Plan start as unknown risk. Leave other descriptions absent where meaning is undocumented.
Never invent Auto or a YOLO mode. A native choice is independent of the skip-permissions launch flag. In a clean 1.6.4
probe both launches reported Default and exposed Default, Accept edits and Plan. The probe established reporting and
switching only. Always keep a known startup bypass visible beside the mode and on every row, including after a change.
Explain that removing it takes a new launch without that flag.

Use session/set_config_option on an advertised mode, not a prompt. Correlate the returned options and current value to
the right session and request. A refusal keeps the previous setting with a visible reason. Conflicting, late or
incomplete evidence never confirms a retired pick. Follow the approved input hold below. Reuse existing setup on clear.
Preserve original launch checks and apply model and effort as before. Test the skipped launch with successful native
changes and no weakening of its shield, missing Auto, idle-only switching, stop, response loss and overlapping editor,
voice and remote submissions.

For both adapters implement the agreed advance disclosure in R-QHC43. When clearing would change permissions, the
built-in row names the restored setting, for example “Start a new conversation. Permissions return to Full access.” If
the explanation has not appeared, Enter reveals it and a fresh Enter proceeds. No dialog. Name the restored permissions
when the new conversation opens. Test with the menu closed and a YOLO launch currently restricted to Read-only. Leave
ordinary clear unchanged.

## PR 4. Codex

Use documented [turn overrides](https://developers.openai.com/codex/app-server/) and the installed stable
TurnStartParams schema. The three supported combinations below describe Codex settings. Do not pretend they are a list
of agent-reported names. Gate on documented host/provider, workspace, trust and managed policy compatibility. No
experimental named profiles, external sandbox, extra roots, network widening in guarded modes or manual reviewer. Refuse
unsupported choices rather than approximate. Use approvalPolicy never with readOnly (no network) or dangerFullAccess,
on-request with auto_review for workspaceWrite. Never means no requests, not an approval of extra access.

Always send excludeSlashTmp and excludeTmpdirEnvVar explicitly for workspaceWrite. Preserve both exclusions from the
verified opening workspace policy. If opening with full access, set both true. Reuse the Guarded requirements,
named-profile and project-layer checks even on YOLO launches before offering either restricted choice. Withhold
unsupported choices. Test each exclusion independently through a round trip to Full access and test a managed profile on
a YOLO launch.

Reuse the existing next-turn path and root policy validator. Check the opening policy on start, resume and clear. Stage
only while idle and show “next turn” on the chosen permission even when idle. Keep the previous active value in the
menu. Replacing the staged choice or returning to the active value cancels the earlier request before dispatch.
Serialize a race with the next send. Keep the turn’s expected settings distinct from launch and from a later pick.
Dispatch all applicable fields together on turn/start, never turn/steer. Consume a choice once on the matching accepted
turn. Codex applies it to subsequent turns. Never promote a failed or ambiguous request. Settings reports name the
thread and lack a turn ID. For this root use stream order. Between dispatch and reply accept only the previous or
requested policy. After acceptance expect only the requested one. After rejection expect only the previous one. Validate
all other fields throughout. Latch any unrestricted root report. Test both policies before and after each reply and a
simultaneous model change. Retain existing interruption and containment warnings on drift. Restore launch on clear
including when that increases access. Preserve existing checks on model and effort.

In a tool-free test with Codex 0.180.0 and a local simulated provider, four turns recorded Full access, inherited Full
access, workspace write and read-only. Neither turn completion nor the metadata read returned permissions. No settings
update arrived. This demonstrates persistence in that test, not sandbox enforcement. Do not poll for an optional
notification or read rollout files in production. Keep accepted and reported distinct in menu wording. Remove the
assigned TODO in this final PR.

## Acceptance and evidence

Test command discovery, spaces, case, duplicates, hostile labels, partial and invalid input, hidden and withdrawn rows,
late catalogs, Tab and Escape, keyboard-only and mouse parity, stale presses, agent command collisions, returned
prompts, voice, chips, attachment and double-click guards. Prove a single authorized action and zero chat messages.
Cover positive and negative permission evidence, simultaneous viewers, readiness, stale revision, queued work,
autonomous intervention, identical retries, stop and disconnect before and after dispatch, refused and successful clear,
restart, replacement, recovery from each checkpoint boundary, backup mismatch, old format and mixed versions. Verify no
restored grant or misleading green mark. Include harness fixtures for all combinations, silent success, actual conflict,
stale report, asynchronous error, child report and unsupported configuration. Test each visible phase at wide and narrow
sizes with real keyboard and pointer events, focus, accessibility and changed goldens. Use the repo's recorded targeted
tests, static checks and contract checks, following AGENTS.md. Avoid real provider calls without opt-in.

## Execution

First verify that the nearest Git worktree or jj workspace containing the session’s working directory belongs to
scode/farhelm (a .git file counts). Never fall back to an enclosing checkout. If wrong, stop before writing anything,
including a log, and report the checkout requirement under the unattended rules. All repository paths are relative to
that root. After claim, resolve the record with `cargo xtask records path plan/prompt-setting-help`. Immediately invoke
agent-resumeable with the absolute path of its log.md. If present read it and resume after checking actual VCS and PR
state. Otherwise start fresh.

Immediately after resume, before delegation, use the scode-build-goal watchdog per its Resource watchdog instructions.
Resolve the installed scripts/watchdog with realpath. Use farhelm-plan-prompt-setting-help-watchdog.json in the
checkout’s parent. Watch checkout, home, system temp, status directory, session scratch and any other filesystem used
for builds or worktrees (restart to add it). Sample every 60 seconds with default thresholds. In each session test
synthetic alert, killed sampler and stall-after 2 with throwaway files and five-second intervals first. Check ALERT,
exit and STALE respectively. Stop test runs. Arm observe before sample, both with --status and sample with --path per
location. Claude uses paired Monitor tasks at maximum timeout, restarting both on expiry. Interactive Codex uses
skillette-codex-wake-on-exit separately for observe --exit-on-event and sample. Acknowledge owned callbacks, rearm
observer on status 10 and replace stale sampler after stopping it and reading buffered alerts. Log fallback to
background sampling with checks for exec or failed verification. Run check --status before every launch and at
boundaries. On shortage pause launches, reclaim owned disposable resources or stop responsible owned work, resume only
on passing check. Pause on monitor failure, restore monitoring and check. Block for absent Deno, persistent shortage or
repeated failure. Record handles, watched paths, mechanism and heartbeat in log and handoffs. Reconcile and stop old
owned monitors via handles or verified sampler pid before restart. Ignore foreign callbacks. Stop own monitors at
completion.

No-workhorse mode. Never invoke, load or follow scode-galaxy-brain or scode-model-routing. Do not delegate to weaker
models or lower effort. Same-model same-effort bounded parallel work is fine in isolated workspaces. Exempt the required
resume check, Blocked question and report cold reads and spec-compliance reviewers under plans/AGENTS.md, “Sub-agents
this file requires”. Use scode-harness-shellout for unavailable native models. Before major departures or repeated
corrective reviews run a fresh scope reassessment at your model and effort. Supply request, decisions, outline, diff,
proposed change, necessity and rejected simpler alternative. Delegates report missing dependencies without building
out-of-scope machinery.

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

Follow plans/.agents/executing.md, “Executing one plan”. Build small linear draft PRs via jjstack on main@origin or this
plan’s own resumed stack, bookmarks `plan/prompt-setting-help/<nn>-<short-name>`. Restructure corrections into the
owning PR even on resume. Never ready or merge. Never edit plans directly, use the queue script. Before finishing each
PR require one fresh-context Opus High review. Give the reviewer the actual checkout root, range, goal, visual evidence,
test checklist where applicable and private findings file. Review correctness, unhandled cases, invariants, UX against
the mocks and acceptance criteria, simpler designs and idiomatic code. Report severity first with file, quoted code,
issue and smallest fix. No edits or VCS mutation. Address findings before continuing.

Never ask the maintainer anything in conversation, even optional offers. Log consequential choices as DECISION with
alternatives. For scope expansion, a weaker promise or missing required behavior without an agreed fallback, block per
the execution instructions and continue only independent work. Put follow-ups in the report. Done when every PR exists,
has passed review including visual acceptance and satisfies the latest Decisions entry. Delivery follows separately.
Leave the brief including status, direction, decisions, Review section and new TODOs to plan review. Reassess the effort
in the delivery report with findings and a recommendation on further scope.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

Planning checklist against root INTERNALS.md:

- R-3BX7G yes. Check crates/farhelm-proto/CONTRACT.md and its direct_agent module for both peer directions. Include
  exhaustive round trips and attention tag coverage (R-BXCXR).
- R-6D400 yes. Check crates/terminal-host/SPEC.md and the supervisor direct_agent contract for host adoption, checkpoint
  format and replay. Reuse host storage and leave the host transport intact.
- R-ZM4W8 and R-QMPWJ yes. Open CONTRACT/durability-and-upgrades.md and the supervisor direct_agent and service/status
  contracts for old conversations, pending changes, restored state and missing evidence.
- R-RDJKN and R-C5698 no. No site fetch, installer, updater or uninstall behavior changes.

Include grid, launch, agent relay, credentials, agent-host, supervisor hosts, running-sessions, helm and supervisor
stores and settings-and-preferences in those checks. Keep the host frames, CLI and terminal input unchanged. Add the new
checkpoint golden and retain every earlier one. No new connection, credential flow, destructive action or shared harness
branch. Keep the short operation busy until acceptance or refusal. Preserve prior slash overlap rules. The Antigravity
input hold lasts through resolution or stop. Codex staging ends on durable acceptance independently of the later turn.

PR 2 uses the authenticated command router (R-G39MG, R-97TAW). Bound the host wait (R-JC44E, R-MBRDM). Count the session
mutation through actual completion for idle suspension, including late answers (R-AM9XZ, R-4EN7D). Keep this separate
from attention (R-X79PX, R-QFDQ8, R-8XZ82). Record the risk facts proved by a reply under its connection claim,
serialized with refresh (R-86HKJ, R-TD4PH, R-B6P9Y, R-CP674). Project the changed row before success (R-E2H8W, R-3FF5Q,
R-6XCCZ, R-898GY). Preserve old cached rows without granting authority or showing stale green (R-W8FW7, R-PR742). Test a
late reply racing refresh.

Keep the dormant Prompt card dormant (R-J7ZD1, R-H5FSH). Preserve its target shield snapshot in agent_requests and
approvals/model (R-04TZ5, R-KFTC9) even for unknown risk with a Guarded launch. Leave proposed launch and restart chips
(R-XCBG6) and admission rules unchanged.

Run scripts/spec-for for all touched paths and affected parts. Preserve R-K9N6P documented support, R-48XTJ harness
boundaries, R-BN9KY untrusted host text, R-4DZA6 opaque ordered relay, R-QFDQ8 attention, R-77XBE and R-7KWMV decode and
size limits, R-9Z1BY backpressure, R-S6GA7 durable acceptance, R-BHMV9 and R-62WE3 version gates, R-A2BX8 surviving
hosts, R-ZRWZT persisted settings, R-N40W8 permission answers, R-YC4WY forms, R-51AQN command provenance and R-QH32R
stale choices. No new polling, website edits, prompt telemetry, launch override or shared terminal behavior. Changes
affect keyboard, focus, accessibility, recovery, host ownership, upgrades, visible risks and consent. No new public CLI,
endpoint provider, stored launch permission or website workflow. Include the required history for changed guarantees.
Apply plans/.agents/executing.md step 11 once over the stack and .agents/spec-compliance-review.md “Repeating a review”.
Unlisted maintainer-gated changes block. Verified local text and spec fixes do not restart ordinary review, scope
reassessment or unaffected tests.

### Must change

Update summaries, detail and enforcement in the PR introducing each behavior. Keep all unaffected cases. The following
are maintainer-approved exceptions. The later Codex acceptance decision governs the earlier reference to an unverified
restriction.

#### PR 2 — Live consent

Current:

- R-YA7TT: On a host that asks before YOLO launches, the helm refuses every YOLO create, clone, replace, replace with
  and restart with that lacks the override, before it sends a launch or restart request to the supervisor.
- R-DF4WV: New Tensorlake and container hosts allow YOLO launches without asking; every other permission, and YOLO on
  other hosts, starts off until the user turns it on.
- R-4DZA6: The helm relays one grid or direct-agent message per data frame unchanged and in order, reading of an input
  message only its kind and mouse fields (R-QFDQ8), admitting outbound frames to 1 MiB, 4,096 frames and 16 MiB per
  attachment; client messages over 64 KiB end the attachment.
- R-650Q4: Prompts, permission answers, question responses, cancels and conversation clears are checkpointed with their
  input position before sending, replaying only what the host never accepted. Handing input over and closing the runtime
  exclude each other (late output and local refusals in detail). A retraction is shown to viewers only once an accepted
  checkpoint holds it. Announce the first checkpoint holding a prompt as waiting or sent and the first holding its
  undelivered entry. Warn on broken-stdin loss (which fails a start whose agent outlives it by five seconds) and
  uncheckpointed loss after reconnect (detail). On a Codex protocol failure withdraw unsafe writes still in the
  runtime's hands. Hold the old root's unsubscribe and the new one's first prompt until capture withdrawal.
- R-MG4R6: Protocol-neutral events and inputs carry keyed text changes, tool outcomes with reported command exit codes,
  phase, held prompts, the pending change (what the supervisor waits for between turns), live changes to each, the
  prompt record, undelivered prompts and save notices, a stop by target, the refusal of any viewer input (always told
  apart from a warning the conversation keeps, and a refused clear from any other), linked child activity and
  permissions, blocking and nonblocking forms with actions, consent requirements, answers and resolution, lost turn
  continuity (live signal and retained `OutputLost` warning) and one fixed Restart information notice text. Optional
  reply, tool, permission, question and turn-finish times are live observations only (Unix ms, omissions in detail).
  Timing never identifies an approval or a question. Each live metadata update replaces the optional context reading.
  Tokens used and capacity are unsigned 64-bit counts with positive capacity and usage at most that capacity. Absence
  clears the reading. Omit it before displacing other data. Metadata distinguishes waiting, splitting and steering,
  advertises audio support and keeps pending next-turn choices separate from current settings. A prompt can explicitly
  queue or target a turn. Selection phase and an unverified model and effort are optional and for display only. An
  unverified pair leaves current model and effort unknown.

Approved:

For a live permission choice, show scope, risk and persistence on the option before selection. An explicit selection
authorizes that exact change without a second prompt. Preserve the separate Codex rule for an unverified restriction.
Leave launch exemptions unchanged. Use a separate typed helm action for all permission changes. Bind single-use
authority to the host connection and identity, session, viewer, run, conversation, offer revision and exact choice.
Recheck on dispatch and reject stale, duplicate and alternate writes at the supervisor. Keep the direct relay opaque.
Identify refusals by request ID. Publish pending, replaced, cancelled and dispatch state only after durable acceptance.
Never replay an ambiguous change.

#### PR 3 — Antigravity input

Current:

- R-X38P6: Antigravity (Farhelm) defaults to Guarded, a protocol mode the supervisor sets; YOLO adds
  `--dangerously-skip-permissions`; it offers no Custom permission flags; a Wrapper prefix is kept.
- R-ATSYP: The host refuses new prompts while 64 or more sent prompts have no sign of a read (R-ACCKR). Prompts typed in
  a connected session go straight to the host's single prompt queue, except while `/clear` opens a conversation. Then
  the app holds them for that conversation or gives them back (closing the app loses them). The host's queue survives
  session switches, app restarts, disconnects and supervisor restarts. Explain when queued messages await the end of a
  turn asked to stop, including after reconnect. Show a slow take-back as pending until settled. The host sends them in
  order once the agent is ready or the turn ends, with two exceptions. Antigravity (Farhelm) takes a message at once and
  ends its open turn (R-7SXR6). In Codex (Farhelm) Enter steers the open turn and Queue or Ctrl+Enter waits for a new
  one (R-H7VBZ). A message for the open turn comes back if that turn ends before it goes out. From a focused permission
  answer Escape only returns to the active form field or draft (R-N40W8). Otherwise Escape takes back the newest queued
  prompt shown (into the editor, or, if the editor holds anything, the prompt with its available attachments into the
  prompt history). A newer prompt of the user's own still on its way comes first. Escape takes it back if waiting and
  stops its turn if running. Skip prompts already asked for on this attachment. With none, Escape stops the agent,
  whatever the editor holds and also while a form waits, one action per fresh press (`Ctrl+C` and edge cases in detail).
  A stop or take-back interrupted by a reconnect leaves a note if the refreshed session doesn't show that it worked. The
  note stays until the user acts or the session shows otherwise. Nothing is retried (exceptions in R-A70GF). When Escape
  or Ctrl+C tries to stop work while disconnected, say this press did not stop the agent. Send nothing and never retry
  it. Keep any separate note about an earlier stop. The built-in `/clear` never touches waiting prompts (R-QHC43). These
  key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT. While a blocking form
  waits (R-YC4WY), Enter keeps the draft and says why and Ctrl+C doesn't stop the turn. Escape puts an open form away
  first. A child permission alone leaves root messages free to go out. Restart starts with an empty queue. The host
  warns about each prompt the agent did not get or may not have got and keeps its text for Up, even across Restart,
  until a new conversation opens or the oldest entries give way with a warning (128 prompts, 1 MiB encoded, exceptions
  in detail). While a sent or returned message remains in history, Up restores its available files and recordings, even
  files alone. It sets the draft and its files aside and sends nothing. Name each known missing file and count the rest.
  After a host reboot the app keeps the last queue it saw in memory for copying, with delivery marked unknown when the
  host cannot settle it.
- R-ACCKR: Prompts the agent cannot take yet wait in one queue in arrival order (steers go first during their turn, up
  to 16 prompts and 128 KiB, refusing past either). Each keeps one ID across queue updates, release and adoption. Every
  change reaches live viewers as one whole-queue update. Record every open prompt and the 64 most recently accepted
  settled ones by prompt ID in acceptance order, tracking which an accepted checkpoint holds. Refuse repeated IDs still
  in the record or undelivered list and new prompts while 64 or more sent prompts lack evidence of a read (evidence and
  settlement in detail). Return protocol refusals and expired steers by ID to the sending attachment if still present.
  Keep other prompts the agent did not get or may not have got, with their text and file paths, in a separate list
  across Restart. Warn for each prompt, distinguishing possible from certain loss and quoting its escaped start when
  available. Count its files and advise adding only those missing on recall. Give totals for several prompts together
  (bounds and accepted gaps in detail).
- R-2G0T3: Pending permission requests survive viewer disconnects and supervisor restarts with their fixed arrival
  action and options independent of trimmed history. On Codex allow only exact pending edits and explicit turn-scoped
  access, including for verified child turns. Decline commands. Withdraw a changed proposal. After lost output use
  bounded root history to repair the transcript and establish delivery, never to restore a decision. Require fresh
  permission evidence before continuing. On ACP cancel oversize or unshowable requests, ones with a blank choice label
  or a missing, empty or duplicate agent answer ID (a saved one is hidden, then cancelled once adoption has caught up),
  and lost-tool-state/gap-invalidated requests, and requests about a call that counts as ended by Farhelm, with a notice
  (an output gap retires pre-gap running calls and engages the persisted lost-tool-state guard until the agent answers
  the then-open turn or `/clear` opens a fresh conversation; a stdout line dropped past 4 MiB, or a damaged protocol
  message other than stdout's unfinished last line, counts as a gap unless it counts as a notification (never a
  `session/request_permission` or `elicitation/create`, wherever its `id` is, nor a complete JSON object that the bytes
  Farhelm kept show followed by non-whitespace bytes on the same line), and in a live conversation (one being opened,
  resumed or set up, a ready session, or a running conversation clear, but not a `session/load` replay), a notification
  dropped past 4 MiB or damaged, another broken JSON line or a tool message without a readable call ID clears kept
  actions and engages the lost-tool-state guard alongside its warning; evicting a running call past 256 there also
  engages it, keeping the remaining tracked calls' actions intact); a gap steps the count request IDs come from; a gap
  in a ready session retires unanswered mode and setting changes with a warning, as does a stop that names them
  (R-HCKBW), a switch to a mode that does not ask counting as made (older checkpoints, title mismatch, post-gap read,
  and ignored `rawInput` and `_meta` in detail). Omit optional times before refusing an otherwise admissible request for
  size.

Approved:

Offer the running Antigravity session’s native modes in supplied order. Change a supported mode only while ready and
idle with no overlapping work, prompt, form, approval or setting change. A mode choice never removes a launch override.
Until resolution or stop, refuse new prompts from every sender before queueing, by ID where applicable. Explain the wait
and retain drafts, files and voice input without automatic submission. Only a matching current value confirms the
change. Keep existing possible-bypass warnings on bare success, lost output or stopping the wait. Treat such a change as
uncertain, never as a confirmed current value. Stopping the wait does not undo it.

#### PR 4 — Codex turn acceptance

Current:

- R-072SE: Codex (Farhelm) defaults to Guarded with automatic review and workspace write. Human review is unavailable.
  Only an authorized YOLO launch requests unrestricted access. Verify the folder, provider and full effective policy
  before sending input and on root settings updates. On uncertainty or mismatch fail visibly and withhold prompts and
  grants. During a run also request interruption of any active turn and warn about containment. Latch YOLO on a switch
  to unrestricted access (R-X3YRS).
- R-3CZP5: Switching to an unrestricted mode latches YOLO for the run (kept across `/clear`); a Guarded launch that
  cannot be guarded, or a Guarded clear that loses output after its new conversation opened and before its setup
  finished, fails before the first turn or cleared conversation's first (detail). Codex also fails if it loses the
  agreed permissions during a session, withholding prompts and grants and interrupting the active root turn. A refused
  candidate leaves the existing root in place.
- R-QHC43: Typing `/` at the start of a single-line prompt opens a non-focusing menu above the editor and ask bar with
  built-ins (`/model`, `/effort`, `/clear`) and agent commands (excluded names, Escape, fragment reopening and setting
  choices in detail), visibly and accessibly distinguished by origin (Farhelm's mark vs. the session's harness mark,
  quiet section headers, truncation-safe origin labels, and screen-reader origin prefixes); on duplicate names such as
  `/clear`, Farhelm's built-in always lists first and runs on a typed name plus Enter unless an agent command was
  explicitly picked, completed or recalled. A picked agent command or choice the agent isn't listing is refused, never
  replaced. A nonblocking form leaves slash commands available. Farhelm's `/clear` starts a fresh conversation only when
  the agent is ready, no turn, permission request, blocking form or waiting message stands in the way and the connected
  conversation has been on screen. Opening one removes the old conversation's undelivered messages from Up (R-ATSYP).
  Otherwise it changes nothing, keeps the draft where the app can tell, and says what is in the way. When the app
  refuses `/clear` because of work, a message, a permission request, a question, a setting change or another clear,
  remove that explanation once its reason changes or ends, even if something else still blocks the command. Leave other
  warnings alone and never retry the command. Background work alone allows `/clear`. Warn in the new conversation what
  keeps running and how to end it with Restart or, when unavailable, Stop. A `/clear` or setting change interrupted by a
  reconnect leaves a note if the refreshed session shows it neither done nor pending. The note stays until the user acts
  or the session shows otherwise. Nothing is retried (exceptions in R-A70GF). The app can ask for a clear after Escape
  targeted a message on its way (the host still checks). If a reconnect leaves delivery uncertain, say so and keep the
  text under Up (R-A70GF). The prompt strip shows a pill naming a pick when the menu isn't drawn. After any pill, lead
  with the session's short agent name when known, even before settings arrive. Keep that identity accessible once in
  full even if hidden (mark and fit in detail). Show reported settings only, except that Codex (Farhelm) shows the
  host-accepted Model and Effort together immediately. Leave a known unsent idle pick unqualified. Show other pending
  and unconfirmed picks with a muted status where it fits (detail). Keep confirmed values available during work, explain
  when idle picks expire and give retry advice once if verification fails. Refuse `/clear` while checking a switch after
  a turn (timing in detail).

Approved:

Codex may request unrestricted access on an authorized YOLO launch or an explicitly authorized live change. Offer
documented, permitted combinations only. Read-only requests readOnly without network and never approve. Workspace write
requests workspaceWrite without extra roots or network, on-request with automatic review. Full access requests
dangerFullAccess and never ask. Stage only while idle with an empty queue and no pending or autonomous work. Show the
accepted choice with “next turn”. Apply only to the selecting viewer’s next explicit new prompt. Expire it visibly if
other work intervenes. Never change a steer, existing queue or running turn. Tell the user it persists for subsequent
work from all senders. For a supported override on a verified conversation, show the selected setting as active when
Codex accepts the corresponding turn, without requiring a separate settings notification. Describe it as the accepted
setting, never as independently verified enforcement. An absent optional update alone is not uncertainty. Preserve the
separate conservative session shield and any existing unrestricted-access latch. Handle rejection, asynchronous errors
and ambiguous delivery visibly without assuming the change succeeded or retrying automatically. Preserve opening and
clear verification, refusal on unsupported configuration, and failure, withholding and interruption on conflicting or
unattributable reports, lost evidence or failed recovery.

#### PR 3 and 4 — Clear

Current:

- R-BWGME: `/clear` opens a fresh conversation (resetting the transcript and detaching viewers to attach again) only on
  a ready run with an idle root and no held prompt, never resending the initial prompt. A refusal gives the reason and
  changes nothing. Background work can continue across the switch, with a warning. Until the agent names the new
  conversation, refuse a viewer's prompt by ID. The app holds messages typed then and gives them back if no new
  conversation opens (R-A70GF). The switch is published only once a reconnect can recover it even if the host's journal
  lost the agent's answer. After that, prompts and Restart never revert to the prior conversation, except an ACP Restart
  that chose its conversation before the switch (R-BPTZ2). Keep the prompt record and clear the old conversation's
  undelivered list (R-ACCKR). The fresh snapshot also reports each input lost during recovery (R-650Q4) (in-flight
  prompts and permission requests in detail).
- R-A6JEC: Codex checks the gateway, provider, instructions and effective permissions before accepting a root. Resume
  only the verified target, holding the launch prompt behind any automatic goal turn. Model and effort picks apply to
  the next user turn. Save them only on confirmation (detail). On ACP apply mode, model and effort before the first turn
  and after `/clear` (a model or effort the agent does not offer is a warning: R-ZE9PQ). Save the active pair on an
  accepted `/model` or `/effort`. When plain Restart carries it, its exact IDs replace both launch selectors (an absent
  ID leaves that setting to the agent), and a fallback at Restart or `/clear` updates it only when setup finishes
  normally. Warn when any setting answer, the user's own included, reports another value or omits the requested choice,
  or, for the user's own mode change, does not say which mode is active. A named start continues by resume or load or
  fails (uncontinuable runs capture nothing new and withdraw Restart of that launch; unusable or >128 B opening IDs, a
  resume or load answered with another conversation, and a protocol version other than 1 fail; load replay, superseded
  changes and answer order in detail).

Approved:

When a clear would change permissions, explain the resulting launch settings before proceeding. On a successful clear
discard staged and applied live choices and establish the original launch policy before any fresh work. Keep startup
overrides. Refuse a clear during an unresolved switch and fail visibly without sending held prompts if required setup
cannot be verified. A failed clear before switching leaves the old conversation unchanged. Restart uses stored launch
permissions. Preserve existing Model and Effort persistence, independent of permissions.

#### PR 2 — Risk evidence

Current:

- R-B7Q33: Every row except a shell's has one permission mark: amber slashed shield (YOLO), green plain shield (guarded,
  approval mode, or asserted not YOLO), amber question mark (unclassified legacy command); shells show `$_` or `%_`.
- R-X3YRS: A definite no-checks status reading for Claude, Grok, Muse or Cursor, or a direct agent's reported switch to
  unrestricted access, escalates non-YOLO shields to YOLO. This includes a Codex (Farhelm) root reporting unrestricted
  access even when that fails the run, and switches counted as made after lost output or once the user stopped waiting
  for an answer. Hover and screen-reader text name the source (detail).
- R-XJB4D: The card's agent line keeps the stored launch facts and adds "YOLO observed" on observed evidence (a
  status-line reading, or a directly integrated agent's protocol evidence, R-X3YRS); the actions-menu header shows only
  the stored launch.
- R-P951M: Observed YOLO latches for the rest of the agent run and never makes a shield safer. Restart, Replace and
  resume clear it. A supervisor restart clears it until definite evidence, including a direct agent's checkpoint
  recording unrestricted access (R-30RW7).
- R-XK5ZE: Beyond R-X3YRS, the shield's escalation reads the supervisor's run-scoped `screen_yolo` latch, and ahead of
  the existing hover and screen-reader description goes the vendor's observed-mode wording, or for a directly integrated
  agent a sentence naming its protocol evidence: a switch the agent reported, or one the user asked for that Farhelm
  never received confirmation of.
- R-FFRWB: A definite YOLO footer or a direct agent's switch to unrestricted permissions latches `screen_yolo`,
  including a Guarded Codex (Farhelm) run that fails over that switch. Later readings cannot clear it. Hint on change.
- R-30RW7: Rename keeps the latch. Restart starts it false. A supervisor restart clears it until definite evidence. Keep
  a saved latch for Codex (Farhelm) or, for ACP, only with a listed unrestricted current mode (R-3CZP5).
- R-6BT3F: After an older supervisor database is restored, a session whose agent still runs from a later Restart shows
  that agent and its real status, so Restart asks as usual. If something from a later Restart may still run but cannot
  be read, the session shows as unknown, not as ended. A directly integrated agent found this way shows as unknown until
  it reports its status.

Approved:

For direct sessions show green only with current evidence of a recognized check and no bypass, YOLO launch, unresolved
risk or latched warning. Otherwise use the dangerous shield. Distinguish launch facts, actual unrestricted root reports,
inferred switches and missing evidence in hover and accessible text. Reserve “YOLO observed” for actual observations. An
unrestricted root report, authorized or conflicting, latches for the run across clear, switch back and supervisor
recovery. Preserve existing conservative inferred warnings separately. Uncertainty alone can clear on fresh proof. Never
treat a child report as root evidence. Restored or legacy data without trustworthy live evidence cannot establish
Guarded or authorize a change. Keep terminal behavior and launch defaults unchanged.

#### PR 2 with each adapter — command

- R-QHC43: Typing `/` at the start of a single-line prompt opens a non-focusing menu above the editor and ask bar with
  built-ins (`/model`, `/effort`, `/clear`) and agent commands (excluded names, Escape, fragment reopening and setting
  choices in detail), visibly and accessibly distinguished by origin (Farhelm's mark vs. the session's harness mark,
  quiet section headers, truncation-safe origin labels, and screen-reader origin prefixes); on duplicate names such as
  `/clear`, Farhelm's built-in always lists first and runs on a typed name plus Enter unless an agent command was
  explicitly picked, completed or recalled. A picked agent command or choice the agent isn't listing is refused, never
  replaced. A nonblocking form leaves slash commands available. Farhelm's `/clear` starts a fresh conversation only when
  the agent is ready, no turn, permission request, blocking form or waiting message stands in the way and the connected
  conversation has been on screen. Opening one removes the old conversation's undelivered messages from Up (R-ATSYP).
  Otherwise it changes nothing, keeps the draft where the app can tell, and says what is in the way. When the app
  refuses `/clear` because of work, a message, a permission request, a question, a setting change or another clear,
  remove that explanation once its reason changes or ends, even if something else still blocks the command. Leave other
  warnings alone and never retry the command. Background work alone allows `/clear`. Warn in the new conversation what
  keeps running and how to end it with Restart or, when unavailable, Stop. A `/clear` or setting change interrupted by a
  reconnect leaves a note if the refreshed session shows it neither done nor pending. The note stays until the user acts
  or the session shows otherwise. Nothing is retried (exceptions in R-A70GF). The app can ask for a clear after Escape
  targeted a message on its way (the host still checks). If a reconnect leaves delivery uncertain, say so and keep the
  text under Up (R-A70GF). The prompt strip shows a pill naming a pick when the menu isn't drawn. After any pill, lead
  with the session's short agent name when known, even before settings arrive. Keep that identity accessible once in
  full even if hidden (mark and fit in detail). Show reported settings only, except that Codex (Farhelm) shows the
  host-accepted Model and Effort together immediately. Leave a known unsent idle pick unqualified. Show other pending
  and unconfirmed picks with a muted status where it fits (detail). Keep confirmed values available during work, explain
  when idle picks expire and give retry advice once if verification fails. Refuse `/clear` while checking a switch after
  a turn (timing in detail).
- R-P2EH0: Enter acts on the item highlighted with the arrow keys in a scrollable list even when the list has scrolled
  it partly or wholly out of view, except for a direct agent's permission options (R-N40W8).
- R-3K9DF: Host text yields only its escaped spellings, its raw value and its plain stretches to act on; an escaped
  spelling never becomes a saved value. A launcher or template editor field that R-YQCPT names shows hidden characters
  spelled out and reads each complete spelling back as its character, for as long as that rule says. A direct agent's
  prompt editor shows a completed choice ID escaped and uses the raw ID the pick records (R-51AQN). A picked agent
  command goes out by raw name (R-QHC43). A returned message goes out as shown, with hidden characters in its first
  slash word escaped. A draft with hidden characters has an escaped copy beside it.
- R-67S0N: Beyond R-TVR0D, all agent/host text renders via the host-text element. Tab writes a choice ID escaped.
  Returned messages follow R-3K9DF. Show an escaped copy beside any draft with hidden characters. Table content escapes
  tabs too.
- R-P8XKC: In the editor Enter sends the prompt (completed attachments alone count) or runs a picked row or a typed
  built-in. It never answers a permission request. Tab into the answers selects nothing. Enter there requires an arrow
  choice (R-N40W8). With the menu open Enter runs its highlight only when R-51AQN's presentation and availability checks
  pass. A still-matching typed fragment reopens the menu on Enter only after a close without Escape, with room and no
  blocking form waiting. Once R-51AQN's presentation checks leave Enter to the draft, outside a history walk, Enter on
  typed bare `/model` or `/effort`, trailing spaces included, opens choices even after Escape or explains what prevents
  it, sending nothing. Shift+Enter breaks the line unless dictation takes it (R-6VHWT). The menu hint names Enter and
  Tab only with a highlight, otherwise just Esc. A blocking form (R-YC4WY) prevents prompt sends and hides the send
  hint. A minimized optional form leaves both alone, including voice auto-send. With the form open Enter is the form's
  unless focus is in the permission answers (R-N40W8). Require review and explicit Submit for consequential answers.
  During a steerable turn, show and announce that Enter steers and Ctrl+Enter queues, alongside a Queue button, even
  when settings fill the strip. With `Steer`, keep the draft if the shown destination changed and require confirmed
  audio support before recording and again before auto-send. Keep the recording for manual submission if the voice
  checks below fail. A child permission request alone blocks voice auto-send but leaves manual starts, steering and
  Queue available.
- R-51AQN: Beyond R-QHC43, Enter without a menu follows the draft (typed, picked or a returned or dictated message).
  Only Escape drops unwritten picks on close. Open the never-focus menu on one-line `/` edits, running a picked setting
  command or Enter on a matching fragment after dismissal without Escape. Enter on typed bare `/model` or `/effort`,
  trailing spaces included, requests choices even after Escape. Keep the draft and explain missing choices, a waiting
  blocking form or too little room (history and presentation limits in detail). Freeze rows except one late batch of
  agent commands. Keep origin marks, headers, pills and accessible prefixes. Highlight the pick, nothing if absent. With
  no pick, prefer exact match, current choice or first row. One check covers Enter, Tab and clicks (visibility, 400 ms
  and early keys in detail). Refuse withdrawn rows. The menu delays forms (R-YC4WY). Escape cancels dictation first.
  Built-ins never queue. Show host-accepted selections on the strip. Freeze separate current and selection marks in the
  menu, including their accessible names. Explain an idle pick's lifetime in both choice menus and the strip's
  accessible description (phase conditions in detail). Outside composition, plain Page Up and Page Down from the editor
  scroll an overflowing choice menu with a note without moving the highlight. An unverified pair never settles a setting
  on reconnect. Clicks and `/clear` require the conversation shown uncovered. `/clear` keeps chips.

Approved in conversation. Apply the following exception to R-P2EH0, R-QHC43 and R-51AQN, including details and decision
history. R-G9FHQ “Keys typed before a menu finishes appearing apply in order, as if typed slowly” gains “For a
permission setting only, early Enter reveals the choice and never applies it. Preserve the order of other keys.” Test a
fast arrow then Enter, held Enter, partially hidden risk and a full scroll away, through both entry points. Assert no
change until the warning is visible and a new activation occurs. This explicit decision governs the overflow case even
when the short lists in the mock fit.

Add Farhelm’s /permission alongside /model and /effort wherever native permissions are supported. A bare command opens
the shared permission menu. Use the entire trimmed remainder as a single display name, including interior spaces,
without shell quoting or flag parsing. Filter as the user types. Only an exact unambiguous label (ASCII case
insensitive) or an explicit row selection may apply a change, using the same shown risk, scope, single authorization and
availability checks as a click. Never activate a partial match by default. Tab completes without applying. Preserve the
exact native identity for an explicitly picked row, including disambiguated names. Refuse ambiguous, invisible, stale
and unsupported choices, preserving draft and attachments. Enter without a visible current offer first reveals choices.
Never queue or send a Farhelm permission command as a prompt. Preserve deliberate agent command selection, returned
message and dictation rules. Keep existing Escape, stale selection and presentation guards. Reserve /permission even
when unavailable. Place it before /clear. For both the setting menu and /permission, Enter before the choice, scope and
risk have appeared, or after they have scrolled out of sight, only reveals them or explains why it cannot. A fresh Enter
is required, even after arrow selection. Never defer an early key or accept repeats. Other lists keep their existing
rules.

For R-G9FHQ and R-51AQN the permission-setting exception includes the PR 3 disclosure when `/clear` changes permissions.
Narrow “Whole offered commands and resolved choices take one Enter” and the early-draw rule accordingly. Keep the
existing first-frame clear test for ordinary clears and add the permission-changing case.

R-A70GF extend “dispatching /model or /effort” to include /permission when consumption empties the editor. R-67S0N and
R-3K9DF use escaped permission labels for Tab with the raw picked identity, keeping model and effort IDs unchanged.
Preserve offscreen behavior in unrelated menus. R-P8XKC and R-51AQN apply the permission exception even to completed
text and restored picks.

#### PR 1 — interaction amendments from the reviewed layout

- R-X68AF current excerpt “A guarded hover names the mode and its meaning, shows the stored command under Launched with,
  and lists what can loosen it (list in detail); a directly integrated agent's permission hovers and details-bar command
  also name the model, effort and mode Farhelm requested at launch.” — add exception “Only the prompt strip’s
  Permissions menu may omit the command, launch model and effort, and full list of caveats. It separates the requested
  launch mode when known from available evidence, warns that actual access can vary and points to the session shield for
  launch details.”
- R-QHC43 current excerpt “The strip only shows. Nothing on it is a button or a Tab stop.” — replace with “When
  available, Model, Effort and Permissions share one Tab stop before Transcript. Left and Right move between settings.
  Hover previews choices without taking focus. Click or Enter opens the same menu for keyboard use. A choice can also be
  clicked directly from hover.”
- R-A06TZ current excerpt “A scrollable region whose content holds nothing focusable gets its own tab stop with an
  accessible name.” — add exception “The prompt strip’s pointer preview has no separate stop. The same list opens from
  the strip by keyboard, with a named scroll stop when it has no focusable content.”
- R-2805S current excerpt “Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the
  thing it is about is gone, a session's or group's sidebar menu or a host's menu would show different items or shift
  them within it, the actions a marked-session menu offers change, fewer than two marked sessions remain shown for a
  marked menu opened by right press or Shift+F10, the attention list above a sidebar menu changes (R-M37S7), an anchored
  question's anchor goes, the tab a close question names is renamed, or the connection to the helm resets (Settings
  unsaved-changes and configuration import exceptions in detail).” — add exception “A prompt setting menu also closes
  when its session, run, anchor, usable space or eligibility goes away, a blocking question or approval arrives. Changes
  to selection marks alone leave it open.”
- R-REG31 current excerpt “After Escape closes the last open dialog or menu, cancels voice dictation, or leaves an
  approval card with no dialog or menu open, a held Escape or a second tap within half a second goes nowhere. After a
  session, group, marked-session, right-click or host menu closes on its own and returns focus to a session, unmodified
  Escape and unmodified Enter go nowhere for half a second, nor does the rest of such a press if it is held longer,
  unless another key or click happens first. Otherwise, Enter after a close goes to whatever has focus.” — add exception
  “The same half-second protection applies to a focused prompt setting menu closing itself under R-2805S and returning
  to a session. Hover alone never arms it.”
- R-7W585 current excerpt “The session, group, marked-session, host and transcript web link menus opt in, however they
  were opened. Every other `Popover::menu` caller stays ordinary when its anchor or subject goes, the session header's
  Restart and Replace menus and the all-tabs list included (as are sign-in, tunnels, notices and pickers), and so do
  dialogs and anchored questions. A reset of the connection to the helm is an ordinary close too. A submenu closes with
  its parent (R-9B0KF).” — add exception “Focused prompt setting menus also opt in on automatic closure under R-2805S.
  Ordinary dismissal, passive hover and connection reset do not opt in.”
- R-KR9GC current excerpt “Inside a dialog or menu focus stays inside; when the focused control goes, focus moves to the
  closest remaining control there (or one named by the action or update that removed it, R-RW94D), never out, except
  that a session's, group's or marked-session sidebar menu, or a host's menu, closes instead (R-2805S).” — add exception
  “A focused prompt setting menu may also close under R-2805S and return focus normally.”
- R-V4P1S current excerpt “New terminal immediately selects and focuses the opening tab. Its completion never takes the
  user back after a switch. Once the user has moved on, a later result moves no focus, opens no dialog and switches no
  session, except that a Replace whose source is still selected selects its replacement (still moving no focus), and
  that an open session, group, marked-session or host menu closes and returns focus when the result changes its items
  (R-2805S).” — add exception “A late result that invalidates a prompt setting menu may close it under R-2805S and
  return focus normally.”
- R-6V6DF current excerpt “After the user dismisses, answers or submits something, a fresh press or click is ordinary
  input, subject to R-9K1CK, R-REG31, the pause before a permission request takes an answer (R-N40W8) and the later
  clicks of a double-click, which answer no question, agent permission request, agent form action or approval card
  (R-45WFZ, R-N40W8, R-6DGH0), close no further tab (R-Z8SP5), cancel no further download (R-XWERQ), press no Discard,
  Continue or Send on a kept recording's bar or notice and no live Send or Cancel while opening the microphone or
  listening (R-3J7J9) and reach nothing under the file status line or refused-click explanation that the first click put
  away (R-GJ3JZ) or the upload messages it dismissed in a terminal or chat (R-EDBS2).” — add exception “Later clicks of
  the same double-click never activate another prompt setting or menu choice or press a control underneath the dismissed
  menu.”
- R-W4PPP current excerpt “Every scrollable region can be reached and scrolled by keyboard alone on every platform the
  desktop app ships on (exceptions in detail).” — add exception “For a prompt setting preview, the focused menu provides
  keyboard access to the same scrolling content, including explanations and disabled choices.”

#### Companion edits dictated by these choices

- PR 2 projects the new action via the ordered helm connection (R-E830M, R-97RYH, R-FECK4). Preserve named guards and
  shown targets under R-G9KB0, R-YT23K and R-RC5MA. Keep launch cards on launch facts (R-AWCHE). Route R-YA7TT and
  R-QJB3P through GUI direct_agent implements_rules for the live consent and risk disclosure. No host defaults change
  (R-DF4WV).
- PR 2 R-ZE9PQ and R-05KGH currently hold attachment during pending publication of conversation switches, root
  confirmation changes, prompt returns and queue removals. Extend both with “Withhold viewer events and refuse new
  attachment to retry while a live permission change awaits durable publication under R-650Q4.” R-6A50T “The snapshot
  names the run” and R-ZE9PQ snapshots also carry current bounded permission evidence, eligibility and request state.
  Exclude live change events and refusals from replay. Trimming cannot make an ambiguous offer selectable.
- PR 2 R-HCKBW “Runtime refusals go to that viewer alone” and R-MG4R6 “change the mode or a configuration option” now
  require “Live permission changes use only the typed route, with the same viewer and rebuild checks. Return a refusal
  only to the originating viewer by request ID. Generic setting writes cannot change permissions.” Keep other refusals
  intact.
- PR 2 R-3CZP5 “Only a supervisor restart may clear it” yields to the approved run-long latch on adoption. In PR 3
  replace “count the switch as made and record its ID as current” with the approved distinction between possible bypass
  and confirmed mode. Keep the legacy recovery rule separate. PR 4 applies the Codex exception.
- PR 3 R-D4659 “Delivered prompts go immediately to sessions that split turns unless held” gains “During a live ACP
  permission change refuse another agent’s prompt before queueing too.” Preserve the dormant path.
- PR 2 R-P8XKC “Send any other text as typed” excludes the new built-in including a bare command or a value blocked
  locally by a form. Preserve leading-space and multiline message rules. R-K1HWE still concerns answers only.
  Cross-reference R-51AQN’s independent setting exception there. Keep ordinary early Enter, ID matching, and changes
  during turns for Model and Effort alone among these settings.

- PR 1 R-H7VBZ and R-QHC43 change the single next-turn cue to per-changed-value timing, retaining a single pair cue on
  ambiguity and existing fit and persistence. R-0X2W3 and R-KNSJK extend the scroll-stop exception to the passive
  preview with equivalent focused access.
- PR 2 R-BCYZQ scope the visible permission vocabulary to launch. R-QJB3P replace the current narrower shield caveat
  with the integrated evidence rule above. R-AE47K replace format 13 as writer with the next free version and preserve
  all readers. R-6A50T include live setting evidence and request state in snapshots, exclude live-only refusals. Extend
  R-MG4R6 refusal IDs to permission operations. Apply R-650Q4 acceptance ordering to those operations as above.
- PRs 3 and 4 R-QHC43 extends the reported-only strip exception per adapter above. PR 4 R-H7VBZ “Otherwise an idle pick
  and confirmed settings need no qualifier” becomes “Otherwise an idle Model or Effort pick and confirmed settings need
  no qualifier. A staged permission shows next turn even when idle (R-072SE).” Keep actual reports distinct. R-A6JEC and
  R-BWGME preserve launch setup after clear and never carry a live override into it.

## Release note

No release note needed.
