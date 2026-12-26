# Keep launch approval tied to the checkout the user saw

## Request and settled scope

From `TODO.md`, “Plan follow-ups”.

> - **Keep launch approval tied to the checkout the user saw.** The question names the host. The folder is in the
>   launcher behind it. Hold **Start, and don't ask again on this host** to the original checkout just like the two
>   one-time answers (R-JKVMN, R-Y0FQK).
>   - Check before saving. If the folder changed, save nothing, launch nothing and ask the user to review it.
>   - Check again before launching. If it changed during the save, say the host setting was saved and stop for review.
>     Keep the exception for a sleeping host whose folder is only allocated on wake.
>
>   From plan `launch-answers-tell-the-truth`.

The maintainer adopted Q1 of `product-council/decisions/2026-12-25-launch-answers-tell-the-truth-review.md`, including
the reserved approval decision. The host setting covers future launches. It doesn't authorize silently changing the
folder for this one.

## Implementation and acceptance

1. In `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`, follow the refused request's checkout_path through
   asked_checkout, launcher_owner and the permanent setting write. Replace the permanent answer's discarded checkout
   with the same binding the one-time answers carry. Keep the original path even if a reconnect invalidates the preview.
   Compare the actual directory, since an unchanged repository and name input can now allocate a different number.
2. Before issuing the write, validate the question, shown launch, source, installation or connection and checkout. For a
   connected checkout awaiting a fresh preview, defer the write through the existing preview continuation in
   `launcher/view/checkout.rs`. Recheck on completion. A changed or failed preview must explain the refusal and require
   review, without a write or launch. While waiting for the pre-write preview, an edit cancels the pending launch and
   closing the form ends it silently. Settle any inline attempt before allowing dismissal. Once the host write starts,
   keep the launcher open until its reply, even if an edit retires the question. Preserve the existing template hold and
   report the write’s outcome. Count intervening activity from the answer press. Preserve the single pending operation
   and existing cancellation messages.
3. On success keep the saved-setting disclosure and repeat the checks through submit_or_wait_for_preview and final
   dispatch, including a new preview during the save. On mismatch show both results, keep the new setting and require a
   fresh launch. Never roll back or silently retry. Permit a fresh allocation only if the answer itself starts the
   verified wake from a frame that disclosed allocation on wake. A host that independently reconnected still needs the
   original path. Preserve write failure, plain Replace and non-checkout behavior.
4. Extend checkout_tests and yolo_tests with controlled previews and a held settings reply. Assert write and create
   counts (zero/zero before, one/zero during, one/one unchanged), alert and saved-setting lifetime, stale callback after
   edit, failed save, unchanged and changed path after reconnect, and both sides of the displayed wake exception. Run
   those and the existing guarded and one-time wake cases.

## Execution

First verify that the nearest Git worktree (including a .git file) or jj workspace containing the session directory has
a remote for `scode/farhelm`. On mismatch stop, write nothing, including the log, and report that execution needs a
Farhelm checkout. Never try an enclosing checkout. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the record
`plan/hold-yolo-to-checkout` with `cargo xtask records path plan/hold-yolo-to-checkout` and immediately invoke
`agent-resumeable` with the resolved absolute path to its `log.md`. Start fresh only if absent. Otherwise read it all,
reconcile with GitHub, local state and current Decisions and resume per steps 5–7. Follow
`plans/.agents/outside-files.md`, “Files outside the repository”, “The maintainer's settings” and “When records are
pushed”.

### Resource watchdog

Right after the resume protocol, before delegating anything, resolve the installed `scode-build-goal` skill's
`scripts/watchdog` with `realpath`. Start your own Deno watchdog each session. Keep
`farhelm-plan-hold-yolo-to-checkout-watchdog.json` in the executing checkout's parent directory, outside the record.
Reconcile a fresh earlier heartbeat first. Stop the previous owned monitors by recorded handles or their sampler by the
recorded pid before replacing it. Log handles, directories, delivery method, status and watched paths, and include
running state in handoffs. Ignore callbacks you didn't arm. Stop owned monitors at close.

Use `observe --status <file>` first, then `sample --status <file>` every 60 seconds with a separate `--path` for
checkout, home, system temporary directory, status directory and session scratch. Restart with any new worktree or build
on another filesystem included. Keep default alerts (disk below 5 GiB or a quarter on volumes smaller than 20 GiB, or
below both 10% and 20 GiB, memory including cgroup below both 10% and 4 GiB). Expect repeats after another quarter lost
and a recovery notice.

In Claude Code use paired 30-minute Monitors. Treat every line as a notification, rearm both on expiry or restart,
observer first, then check. An unexpected exit is a failure. In connected interactive Codex use separate
`skillette-codex-wake-on-exit` runs via `skillette`, observer with `--exit-on-event`. Acknowledge exit 10 at turn end,
rearm the observer and check. On STALE stop the hung sampler through its handle, inspect its stdout log for missed
alerts and replace it. Sampler exit is a failure. Stop via TaskStop or wake-on-exit stop as appropriate.

