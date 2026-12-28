# Keep the window title bar usable over dialogs

## Settled request

- **Keep the window title bar usable over dialogs.** Allow Linux dragging, double-click, Minimize, Maximize and Close
  and Mac dragging. Keep app controls underneath inert. Title-bar input must leave quick switcher and shortcut popups
  open. Resolve open-dialog-freezes-window-bar.md. From plan `rules-hosts-and-app`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/layers.rs`, use the existing Linux bar height and content area to keep the drawn window
bar reachable above ordinary and raised veils. Avoid subtracting its height twice. Preserve placement, native
decorations, fullscreen behavior, approval ordering and the existing commands in `desktop/linux_title_bar.rs`. Close
still closes its own window through normal handling. Correct comments promising an inert bar.

On Mac reuse `desktop/title_band.rs` row geometry, exclusions, activation handling and gesture decisions. A veil can
hide hover hitboxes. Recognize exposed band background under it without cutting a hole through to tabs, buttons, text or
resize handles. Leave actual dialog and card hits above it alone. Preserve background zoom, same-row double-click and
activation drag. Window gestures consume their own presses without changing keyboard focus or dismissing a popup. Keep
modal Tab confinement and ordinary backdrop behavior. Apply the four edits below in this PR.

Test a normal dialog, quick switcher and Keyboard shortcuts through real layer dispatch. Inject the Linux drawn bar and
its height together where test decorations would hide it. Check drag, double-click maximize and restore, each window
command, Mac empty background versus excluded controls, focus, inert page, usable approvals and a subsequent genuine
backdrop press. Move any backdrop test pressing the Mac band in `shortcuts/tests.rs` to exposed page space. Close
`review_feedback_queue/open-dialog-freezes-window-bar.md` here.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/keep-modal-window-controls` with `cargo xtask records path plan/keep-modal-window-controls` and invoke
`agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and
reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`.
Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-keep-modal-window-controls-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at five seconds.
Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background fallback for
unavailable or failed delivery). Sample every 60 seconds at default thresholds. Watch checkout, home, system temporary
directory, status directory, session scratch and additional worktree or build filesystems. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before every launch and at boundaries. Pause launches on
shortages or failed monitoring until recovered and checked, reclaiming only owned resources. Log persistent blockers.
Stop owned monitors at close.

No-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider bounded same-model, same-effort
help if faster at equal quality, using separate workspaces for writers. Integrate their work yourself. Delegates leave
new mechanisms outside the outline unbuilt and report dependencies, checks and unfinished work. Reviews retain their
required models. Exempt the resume check, question and report cold reads, spec-compliance and applicable user-facing
text reviews under `plans/AGENTS.md`, "Sub-agents this file requires". Use native agents or `scode-harness-shellout`
when the required model is unavailable natively.

### Scope reassessment

Before a substantial departure or another round of repeated repairs, have a fresh reader at your own model and effort
reassess necessity. Reuse a suitable checkpoint. Supply the request, decisions, constraints, existing paths, outline,
diff, proposed departure, why it is needed and simpler alternative ruled out. Give this charter.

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

Never ask the maintainer in conversation, even to offer extra work. Decide routine forks, including in-scope reuse
choices after reassessment, and log consequential choices and alternatives as DECISION. Drop needless machinery. For
scope expansion, weaker guarantees or omitted requirements without a settled fallback, continue independent work and
block under step 10. Neither review nor logging grants permission. Apply later scope reductions to code and checks. Put
caveats and follow-ups in the report.

### Draft PR and review

Aim for one small PR. Own a linear `jjstack` stack on `main@origin` or resume only this plan's open PRs per step 6. Stay
on that base through delivery. Use `plan/keep-modal-window-controls/<nn>-<short-name>`. Restructure even earlier runs'
PRs to fold corrections into their owners. Verify the claim with `queue status` and push records before every bookmark
push per step 9. Keep PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Supply
`.agents/test-authoring.md` verbatim to the reviewer for test changes. Leave `plans/`, `website/src/content/docs/` and
`scripts/docs-shots/` alone. Use the queue script for state. Remove the covered `TODO.md` entry in the last code PR. For
any open feedback item fixed, follow `review_feedback_queue/AGENTS.md` and remove its file and index entry in the fixing
PR.

Require one fresh-context **Opus high** review per PR before finishing it. Give the reviewer no author conversation.
Supply the executing checkout root, range or bookmark, goal and a private findings file. Review for correctness, bugs,
unhandled cases, broken invariants, acceptance criteria, design fit, simpler solutions and idiomatic code. Write
findings only to that file, most severe first, with file, quoted code, problem and smallest fix. Change no source or VCS
state. Resolve findings before moving on.

Done when every PR exists as an open draft, passes its gate and together they meet the goal and latest `## Decisions`,
which override conflicting instructions here. Delivery and close follow under steps 11–12.

## Spec compliance

### Must honor

