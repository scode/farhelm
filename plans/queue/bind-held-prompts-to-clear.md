# Keep messages held during /clear out of later conversations

## Settled request

- **Keep messages held during /clear out of later conversations.** A reconnect after another window cleared again must
  return the message with an explanation. Identify the opening clear across reconnects or require exactly one advance in
  the same run and return on uncertainty. Coordinate with direct-agent-codex. From plan `keep-typed-messages`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/direct_agent/outbox.rs` use the existing run and conversation at the time of the hold.
Compare before replacing that baseline. A higher number alone cannot tell one clear from two. Promote Held to Ready only
for the checked successor in the same known run with no other clear pending. Stay Held on the original number only while
the same clear waits. Return on uncertainty, overflow, refusal, closure, another clear or a skipped target. Recheck
Ready against its exact target until live and non-inert. Send in order once, even during setup.

Use the existing hand-back and aggregate note in `view.rs`. Explain why the message stayed unsent even if another draft
occupies the editor or only a count fits. Preserve recovery of files, recordings and literal messages. Keep reconnect
action notices separate. Check the supervisor's counter in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` and
coordinate with `direct-agent-codex` over the shared counter and held prompts. This uses the existing contract and needs
no Codex-specific work or ordering.

Extend `tests/clear_hold.rs` under the GUI module. Disconnect at N with two held prompts and first reattach at N+2 after
another window clears. Assert no dispatch even on subsequent live frames, an explanation and recovery exactly once.
Contrast N+1, N still clearing, changed or unknown run, refusal, and an intervening clear while Ready behind the veil.
Include an occupied editor and attachments.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/bind-held-prompts-to-clear` record with `cargo xtask records path plan/bind-held-prompts-to-clear` and invoke
`agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile with
the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-bind-held-prompts-to-clear-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop any surviving sampler for this plan before starting your own. Verify alert, exit and stale
delivery with throwaway five-second runs. Arm observer before sampler using the skill's harness procedure or logged
background fallback. Sample every 60 seconds at default thresholds, covering checkout, home, system temporary directory,
status directory, session workspace for temporary files and any new worktree or build filesystem. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before launches, on resume and at boundaries. Pause
launches on shortages or monitoring failure until corrected and checked, log unresolved blockers and stop owned monitors
at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation or investigation to a weaker model or lower effort. Consider
bounded same-model, same-effort parallel work in isolated checkouts when useful. Integrate it yourself. The resume
check, cold reads of a block and report, spec-compliance review and final user-facing text review in `plans/AGENTS.md`,
“Sub-agents this file requires”, are exempt and keep their prescribed settings. Use `scode-harness-shellout` for
required models unavailable natively.

### Scope and decisions

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your own model and
effort. Reuse an appropriate checkpoint. Give the reviewer the request, decisions, outline, constraints, relevant paths,
diff, proposed departure, why it's needed, simpler option ruled out and a private findings file. Use this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and gaps. Remove unnecessary machinery.
Log consequential choices and alternatives as DECISION. Never ask in conversation, even for optional work. Decide
routine forks within scope. For an uncovered approval, expanded scope, weaker guarantee or omitted requirement, finish
independent work and block under step 10. A review or log entry grants no authority. Apply any later scope reduction to
code and checks. Put useful context and possible follow-ups in the report.

### Draft PRs and review

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base or this plan's own resumed stack.
Never build on another plan or rebase mid-run or before delivery. Use
`plan/bind-held-prompts-to-clear/<nn>-<short-name>`. Restructure the owning PR, including earlier runs, instead of
stacking corrections. Apply step 9 before each push. Never mark ready or merge. Only the queue script changes plan
state. Leave `plans/`, docs pages and screenshot specs untouched.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including targeted
regression checks and a final assessment of the combined diff. Remove the covered `TODO.md` entry in the last code PR.
Remove any open `review_feedback_queue/` item explicitly fixed in its fixing PR following that queue's rules.

Before finishing each PR require one fresh-context **Opus high** reviewer, with no author conversation. Supply checkout
root, range or bookmark, acceptance criteria, a private findings filename and the full test checklist for test changes.
Review general correctness, bugs, missed cases, invariants, goal compliance, design fit, simpler alternatives and
language idioms. Write findings only to that file, most severe first, with path, quoted code, defect and smallest fix.
Change nothing else, including VCS state. Address findings before moving on.

Done means the open draft stack passes every PR gate and meets the acceptance criteria and latest `## Decisions`, which
control on conflict. Finish reviews and deliver the report under step 11, then close under step 12.

## Spec compliance

Run `scripts/spec-for` on the actual paths and affected parts before editing. Check history, routing, consumers and
enforcement, and run `python3 -B scripts/spec-for check`. Apply every listed edit with the code it governs, keeping
summaries and details consistent. These routine changes follow directly from the settled request. No separate approval
is implied.

### Must honor

- R-ATSYP, R-PXT0D, R-QHC43 — Hold only for the intended clear, preserve its refusal behavior and never retry a prompt.
- R-48NJ4, R-ACCKR, R-QEZRK — Wait for complete catch-up and preserve ID-based settlement of prompts actually sent.
- R-F20D9, R-F8PMQ, R-Q6JN1, R-51AQN — Keep recovery, history and attachment rules including literal slash text.
- R-BWGME, R-6A50T, R-ZE9PQ, R-05KGH, R-0STE1, R-0HQSX — Count successful openings, distinguish named setup, and respect
  checkpoint and closure boundaries.
- R-HCKBW, R-GTBE3, R-4DZA6, R-MG4R6, R-119V8, R-BHMV9, R-48XTJ — Preserve attachment fencing, command shape, refusals
  and shared harness behavior.
- R-CZFGC, R-DBDAA, R-WHJ9X, R-P2FZ3, R-RBT5F — Keep pending rows, local take-back, inert and draft guards and warning
  placement.
- R-1S9PD, R-04EA0, R-MQKCY, R-MQ6EB, R-7KWMV, R-PRYFD, R-27FD6 — Respect chip restoration, recording identity, voice
  guards and queue and file limits.
- R-0GZCQ, R-R6TZG, R-B37QE, R-KJ5VF, R-67S0N, R-3K9DF, R-TVR0D, R-07RYQ, R-P8XKC — Give accessible, escaped reasons per
  session and retain literal messages.
- R-HTCR3, R-KD04V, R-PFA82, R-GQR9N, R-J76YW, R-30C28, R-XBJDM, R-B403W — Keep existing reconnect policy. A full UI
  reset still loses unsaved copies.
- R-T2TN6, R-N05K3, R-HSMRA, R-T7BJX — Use seeded headless tests, ordered channels and presented frames.

### Must change

In `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, edit R-A70GF.

- Current summary clause “During a `/clear`, hold prompts for the new conversation.” Replace with “During a `/clear`,
  hold prompts for the next conversation only. Require exactly one advance in the same known run and explain a skipped
  conversation when giving them back.”
- Current detail “A snapshot with a higher conversation number in the same run identifies the new conversation.” Replace
  with “Only a snapshot with exactly one advance in the same known run identifies the new conversation. If the number
  skips ahead, give the prompts back as unsent and explain that the conversation changed again.”

### Concern checks

R-3BX7G and R-6D400 — No change to supervisor or host wire formats, snapshots or negotiation. R-ZM4W8 and R-QMPWJ — No
change to persisted data, defaults, restart survival or requirements on older sessions. R-RDJKN and R-C5698 — No change
to release services, installer or updater layout, uninstall reads or the Mac bundle. No new connection, credentials,
trust decision, destructive action or branch outside the harness and provider maps. No change to the taught agent CLI or
terminal content.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