Prove delivery each session before real monitoring on separate scratch statuses with `--interval 5`. Verify ALERT from
`--synthetic-alert`, exit from killing the throwaway sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the probes. For noninteractive Codex, unavailable
callbacks or failed verification log why and sample in the background. Never poll on a timer or rely on exits for live
alerts.

Run `check --status <file>` after arming, on events, before every workload launch including the first on resume and at
returns, PR boundaries and handoffs. Pause launches on shortage, stale or unreadable monitoring, errors, death or
missing Deno. Free only owned gated worktrees and caches, wait for or stop the responsible owned worker, restore
monitoring and require a passing check even after recovery. Log an unrelieved shortage or repeated pre-sample death or
read failure as a blocker. Retry the latter only at a natural boundary.

### Scope and review

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your work to weaker models or lower effort. Consider same-model, same-effort help
for speed without sacrificing quality, isolating concurrent writers in separate worktrees or jj workspaces. Own
integration and all PRs. Use native agents or `scode-harness-shellout` when the required model isn't native. Exempt the
demanded PR reviewer and all checks in `plans/AGENTS.md`, “Sub-agents this file requires”, including resume check,
Blocked and report cold reads, spec review and user-facing text review.

Before a substantial departure or another round of repeated repairs to one component, reassess with a fresh reviewer at
your model and effort. Reuse an adequate checkpoint. Give the request, decisions, outline, constraints, diff, proposed
departure, need, rejected simpler option and a private output path. Use this charter.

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

Keep delegates within the outline. At handoff have them identify unapproved dependencies, checks and unfinished work,
leaving those mechanisms unbuilt. Under `plans/AGENTS.md`, “Unattended means no questions”, ask nothing in conversation,
even optional questions or offers. Decide routine forks, remove needless machinery and log consequential choices and
alternatives immediately as DECISION. Reviews and logs grant no authority. For uncovered scope expansion, weakened
guarantees or omissions continue independent work then block under step 10. Apply later scope reductions to code and
gates. Put observations and possible follow-ups in the report.

### Delivery

Use `jjstack` for small linear draft PRs on step 6's `main@origin` base or this plan's own resumed stack only. Use
`plan/hold-yolo-to-checkout/<nn>-<short-name>`. Keep that base through delivery. Restructure corrections into their
owning PRs, including earlier runs. Check claim and push records per step 9 before every bookmark push. Never mark ready
or merge. Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Leave `plans/`
to the queue script. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. Remove the quoted TODO in the last
code PR. Remove or narrow covered feedback in the fixing PR per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** agent with no author conversation. Give the execution
root, range or bookmark, acceptance criteria, private findings file and applicable test checklist verbatim. Review
correctness, bugs, missed cases, invariants, design fit, simpler alternatives and language idioms. Write findings by
descending severity with file, quoted code, problem and smallest fix. Change nothing else or any VCS state. Resolve
findings before moving on.

Done means every draft PR exists, passes its gate and together they meet acceptance and the latest `## Decisions`, which
override this text. Report delivery and close follow separately under steps 11–12.

## Spec compliance

Run the whole-stack review under `plans/.agents/executing.md`, “Executing one plan”, step 11, then its applicable
wording review. Follow `.agents/spec-compliance-review.md`, “Repeating a review”. Block at step 10 on any unlisted
change needing maintainer approval. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected runtime checks.

### Must honor

- R-2ZPSB, R-0AXBD, R-M542Q, R-ZAP3G, R-WEMXD and R-M95NG bind dispatch to the refused launch and verified target.
- R-1QBY8, R-V6G9Y, R-W3WBW and R-F8ZQN preserve answer order, guarded choices, save before retry and refusal on
  failure.
- R-2FHV4, R-KBF6F, R-7WKAX, R-Q2JT9 and R-784JA govern preview, allocation and the disclosed wake.
- R-QHP63, R-1ZYR9, R-Q8HQG, R-NGHY8 and R-SK9D8 govern waits, visible warnings, refusal and moving away.
- R-397JH, R-WCVME and R-T8V44 preserve source guards and separate plain actions.
- R-NDFEJ, R-YA7TT — explicit confirmation and helm enforcement on asking hosts.
- R-CYFE7, R-6DWQA, R-DT3YT, R-TS3VJ, R-2TZ5M, R-45WFZ, R-0G28N, R-G9KB0, R-XRNS6 — the presented question, target,
  source warning and first valid answer.
- R-GYPW2, R-JGR7C, R-VMEW7, R-MC5FK — fallible-answer ownership, dismissal, failure and template holds.
- R-3MP7K, R-ZN25R, R-28N2Z, R-XQDY3 — only a current, authoritative preview may supply the checkout path.
- R-3AJV4, R-M7QSN, R-97RXT — lost races and the separate rules for numbered and hidden allocations.
- R-WG0N3, R-S5F31, R-0762X, R-04C7G, R-G2CDR, R-VQ08N — one submission, modal confirmation and no queued answer behind
  another launch.
