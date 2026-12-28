# Require a fresh press before New or Clone wakes a host

## Settled request

- **Require a fresh press before New or Clone wakes a host.** If the last displayed connected host fell asleep, keep the
  draft and display its state before accepting a new press. Cover held clicks, ordinary clicks and Enter including
  recent repositories, edited folders and managed checkouts. An awake host still takes one press. From plan
  `launcher-environments-explain`.

## Implementation and acceptance

A user can press Launch while the host still looks connected and start paying for a resumed sandbox. In
`crates/gui/farhelm-gui/src/launcher/view.rs`, the footer already checks what the user saw before mouse-down, but only
Replace with and Restart with use the wake check. Apply it to visible New and Clone whenever the resulting draft would
wake an existing host. Reuse `wake_frame`, `LaunchDraft::can_wake` and the current installation. A frame for another
destination cannot authorize this wake. Use the button's `shown_before_press` for clicks and the presented frame for
Enter. GPUI can redraw before dispatching the key. A frame shown after mouse-down is too late even if release reaches
its new handler.

Cover the ordinary and after-choice Enter paths and the empty command pane's direct call to `press_at` in
`view/search/start.rs`. A still-valid recent setup fills normally. Judge the wake for the installation the row offered
and the placement it actually supplied. Keep one-press Enter for a retained repository whose host was already shown
asleep, even when the old form had another destination. Preserve the separate stale-row, launch-revision, template and
default-folder checks.

Use the last frame actually on screen at the start of the press. A host shown suspended, then connected, then suspended
again before redraw needs a fresh press. Ensure the phase is readable before accepting a wake even with a long host
name. If the picker can clip it, show the phase beside Launch for that destination, including after a stale press. Check
visibility using real text metrics. Leave the wider picker layout change separate.

On a stale press keep the launcher open with the draft intact, show the current host phase and applicable checkout
allocation message, and require a fresh press. Send no Resume or create. Do not remember the press for a setting read or
preview completion. Preserve live refusal reasons and cancellation of superseded waits. Check launch answers that can
reach `begin_host_wake` without `press_at` against what their own press was shown, preserving the existing YOLO,
checkout and setup bindings. Do not turn a reconnect, repaint or unrelated edit into permission to wake. Leave hidden
quick launches, new environments, Replace with, Restart with and the accepted wake machinery alone. An otherwise valid
connected launch needs no extra press. Add no confirmation or provider-specific branch.

Extend the in-process GPUI tests in `wake_tests.rs` and `checkout_tests.rs`. Reuse the old-button, drawn-only Enter and
held-click cases in `a_press_wakes_only_a_host_shown_asleep`, with a selectable host for New and Clone. Exercise edited
and default folders, a managed checkout with a connected preview, and Enter on a highlighted recent repository across
suspension. Verify draft values, visible phase, Launch's accessible name and the absence of commands even after
presentation. Then press afresh, observe exactly one Resume and verify creation on the fresh connection, after a new
preview for a checkout. Keep controls for an awake host, a suspension already shown, held Enter and a changed
installation. Run the focused launcher suites including recent setups and launch answers.

