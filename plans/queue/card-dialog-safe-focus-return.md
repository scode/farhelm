# Return focus safely when an approval card's dialog closes

## Settled goal

- **Avoid destructive controls when a dialog opened from an approval card closes.** When any dialog or warning opened
  from an approval card (such as the SSH tunnel warning or Add host) closes over an open confirmation dialog or menu —
  whether opened by mouse or keyboard, and whether closed by deliberate dismissal, expiry, or completion of a background
  save — follow `R-EN4P4` so focus returns to the prior control only if it is still available and safe, and otherwise
  falls back to Cancel (in a confirmation) or a safe item (in a menu), never a destructive control like Delete. Add this
  exception to `R-DK175` in `CONTRACT/keyboard-focus.md`. From plan `approval-card-focus-and-shortcut`.

Wait for `skip-discard-on-card-return.md` to land. Its R-XY93X marks immediate Discard buttons as destructive, including
the neutral Discard in a Settings confirmation. Without it a stray Enter could still throw away edits. Use that
classification unchanged. The prerequisite also clarifies the existing lost-card case in R-EN4P4.

The maintainer approved the exception below on 2026-12-27 (item 95, first question in
`product-council/decisions/2026-12-26-approval-card-focus-and-shortcut-review.md`). A second Enter after Cancel or while
Allow finishes saving is as risky as one arriving at expiry. After the detour the user must select Delete again. Keep
ordinary Delete followed by Enter working. Leave shortcuts, Tab order, approval decisions and dialog admission alone.

## Proposed implementation and acceptance

Aim for one small PR. Read the routed specs for the actual paths and affected product parts first. Under
`crates/gui/farhelm-gui/src/`:

1. Retain the origin already reported to `layers::opened_from_approval_card` on the layer, separately from whether focus
   was on a card. A mouse press leaves focus underneath. Clearing the parent preserves independent lifetime but loses
   the distinction from other root dialogs. Trace `approvals/tunnel.rs`, `hosts/add.rs` and `hosts/setup.rs`, including
   setup and reopen. Keep Add host's refusal over another dialog. Raising a warning alone says nothing about origin.
2. When the normal close would return focus from that layer into a still-open confirmation or menu, use `focus.rs`'s
   `return_from_card` before an ordinary opener or named target can win, even if the card still exists. Use the prior
   control in the exposed layer. Preserve safe replacement order and the focus coordinator's close guards, pending-move
   cleanup and reveal. Distinguish questions and menus from ordinary dialogs and lists using the layer and prompt
   registrations, adding only the distinction needed where missing. For inline confirmations follow R-BTVHC. Use the
   owner's safe return in a dialog. On the page restore the safe prior control or go home. A click can leave the opener
   on an interrupted session's Replace answer. Return home in that case. Keep focus already elsewhere, including on a
   card. Preserve newer covering layers, ordinary closes, ordinary page returns (including to a surviving card there)
   and existing lost-card recovery. No close-reason policy, input delay or persistent state.
3. Extend in-process tests in `approvals/region_tests.rs` and `layers_tests.rs`. Click Tunnel and open with Delete
   focused and no prior card focus. Exercise expiry, explicit Cancel or Escape and successful delayed consent save
   separately. Check the warning actually closes, the original question survives on Cancel and a fresh Enter cannot
   delete. Include keyboard opening with the card still drawn, a harmless prior link, a vanished target, a danger menu
   item with a safe alternative and an unsaved-changes Discard. Check actual focus and activation through redraw,
   including a harmless prior control removed at close while the old frame still shows it. Safe recovery must survive
   that redraw even when Delete is closest. Later independent losses still follow R-KR9GC. Keep coverage for ordinary
   warnings, Add host refusal and page return, failed saves, late replies and deliberate deletion. Use the existing fake
   helm and frame helpers.
