# Keep input-method text inside the active dialog, question or menu

## Settled request

- **Keep input-method text inside the active dialog, question or menu.** Reject accessibility focus requests targeting
  the page behind the active layer before keyboard focus changes. Close the momentary escape on a Linux click of the
  menu opener. Preserve independent approval controls. From plan `screen-readers-reach-controls`.

## Implementation and acceptance

Reuse the live `layers::focus_allowed_on` policy at both entry points. In `vendor/gpui/src/window.rs` let the Farhelm
coordinator guard AccessKit Focus for its window after resolving the target and before `self.focus` changes keyboard
focus, pending keys or composition. Keep the default unrestricted elsewhere. Leave accessibility Click hit testing
alone. A blanket veto on every focus move could prevent a layer taking focus before its first frame. Follow
`vendor/README.md` for the GPUI patch, markers and documentation. Add R-KR9GC to `implements_rules` in
`vendor/CONTRACT.md` alongside R-1Q5TH so the GPUI guard also sees the standalone menu requirement.

Add R-TB8SP to `implements_rules` in `crates/gui/farhelm-gui/src/focus/CONTRACT.md`. The coordinator controls hover and
focus return in session header split menus. Check that editing `focus.rs` alone routes this rule and editing the
vendored window alone routes R-KR9GC.

In `crates/gui/farhelm-gui/src/focus.rs`, keep default prevention in `track_as` and check the destination after
capture-phase dismissal before either button or ancestor takes focus. A Linux press on the opener must leave focus
inside the still-open menu or question through release. Preserve toggle behavior, ordinary presses after dismissal, Mac
conventions, legitimate card focus and safe return. Keep stray-focus recovery and interceptor priority for actual
escapes. Preserve same-turn protection against unintended activation. Apply the R-XBPQ5 edit below with this fix and
update stale comments.

Extend the existing GPUI accessibility test dispatch to exercise real Focus. Assert immediately before redraw or repair,
and between Linux down and release. With a covered editor behind each trapping layer, verify both keyless commit and
text from an input-method-consumed key never reach it. Check the active editor still receives legitimate text, parent
menus and higher layers work, approval controls remain independent where allowed, disappearing cards recover safely, and
page focus works after closing. Keep the forced-stray recovery and immediate Enter tests separate from real rejected
Focus requests. Exercise the latter before repair too.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/contain-modal-input-focus` with `cargo xtask records path plan/contain-modal-input-focus` and invoke
`agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and
reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`.
Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-contain-modal-input-focus-watchdog.json` in the parent directory of the executing checkout, outside the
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
on that base through delivery. Use `plan/contain-modal-input-focus/<nn>-<short-name>`. Restructure even earlier runs'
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