- R-N25GD, R-656ZK, R-ZF97Y and R-RXA7R preserve band exclusions, platform scope and activation handling.
- R-1Q5TH, R-KR9GC, R-FSJA7 and R-XBPQ5 keep page controls inert and focus confined.
- R-9VHNH, R-GZTRS, R-JTDP4 and R-EN4P4 preserve layering and independent approval controls.
- R-DBKX9 and R-KB711 keep dismissal hooks. R-RQX27 keeps platform tests representative.
- R-TWR1P, R-SJJ3S, R-M3ANW, R-A373P, R-NHE74 and R-6SWP4 keep dimensions, native controls and independent notices
  close.
- R-NJES0, R-CEG08, R-4J7VJ, R-7WYCK and R-RKT1Z retain accessibility, activation and help.
- R-QZBPF, R-J71VR, R-8GH0R, R-ZQNZD, R-GTEKC and R-K8WN2 keep modal focus ownership.
- R-8E0C9, R-QA2VK, R-MJM9P, R-D37B0 and R-P7CB7 preserve ordinary press accounting and activation exceptions.
- R-V4P1S, R-1AA63, R-895Y0, R-53Q3V, R-HJR7J and R-51X61 preserve checks for a subsequent user action.
- R-2805S, R-DK175, R-X7RG1, R-RPNXY, R-REG31 and R-2F5EB preserve focus return, Escape and template-only switcher
  behavior.
- R-3G09N, R-MRDFC, R-D2GV0 and R-GN61V preserve layer ownership and placement.
- R-YNWCW, R-8JN3P, R-YXHDK, R-PCB77, R-Z5KZB, R-PB8A8 and R-4PRNS preserve hit testing and warning order.
- R-P1QYF, R-54J4H, R-613A0 and R-R42A3 preserve card focus and its existing limits.
- R-KJ5VF, R-6V6DF, R-2J825 and R-45WFZ guard against unintended actions.
- R-S1EJY, R-APRGK and R-WSGMQ keep geometry, press handling and approval behavior.
- R-G9KB0, R-YT23K and R-6DGH0 keep activation tied to the displayed target.
- R-W8J6F, R-WP6AH and R-KJ9BA keep normal window close and quit handling.
- R-9CBSD and R-T7BJX preserve focus and platform test coverage.

### Must change

The TODO settles the open question directly. In `CONTRACT/desktop-chrome-and-ui.md` make the following replacements,
keeping the rest intact.

**R-8DCBW** current summary ending

> and without a click or drag taking keyboard focus (in detail).

Proposed

> and without a click or drag taking keyboard focus. These pointer actions still work during dialogs and do not dismiss
> them.

Current detail

> A click on a button and a drag leave keyboard focus where it was, though Tab still reaches the buttons. The main
> window's bar does nothing while a dialog is open in it.

Proposed

> A click on a button and a drag leave keyboard focus where it was. Tab reaches the buttons outside a focus trap. While
> a dialog is open, the bar still takes pointer input without dismissing the dialog or taking focus out of it. Close
> still closes its own window.

Remove the resolved text “open-question: whether the bar should keep working while a dialog is open. The sentence about
dialogs says what the app does today.”

**R-3Q5QY** current

> Escape, Close (×) or a click outside closes the quick switcher and restores the previous focus.

Proposed

> Escape, Close (×) or a click on the backdrop closes the quick switcher and restores the previous focus. Title-bar
> input leaves the switcher open.

**R-N66ZJ** current

> Escape, Close or a click outside closes Keyboard shortcuts and restores the opener's focus (such as the terminal or ?
> button).

Proposed

> Escape, Close or a click on the backdrop closes Keyboard shortcuts and restores the opener's focus (such as the
> terminal or ? button). Title-bar input leaves Keyboard shortcuts open.

**R-H223C** in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`. Current summary

> Only a dialog that asks for it closes on a press its veil takes.

Proposed

> Only dialogs that opt in dismiss on a backdrop press, through Escape’s dismissal hook. Window title-bar input never
> counts as a backdrop press.

Current detail opening

> A dialog that asks for it (the quick switcher) also closes on a press its veil takes, through Escape's path, so the
> same dismissal hook decides.

Proposed

> A dialog that asks for it (the quick switcher or Keyboard shortcuts) also closes on a press its veil takes, through
> Escape's path, so the same dismissal hook decides. The veil never treats window title-bar input as a backdrop press.

### Concern checks

R-ZM4W8 is no. No persisted format, default, snapshot, field meaning or restart behavior changes. R-3BX7G and R-6D400
are no. No component wire, stored launch or running host handoff changes. R-QMPWJ is no. Existing sessions and resumed
conversations need nothing new after upgrade. R-RDJKN and R-C5698 are no. Release site, feedback endpoint, installer,
updater and Mac bundle stay unchanged. No agent CLI or terminal output changes, new connections, credentials, trust
decisions, destructive actions or harness or provider branches.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, "Executing one plan", step 11, from
the step-6 base to tip. Apply `.agents/spec-compliance-review.md`, "Repeating a review", to all subsequent edits.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks. An unlisted rule change needing the maintainer without a covering decision blocks at step 10. Follow step 11 for
any final wording review.

## Release note

No release note now; ask during the release.