Remove the covered TODO entry in this PR. Remove any open review feedback item it fully resolves, narrowing partial
overlap. The separate picker clipping and scrolling warning issues stay out of scope.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/refresh-before-launcher-wake` with `cargo xtask records path plan/refresh-before-launcher-wake` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-refresh-before-launcher-wake-watchdog.json` in the parent directory of the executing
checkout, outside the record. Sample every 60 seconds with default thresholds on the checkout, home, system temporary
directory, status directory, session scratch and any additional worktree or build filesystem. Log handles, paths and
delivery state through handoffs. Check before each launch and at boundaries. Pause launches on shortage or monitoring
failure until remedied and checked. Stop owned monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`, or delegate any work to a weaker model or lower effort than your own. Consider bounded parallel
work at your own model and effort when useful, with separate worktrees or jj workspaces for writers. You own integration
and the PRs. The PR gate and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt (resume check,
Blocked and report cold reads, spec compliance, user-facing text and landing checks). Use native agents or
`scode-harness-shellout` for unavailable models where allowed.

### Scope and decisions

Treat the TODO above and subsequent Decisions as requirements. The outline is a proposed way to meet them. Before a
substantial departure or another round of repeated repairs, get a fresh-context scope review at your model and effort.
Reuse a suitable checkpoint. Supply the request, decisions, outline, current diff, proposed departure, why it is needed
and the simpler option ruled out. Use this charter.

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

Have delegates leave unapproved mechanisms unbuilt and report the dependency, checks and incomplete work. Drop
unnecessary machinery. Decide routine forks, including close reuse calls within scope after review, and log
consequential choices and alternatives as DECISION when made. Never ask conversational questions or make offers. Put
information and possible follow-ups in the report. A scope expansion, weakened guarantee or omission without an agreed
fallback needs a decision. Continue independent work, then block under step 10 with the concrete tradeoff. Neither
review nor logging grants approval. Remove excluded work and its gates when a Decision narrows scope.

### Delivery

Aim for one small PR. Use `jjstack` for a linear stack on `main@origin` or this plan's own resumed PRs only. Keep the
step 6 base through delivery. Use `plan/refresh-before-launcher-wake/<nn>-<short-name>`. Restructure corrections into
the owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all
PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Leave `plans/`
to the queue script and leave user docs and `scripts/docs-shots/` alone. Remove the covered `TODO.md` entry in the last
code PR. In the PR fixing an open `review_feedback_queue/` item, remove the file and index entry for complete coverage
or narrow both to the remainder per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Supply the
executing checkout root, range or bookmark, acceptance criteria, a private findings filename and, for tests or fixtures,
the full `.agents/test-authoring.md` verbatim. Give this charter. Review correctness, bugs, missed cases, broken
invariants, behavior against acceptance criteria, design fit, simpler options and language idioms. Write findings only
to the named file, most severe first, each with path, quoted code, failure and smallest fix. Make no other edits or VCS
changes. Resolve findings before proceeding.

The goal is met when the open draft PRs collectively satisfy the request and latest `## Decisions`, if any, and each has
passed its gate. Finish under steps 11 and 12, including the applicable wording review. Delivery of the report is a
closing step.

## Spec compliance

### Must honor

- R-G9KB0 binds input to the presented action.
- R-YT23K keeps explicit guards in force even during the early-input interval.
- R-XRNS6 preserves the stronger rules for Replace with and Restart with.
- R-TS3VJ distinguishes a key-triggered redraw from presentation.
- R-DT3YT starts the check at the control that sends the command.
- R-4TF9J forbids automatic sandbox resume.
- R-6J06Y preserves Resume, reconnect and the unfinished-setup refusal for accepted launches.
- R-B4C16 keeps a host already changing state unavailable.
- R-0MWZD keeps the launcher's tagged wake bound to the same installation.
- R-YYJ0Y shows the host phase in the picker.
- R-A646P keeps the operation and target in the action's accessible name.
- R-ZVB57 keeps ordinary Enter and Launch validation together.
- R-YPHS5 keeps the choice and permission checks before launch.
- R-9RDJC never launches from repeating Enter.
- R-WHFSN preserves withdrawal handling for vanished rows.
- R-DTNEW resolves the same highlighted setup at dispatch.
- R-AQDRR preserves the applied setup's installation claim.
- R-XH3G1 uses the default folder shown at an accepted wake press.
- R-QHP63 ends stale preview waits without submitting them.
- R-P8CTX binds a press waiting on setup to its original destination.
- R-5BEXS keeps setup answers bound to the displayed launch.
- R-M95NG preserves verified YOLO consent across an authorized wake.
- R-JKVMN keeps the confirmed checkout path except on the answer's own disclosed wake.
- R-97RXT preserves direct template checkout launch.
- R-4VP47 keeps an Enter that drops a waiting template from launching.
- R-48XTJ leaves wake eligibility with the existing provider decisions.
- R-45WFZ — changed launch answers wait for presentation, including across held clicks.
- R-2TZ5M — live state can still refuse the press.
- R-9XP79 — Enter on a highlighted folder picks only.
- R-JM7S7 — dialog Enter goes to the main action.
- R-RBT5F — a refresh preserves typing, caret and focus.
- R-R6TZG — expose the host state to assistive technology.
- R-CK99T — resolve the offering installation.
- R-28N2Z — retain history revision checks before preview.
- R-EJQPF — preserve bound-folder refusal and unbound typed paths.
- R-2FHV4 — preserve exact preview unless an existing exception applies.
- R-5HJ9N — recent repositories request fresh checkouts.
- R-Y0FQK — changed YOLO launches stop and explain any setting saved.
- R-ZZS4P — setup continuation must match its destination.
- R-33S1Z — Clone remains independently editable and cancellable.
- R-RH01T — hidden templates still use New's submission path.
- R-ESEV3 — preserve stopped-container behavior and unfinished setup refusal.
- R-S5F31 — only accepted submissions hide and hold the launcher.
- R-KJ5VF keep equivalent controls in sync.
- R-0GZCQ keep live failure reasons actionable.
- R-569FE guard ordinary accidental presses.
- R-TZDNA a launch press must follow presentation of the last applied template batch.
- R-MDAXG preserve each setup answer's save behavior.
- R-Q8HQG retain the alert for refused or dropped launches.
- R-VR614 preserve the prompt when a recent fills.
- R-GV6GH taking a recent from Command switches to Agent.
- R-RJXW9 no new wizard or ordinary confirmation.
- R-D5KC3 closed-picker Enter uses the shown target.
- R-ZN25R invalidate stale previews.
- R-DVF7R respect existing identity-less host behavior.
- R-0AXBD preserve a verified answer across its authorized wake.
- R-M542Q an unverified answer covers only its original live connection.
- R-VE9DD use real glyph widths if checking clipping.
- R-5NHH8 retain ordinary early input.
- R-P2EH0 retain a deliberate keyboard highlight across scrolling.
- R-C2J4H keep provider-specific wording in its owner.
- R-JGN2F never resume a suspended sandbox automatically.
- R-0H0EZ distinguish stopped from suspended.
- R-169ME keep refusal messages beside the action.
- R-505C2 keep the open host entry and recheck the installation.
- R-SK9D8 keep answers bound through waits.
- R-NGHY8 preserve differing preview waits for setup and YOLO.