- R-1Q5TH, R-KR9GC and R-714H9 preserve modal boundaries and parent menus.
- R-J71VR, R-GTEKC, R-60DWB, R-WRNKE and R-GWYZ0 preserve coordinated platform press handling.
- R-8GH0R, R-DYCFS and R-2J825 keep focus and command dispatch safe.
- R-EN4P4, R-WSGMQ, R-54J4H, R-JTDP4 and R-PB8A8 preserve card exceptions and tunnel warning limits.
- R-GMSQZ governs the vendored GPUI change.
- R-K8WN2, R-PCB77, R-TB8SP and R-EC8PY keep platform input accounting, dismissal and split menu focus return.
- R-Y35VV, R-S0XCJ and R-QTNR6 preserve terminal keys and home focus.
- R-1AA63, R-6DGH0 and R-YT23K preserve focus boundaries, approval pauses and activation guards.
- R-6VHWT, R-2P4J5, R-X3YRT and R-WDPFA keep dictation, repeat and composition handling.
- R-QA2VK, R-MJM9P, R-R9P8N and R-7W585 preserve press accounting, help clearing, recovery and automatic dismissal.
- R-G645K, R-ARD2Y and R-N5DRS keep callback, draw and dependency constraints.
- R-765KA keeps summaries conservative about exceptions. R-GF2M4 limits unsolicited focus changes.
- R-3YG60 and R-53Q3V preserve shared approval guards and the effect of presses during a pending answer.
- R-47XMQ, R-6A4K7 and R-1A872 retain dependency upgrade, prepaint and listener rules.
- R-C6Q1P, R-4XB1H, R-57V6P, R-V4D20 and R-895Y0 keep resting focus, reveal and late moves unchanged.
- R-M4H51, R-3R00D and R-MC09V preserve frame timing, visible highlights and platform Tab behavior.
- R-3G09N, R-9B0KF, R-PQ8Y1, R-0FVHQ and R-Z5KZB preserve layer ownership, lifetime and submenu replacement.
- R-0WP18, R-M8STH, R-YNKQ8 and R-4PAGG preserve question presentation, return and initial button choice.
- R-Z7T07 and R-5NHH8 retain keyboard navigation and protection against early input.
- R-N1BTB, R-SDZ3R and R-HW2AY retain the distinction between trapping and nontrapping layers.
- R-1CA9Z, R-F8C4B, R-QCGPR and R-ED8A6 keep focus changes coordinated.
- R-TJPYT, R-B6QNX and R-G9KB0 preserve interception and accessibility Click behavior.
- R-T2TN6, R-T7BJX, R-9CBSD and R-RQX27 govern the in-process tests.
- R-ZQNZD, R-R42A3, R-FSJA7, R-9GM3R and R-G9FHQ keep trap scope and menu key order.
- R-9K1CK, R-JM7S7, R-REG31, R-RPNXY, R-DK175 and R-2805S keep fresh activation, dismissal and return guards.
- R-6V6DF, R-RXA7R, R-8E0C9 and R-GRAV1 retain platform and text-input behavior.
- R-613A0, R-YNWCW, R-P1QYF, R-4PRNS, R-XY93X and R-BTVHC preserve card access and recovery.
- R-FZ5CF, R-RW94D, R-ZTWH0, R-52JBW, R-TWPXK and R-9ZHBH retain first-frame handling, interception and composition.
- R-X7RG1, R-KB711, R-H223C, R-6Z885, R-RWZ0K, R-X9JFN, R-D2GV0, R-56JNK, R-4F46F and R-GQ2XD keep the existing
  distinctions between layers.
- R-RC5MA, R-45WFZ, R-TS3VJ and R-CEG08 preserve guards on activation.
- R-STXSN, R-QDBET, R-5HAG9, R-WT484, R-KJ5VF and R-569FE retain product precedence, Rust source constraints and
  consistent controls.

### Must change

The TODO directly closes both input-method gaps in R-XBPQ5 in `crates/gui/farhelm-gui/src/focus/CONTRACT.md`. Preserve
all other clauses and enforcement. Add references to the new regression tests.

Current summary

> While a layer that keeps Tab inside it is open (a dialog, a menu with its submenus, or a question over the page),
> focus moves only inside the topmost one, into a layer opened above it or onto an approval card, and a screen reader's
> request for anything else is undone (gaps in detail); a move between parts of one control starts from the part holding
> focus.

Proposed

> While a layer keeps Tab inside it (a dialog, a menu with its submenus, or a question over the page), focus stays in
> the topmost such layer, a layer above it or the approval region (R-8GH0R). Reject outside screen-reader focus requests
> and opener focus moves before focus changes, including during composition. Recover actual stray focus after the next
> frame or on the first earlier intercepted key press, consuming that key unless armed capture or dictation cancellation
> takes it. Return to the control that had focus. If it is gone, follow R-KR9GC for a layer or R-EN4P4 for a card. A
> move between parts of one control starts from the part holding focus.

Current detail

> A screen reader can ask to focus any control without going through the coordinator. While a layer that keeps Tab
> inside it is open, a request for something outside the topmost such layer, the layers opened above it and the approval
> cards is undone after the next frame, or at the next key press if that comes first.

Proposed

> While a layer that keeps Tab inside it is open, reject a screen reader's focus request outside the topmost such layer,
> the layers opened above it and the approval region (R-8GH0R) before keyboard focus changes. If focus nevertheless
> strays, undo that move after the next frame, or at the next intercepted key press if that comes first.

In the following sentence replace “so it never runs what the request landed on (R-2J825)” with “so it never activates
the stray target (R-2J825)”.

Current detail ending

> The same undo applies to a press on the control an open menu or question hangs from, which leaves the layer open and,
> on Linux, focuses that control. Accepted gap: text an input method commits without a key press before then can still
> go to the control the request named. Known gap, not accepted: so can the text of a key that an input method takes,
> because such a key does not bring focus back.

Proposed

> A press on the opener of a menu or question that stays open must not move focus outside the allowed controls, even
> momentarily on Linux. Neither that press nor a rejected accessibility request can send text to a covered control,
> whether the input method commits without a key press or consumes a key.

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
