# Offer Up only when it can recall the returned message

## Settled request

- **Offer Up only when it can recall the returned message.** When a waiting permission over an empty editor or the slash
  menu owns Up, say the message is in history. Restore the key hint when available. Include a single disconnected unsent
  prompt whose text remains in history. From plan `returned-prompt-missing-file-row`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/direct_agent/view.rs` derive the hint at draw time. Use the existing outbox pass in
`recovery_note`, including history and counted returns. Exclude the editor lead itself. Preserve the current eligibility
test for what actually entered history. Do not rebuild history per frame or infer membership from displayed quotes.

Share the relevant predicates with vertical navigation. Check the shown slash menu, including the no-room case, and a
waiting permission over an empty editor outside a walk. Whitespace and finished chips count as draft content. An upload
alone does not. Avoid relying on a previous frame's readiness flag. Carry the result through quoted and counted
variants, including `before_quote` and `came_back_text`. Remove the lone cut-off suppression. Name history when the key
is unavailable and describe browsing without promising a one-press jump. Preserve delivery uncertainty, separate file
reminders, closed and form states, accessible names and clamping. Leave key dispatch and attachment storage unchanged.

In the chat harness inspect the same note and press Up across menu open and close, permission arrival and resolution,
draft changes, an open form and a closed run. Cover a single disconnected unsent text return, grouped and count-only
returns and a message with no recallable content. Verify restoration without another return.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/accurate-recall-hints` with
`cargo xtask records path plan/accurate-recall-hints`. Invoke `agent-resumeable` on the absolute path of its `log.md`.
Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs, and resume
after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-accurate-recall-hints-watchdog.json` in the executing checkout's parent directory, outside the record.
Reconcile old handles and prove alert, death and stale detection on disposable five-second runs each session. Arm
observer before sampler using the harness mechanism, or log the prescribed background fallback. Sample every 60 seconds
at default thresholds across checkout, home, system temporary directory, status directory, session workspace and any
additional build or worktree filesystems. Log handles, paths and delivery method and carry them through handoffs. Check
before each launch and at boundaries. Pause launches on shortages or failed monitoring until restored and checked,
reclaim only owned resources, log unresolved blockers and stop owned monitors at close.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider same-model, same-effort help when
useful, isolating concurrent writers in separate workspaces. Own integration and all PRs. Use native agents or
`scode-harness-shellout` when needed. The specified PR gate and `plans/AGENTS.md`, “Sub-agents this file requires”
(resume check, blocked-question and report cold reads, spec compliance and applicable final wording review) retain their
prescribed assignments.

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/accurate-recall-hints/<nn>-<short-name>`. Restructure the owning
PR for corrections, including earlier runs. Verify the claim with `queue status` and push records before every bookmark
push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs and
screenshot specs alone. In the last code PR remove the covered `TODO.md` entry. Remove any open `review_feedback_queue/`
item explicitly fixed in the PR fixing it, following its instructions.

Apply `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Run the focused regressions
and applicable structural checks. Before finishing each PR commission one fresh-context **Opus high** review with no
author conversation. Supply the actual root, bookmark or range, request, acceptance criteria, named findings file and,
for tests, `.agents/test-authoring.md` verbatim. Require a read-only review for correctness, omissions, broken
invariants, design fit, simpler alternatives and idiomatic code. Write only findings, most severe first with file,
quoted code, problem and smallest fix. Touch no VCS state. Resolve findings before proceeding.

Before a substantial departure or another round of repeated repairs, get a fresh review at your own model and effort.
Supply the request, decisions, outline, diff, proposed departure, need and rejected simpler option. Use this charter,
also bounding any delegates to the agreed outline.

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

Log consequential decisions and alternatives as DECISION. Drop unnecessary machinery. Never ask questions or offer
extras in conversation. Decide routine forks within scope. For a new mechanism outside scope, weakened guarantee,
omitted requirement or missing authorization, leave dependent work undone, report the dependency and checks at handoff,
finish independent work and block per step 10 unless a settled fallback covers it. Put caveats and possible follow-ups
in the report. Done means all required PRs are open drafts, gated, jointly satisfy the goal and meet the latest
Decisions. Delivery and close follow under steps 11 and 12.

## Spec compliance

### Must honor

- R-ATSYP keeps delivery, queue and take-back semantics.
- R-F8PMQ keeps history membership, order, deduplication and the set-aside draft.
- R-1S9PD keeps placement and file reminders distinct from arrow ownership.
- R-CZFGC preserves parking for outstanding returns.
- R-0HQSX keeps closed drafts copyable.
- R-P2FZ3 keeps the warnings below a request or form.
- R-F20D9 keeps the request readable beside the warnings.
- R-N40W8 preserves the empty editor definition and permission guard.
- R-K1HWE preserves fresh presses, repeats, composition and covered states.
- R-QHC43 keeps menu navigation.
- R-51AQN preserves the no-room exception.
- R-YC4WY keeps the open form's arrows.
- R-Y35VV preserves key priority in the editor.
- R-RBT5F leaves typing, caret and focus alone.
- R-R6TZG exposes the full warning.
- R-67S0N keeps host sentences for notes.
- R-3K9DF separates displayed and recalled text.
- R-TVR0D escapes host notices and names.
- R-07RYQ keeps hidden characters visible.
- R-0GZCQ keeps failures actionable.
- R-T2TN6 keeps the behavior testable without a human.
- R-T7BJX queries after rendering the frame.
- R-VE9DD uses real text for layout-dependent checks.

### Must change

In the fix PR apply this wording directly from the settled request. In
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` R-A70GF replace summary “Hide the Up hint while a form replaces
the editor and restore it when the editor returns.” and detail “Hide the Up hint while the form replaces the editor
(R-YC4WY) and restore it when the editor returns.” with “Offer Up for recallable returns in history, even for one unsent
message after a disconnect. While a slash menu takes the arrows or a permission request waits over an empty editor, name
history without Up. Hide Up while a form replaces the editor (R-YC4WY). Restore the hint when available.”

### Concern checks

R-3BX7G and R-6D400 are negative. Neither supervisor nor host wire changes. R-ZM4W8 and R-QMPWJ are negative. No stored
format, field meaning, default, snapshot, restart guarantee or live session upgrade requirement changes. R-RDJKN and
R-C5698 are negative. Release site, web, installer, updater and Mac bundle stay untouched. No agent CLI or terminal
contract changes. No new connections, credentials, trust decisions, destructive actions or harness or provider branches.

At step 11 of `plans/.agents/executing.md`, “Executing one plan”, run one spec-compliance review of the whole stack from
the step 6 base to tip. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Block on any unlisted rule
change needing the maintainer without a covering decision. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

## Release note

No release note now; ask during the release.