### Must change

These edits follow directly from the settled TODO. In the same PR update the following clauses and add the new
regression tests to their `enforced_by` lists. Leave the remainder of each rule intact.

- R-MQ2SJ in `CONTRACT/launcher-flow.md`. Before the current summary “An accepted launch keeps the launcher hidden
  through a host wake” and the detail “The wake is R-6J06Y's.” add in both places “In visible New and Clone, a press may
  wake an existing host only if the frame on screen when the press began showed that same installation needed waking. If
  a wake is needed but was not shown for that installation, keep the draft, show the current state and wait for a fresh
  press.” Add in detail “This includes Enter on a recent setup. Showing the new state while the mouse button is down
  does not count. A connected host needs no extra press.”
- R-Q6GC6 in `CONTRACT/launcher-flow.md`. Replace “unless filling the form drops a waiting template (R-4VP47)” in the
  summary with “unless filling the form drops a waiting template (R-4VP47) or the press would wake a host without
  meeting R-MQ2SJ”. Replace “Enter also launches it through the ordinary Launch path.” in detail with “Enter also
  launches it through the ordinary Launch path. If the wake check in R-MQ2SJ fails, Enter fills the form and waits for a
  fresh press.”
- R-Q2JT9 in `CONTRACT/checkouts.md`. Replace “one press wakes it, previews and creates” in the summary with “one press
  wakes it, previews and creates (visible New and Clone require the wake shown at press time, R-MQ2SJ)”. Replace “One
  press wakes the host, obtains a fresh preview and creates the session.” in detail with “One press wakes the host,
  obtains a fresh preview and creates the session. In visible New and Clone that press must meet R-MQ2SJ. Otherwise show
  the host state and wait for a fresh press. A direct template launch prepared out of sight needs no displayed host
  state.” Keep the direct-template exception in R-97RXT.

In `CONTRACT/index.md`, add this trigger for the existing template guard and verify that each path opens its rule. The
dependency alone routes only the templates contract.

```toml
[[trigger]]
name = "launcher-template-presentation"
question = "Does a launch press still require a frame showing the last applied template batch?"
paths = [
  "crates/gui/farhelm-gui/src/launcher/view.rs",
  "crates/gui/farhelm-gui/src/launcher/view/search/start.rs",
  "crates/gui/farhelm-gui/src/launcher/view/hook_question.rs",
]
open = ["crates/gui/farhelm-gui/src/templates/INTERNALS.md"]
```

### Concerns

The launcher, launch, recents and search contracts route the changed launcher-flow and checkout rules. The launcher's
existing presentation checks implement the explicit guard under R-YT23K. The general early-input allowance stays
unchanged. Check the launch and checkout docs mappings in `website/CONTRACT.md`. No public API changes.

- R-3BX7G and R-6D400 — no wire, version, framing, running-host, checkpoint or fixture change.
- R-ZM4W8 and R-QMPWJ — only transient GUI input changes. No stored format, default, restart, session or upgrade impact.
- R-RDJKN and R-C5698 — no site, feedback, release, installer, updater or bundle changes.
- No agent CLI or terminal change. No added connection, credential flow, trust decision, destructive action or
  per-harness or per-provider branch. The existing Resume command runs only after the appropriate press.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
