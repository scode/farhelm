# Explain why Farhelm can't recover a chat

## Goal and settled decisions

Distinguish a missing saved conversation, one Farhelm can't read and one that needs a newer version. Keep technical
details in logs. Explain what Delete would remove before suggesting it. Include the shared advice about deleting a whole
sandbox or container and distinguish a process known to belong elsewhere from one Farhelm can’t identify.

The maintainer adopted the confident recommendations in
`product-council/decisions/2026-12-27-session-activity-recovery-review.md` and chose “Keep the distinction” and “Include
shared Delete advice”. A known mismatch warrants a more specific explanation. The shared warning matters because an
unidentified failed run can lead to the same recommendation even when the message never mentions the failed recovery.
Include other sessions served by that advice. Keep activity tracking as shipped. Leave unrelated startup messages,
queue-limit diagnostics and maintenance output alone.

## Implementation outline and acceptance

Aim for one wording PR covering both the supervisor and the helm. Under `crates/farhelm-supervisor/src`, trace
`direct_agent/runtime.rs` and `service/core/direct_agents.rs` through `service/core.rs` and `service/session_hosts.rs`.
Check what users actually read on attach, Stop, Restart including Restart with, Delete and opening a terminal, including
bulk callers where applicable.

Reuse the runtime's Stopped distinctions and the chat view's plain explanations. Share a short cause where it means the
same thing. Keep action-specific advice and refusal results at the caller. Never interpolate an entire Restart error
into another message. Keep tag numbers, checkpoint jargon and decoder details in appropriate supervisor logs without
logging conversation contents. Preserve any specifically required paths, IDs and causes.

Distinguish a missing save here from unreadable state, a newer save from a newer ownership tag, and inability to verify
ownership from proof the process belongs elsewhere. Don't infer that a conversation is gone everywhere. Preserve when to
retry, update, leave the process alone or offer deletion. Explain loss of the session and its Farhelm history before
recommending Delete. Respect the distinction between the agent's own copy and deleting its whole environment, including
the Error row and individual app versus sandbox or container paths. Don't promise another copy, successful deletion or
recovery. Keep guards, action availability, classifications, persistence and wire semantics unchanged.

Check every place that quotes these reasons, including `SessionHostUnsettled` and failed Restart rollback. Don't offer
Delete where the evidence rules it out or claim nothing stopped after teardown. Keep required advice about an agent copy
conditional on it existing. Carry the distinction from the decoder when `Stopped::Foreign` would lose it. Never parse
diagnostics. Share only presentation where adoption, settlement and Delete check different things. Preserve the
failed-create caller's outcome. Keep useful version and decoder evidence, using safe categories and positions where a
parser might echo private input.

Follow the ordinary Delete advice through `DeleteMode::unverified` and `DELETE_RECOVERY`. Retain the reason when Farhelm
can't identify a failed run. For environment Delete the supervisor still gives only the cause. In
`crates/farhelm-helm/src/sessions/sandbox.rs` explain that removing the whole sandbox or container loses all its
sessions, their Farhelm history and files in the environment before directing users to Hosts. Keep that advice limited
to the two existing refusal kinds. Preserve the difference between removing one session and destroying its environment,
including the last session. No new confirmation or override.

In this PR add the rule under Must change, with focused enforcement references. Spell out both ownership outcomes and
the loss of all sessions in the detail. Keep the existing allowance reasons in the adjacent CONTRACT accurate.

Extend the supervisor refusal and settled-launch tests. Check final messages, the action refused, correct advice
including negative cases, and absence of nested errors and raw diagnostics. Include replay failure on New terminal, both
forms of ownership failure, a missing save with no identified run and the different routes for Delete. Retain the
process survival assertions in `service/core/tests/failed_creates.rs` and check the runtime tests. Extend
`environment_delete_points_to_hosts_instead_of_offering_force` in `crates/farhelm-helm/src/sessions_tests.rs` to check
the assembled advice and order, the ordinary conflict without it and unchanged markers. Run the affected tests. Existing
assertions on the shared Delete advice include the supervisor's `service/core/tests/host_terminals.rs` and
`host_creates.rs`, `host_tabs.rs` and `host_terminals.rs` under `crates/farhelm/tests/e2e/`.

## Running the goal

First confirm the nearest Git worktree or jj workspace containing the working directory (a .git file counts) has a
remote for github.com/scode/farhelm. If it doesn't, stop without writing anything, including the log. Report that this
needs a Farhelm checkout. Never fall back to an enclosing checkout. Paths below are relative to that checkout.