- R-MQ2SJ, R-0MWZD, R-6J06Y, R-ESEV3 — verified wake ownership and fresh preview.
- R-C6E1B, R-8E0C9, R-V4P1S, R-51X61 — count intervening activity from the answer press.
- R-169ME, R-0GZCQ, R-R6TZG, R-AMCX3, R-07RYQ — adjacent, actionable and accessible refusal and disclosure.
- R-4PAGG — preserve Cancel as initial focus.
- R-ZAXXN, R-9VCZC, R-68T9A, R-XMES4, R-6HJWY, R-1ZM6T — host-keyed save, truthful failure and no automatic retry.
- R-KD04V, R-PFA82, R-B403W — reset retires the pending GUI answer without replay.
- R-569FE — prevent the accidental switch of checkout destination.
- R-T2TN6, R-N05K3, R-T7BJX, R-HSMRA, R-RQX27 — deterministic GUI coverage of the actual production behavior.
- R-STXSN, R-SMCM7, R-F64VS and R-4DGJ9 keep product rules authoritative and confirmed decisions consistent.

- R-PKF9T, R-S6GA7, R-KT45S, R-BN9KY and R-KJ5VF retain authority, explicit consent and server ownership.
- R-W7PNN, R-YVWZJ, R-EZ7S8 and R-XTSRJ preserve ordinary answers, allocation, quick-launch refusals and save ownership.

### Must change

In the PR changing each behavior, edit the following clauses in summary and detail together, retaining unrelated
qualifications. Check history, record lasting decisions in the owning HISTORY, update enforcement references and run
`python3 -B scripts/spec-for check`. The maintainer explicitly confirmed this approval change by adopting Q1.

- R-JKVMN currently says “A connected checkout retry uses the first request's directory; only an answer that starts a
  wake from a frame offering allocation after wake may use another.” Replace that clause with “All three approving
  answers to a launcher's YOLO question keep the first request's checkout directory. Stop asking checks it before saving
  the host setting and again before dispatch, waiting for a pending preview. Only an answer that itself starts a wake
  from a frame offering allocation after wake may use another directory. A reconnect to the same installation keeps the
  original directory binding, even if the launcher has since shown a different preview. An independent reconnect does
  not count as a wake started by the answer. Compare the effective directory, since the same repository and naming
  choices can yield another directory.”
- R-Y0FQK currently says “If the launch changed before a YOLO answer could start it, nothing starts and the launcher, or
  for plain Replace the session, says why (wording depends on whether the setting was saved; a source that is no longer
  listed in detail).” Replace that clause with “If the launch changes before a YOLO answer can start it, nothing starts
  and the launcher, or for plain Replace the session, says why. For a connected checkout, Stop asking waits for a
  current preview and checks the original folder before saving and again before launching. The launcher saves nothing if
  the launch has already changed and reports a setting already saved. All three approving answers keep the original
  checkout folder unless the answer itself starts a wake that offered allocation after wake. A folder change requires
  review before another launch (disclosure lifetime and unlisted source in detail).” Keep the opening, plain Replace
  paragraph and accepted gap. After the opening add “For a connected managed checkout, a different folder from the first
  request counts as a changed launch for every approving answer. Stop asking checks the folder before saving and again
  before launching, waiting for a pending preview. A mismatch at either check asks the user to review the folder and
  press Launch again. If the setting was saved, leave it saved and report that separately from the refusal. A failed
  save follows R-W3WBW. Only an answer that starts a wake of the verified installation from a frame offering allocation
  after wake may use a newly allocated folder.”
- R-MC5FK currently says “While the launcher's open YOLO question's host write is out, a template press changes nothing;
  once an edit retires the question, presses apply again, since a retired question's write launches nothing (the
  launcher itself stays held until the write settles, R-JGR7C, R-Y0FQK).” Keep that text unchanged. Move the rule with
  its detail, ID and enforcement from templates/INTERNALS.md to launcher/INTERNALS.md alongside R-SK9D8. The launcher
  owns the hold. This routing correction needs no approval.

### Concern checks

Yes for approval. Opened `CONTRACT/launch-agent-options.md`, `CONTRACT/checkouts.md` and the launcher launch CONTRACT.
In the same PR pin R-ZAXXN and R-9VCZC from settings-and-preferences in launcher/launch/CONTRACT.md via
implements_rules. This module starts the write and reports its outcome. Preserve the template hold only while the
question remains live. No new credential, network or destructive action. This narrows when an existing host preference
gets written, with no change to its meaning.

R-3BX7G and R-6D400 no. No supervisor wire, terminal or agent host protocol, stored launch, snapshot or negotiation
changes. R-RDJKN no. Release and feedback endpoints stay unchanged. R-ZM4W8 and R-QMPWJ no. No changed persisted format,
default, restart survival or old session dependency. R-C5698 no. Installer, updater, uninstall and Mac layout stay
unchanged. No taught CLI or agent terminal change. No new per-harness or provider branch in shared code.

Check ownership and implementation edges for each changed file, including narrow rule pins, dependencies, participants
and website mappings. Trace affected consumers against the changed clauses. Keep other public contracts stable. Cite
external guarantees by ID in comments and explain local reasoning. Inspect touched warnings and open questions and add
truthful missing routing in the owning PR.

## Release note

No release note now; ask during the release.