4. In that PR make all edits under Must change, wire the regression tests into `enforced_by`, and remove only the
   matching TODO.md entry in the last code PR. Follow `AGENTS.md`, “Tests and validation”, “Conventional Commits” and
   “Changelog fragments”. Run the targeted GUI checks through the recorder and check the spec tree. Leave website docs
   pages and `scripts/docs-shots/` alone. Never edit `plans/`. Only the queue script moves state.

## Execution and resume

First verify the nearest Git worktree or jj workspace containing the session (a Git file counts) is Farhelm, root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`. Otherwise stop before writing anything, even the log, and report that a
Farhelm checkout is required. Never try an enclosing checkout. Resolve project paths from that root.

Follow `plans/AGENTS.md` and its executor reading list. After claim use `plans/.agents/executing.md`, “Executing one
plan”, steps 5–7. Read the fresh goal and Decisions. Resolve the record with
`cargo xtask records path plan/card-dialog-safe-focus-return` and invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh only if absent. Otherwise read it all, reconcile notes and Decisions against the checkout and
actual open PRs, and resume from verified progress after the independent check. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md`, “When records are pushed”.

### Resource watchdog

Immediately after resume setup and before delegating, follow the full Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve that skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-card-dialog-safe-focus-return-watchdog.json` in the executing checkout's parent, outside the record.
Reconcile a fresh heartbeat and stop earlier owned monitors by logged handles or verified sampler pid before starting
your own. Log handles, watched paths, status location and delivery mechanism. Carry running state in handoffs.

Each session prove delivery on disposable files at five seconds with a synthetic alert, killed sampler exit and a stall
after two samples (STALE within two intervals of the missed sample). Stop probes. Arm observe before sample. Pair Claude
Code Monitors at 30 minutes and rearm together. In connected interactive Codex use separate
`skillette-codex-wake-on-exit` runs, observe with `--exit-on-event`, acknowledge and rearm on events. Ignore foreign
callbacks. For exec, missing delivery or failed verification log the fallback and run the sampler in the background with
boundary checks, without polling. Without Deno pause launches.

Sample every 60 seconds at default disk and memory thresholds including cgroups. Supply a `--path` each for checkout,
home, system temporary directory, status directory and session scratch. Restart to add worktrees or builds on other
filesystems. Run `watchdog check --status <file>` after arming, before every workload launch and on returns, PR
boundaries and handoffs. Pause launches on shortage, stale heartbeat, errors, exit or failed check. Reclaim only owned
disposable output or stop responsible owned work. Check missed alerts and stop a hung sampler before restarting. Log
persistent failures as blockers and wait until the next natural boundary to retry. Resume only after a passing check.
Stop owned monitors at step 12.

### Scope and review

No-workhorse mode is explicit. Stop any active galaxy-brain. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never send your work to weaker models or lower efforts. Consider same-model, same-effort parallel
help when useful, with separate workspaces for writers. You own integration and PRs. Exempt the resume check, cold reads
of blocks and reports, spec and user-facing text reviews in `plans/AGENTS.md`, “Sub-agents this file requires”, and the
reviews here. Launch natively or via `scode-harness-shellout` when unavailable natively, without substitutions.

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your model and
effort. Reuse a suitable checkpoint. Supply the request, decisions, outline, diff, proposed departure, why needed and
simpler alternative ruled out. Bound delegates to the outline. Have them report unexpected dependencies, unfinished work
and checks before implementing extras. Give the reviewer this charter.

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

Decide routine forks, including close reuse calls within scope after reassessment. Log consequential choices and
alternatives as DECISION when made. Drop unnecessary machinery. Never ask anything in conversation, even an optional
offer. Continue independent work. For a decision only the maintainer can make, including expansion, weakened guarantees
or omissions without agreed fallback, follow step 10 through cold read and `queue block`. Reviews and logs grant no
approval. Put caveats and possible follow-ups in the report.

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base, resuming only this plan's own open
PRs. Stay on that base through delivery. Use `plan/card-dialog-safe-focus-return/<nn>-<short-name>`. Restructure
corrections into their owning PRs, including on resume. Before each bookmark push confirm your claim with `queue status`
and push records per step 9. Never mark ready or merge.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the runtime
checkout root, range or bookmark, goal, private findings file and verbatim `.agents/test-authoring.md` for test changes.
Review correctness, bugs, missed cases, broken invariants, acceptance criteria, design fit, simpler options and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only findings and touch
no VCS state. Resolve findings before proceeding. Done when every required draft PR exists and passes its gate and
together they meet this goal and the latest Decisions. Reporting and delivery follow as closing steps.

## Spec compliance

### Must honor

- R-STXSN, R-ZQNZD, R-R42A3, R-SMCM7, R-F64VS, R-4DGJ9 and R-765KA preserve product authority and confirmed exceptions.
- R-569FE, R-2J825, R-KJ5VF and R-0GZCQ guard against accidental activation and keep failures visible.
- R-1CA9Z, R-F8C4B, R-3G09N, R-J71VR, R-GTEKC and R-2JEE1 keep layers, focus moves and questions with their owners.
- R-9B0KF, R-2805S, R-SH3DN, R-DBKX9, R-X7RG1, R-KB711, R-6E7NY, R-X9JFN, R-6Z885, R-7W585 and R-D2GV0 preserve lifetime
  and dismissal.
- R-613A0, R-P1QYF, R-54J4H, R-WSGMQ, R-1AA63 and R-GF2M4 preserve card entry, Escape and handoff.
- R-8E0C9, R-V4P1S, R-DJG9G, R-895Y0, R-FZ5CF and R-MGT79 keep late moves from overriding newer input.
- R-1Q5TH, R-FSJA7, R-YNWCW, R-4PRNS, R-XBPQ5, R-35JH4, R-JTDP4, R-Z5KZB, R-PB8A8 and R-XNZ0F preserve confinement and
  warning placement.
- R-XY93X, R-BTVHC, R-70PPJ and R-JM7S7 keep destructive targets and confirming containers out of safe returns.
- R-0WP18, R-4F46F, R-KB8RG, R-930QX, R-0Q647 and R-CA47T preserve how each question takes and gives up focus.
- R-KR9GC, R-8GH0R, R-S0XCJ, R-C6Q1P, R-QTNR6, R-KE5VJ, R-Y35VV, R-M4H51, R-4XB1H and R-RQADB govern recovery, home and
  scrolling.
- R-YNKQ8, R-4PAGG, R-HHRNV, R-MC09V, R-7MSZ7, R-RDWSH, R-M8STH, R-JV4T2 and R-W310D preserve initial focus, traversal
  and prior exceptions.
- R-9K1CK, R-6V6DF, R-REG31, R-RPNXY, R-B6QNX, R-TJPYT, R-45WFZ, R-6DGH0, R-9GM3R, R-4VRJV, R-G9KB0, R-714H9, R-3R00D
  and R-RC5MA preserve press guards and menu activation.
- R-GYPW2, R-YC8V2, R-VMEW7, R-HJR7J, R-JGR7C and R-PT006 keep pending answers and late results with their attempt.
- R-G4PW5, R-V116B, R-PF3M9, R-CJBKS, R-PEB3G and R-3YG60 preserve host admission, origin and consent-save lifetime.
- R-34JY5, R-Q7TQ3, R-NM54E, R-Z0J91 and R-6D9A7 keep tunnel eligibility and consent unchanged.
- R-T2TN6, R-T7BJX, R-9CBSD, R-HSMRA and R-RQX27 require deterministic in-process checks of real behavior.

### Must change

In the implementation PR amend R-DK175 in `CONTRACT/keyboard-focus.md`. The summary currently ends “(exceptions in
detail: R-JV4T2, R-M8STH, R-W310D).” Replace that suffix with “(exceptions in detail: R-JV4T2, R-M8STH, R-W310D and
approval-card dialogs or warnings closing over confirmations or menus, R-EN4P4).” Current detail follows.

> Closing something the user opened returns focus to where it was before it opened, on every platform, including those
> where clicking the button that opened it did not move focus to the button. On macOS, closing a session row's menu
> opened with a click while typing in a terminal returns focus to that terminal. Where focus was before it opened and
> the button that opened it are the same control, focus returns there. Exceptions: closing Rename opened by its shortcut
> returns focus to the terminal even when another control held focus (R-JV4T2), Escape on a session-header confirmation
> returns focus to the terminal even when the header button held focus (R-M8STH, R-RDWSH; Cancel still follows this
> rule), and Keep editing or Escape on the Templates editor's unsaved-changes question moves focus to the Name field
> when focus was outside the editor before the question opened (R-W310D; when focus was inside the editor, it still
> follows this rule).

Keep that text and append the maintainer-confirmed addition verbatim. Record the 2026-12-27 confirmation, source and
reason under R-DK175 in `spec-lore/HISTORY.md`.

> When a dialog or warning opened from an approval card closes over a confirmation or menu, follow R-EN4P4 whether it
> opened by mouse or keyboard and whether it closed by dismissal, expiry or completion of a background save. Return to
> the prior control only if it is still available and safe. Otherwise prefer Cancel in a confirmation or a safe item in
> a menu. Never return to a destructive control.

The following internal edits under `crates/gui/farhelm-gui/src/` follow directly from that decision. Keep all other
cases.

- R-EN4P4 in `layers/CONTRACT.md`. After the prerequisite the summary and detail cover “a layer opened from a focused
  card control closes after that card has gone”. Keep this case. Append to both return passages “When a dialog or
  warning opened from a card closes over a confirmation or menu, follow the same safe order (including R-BTVHC for
  inline questions), even if the card remains or never held focus, however opened or closed (R-DK175).”
- R-60DWB in `focus/CONTRACT.md`. Replace the summary clause “closing returns focus to where it was before the layer
  opened, the button only if it held focus then.” with “closing follows R-DK175, including safe return from a card's
  dialog or warning over a confirmation or menu (R-EN4P4).” In detail replace “Closing returns focus to where it was
  before the layer opened (R-DK175): to the button if it held focus then, and otherwise to whatever held it, as on
  macOS, where a click leaves a button unfocused.” with “Subject to R-DK175's exceptions, closing returns focus to the
  button only if it held focus when the layer opened. A Mac click leaves a button unfocused. For a card's dialog or
  warning closing over a confirmation or menu use R-EN4P4.”
- R-RW94D in `focus/CONTRACT.md`. After “which holds until that layer closes.” in the summary add “Only a safe
  replacement qualifies on returns under R-EN4P4.” Replace “When the covering layer opened from a focused approval card
  and that card is gone, the named target can replace a missing control in the covered layer only if it is safe to focus
  (R-EN4P4).” with “On every return under R-EN4P4, including a card's dialog or warning closing over a confirmation or
  menu, the named target can replace a missing control only if safe to focus.”

### Concern checks

All six are negative. Focus stays local to the window. No helm or supervisor messages (R-3BX7G), host negotiation,
replay or snapshots (R-6D400), site or feedback traffic (R-RDJKN), persisted formats, defaults or restart behavior
(R-ZM4W8), session or conversation upgrade paths (R-QMPWJ), installer, updater, bundle or publication (R-C5698) change.
No compatibility fixture, CLI, agent terminal, harness or provider branch changes. No new connection, credential flow,
trust decision or destructive action. The approved change guards existing controls and leaves consent intact.

Run the fresh whole-stack spec review once at `plans/.agents/executing.md`, “Executing one plan”, step 11, from the step
6 base to tip across all shards. Follow `.agents/spec-compliance-review.md`, “Repeating a review”, for all corrections.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks. Block at step 10 for any unlisted rule change needing the maintainer unless Decisions cover it. Follow step 11's
wording review if applicable.

## Release note

No release note now; ask during the release.
