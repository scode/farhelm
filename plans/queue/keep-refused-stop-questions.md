# Keep centered Stop and Suspend questions open on refusal

## Settled request

- **Keep centered Stop and Suspend questions open on refusal.** Explain why Suspend or Stop and suspend could not start,
  including the container Stop alternative. For plain Stop look up the host independently of row filters so ongoing and
  failed deletions still explain the refusal. Coordinate with confirm-stop-work. From plan
  `session-pane-cards-offer-help`.

## Implementation and acceptance

Keep a centered single-session question open when the window cannot start the requested operation. Show what did not
start and why, even after the row has scrolled or filtered away. Close on dispatch. A later refusal from the helm
belongs to the existing session result path. It must never leave an answer armed for work that might already have run.

1. In `crates/gui/farhelm-gui/src/session_list/environment.rs`, return the local start result to the caller as `stop.rs`
   does. Keep the session line alongside any existing recovery or slow Delete notice. Use the actual lifecycle reason,
   the shared busy reason with the action named, or a concrete couldn't-send explanation for an invalid route. Keep
   disabled answers and their live help. Settle every prompt attempt, including early exits.
2. Use `prompt::ask_fallible` for centered Suspend and Stop and suspend, including `menu.rs`'s row fallback via
   `ask_about_row_or`, `outcome.rs`'s recovery Suspend and `session_pane/header.rs`'s missing-anchor fallback. Use the
   same centered handling for header Stop. Attach the container's Stop and suspend choice with
   `Question::fallible_alternative` only for centered Stop. Select the answer wiring when choosing the presentation.
   Keep the same question text, captured guards and ordinary one-shot answers beside the row or header. Fallible answers
   would prevent those anchored questions from opening. Preserve subject tracking, opener bookkeeping, Escape behavior
   and the recovery activity check. Update stale comments including the one on `bulk::not_sent`.
3. Before dispatch look up the captured host in the current registry independently of the filtered session list. Keep
   plain Stop's unresolved-host and ownership checks. Use `Environment::of_host` and `deleting()` for both ongoing
   deletion and failed deletion awaiting Retry. Do this even with a free session operation key. The provider's reason
   wins over generic busy text in both the question and the session line. Keep the failed deletion's advice to retry in
   Hosts. Filtering alone must still allow dispatch with the original full session reference and guards.
4. Leave bulk actions, Hosts, Resume and the decision to ask alone. `confirm-stop-work` owns changes to when Stop asks.
   Preserve its guards and warnings if present. Neither plan requires the other to land first.

Extend the in-process GPUI cases in `session_list/environment_tests.rs` and exercise the header fallback. Hold the
session key after the question opens. Cover each centered answer, including the container alternative and recovery.
Assert no request, an actionable reason in the same prompt, Cancel and Escape available, and no retry before the refusal
is shown. Release the hold and verify one fresh press sends exactly the frozen request and closes before the reply.
Verify an eventual failure goes to the session. Extend the centered deletion test with the row absent from the store,
both deletion states and both busy and free keys. Keep the healthy filtered control, anchored questions, launch
exclusion, recovery and subject removal/reset covered. Remove only feedback actually resolved by this change under
`review_feedback_queue/AGENTS.md`. Leave the busy-work confirmation item to `confirm-stop-work`.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/keep-refused-stop-questions` with `cargo xtask records path plan/keep-refused-stop-questions` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-keep-refused-stop-questions-watchdog.json` in the parent directory of the executing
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
step 6 base through delivery. Use `plan/keep-refused-stop-questions/<nn>-<short-name>`. Restructure corrections into the
owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all PRs
drafts. Never mark ready or merge.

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