Immediately use agent-resumeable on the absolute log.md path in the directory from
`cargo xtask records path plan/conversation-recovery-messages`. If it exists, read it all and reconcile it with the
working copy, pushed PRs and latest Decisions before resuming. Otherwise start fresh. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check, the slot's worker settings, the fixed
step 6 base, claim and records checks before each push, and the block and delivery procedures. The latest applicable
Decisions win.

### Resources

Start the scode-build-goal resource watchdog after the resume protocol and before delegating. Use realpath on
scripts/watchdog beside that skill and follow its Resource watchdog instructions. Keep
farhelm-plan-conversation-recovery-messages-watchdog.json in the checkout's parent. Record paths, handles, delivery
mechanism and state in the log and handoffs. Reconcile any prior monitors first. Stop owned runs through their handles,
or the prior sampler by its recorded pid after verifying identity if the handles no longer work. Always start your own.

Sample every 60 seconds with a --path each for checkout root, home, system temp, status directory and scratch. Restart
with any worktree or build on another filesystem added. Use the default alerts (under 5 GiB free, a quarter for disks
under 20 GiB, or below both 10% and 20 GiB, and memory including cgroup below both 10% and 4 GiB). Shortages repeat
after each further quarter lost and report recovery.

Prove delivery each session with fresh scratch status files at --interval 5. Check --synthetic-alert, exit by killing
the throwaway sampler via its recorded pid and STALE with --stall-after 2 within two intervals of the missed sample. Arm
the observer first. Stop throwaways. In Claude Code use paired 30-minute Monitors for observe then sample, both with
--status. Treat each line as a notification. Rearm both on expiry, observer first, then check. In interactive Codex use
skillette-codex-wake-on-exit separately for observe --exit-on-event then sample. Callbacks arrive at turn ends.
Acknowledge only owned runs, rearm the observer on exit 10, and for STALE stop the sampler via wake-on-exit stop,
inspect its stdout for alerts and replace it. Run check after arming.

If neither works or verification fails, log it and use a background sampler with boundary checks. Never poll on a timer.
Run check --status before each workload launch, on resume and at natural boundaries. For ALERT or WORSE pause launches,
free owned gated worktrees and caches, wait for or stop the responsible delegate and resume only on a passing check. For
STALE, ERROR, unexpected exit or failed health check pause launches, stop any hung sampler before replacing it, restore
monitoring and check again. Log persistent problems as blockers. Don't retry a second immediate failure before the next
boundary. Missing Deno stops launches. Check on FRESH or RECOVERED. Stop owned monitors at close.

### Review and decisions

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. If galaxy-brain is
already active, block dependent work for a decision. Never give your own work to a weaker model or lower effort.
Consider same-model, same-effort parallel help where useful, isolating writers in separate worktrees or jj workspaces.
Integrate their work yourself. The reviews required by `plans/AGENTS.md`, "Sub-agents this file requires", including
resume, cold reads, spec and user-facing text, and the selected PR review retain their prescribed models and effort. Use
native agents or scode-harness-shellout for models unavailable natively.

Keep a linear jjstack of small draft PRs on main@origin or this plan's own resumed stack. Stay on the step 6 base
through delivery. Use bookmarks `plan/conversation-recovery-messages/<nn>-<short-name>`. Restructure the owning PR for
corrections, including earlier runs' open PRs. Avoid intermediate churn. Leave every PR in draft. Never mark one ready,
merge, or edit plans during execution. Leave website docs pages and screenshot specs alone. Follow `AGENTS.md`,
"Conventional Commits", "Changelog fragments" and "Tests and validation". Remove just the assigned TODO in the last code
PR.

Before finishing each PR require a single fresh-context Opus high reviewer. Supply the runtime checkout root, commit
range or bookmark, goal and acceptance criteria, applicable instructions including the test-authoring checklist verbatim
for test changes, a private findings path and this charter. Check correctness, bugs, missed cases, broken invariants and
failures against the goal. Check design fit, simpler alternatives and idiomatic code. Report most severe first with
file, quoted code, problem and smallest fix. Write only the named findings file and touch no VCS state. Resolve findings
before continuing.

Before a substantial departure or another round of repeated repairs to the same component, reassess necessity with an
independent fresh reader at your model and effort. Reuse a suitable checkpoint. Supply the request, decisions, outline,
current diff, departure, reason, simpler alternative ruled out and private findings path. Give the reader this charter.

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

