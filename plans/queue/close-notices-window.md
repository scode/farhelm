# Close the active Open-Source Notices window from the keyboard

## Settled request

- **Close the active Open-Source Notices window from the keyboard.** Handle Escape on Mac and Linux and Cmd+W on Mac in
  that window. Leave the main window's tabs and sessions alone and add no menu command. From plan
  `screen-readers-reach-controls`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/desktop/licenses.rs`, handle the existing Escape dismissal and Mac Cmd+W action on the
Notices window's own dispatch path before any main-window handler. Inspect `crates/gui/farhelm-gui/src/actions.rs` and
`crates/gui/farhelm-gui/src/desktop/menu.rs` for routing. Reuse the window's close path. Consume the action once,
including with focus on Linux chrome. Avoid app-wide bindings, changes to the Mac menu or forwarding a Delete. Keep
scroll focus, single-window activation and reopening after close.

Extend `crates/gui/farhelm-gui/src/desktop/tests.rs` with two windows. Exercise real key dispatch, focus changes,
repeats and unrecognized modifiers. Verify only active Notices closes, the app stays up, no session or shell tab changes
and no confirmation opens. Reopen and test the ordinary main-window routes with Notices still open. Linux gains no Cmd+W
binding.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/close-notices-window` record with `cargo xtask records path plan/close-notices-window`. Invoke `agent-resumeable`
with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all, reconcile the checkout,
open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's `notes/` per
`plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-close-notices-window-watchdog.json` in the
parent directory of the executing checkout, outside the record. Follow the skill's “Resource watchdog” instructions in
full, including verification, callbacks, fallback and shutdown. Reconcile prior handles, start your own observer before
the sampler and log handles and paths. Sample memory and disk every 60 seconds at default thresholds, covering checkout,
home, system temporary directory, status directory, private work area and any additional build or worktree filesystem.
Check before each launch and at boundaries. Pause launches on shortage or monitoring failure, reclaim only owned
resources or restore monitoring and require a passing check before resuming. Log unresolved blockers. Stop owned
monitors on close.

Use explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to weaker models or lower effort. Consider same-model, same-effort help for
bounded independent work in separate workspaces when useful. You own integration and PRs. Required reviews are exempt,
including the resume check, Blocked question and report cold reads, spec-compliance and user-facing text reviews in
`plans/AGENTS.md`, “Sub-agents this file requires”. Use `scode-harness-shellout` for unavailable native reviewer models.

Before a substantial departure or repeated repairs, get a fresh scope review at your model and effort. Supply the
request, decisions, outline, diff, proposed departure, why it is needed and the simpler alternative ruled out. Have the
reviewer identify excess scope and duplication, trace each substantial mechanism to a requirement, compare reuse, narrow
generalization and separate implementations including costs and contract differences, and propose the smallest coherent
design. Challenge planner assumptions, flag close calls and simplifications that would break requirements. Report
concrete alternatives or no issues to a private file without editing code or VCS state. Delegates leave unapproved
extensions undone and report checks and gaps. Drop needless machinery.

Never ask questions or offer more work in conversation. Decide routine forks and log consequential choices and
alternatives as DECISION. Continue independent work. For an uncovered scope change, weakened guarantee, omission or
required decision, follow step 10 to block. A review or log cannot grant approval. Put things to know and possible
follow-ups in the report.

## Delivery

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/close-notices-window/<nn>-<short-name>` bookmarks. Restructure the
owning PR, including resumed work, for corrections. Check the claim and push records before each bookmark push per
step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs pages and screenshot
specs alone.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Route actual paths before
edits and check the resulting specs. Remove the covered `TODO.md` entry in the last code PR. In the fixing PR remove any
open `review_feedback_queue/` item explicitly fixed, narrowing partial items to outstanding cases under its AGENTS.md.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the checkout
root, range or bookmark, goal, private findings path and, for tests, the full test-authoring checklist verbatim. Check
correctness against acceptance criteria, missed cases and invariants, design fit, simpler options and idiomatic code.
Report most severe first with file, quoted code, problem and smallest fix. Change nothing else, including VCS state.
Resolve findings before moving on.

Done when all PRs exist as open drafts, pass their gates and together satisfy the goal and latest `## Decisions`, if
any. Decisions override conflicting plan text. Report delivery is the executor's closing step.

## Spec compliance

### Must honor