- R-0GZCQ — Explain failure where the user can see it.
- R-KJ5VF — Share the action and its state across surfaces.
- R-97RYH — A refused answer cannot disappear silently.
- R-2JEE1 — Use the existing prompt.
- R-CYFE7 — Freeze target, consequences and preconditions.
- R-0G28N — Extra answers act on that same value.
- R-2TZ5M — Current state may veto, never retarget.
- R-GYPW2 — Freeze answers through the start attempt and show failure inside the question.
- R-X70QV — Keep fallible centered questions on the empty-click rule. Never use a fallible anchored answer.
- R-45WFZ — Wait for the refusal to be shown before rearming non-Cancel answers.
- R-VMEW7 — Leave Cancel immediately available after failure and require a fresh press to retry.
- R-HJR7J — Move focus to Cancel only if the user waited.
- R-53Q3V — Count intervening presses on the question itself.
- R-PT006 — Subject loss and reset still dismiss.
- R-M8STH — Header Escape returns home, Cancel to the opener.
- R-R6TZG — Expose the refusal and unavailable controls to assistive technology.
- R-AMCX3 — Announce each new failure, including a repeat with identical words.
- R-6P0SX — Keep the original full session reference.
- R-DEXZZ — Keep competing operations excluded on the session.
- R-NFHE1 — Use the shared busy wording unless a specific explanation applies.
- R-MSEN9 — The answer authorizes only the displayed consequences.
- R-9BG71 — Retain supervisor preconditions.
- R-5939G — Carry the same tab, ended-agent and failed-run guards for both Stop choices.
- R-SBZ3E — After a dispatched consent refusal, start afresh.
- R-T55JR — Preserve the warning about what Stop would end.
- R-94YRK — Keep the Stop question triggers and consequences in force at execution.
- R-CR7XB — Respect the existing skip preference and its limits.
- R-ETMN8 — Recheck competing launches on the host and keep the affected answers disabled.
- R-0QQ0X — Keep the host activity and uncertainty checks.
- R-N0VYH — Preserve the narrow exemption for Stop and suspend.
- R-5Y41Z — Never send plain Stop to an unresolved or session-owned sandbox host.
- R-JNWNQ — Preserve the sandbox's sole Stop and suspend choice and its disclosure.
- R-D683N — Keep both container choices distinct.
- R-4S0RT — Keep actions unavailable during deletion and while a sealed deletion awaits retry.
- R-HH78C — Preserve the two container deletion states and retry guidance.
- R-FYHV7 — Results survive switching.
- R-0AM7N — Preserve plain Stop waiting and failure handling.
- R-VFSWX — Keep typed Stop and suspend outcomes, including deadlines.
- R-CCZG5 — Recovery checks activity anew and never repeats Stop.
- R-48XTJ — Reuse provider decisions and wording in their existing homes.
- R-RZCKS — Use a full reference on every session route.
- R-CD77R — Never rebind that reference to another host entry.
- R-1CJK0 — A refusal starts no work and does not itself erase a slow Delete notice.
- R-DJG9G — Start delayed questions on Cancel.
- R-YNKQ8 — Keep the initial focus for immediate Stop.
- R-DK175 — Cancel restores prior focus even when the button never held it.
- R-S63QS — Keep unavailable Stop controls and their specific explanations.
- R-HXPNJ — A skipped Stop question never skips the activity warning.
- R-6PA0Z — Use shell-neutral failure wording.
- R-RY5HT — Use the session's operation key for each attempt.
- R-T7BJX — Flush outside updates and show a frame before inspecting the GUI.
- R-HSMRA — Use the fake ordered channel and executor time.

### Must change

Both edits in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` follow directly from the settled TODO. In the same
PR replace these clauses and add the regression tests to the corresponding `enforced_by` lists. Preserve the rest,
including bulk rules. No consent condition changes.

- R-08Z5Q summary currently says “and open questions keep visible refusals (surface differences and bulk actions in
  detail).” Replace with “and open questions keep visible refusals. Centered single-session Stop, Suspend and Stop and
  suspend questions stay open with the reason when an answer cannot start the request (surface differences and bulk
  actions in detail).” Detail currently says “Once a question is open, keep its own guards and show a refusal if the
  operation cannot proceed (R-0GZCQ, R-M9ES0).” Replace with “Once a question is open, keep its own guards and show a
  refusal if the operation cannot proceed (R-0GZCQ, R-M9ES0). If a single-session Stop, Suspend or Stop and suspend
  request cannot start, leave the reason on the session. A centered question also stays open with that reason, including
  for the container Stop question's extra answer and recovery Suspend (R-PT006 still applies). An anchored question
  closes on confirmation. Once the request starts, close the question and report the outcome on the session.”
- R-M9ES0 summary currently says “Single-session and bulk Stop recheck the host at dispatch.” Replace with
  “Single-session and bulk Stop recheck the captured host at dispatch even when a filter hides the row. For a
  single-session plain Stop, explain a deletion in progress or a failed deletion awaiting Retry even then (R-08Z5Q).”
  Detail currently says “If that check refuses the Stop, a question asked from the session's row and centered in the
  window stays up with the reason. Any other question closes and leaves the reason on the session.” Replace with “If the
  session's environment is being deleted or its deletion failed and awaits Retry, refuse plain Stop and explain which
  applies, even if the row is filtered out or another operation is pending. Show the refusal as in R-08Z5Q.”

### Concerns

- R-3BX7G and R-6D400 — No wire, version, stored launch, stream, host process, replay or snapshot change.
- R-ZM4W8 and R-QMPWJ — No persistence, default, restart, running-session upgrade or resumed conversation change.
- R-RDJKN and R-C5698 — No site, feedback, installer, updater, bundle or release layout change.
- No agent CLI or terminal output change. No new outbound connection, credential flow, trust decision or destructive
  action. Existing Stop consent stays intact under `CONTRACT/destructive-consent.md` and
  `CONTRACT/sessions-lifecycle.md`. The GUI session list and prompt contracts govern refusal lifetime. The sandbox and
  container contracts govern deletion states. No new harness or provider branch.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