Bound delegates to the outline. Have them return unapproved work unimplemented, explaining dependencies, checks and
gaps. Decide routine forks, including close reuse choices within scope after reassessment, and record consequential
choices and alternatives as DECISION. Drop unnecessary machinery. Never ask questions in conversation. A material scope
change, weaker guarantee, omitted requirement or missing authorization without an agreed fallback blocks dependent work.
Continue independent work, then use step 10. Neither a review nor a log grants permission. If scope narrows remove
excluded work and gates. Put useful observations and remaining ideas in the report.

Done means every acceptance criterion and applicable Decision holds across open draft PRs that passed review. Follow
step 11 for whole-stack review, wording review and delivery. The report is the closing procedure.

## Spec compliance

Apply the whole-stack review in `plans/.agents/executing.md`, "Executing one plan", step 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Block for any unlisted change needing the maintainer.
Verified local text and spec corrections don't restart ordinary review, scope reassessment or unaffected tests.

### Must honor

- R-0GZCQ. Give the concrete failure and only applicable advice.
- R-X0VQ2. Keep diagnostic evidence.
- R-YNDD0. Use tracing.
- R-AC1JV. Log in the supervisor.
- R-KMFRF. Preserve tag and checkpoint evidence for failed-run identity.
- R-1PMHJ. Permanent refusal proves no liveness.
- R-HADPJ. Refuse unreadable saves without overwriting them.
- R-N0Z5E. Permanent refusal leaves Unknown or Error.
- R-KS6WW. Unreadable doesn't mean gone.
- R-BQ832. Preserve Restart and Stop's exact advice by cause, stage, and applicable guard, including the conditional
  fate of an agent copy.
