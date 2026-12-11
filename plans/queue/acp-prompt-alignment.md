# Align the cursor with the prompt in ACP sessions

## Request

**Fix the misaligned prompt input area in experimental ACP sessions.** In the new experimental ACP session view, the
line editing area is misaligned: the `>` prompt indicator sits at the left on one line while the cursor sits on the next
line and indented, above the `mode Default` footer, so the input area looks broken.

## Approved layout and acceptance

In an experimental Antigravity (ACP) session, the empty, focused editor should look like `› ▏`. Type a word and it
should look like `› hello▏`. Keep the existing prompt mark and its readiness colors. Put the cursor and the first
character at the text column after the two-cell gutter, on the same row as the mark. Keep the mode line separate below
the editor.

When the editor grows, leave the mark beside the first visible row. Wrapped text and deliberate line breaks start in the
same text column. Keep this working across terminal text sizes and when the pane narrows. Preserve focus, selection,
Enter to submit, Shift+Enter for a line break, and the existing behavior of waiting requests, attachment chips and the
slash command menu. Leave terminal sessions, other fields, agent behavior, storage and protocol alone.

## Implementation and checks

One fix PR, independent of other plans. The implementation outline is the planner's recommendation.

1. Start in `crates/gui/farhelm-gui/src/direct_agent/view.rs` at `DirectAgentView::composer`. The mark and the editor
   already share a flex row. Reproduce the offset and compare the mark's line with the actual text origin inside the
   growing field. Check line height and insets. GPUI Kit gives its multiline editor internal padding even with its
   border and appearance off. Centering the mark against the entire editor would put it halfway down a multiline prompt.
2. Reuse the terminal cell metrics, existing gutter and growing `TextInput`. Correct the geometry locally. If the
   field's inner layout needs adjusting, keep that in the composer styling in
   `crates/gui/farhelm-gui/src/components/text_input.rs`. Preserve other callers' defaults. Avoid a pixel nudge tied to
   one text size. There is no need for a second editor or new session state.
3. Add a regression in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` with the fake direct-agent stream and a real
   text system. Use the existing GPUI test support (see `test_support::headless`). The usual fake text metrics can't
   establish wrapping or alignment. Compare the rendered mark with the empty caret and the first typed text, allowing
   for pixel rounding. Matching outer bounds alone would miss an inset inside the field. Demonstrate failure before and
   success after. Cover multiline growth and check a narrower pane and a changed text size. Run relevant existing
   prompt, menu and text-size tests, and affected component tests if that layer changes. No real agent turn is needed.
4. If this PR touches the shared component module, make the conditional manifest correction below in the same PR. Follow
   `AGENTS.md`, "Tests and validation", "Conventional Commits" and "Changelog fragments". While the feature remains
   unreleased, its fragment is `releasing/changelog.d/antigravity-acp.md`. Remove only the covered TODO entry in this
   PR.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/acp-prompt-alignment` (`plans/.agents/outside-files.md`, "Files outside the repository").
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
`farhelm-plan-acp-prompt-alignment-watchdog.json` in the parent of the executing checkout as the status file, outside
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
per step 6. Use `plan/acp-prompt-alignment/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections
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

- R-B9WN9 R-G77EW R-E29QB R-GB343 R-CZFGC keep the local editor on the direct-agent main surface. Preserve inert and
  terminal-tab behavior.
- R-P2FZ3 keep the flat monospace rows, terminal palette and two-cell gutter.
- R-0STE1 R-F20D9 R-0HQSX keep the readiness cue and replacement for a closed editor.
- R-X7A0R R-MVNCQ keep the experimental indicators tied to the launch.
- R-Q52B9 R-XJGTX R-1G35Z R-WQ1JJ R-0VDWM R-7V91N R-WNZFC R-KG94Z follow live terminal text-size changes, including
  shortcuts without a shell tab.
- R-WZMRH R-6A4K7 R-5BHQ2 R-A9CWW R-Q76YA keep the live view uncached, the field shrinkable and the transcript height
  definite. Preserve redraw and scroll following.
- R-VZAZZ R-3WZ1J R-M5CSB preserve both desktop platforms, the pane width floor and palette.
- R-P8XKC R-869QJ R-RSZ8T R-ATSYP R-DBDAA R-F8PMQ preserve editing and interruption keys, submission, line breaks, queue
  and draft lifetime.
- R-40VYY R-7Q1B1 R-J71VR R-8GH0R R-Y35VV R-S0XCJ R-RBT5F R-9K1CK R-R6TZG preserve coordinated focus, keyboard access,
  IME composition, selection and accessible status.
- R-N40W8 R-K1HWE R-QHC43 R-51AQN R-MRDFC R-JARBF R-RWZ0K R-X9JFN R-1A6DV preserve the guarded permission request, the
  menu above the request and editor without taking focus, and the separate status line.
- R-PGWZB R-DMFXM R-1S9PD keep attachment chips above the prompt and ordinary pasted text in the editor.
- R-07RYQ R-TVR0D R-67S0N R-BHA03 R-3K9DF preserve escaping of host text.
- R-1CA9Z R-F8C4B R-NJES0 R-ZXHK1 R-4J7VJ R-BN6N3 R-SEXFD R-BB5SS R-3G09N R-B73XR R-F2Q8S R-N5DRS R-47XMQ retain the
  themed, labeled control with help, existing overlay ownership and Kit confinement. Keep the pinned versions.
- R-G645K R-8MRC4 R-HSMRA keep callbacks safe and tests deterministic.
- R-T2TN6 R-T7BJX R-Q02ZC R-9CBSD R-RQX27 R-VE9DD R-SAMRN use real text, settled frames and stable identities. Keep test
  observations out of rendering decisions.
- R-EJHF8 R-BE9N5 R-FFS9P keep the launcher's and template editor's growing prompt fields unchanged.

### Must change

No rule changes. The planning review found missing routing in `crates/gui/farhelm-gui/src/components/CONTRACT.md`. If
the fix touches that module, add the following missing entries to its `implements` array, retaining all other entries.
Recheck them against the actual diff. A fix confined to the direct-agent view and tests leaves the manifest alone.

- `session-creation` for the launcher's capped initial prompt and its Enter behavior (R-EJHF8 R-BE9N5).
- `hosts-ui` for expanded host rail labels and reduced motion (R-S9E1X R-1M6XG).
- `environments-sandbox-sessions` for the recipe mark in a select (R-X40DV).
- `app-updates` for the update spinner (R-38TP3).

These are existing obligations. Leave the features themselves alone.

### Concern checks

- R-3BX7G no. No supervisor messages change.
- R-6D400 no. No terminal or agent host frames, adoption or replay change.
- R-RDJKN no. The release site and web content stay as they are.
- R-ZM4W8 no. No stored field, meaning or default changes.
- R-QMPWJ no. Running sessions rely on the same inputs and paths.
- R-C5698 no. Installer and updater layout stay as they are.

The remaining checklist answers are also no. Older and newer peers see identical data and no format fixture changes. A
restart or an update retains the same state. Packaging, the Mac bundle and release downloads stay unchanged. Only the
desktop user's prompt moves, with no change to agent CLI or terminal input. There is no new connection, credential flow,
trust decision, destructive action or harness or provider branch.

Run the independent spec reviews in `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, including before
pushing any manifest edit and on the full stack before delivery. Block under step 10 on an unlisted rule change that
needs the maintainer unless a later decision explicitly approves its wording.

## Release note

No release note needed.