- R-6SWP4 and R-C6Q1P preserve Linux access, notice contents and initial keyboard scrolling.
- R-X3S14, R-QZBPF and R-453WA preserve all main-window shortcut, modal and shell confirmation behavior.
- R-6VHWT preserves dictation priority.

- R-8DCBW keeps Linux title controls usable and Close local.
- R-WTHDF and R-973H7 preserve bundled notices.
- R-SSWX3 retains the terminal shortcut, repeat and composition guards.
- R-XEHXG and R-M0DN7 preserve main-tab, busy, unseen and unavailable cases.
- R-KJ5VF and R-BKMZE keep equivalent ways of closing the same window on one action.
- R-VWZ6A and R-9ZHBH keep declarations and interception in actions.
- R-ZTWH0 and R-X7RG1 preserve capture and Escape precedence.
- R-6VHWT and R-2P4J5 keep dictation's existing priority and window ownership.
- R-17VXP, R-R94TA and R-QG05J preserve once-per-press dispatch and consumption.
- R-TJPYT, R-Y35VV and R-R3P45 keep held repeats out of the next terminal and preserve fresh terminal input.
- R-REG31, R-B6QNX and R-6V6DF keep the existing guard boundaries.
- R-WDPFA and R-X3YRT count input before dispatch.
- R-C6Q1P, R-TQE7R and R-J71VR keep drawn Notices text as the coordinator's home.
- R-W4PPP, R-A06TZ, R-KNSJK and R-N004A keep the scroll stop and keyboard scrolling.
- R-1CA9Z, R-F8C4B and R-S2A5M preserve existing foundation ownership and menu installation order.
- R-T2TN6, R-9CBSD, R-8GH0R, R-T7BJX, R-RQX27 and R-HSMRA require representative activated windows and settled frames in
  deterministic tests.

- R-ZQNZD — Apply the keyboard focus rules to this window.
- R-1AA63 — Only the user initiates the focus change.
- R-DK175 — Preserve the main window's prior focus on return.
- R-Q56DY — The window keeps its own scroll focus handle.
- R-PQ114 — Keep the focus-stop semantics of the region.
- R-2ZY9Q — Preserve the scroll keys, region role, ring and Mac Tab reach.
- R-8E0C9 — Count fresh key presses as moving on.
- R-08A13 — Respect capture consumption and cancellation.
- R-7H6BW — Use the recorded held flag if a binding handler needs it.
- R-2805S — Leave the other window's dialogs and confirmations alone.
- R-2J825 — No unintended command during a focus race.
- R-XBPQ5 — Preserve focus inside any main-window dialog.
- R-VDCN9 — Preserve the session shortcuts' composition checks.

### Must change

In the same PR update `CONTRACT/desktop-chrome-and-ui.md` directly from the settled request.

- R-NHE74 currently ends its detail with “Choosing the item again brings that window forward rather than opening a
  second one, and closing it leaves the app running.” Keep that and append to summary and detail “With Open-Source
  Notices active, Escape on Mac and Linux and Cmd+W on Mac close only that window. The main window's tabs and sessions
  stay open.”
- R-W8J6F currently says “The Mac app's Window menu has no Close Window item; the window close button and Cmd+Q still
  close the app.” Replace with “The Mac app's Window menu has no Close Window item. The main window's close button and
  Cmd+Q still close the app.” Replace “Leaving the item out leaves Cmd+W to the session (Delete, or closing the shown
  shell tab, R-X3S14).” with “In the main window Cmd+W stays with the session (R-X3S14). In Open-Source Notices it
  closes that window (R-NHE74).” Keep the dictation exception.

### Concern checks

This changes desktop interaction only. No taught CLI or agent terminal output changes. This closes a read-only window
and leaves destructive consent untouched.

R-3BX7G and R-6D400 are no because wire formats, host negotiation, replay and fixtures stay unchanged. R-ZM4W8 and
R-QMPWJ are no because nothing persisted, read across restarts or required by older sessions changes. R-RDJKN and
R-C5698 are no because release sites, feedback, bundle and install or update layouts stay unchanged. No new connection,
credential flow, trust choice, destructive action or per-harness or provider branch.

Run the whole-stack spec review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted change needing
maintainer approval unless a decision covers it. Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks. Follow step 11 for the final wording review where applicable.

## Release note

No release note now; ask during the release.