- R-BYFGV. Preserve Stop and Delete's distinct teardown.
- R-ZE9PQ. Attach keeps the reason and failure kind.
- R-HHQBD. Refuse tab opening on unreadable host.
- R-EEMBV. Refuse known foreign or unreadable agent identities before teardown.
- R-JTD92. Distinguish an unanswered host from an unreadable agent tag.
- R-FYA95. A mismatch found after teardown retains the session without touching that host.
- R-1P2ZG. Avoid retry advice for permanent blockers.
- R-JGQCF. Keep failed-run, liveness and tab checks independent.
- R-NFG8B. Keep unreadable-tag host unavailable.
- R-9K9QQ. Preserve live directory checks.
- R-K6QFQ. Keep one owning connection.
- R-ESHTV. Distinguish temporary unavailability and absence.
- R-M9NRD. Preserve launch record paths, update and route-specific advice.
- R-RZ3CE. Settle before stopping.
- R-BDDCN. Preserve status precedence.
- R-CF6Z6. Only evidence establishes an ended agent.
- R-1N89H. Allow partial progress.
- R-FKDYP. A retained row proves no survival of content.
- R-5ZTSZ. Keep failure visible.
- R-C0AHZ. Preserve Restart with rollback outcomes.
- R-NKQG2. Preserve ambiguous replacement history rules.
- R-DCCV6. Preserve the failed Restart undo exception.
- R-DS43B. Retain failed-create uncertainty.
- R-KJ5VF. Keep equivalent controls consistent.
- R-Y06B7. A supervisor can outlive the app and an agent can outlive its supervisor.
- R-BN9KY. Redact secrets, keep operational evidence.
- R-RJVZX. Keep session IDs safe in logs.
- R-R73TB. Keep error classification independent of wording.
- R-48MNQ. Lead with the cause and give only applicable advice without promising recovery.
- R-PHRDP. Give conditional environment advice since supervisors don't know host kind.
- R-07RYQ. Escape host text.
- R-67S0N. Keep chat text on the existing host-text path.
- R-RRTQ6. Work survives a supervisor restart.
- R-0HQSX. Preserve final transcript after exit.
- R-9BG71. Preserve liveness, failed-run and ownership guards.
- R-SBZ3E. Keep advice accurate after partial settlement and restrict override warnings.
- R-KZ5JW. Environment Delete always asks.
- R-B6ZV0. Stop leaves the session.
- R-Y0HXW. Distinguish unconfirmed launches and retain applicable remedies.
- R-6S5D7. Preserve work confirmation on Restart with.
- R-V600X. Keep ordinary Restart with controls.
- R-5ET5A. Retain both IDs on failed source removal.
- R-FYHV7. Keep failures visible on the source or in late notices.
- R-87FAP. Explain bulk refusals on the affected rows.
- R-CH7N8. Preserve Restart versus Replace selection.
- R-CCZG5. A failed Stop prevents suspension.
- R-WBB7X. Distinguish failed removal from lost reply.
- R-HHW48. The helm adds whole-environment recovery.
- R-21Z2X. Distinguish session and whole-sandbox Delete.
- R-CWXNF. Last-session removal destroys the sandbox.
- R-HE8FA. Preserve the whole-sandbox warning.
- R-9953G. Hosts acts on the whole sandbox.
- R-313KE. The last session takes the container with it.
- R-HKQQ0. Preserve the whole-container warning.
- R-0RC7R. Hosts acts on the whole container.
- R-6DFVM. Keep shared refusals useful when capped.
- R-1K60C. Preserve agent Stop's scope.
- R-WEFWM. Hold agent Delete to its card.
- R-XSZ2K. Preserve agent Delete teardown and notices.
- R-1ZYR9. Preserve the launcher draft and refusal notice.
- R-BHMV9. Retain compatible semantics.
- R-JARWN. Derive lasting refusal and reason together.
- R-W8BNX. Preserve detached marker.
- R-399SH. Preserve the displayed guard.
- R-M429Y. Preserve both marked Replace checks and marked Restart eligibility.
- R-BE18C. Keep refusal kinds and override eligibility.
- R-R013M. Preserve helm-only markers.
- R-19H3A. Keep Restart with edits and refusal reason.
- R-FZD2N. Retain the same result for Replace with.
- R-PHXYW. Preserve partial Stop results.
- R-YFS7C. No body-driven actions.
- R-K9Q1A. Preserve typed reply markers.
- R-JEEEJ. Distinguish timeout from definite refusal.
- R-B2QVC. Preserve each Stop route's guards.
- R-068V0. Preserve outcome notices.
- R-MGMZY. Preserve late environment outcomes.
- R-5939G. Derive guards from displayed run.
- R-HTBMC. Preserve the ordinary single-session warning.
- R-P529B. Keep environment deletion separate.
- R-2ABHP. Preserve refusal for unconfirmed launches.
- R-C927G. Never imply proof that all processes ended.
- R-VVYHG. Bound transcript claims to retained history.
- R-KZ016. Refuse before stopping when retained history cannot be read.
- R-8Y3CF. Never substitute empty chat for unreadable history.
- R-ZHVGQ. Preserve work consent.
- R-2AHS7. Retain recheck of recovered chat.
- R-N3XXK. Keep definite refusal distinct from lost reply.
- R-S3ZQR. Preserve late outcome notices.
- R-NNGTQ. Never assume an unreadable agent belongs to the session.
- R-PSX9S. Preserve detach codes.
- R-GRV1B. Keep reason and retry behavior together.
- R-K3WPG. State what successful Delete removes.
- R-W1MDY. Preserve process cleanup and its force exception.
- R-NGMQG. Never restart an agent on failed Delete recovery.
- R-4QCZA. Respect the limited single-session override.
- R-CP3RF. Preserve late failure reporting.
- R-BBMQG. Keep the reason distinct from an unknown outcome.
- R-75GZX. Preserve Delete's known limits.
- R-GPRZM. Distinguish restoring a runtime from restarting an agent.
- R-DCQ1C. Delete covers identifiable hosts.
- R-NMG3V. Preserve the missing terminal distinction.
- R-4PGFK. A failed launch can leave a host.
- R-SQ25T. Keep that host reachable by Delete.
- R-6JWHW. Whole-environment deletion needs no reachable supervisor.
- R-QPZ8A. Don't assume the environment's session list is complete.
- R-48XTJ, R-7NVTN, R-H9ZJQ, R-0GR9Q. Preserve provider dispatch and ownership checks.
- R-AF6SM, R-2VD3M. Preserve compatible peer behavior and attach refusal classifications.
- R-RTG00. Keep the existing batch guards.
- R-CMWST, R-4NHYT. Preserve marker authority and typed dispatch.
- R-ZAA63, R-7GYHB, R-GMSJ7, R-ZSN74. Preserve verification before sealing and warnings about remaining sessions.
- R-NZZMZ. Non-last removal discards only the selected session and unshared checkout.
- R-0KDNY, R-TCVAF. Whole-environment deletion bypasses trash.
- R-ADJTZ, R-6T8VQ, R-YKQTS, R-V1F7P. Never escalate a refusal or late answer.
- R-1CJK0, R-5EYGS, R-E0MQN, R-6EA17. Preserve distinct bulk, partial and delayed outcomes.
- R-9XTR3, R-MSM0D. Preserve Replace IDs and outcomes.
- R-H0WDZ, R-8SEYK. Keep grouped and single Stop outcomes.
- R-MBTTZ, R-8K281, R-VZZNA, R-1QASV, R-V6QWK, R-KC3RE. Preserve shared refusals and agent relay classifications.
- R-2Y9AW, R-9EWET, R-G6MD5, R-CH25D, R-YJHT6, R-CRBR1. Preserve agent lifecycle scope, guards and consent.
- R-ZEPEX, R-9XRNS, R-CZKAR, R-MPB3Y. Keep keyed failures and approval paths.
- R-GB343. Keep shell tabs distinct from chat.
- R-6EKEX. Treat an unusable host as potentially running.
- R-R9KTJ, R-KW9AD. Preserve tab and settlement outcomes.
- R-CKFZJ. Retain record recovery and retry limits.
- R-1THJK. Respect ownership through teardown.
- R-HGZ4T, R-S3E58, R-BDF96, R-H82M3, R-8KXJG. Distinguish one session from all sessions and environment files.
- R-CNY1E. Never infer last-session status in the helm.
- R-NE49M. Keep the connected supervisor's delete or seal decision.
- R-ADKGZ. Apply the sandbox contract to containers.
- R-05KGH. Preserve adoption and run identity.
- R-NDD3T, R-6BT3F, R-CZ0W6. Keep Error, unknown and ended distinct.
- R-263MH, R-KQHJK. Preserve process identification and pins.
- R-W9XEF, R-BB0YW, R-J75PP, R-KTME5. Preserve tab gates, rechecks and viewer behavior.
- R-TK73X, R-8G7M0. Preserve relaunch and failed undo.
- R-QNMRT, R-6BWN3. Preserve host checks and late Delete outcomes.
- R-PAD9D, R-69EG5. Preserve confirmation and partial failure.
- R-S5M76. Keep last-session and whole-environment deletion distinct.
- R-A2RY0, R-TMNM3, R-158VX, R-FPGPW, R-3ZX8N. Preserve failed-create and cleanup results.
- R-S6GA7. Keep accepted work owned by the server.
- R-F20D9. Keep a lasting refusal free of the progress spinner.
- R-TVR0D. Escape direct-agent text.
- R-0STE1. Keep setup failure distinct from connection loss.
- R-MSEN9. Advice grants no consent.
- R-G7ACS. Keep bulk authorization within its listed scope.
- R-CBH9A. Restart leaves shell tabs running.
- R-1TMAS. Refuse unverifiable tab cleanup.
- R-W9PAV. Keep tab-specific recovery advice.
- R-19PR4. Keep the late-answer limits.
- R-HH78C. Preserve failure visibility.
- R-D683N. Stop failure prevents suspension.
- R-A24HN. Make no promise of recovering deleted attachments.
- R-X6EM7. Distinguish unreadable state from missing state.
- R-66XZH. Preserve host compatibility.
- R-57NB0. Preserve tag and snapshot readers.

### Must change

Add a rule in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` with the generated ID (prefix `R-`, suffix
`0PMVC`). No current general rule. This follows directly from the agreed recovery behavior. Use the following summary
and matching detail.

“When Farhelm can't recover a chat, explain the cause for the action that failed. Distinguish a missing save here, one
Farhelm can't read and one a newer version wrote. Explain when Farhelm can't verify ownership. Keep format and decoder
details in supervisor logs without conversation contents. Before suggesting Delete, explain that it removes the session
and its Farhelm history. Never assume the agent has another copy. Deleting the whole sandbox or container removes its
files too.”

### Concerns

R-3BX7G and R-6D400. Only display text in existing fields changes. No change to messages accepted, flags, framing, tags,
adoption, replay, checkpoints or fixtures. R-ZM4W8 and R-QMPWJ. No persistence, default, path, restart or resume change.
R-RDJKN and R-C5698. No change to site, feedback, installer, bundle or updater.

Agents can see corrected refusal text. Preserve escaping and caps per `crates/SHARED/agent-relay.md` and the guards in
`CONTRACT/agent-cli-core.md`. No change to taught commands, outbound connections, credentials, trust, destructive
actions or per-harness or provider dispatch.

## Release note

No release note needed.
