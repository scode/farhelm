# Stop excess ACP attachments before upload

## Original request

**Fix the ACP 32-attachment limit uploading excess files and hiding refusal notes.** Surfaced by `acp-agent-ready-cue`
(#5285, #5286, #5287): in `DirectAgentView` (`R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), the
32-attachment cap (`DIRECT_AGENT_MAX_ATTACHMENTS`) is checked once per drop against existing chips only, so a drop that
crosses the limit (or runs alongside in-flight uploads) still uploads the excess files to the host even though they get
no chip. In addition, the prompt editor has only one note line, so while an unsent or handed-back prompt note is shown,
the attachment refusal note is masked and the extra uploads disappear silently, violating `R-EDBS2` (upload failures
visible, no attachment disappears silently). Enforce or trim at the limit before uploading and show both notes so
refusal notices are never hidden.

## Goal and decision

Enforce the existing 32-file prompt limit before starting uploads in a directly integrated session. A rejected file must
never reach the host, and its refusal must be visible even when the surface also says what happened to an unsent prompt.

The maintainer chose to refuse the whole batch when it doesn't fit. A partial upload can leave the user thinking the
whole drop succeeded. With 30 chips and one upload in progress, a drop of three must upload none of the three. If an
earlier upload fails and frees a slot, the next drop can use it. Never retry a refused file automatically.

## Implementation and acceptance

- Keep the policy in `DirectAgentView::offer` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`. A drop, ordinary
  paste of files or images, and Paste via File Upload (text included) all get there. Check each offer against current
  capacity once its contents are known, before giving anything to the uploader. Leave ordinary text to the editor. Keep
  visible closed, disconnected and inert refusals and let a connected starting agent take attachments.
- Use the surface’s own `Attachments` in `crates/gui/farhelm-gui/src/terminal/attachments.rs`. Expose a read-only count
  of items waiting plus the one running, including during a directory check. Subtract that count and the chips already
  on the draft from `DIRECT_AGENT_MAX_ATTACHMENTS`, saturating at zero. Call `attach` only if the entire offer fits. A
  refused offer must leave earlier uploads and failures alone. The queue already serializes uploads. Keep its other
  users unchanged.
- Count an item once from acceptance until it becomes a chip or fails. Verify the GPUI update boundary between
  `finished` and the `Uploaded` subscriber so another offer cannot take a slot while its chip is on the way. Document
  that ordering and keep the completion check defensive. No second queue or persistent reservations. An upload failure
  still has its own explanation. Releasing a chip frees its slot and leaves the file on the host. Enter sends or queues
  only completed chips, without waiting for uploads. Outstanding items still count toward the next draft. Keep the
  legacy over-full submit guard, which retains the draft and reports the count separately from prompt length.
- Draw the refusal and unsent note as independent warning rows with distinct stable IDs and the usual escaped
  `HostSentence` labels. Keep the existing restored, named or dropped prompt explanation. Show the count immediately,
  e.g. “None of the 3 files were uploaded. A prompt can have up to 32 attachments.” A successful upload from an earlier
  offer must leave this warning alone. A later offer or successful submission may supersede it.
- Put the compact attachment warning by the editor, inside the area the slash menu opens above. On a closed surface show
  it by the closed message. Keep both messages readable together, clear of the upload overlay. Scrolling the transcript
  must not hide the refusal. Keep long prompt text from displacing the editor. Preserve the gutter and terminal text
  size, focus and scroll position, the permission bar and slash menu. Leave unrelated command refusals and carried
  upload notices alone.
- Check the warnings with all 32 chips at the minimum pane width. If the chips would hide the warning or editor,
  constrain just the chip list using the existing scrolling facilities and keep each remove button reachable. If the
  queue-clearing change is already present, reuse its warning presentation and keep the notices independent. Check that
  showing another warning cannot silently change a selected slash command.
- Document what the queue count includes at its declaration. Update the comments on `uploaded` and `send_prompt` that
  describe refusal on arrival. Cite R-1S9PD and R-MQ6EB for the policy.

## One PR and its checks

One fix PR covers admission and both notes together, the R-1S9PD edit below with its history and enforcement, and
regressions. Remove the matching TODO in it. Follow `AGENTS.md`, “Changelog fragments”, checking whether the original
`antigravity-acp.md` is still unreleased. Clarify that the desktop app refuses the whole drop or paste before upload
when it exceeds the available slots (`website/src/content/docs/docs/using/work-in-a-session.mdx`, “Attach files and
screenshots”).

Extend the in-process GPUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`. Reuse kept drafts, real drop
events and fake transfers. Verify the initial chips and deliberately hold an upload open with another waiting. Check
exact fit, crossing 32 in one batch (no uploads or chips from that batch, even with a slot free), another offer while
both slots are taken, and a full draft. Drain the serial queue and check the exact sources requested, the chips and the
paths in the next prompt. An empty request list before the first transfer finishes cannot prove nothing else was queued.

Cover pasted files or images and Paste via File Upload, capacity after failure and removal, and submission while an
upload is pending. A queued directory should take a slot until it fails visibly. Verify another offer cannot use the
slot before then, and none of the refused files start after the failure.

Verify both the drawn warnings and their accessible labels together after reconnect, with an existing draft and with a
dropped prompt on a closed surface. Give each note and its sentence distinct stable IDs. Check the warning survives an
admitted completion and the user’s text stays intact. Keep the existing closed and over-full draft tests. Use the real
text system to check a 320 px pane with the transcript scrolled up, a long escaped prompt, a busy strip and wrapping
chips, then all 32 chips after completion. Verify the two messages remain readable and clear of a waiting permission
request and the slash menu. Target the affected direct-agent and attachment suites under `AGENTS.md`, “Tests and
validation”.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/acp-attachment-limit` (`plans/.agents/outside-files.md`, "Files outside the repository").
Continue the same record if already opened during claim setup. If it exists, read it all and reconcile earlier work with
the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's "When records are
pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Do not delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
sub-agents when they save time without costing quality. Isolate concurrent writers in separate worktrees or jj
workspaces and integrate their work yourself. Give each a bounded task inside the outline. If it needs a new mechanism,
have it leave that part unbuilt and report the dependency, incomplete work and checks. You own the stack. The resume
check, cold reads and spec reviews under `plans/AGENTS.md`, "Sub-agents this file requires", are mandatory and exempt
from delegation restrictions. Use native fresh contexts for those. For other reviewers use a native fresh context or
`scode-harness-shellout` when the demanded model is unavailable natively.

### Resource watchdog

Immediately after resume setup and before any delegation, including the resume check, start the Deno watchdog. Resolve
`scripts/watchdog` next to the installed `scode-build-goal` skill with `realpath`. Use
`farhelm-plan-acp-attachment-limit-watchdog.json` in the parent of the executing checkout as the status file, outside
the record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and directories.
Carry the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier monitors by their
logged handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before starting your
own. Ignore callbacks for runs you did not arm.

Run `sample --status <file>` every 60 seconds using one continuous sampler. Give it a `--path` each for the checkout
root, home, system temporary directory, status file directory and your scratch directory. Restart with any worktree or
build directory on another filesystem added. Missing paths count at the nearest existing parent. Use default alerts for
disk below 5 GiB (a quarter of capacity below 20 GiB) or below both 10% and 20 GiB, and available memory including
cgroup limits below both 10% and 4 GiB. Expect one alert, another per further quarter lost and one on recovery.

- In Claude Code arm `observe --status <file>` first and the sampler second under separate 30-minute Monitors. Treat
  each output line as a notification. Expiry is routine, early exit is failure. Whenever either needs rearming, stop the
  other and rearm both in that order, then check.
- In interactive Codex use the `skillette` skill's `skillette-codex-wake-on-exit` entry for two separate runs. Arm
  `observe --status <file> --exit-on-event` before the sampler since it relays only new events. Then check and continue.
  Callbacks arrive at turn boundaries. The sampler should never exit. Acknowledge callbacks, rearm the observer after
  its exit 10 on an event or newly stale heartbeat (two sample intervals), then check and act. For STALE first stop the
  hung sampler through its own wake-on-exit stop handle, inspect its stdout log for missed alerts and restart it after
  the observer. Use only owned handles.
- Prove delivery each session before the real monitors. Use fresh scratch status files and the same mechanism with
  `--interval 5`. Confirm `--synthetic-alert` delivers ALERT, killing a throwaway sampler by its status pid reports
  exit, and an observer armed before a sampler with `--stall-after 2` reports STALE within two intervals of the missed
  sample. Stop the throwaways. If unavailable (including one-shot Codex) or verification fails, log why and use a plain
  background sampler with boundary checks. Do not poll or lengthen the interval. Process exit alone cannot deliver
  intermediate alerts. Without Deno pause launches until available.
- Run `check --status <file>` before every workload launch including the first on resume, after arming, at delegate
  returns, PR completion and handoffs. On ALERT, WORSE or a shortage pause launches. Free only your gated worktrees and
  owned build leftovers, wait for or stop the responsible delegate. Log a blocker if still short. On STALE, ERROR,
  monitor death, stale heartbeat or unreadable source, pause launches and restore monitoring, stopping a hung sampler
  before replacing it. If a replacement dies before sampling or a source remains unreadable, log a blocker and wait
  until the next natural boundary to retry. FRESH and RECOVERED need only the check. Resume launches only on a passing
  check. Stop owned monitors at close using TaskStop, wake-on-exit stop or the owned fallback process.

### Scope and decisions

Before a substantial departure from the outline, or before another round of repairs to a repeatedly corrected component,
reassess its necessity. Use a fresh reviewer at your own model and effort, reusing a suitable independent checkpoint
where possible. Give it the request, decisions, outline, repository constraints, implementation paths, current diff,
proposed change, why it is needed, the simpler alternative ruled out and a private findings file. Use this charter in
full.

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

Decide routine forks within scope, including close reuse decisions after reassessment. Remove unnecessary machinery
while preserving the agreed behavior. A review or a log entry cannot authorize wider scope, a weaker guarantee or
omitted behavior. Use an agreed fallback or pause dependent work, finish independent work and block under
`plans/.agents/executing.md`, "Executing one plan", step 10. Never ask anything in conversation, even an optional
question or offer. Put useful caveats and possible follow-ups in the report. Later Decisions win. When they narrow
scope, remove the excluded work and its gates.

### Stack and review

Use `jjstack` to build a linear stack of small reviewable draft PRs on `main@origin` or resume this plan's own open PRs
per step 6. Use `plan/acp-attachment-limit/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections
into the right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never merge.
Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the "Instructions by
path" reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code PR. Never edit
`plans/` as part of the stack. Only queue commands move its state.

Before finishing each PR, require a single independent fresh-context reviewer on **Opus 5.5 at high effort**. Pin that
model and effort. Supply the executing checkout's root, the PR's exact commit range or bookmark, the acceptance
criteria, the rules that apply, a private findings file and this charter. For changes to tests or fixtures, also supply
the full text of `.agents/test-authoring.md` verbatim.

> Check the PR for correctness (bugs, missed cases, broken invariants and behavior against the acceptance criteria),
> design (fit with the codebase and goal, and whether a simpler design would do) and idiomatic use of each language.
> Write findings to the named file, most severe first. For each, give the file, quote the code, explain what's wrong and
> suggest the smallest fix. Change nothing else and touch no version-control state.

Address the findings before moving on. This gate is separate from the required spec reviews.

The goal is met when the open PRs together meet the acceptance criteria and latest Decisions and each has passed its
gate. Then complete the whole-stack spec review and delivery under steps 11 and 12, including the report and close. The
release note is for release curation only.

## Spec compliance

### Must honor

**Attachments and delivery**

- R-MQ6EB — At most 32 absolute host paths per prompt, each at most 4096 bytes without controls.
- R-7KWMV — Keep the separate encoded 60 KiB prompt bound and both peers’ checks.
- R-PGWZB — In a direct session each successful upload gives the next prompt a removable chip.
- R-4YZ96 — Keep clipboard operations responsive outside the existing Mac paste exception.
- R-3FK26 — A failed clipboard read stays silent. A refusal after a successful read must be visible.
- R-G9KB0 — A drop lands where the pointer was released.
- R-ZT4FW — Keep file, image, then text precedence.
- R-DMFXM — Ordinary text paste edits the prompt.
- R-9A5T9 — Reject directories visibly.
- R-6KW0W — Intercept file and image paste on local and remote hosts alike.
- R-E2PP7 — Paste via File Upload keeps exact UTF-8 and generated names numbered with images.
- R-MV5XQ — Preserve the focused shortcut and single upload per keypress.
- R-Q3Z6C — Keep the Mac Edit menu item and its focus rule.
- R-5VAXZ — Keep file and image handling consistent and empty pastes inert.
- R-ZQQ17 — Refuse disconnected attachment attempts visibly.
- R-FSQB0 — Keep typing available during uploads.
- R-EDBS2 — Show upload failures. Never drop attachments silently.
- R-DYVZK — Keep each session-leave interruption notice until dismissed.
- R-632BV — Distinguish a known failure before publication from an unknown outcome.
- R-EH4TX — A cancelled upload can finish publishing.
- R-Z73JE — A file published without acknowledgement stays until session deletion.
- R-FGZ0Q — Stop leaves uploaded files in place.
- R-49MEY — Keep the client-to-helm-to-supervisor path.
- R-254X4 — Add no upload size limit.
- R-80P3Q — Keep ordinary attachments as the intended use.
- R-61HN9 — Keep byte streaming with bounded memory and no file size cap.
- R-EKDXV — Keep HTTP transfers and user-controlled retries.
- R-NBRS5 — Keep uploads off the UI command path.
- R-6YTCT — Preserve interruption and failure handoff across reset, with no retry.
- R-P79B4 — The terminal set routes notices after tab restoration settles.

**Direct-agent surface**

- R-GB343 — Leave shell tabs as ordinary terminals.
- R-E29QB — Only the directly integrated surface has a prompt editor.
- R-B9WN9 — Keep raw terminal mode available.
- R-P2FZ3 — Keep local, flat monospace rows with a two-cell gutter and terminal palette.
- R-Q52B9 — The editor and transcript follow terminal sizing.
- R-XJGTX — Keep text size shortcuts working without shell tabs.
- R-7V91N — Preserve unrelated UI sizes.
- R-CZFGC — Keep the set’s focus, inert state and notice handling.
- R-WZMRH — Preserve the surface’s ownership of its model and redraws.
- R-ATSYP — Preserve local prompt queueing and mid-turn delivery rules.
- R-7SXR6 — Leave Antigravity's handling of a new prompt during a turn unchanged.
- R-89Q4W — Leave readiness and ordering checks for queued prompts intact.
- R-A70GF — Preserve snapshot reconciliation, no automatic resend and the first unsent prompt.
- R-0STE1 — Preserve the connecting, starting, ready and failed states.
- R-0HQSX — Keep the transcript and closed line after exit or connection loss to the agent.
- R-F20D9 — Retain the ready cue, queue rows and calm reason for closure.
- R-F8PMQ — Keep drafts and chips per session within the same UI session.
- R-P8XKC — Preserve Enter’s context-dependent action and Shift+Enter for line breaks.
- R-DBDAA — Leave Escape and Ctrl+C handling alone.
- R-N40W8 — Keep the untruncated permission bar, its options and key guard.
- R-K1HWE — Preserve the 400 ms guard and originally drawn option identities.
- R-QHC43 — Preserve the command menu above the editor and any request.
- R-9GM3R — Enter acts on the single choice highlighted by the last pointer or key movement.
- R-P2EH0 — Enter still acts on the arrow-key selection if scrolling takes it out of view.
- R-QH32R — Refuse a stale, disabled or held choice just as if it were in view.
- R-51AQN — Leave menu focus, lifecycle and chips across `/clear` intact.
- R-Q76YA — Preserve following, scroll position and new-output counts.
- R-40VYY — Keep focus routing to the editor or, when closed, the transcript.
- R-7Q1B1 — Keep the named transcript stop and keyboard scrolling.

**Errors, layout and resets**

- R-0GZCQ — Explain what failed and what the user can do.
- R-765KA — Keep narrow exceptions scoped to their own cases.
- R-KJ5VF — Give equivalent ways of attaching a file the same behavior and state.
- R-BN9KY — Treat host and agent output as untrusted.
- R-07RYQ — Escape hidden and direction-changing characters, including in accessible names.
- R-TVR0D — Apply escaping throughout the direct-agent surface.
- R-67S0N — Keep host sentences for notes that name prompts.
- R-7KPFS — Keep host values typed as `HostText`.
- R-BHA03 — Draw host text through the shared escaping element.
- R-3K9DF — Keep raw values for actions and escaped spellings for display.
- R-V21EK — Preserve direction isolation per host value.
- R-N9C6S — Combine host text with app wording through `HostSentence`.
- R-ZXHK1 — Use existing theme tokens and components.
- R-NJES0 — Supply each control's label, hover help and accessibility role.
- R-4J7VJ — Keep explanatory hover text for the remove buttons.
- R-CEG08 — Use `components::activate_on_click` for clicks.
- R-R6TZG — Expose both warnings to assistive technology.
- R-1AA63 — Completion takes no focus.
- R-RBT5F — Preserve text, caret and focus on refresh.
- R-W4PPP — Preserve keyboard access to scrolling.
- R-A06TZ — Keep named tab stops for scrolling regions without focusable content.
- R-HHRNV — On macOS a region containing only buttons needs no extra tab stop.
- R-4QMTF — Keep Page Up, Page Down, Home and End scrolling from controls in a region that opts in.
- R-8AQQD — Leave arrows and Space to the control. Scroll only the nearest region that takes the key.
- R-4XB1H — Reveal a focused remove button with the least scrolling needed if the chip list scrolls.
- R-J71VR — Leave focus movement to the coordinator.
- R-8GH0R — Preserve one drawn focus target in the harness.
- R-JARBF — Respect the menu’s available height above its anchor.
- R-RWZ0K — Keep the menu non-focusing.
- R-VZAZZ — Preserve platform parity.
- R-A373P — Work at the 720 × 560 minimum window size.
- R-3WZ1J — Respect the 320 px main pane floor.
- R-97RYH — Report user-started actions or their interruption.
- R-HTCR3 — Keep failures of individual transfers independent of window reset.
- R-EYM56 — Keep reset coverage for in-flight transfers.
- R-KD04V — Never replay transient work on reset.
- R-PFA82 — Drop old UI-session callbacks and owners at reset.
- R-J76YW — Keep view state outside the helm store.

**Implementation and evidence**

- R-STXSN — Surface conflicts and honor product promises over module text.
- R-SMCM7 — Distinguish confirmed intent from current behavior.
- R-F64VS — Raise any conflict with a confirmed decision before changing it.
- R-4DGJ9 — Reconcile affected contracts if a confirmed decision changes.
- R-Y07XH — Respect accepted alternatives.
- R-QDBET — Stay in the existing Rust workspace.
- R-5HAG9 — Keep the desktop runtime in Rust.
- R-48XTJ — Add no harness or provider special case.
- R-1CA9Z — Use each GUI concern’s existing owner.
- R-0M22M — Keep the uploader's `Uploaded` event. It must never call back through a parent handle.
- R-F8C4B — Go through the foundation modules for app-wide concerns.
- R-4K6V3 — Detach no feature tasks.
- R-8MRC4 — Keep scheduling on GPUI, with no sleeps or system clock reads.
- R-G645K — Avoid panic-prone unwraps in GUI callbacks.
- R-6A4K7 — Request redraws from updates or handlers.
- R-SAMRN — Give notes stable identities independent of list positions. The chip list currently uses indices. If
  changing it, keep each chip and its remove button identifiable when a preceding chip is removed.
- R-VZ0AB — Avoid repeated text IDs.
- R-44AXK — Keep repeated text items at computed widths.
- R-A9CWW — Allow flexible children to shrink.
- R-T2TN6 — Verify GUI behavior automatically.
- R-N05K3 — Use GPUI’s seeded scheduler.
- R-T7BJX — Settle outside the window update and render before checking.
- R-RQX27 — Inject test dependencies without altering production behavior.
- R-VE9DD — Verify layout with a real text system.
- R-HSMRA — Use ordered in-process fakes and executor timers.

### Must change

If the R-A70GF summary in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` still says “handed back in the editor
when that shows it neither sent nor held”, correct it in the same PR to “handed back in an empty editor or named in a
note beside a draft when that shows it neither sent nor held”. This is the distinction the detail already makes and the
two-warning tests rely on. If the queue-clearing plan has already made that correction, preserve its wording, including
the exception for `/clear`.

In the same PR, update the summary and detail of R-1S9PD in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`. Keep
its existing `enforced_by` tests and add the new ones by name. Check the summary allowance. Append a dated resolution in
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` with the policy and its tests. This closes the recorded
gap against R-EDBS2 and upholds the existing product promises. No product rule change is needed.

#### Current summary and detail

```text
- R-1S9PD: An uploaded attachment becomes a chip whose host path the next prompt carries in `SendPrompt.attachments`, at
  most 32 to a prompt (with a note naming the count, an offer to a full draft is refused before it uploads, one admitted
  with room queues all its files and any that finishes past the limit makes no chip, and an over-full draft is refused
  when sent; a known gap hides the note behind an unsent-prompt note); nothing is typed into the editor, and carried
  notices reach it only through the set; a surface whose agent ended, failed or lost its session refuses an offered file
  before it uploads, with the closed line's words.
### R-1S9PD: Attachments become chips

Beyond R-PGWZB: the surface owns its own `Attachments` (the terminal's pipeline and strip) and takes its `Uploaded`
events itself. Where a terminal types the shell-quoted path, the surface keeps the raw host path on a chip; `submit`
sends the chips' paths with the text and clears them, and a chip removed before then is never sent. A paste in the
editor hands files and images to the pipeline before Kit pastes; text stays Kit's.

One prompt carries at most `DIRECT_AGENT_MAX_ATTACHMENTS` (32) files, the stream codec's bound. A file offered once the
draft already holds that many is refused before it uploads, with a note that names the count. The check is made once per
offer against the chips there are, so an offer admitted while the draft has room queues all its files for upload,
whatever else is still uploading, with no trimming at the limit: one that finishes past the limit makes no chip and gets
the same note, and its file stays on the host, as a removed chip's does. `submit` refuses an over-full set the same way
(a kept draft can predate the bound). None of them ever says the prompt is too long.

Known gap against R-EDBS2 (upload failures visible, no attachment disappearing silently): each of these notes takes the
editor's one note line, which an unsent-prompt note (R-A70GF) holds while it shows, so a refusal made then goes unseen,
and a file that finished past the limit stays on the host with no chip and no message. The fix would show both notes.

A surface whose agent ended, failed or lost its session refuses any file offered, before it uploads, with the closed
line's words: its attachment usually stays live, but the editor and its chips are gone, so an upload would make a chip
the user can neither see nor remove. Its note gives way to an unsent-prompt note too, but the closed line in place of
the editor says the same. A starting agent's surface still takes attachments, since its editor is there.

Upload notices an old view left (carried lines) are the terminal set's to route, as for a terminal (R-6YTCT): the
surface's `Attachments` does not take them itself, and the set hands them to whatever the pane shows once a remembered
tab's restore settles, the surface only when no tab is chosen.

enforced_by: test:tests.rs::a_dropped_file_rides_the_next_prompt_as_a_removable_chip,
test:tests.rs::a_file_past_the_bound_is_refused_by_the_count,
test:tests.rs::a_file_dropped_on_a_closed_surface_is_refused,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agent_sessions_restored_tab_takes_the_carried_upload_notice
```

#### Required summary and detail

```text
- R-1S9PD: A direct agent's draft has 32 attachment slots. Chips and outstanding uploads each occupy one. Refuse an entire offer that does not fit before uploading any of it and show how many were refused and the limit. A refusal stays visible alongside an
  unsent-prompt note, even while uploads finish or the transcript is scrolled up. A successful upload becomes a
  removable chip. Submitting sends only finished chips' raw host paths in `SendPrompt.attachments`, never typed text,
  leaves outstanding uploads for the next draft and refuses an over-full draft intact by count. A starting agent takes
  files, a closed one refuses them before upload in the closed line's words, and carried notices come through the set
  (slot lifetime, note lifetime and paste handling in detail).

### R-1S9PD: Attachments become chips

Beyond R-PGWZB, each surface has its own uploads. An ordinary paste in the editor offers files and images before
the editor takes text. A drop and Paste via file upload use the same admission rule, including text offered as a file.
An agent still starting can take files. Once the agent ends, fails to start or loses its session, refuse files before
upload with the closed line's words. Keep the line itself.

The 32 slots are the prompt's path bound (R-MQ6EB). Count each admitted item once, from admission through any wait,
directory check and transfer until its chip takes the slot or it fails visibly. No other offer can take that slot in
the handoff. When the offer exceeds the available slots, refuse it before queueing any item and say that none of that offer was uploaded. A later free slot never retries the offer. Earlier offers keep their slots. A failure or chip removal frees a slot for a later offer.

Show the refused count and the limit at once. An upload finishing, scrolling the transcript or showing the note about
a prompt that did not go (R-A70GF) must never hide the refusal. A later attachment offer or successful prompt
submission can replace it. Show a closed surface's refusal alongside that prompt note too.

Submission never waits for uploads. Each completed upload gives the draft a removable chip. Submission takes the
remaining chips' raw host paths as attachments and clears the chips, leaving outstanding uploads for the next draft.
Removing a chip drops its path from the prompt and leaves the uploaded file alone. Refuse a kept draft with more
than 32 chips by count, leaving it intact. An attachment count refusal never says the prompt is too long.

The terminal set alone routes carried upload notices once a remembered tab's restore settles (R-6YTCT, R-P79B4).
Only when no shell tab is chosen does it hand them to the direct-agent surface.
```

### Concern checklist

- R-3BX7G — No change to what the helm or supervisor accepts. Refused items never start a transfer. The 32-path limit,
  prompt encoding and checks remain the same.
- R-6D400 — No terminal or agent host message, replay, checkpoint, tag or snapshot changes.
- R-RDJKN — No site, feedback or update endpoint changes.
- R-ZM4W8 — No stored format or default changes. Attachments already uploaded keep their existing storage and lifetime.
  Drafts and upload counts stay local to the UI session.
- R-QMPWJ — No new requirements for running or resumed sessions. A kept over-full draft is still editable.
- R-C5698 — No installer, updater, release layout or Mac bundle changes.

No cross-version or fixture change. No new restart dependency, CLI or terminal program behavior, outbound connection,
credential flow, trust decision, destructive action or per-harness or provider branch. No change to the contract of the
shared uploader for ordinary terminals.

Run the independent review in `.agents/spec-compliance-review.md` at both stages in `plans/.agents/executing.md`,
“Executing one plan”, steps 8 and 11. An unlisted rule change needing the maintainer’s approval is a block under step 10
unless a later decision covers it.

## Release note

No release note needed.
