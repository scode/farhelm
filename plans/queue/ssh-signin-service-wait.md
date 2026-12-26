# Give the host service its full 30 seconds after SSH finishes signing in

## Request and settled scope

From `TODO.md`, “Plan follow-ups”.

> - **Give the host service its full 30 seconds after SSH finishes signing in.** Closing the sign-in question can leave
>   SSH still authenticating. Start the final setup connection wait only once sign-in finishes, including when it was
>   already underway on reaching that step (R-SWJ9D). Keep SSH's own deadlines and the ordinary connection retry limits.
>   From plan `ssh-sign-in-completes`.

The maintainer adopted Q2 of `product-council/decisions/2026-12-26-ssh-sign-in-completes-review.md`. A slow sign-in can
now delay a failed setup or Update until SSH's own deadline. A question disappearing tells the user that the answer was
received. SSH may still be authenticating.

## Implementation and acceptance

1. Trace attach_supervisor in `crates/farhelm-helm/src/provisioning/service.rs`, retry_for_provisioning in `manager.rs`
   and the sessions sign-in completion. The polling loop currently keys off WaitingForSignIn. Use deadlined_attempt’s
   asked flag until sign_in returns, including master verification. Update the service comment to cite R-SWJ9D. Keep
   that UI stage tied to the open question. Give Attach private evidence of the relevant interactive attempt, including
   an already answered question on a still-authenticating attempt. Reuse the actor and its retry ticket or status
   publication. Keep the evidence across polls so a fast question cannot be missed. Scope it to that host, route and
   attempt. Preserve an in-progress sign-in when the provisioning nudge arrives.
2. Exclude the prompted attempt through actual authentication completion, including between prompts. Allow the service a
   fresh 30 seconds from completion. Keep unprompted attempts, retries, a reused master and noninteractive transports on
   ordinary bounds. Never renew the budget on each status publication or ordinary redial. End on removal, cancellation,
   expiry, sign-in failure or a qualifying new refusal as today. Ignore stale completion after retarget or actor
   replacement. Require a new connection on the checked peer. Leave setup-master preflight, SSH deadlines, saved freezes
   and other hosts alone.
3. Extend the existing Attach question test in `crates/farhelm-helm/src/provisioning.rs` and manager tests. Hold fake
   authentication past 30 seconds after the answer, both when Attach is watching and when it joins after the question
   closed. Prove eventual success just inside the new window and timeout beyond it with a paused clock. Exercise
   back-to-back questions, stale completions, cancellation, pre-question failure, refusal tickets and the unprompted
   timeout. Cover a notice ending between polls and a question hidden by ownership refusal. Check no extra dial or
   extension of ordinary retries. Run focused provisioning, manager and SSH sign-in cases.

## Execution

First verify that the nearest Git worktree (including a .git file) or jj workspace containing the session directory has
a remote for `scode/farhelm`. On mismatch stop, write nothing, including the log, and report that execution needs a
Farhelm checkout. Never try an enclosing checkout. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the record
`plan/ssh-signin-service-wait` with `cargo xtask records path plan/ssh-signin-service-wait` and immediately invoke
`agent-resumeable` with the resolved absolute path to its `log.md`. Start fresh only if absent. Otherwise read it all,
reconcile with GitHub, local state and current Decisions and resume per steps 5–7. Follow
`plans/.agents/outside-files.md`, “Files outside the repository”, “The maintainer's settings” and “When records are
pushed”.

### Resource watchdog

Right after the resume protocol, before delegating anything, resolve the installed `scode-build-goal` skill's
`scripts/watchdog` with `realpath`. Start your own Deno watchdog each session. Keep
`farhelm-plan-ssh-signin-service-wait-watchdog.json` in the executing checkout's parent directory, outside the record.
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
`plan/ssh-signin-service-wait/<nn>-<short-name>`. Keep that base through delivery. Restructure corrections into their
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

- R-REZPK, R-CVWH9, R-V0EFW preserve the supported prompts and notices, including replacement browser links.
- R-MX1T3, R-ZE16Y, R-K0SBY, R-SKZ9H preserve visible question state, ownership-refusal precedence and the persisted
  sign-in freeze.
- R-9AFPY, R-9242Z, R-W88EW, R-FNM4N, R-H3RQE preserve cancellation, answer privacy and local failure diagnostics.
- R-S63TE, R-VE1SC, R-0NXFM, R-9RGY3, R-Q7XMP preserve master separation, reuse and noninteractive fallback.
- R-V13MW, R-B4PFN, R-XERNH, R-RF83A preserve setup preflight, ownership and cancellation.
- R-HJNNB, R-542A7, R-DG7E9, R-D77PC, R-6Y9YG, R-Y54PP preserve ordinary retry regimes, per-attempt deadlines and frozen
  states.
- R-AGKEP, R-2K0SM, R-89MR5 preserve explicit retry, actor revival and the other provisioning retry callers.
- R-H1KS5, R-H7FQC, R-VHDXM, R-VDBMV, R-PGBW2, R-Z4DX3, R-74XK6 preserve actor ownership, coherent status and protection
  against stale results.
- R-HG9BC, R-FQ3VN, R-4B4CD, R-YFKMM preserve independent sessions-route resolution, advertised-key checks and
  comparison with the confirmed peer.
- R-0AYHN, R-DMXPN, R-27MHZ, R-5JEKM preserve identity, version and existing-supervisor outcomes.
- R-6WP69, R-6F85B, R-ZXJSR, R-R4XDT, R-VCJH0, R-5PK8W, R-8R68W, R-NNKM3 preserve automatic-update results, eligibility,
  slots and preflight handling.
- R-9ZQ3Y, R-2CZJV, R-AYWDD, R-0JGEP, R-7PNC1, R-FAQTN, R-XJVWX, R-D7K2G, R-VBSGD preserve question and progress
  presentation.
- R-N7GHQ, R-AHFM9, R-09A25, R-1QVQG, R-R9RPJ, R-WWEPC preserve host isolation, responsive removal, terminals, status
  and fleet limits.
- R-JC44E, R-2SENP, R-PPPBX, R-S6GA7 preserve accepted-work ownership and bounded replies.
- R-0GZCQ, R-2N1JJ, R-CZJE4, R-BN9KY, R-SDPP7 preserve actionable failures, fault isolation, trust and bounded metadata.
- R-STXSN, R-SMCM7, R-F64VS and R-4DGJ9 keep product rules authoritative and confirmed decisions consistent.
- R-RKE1Q — removal during a pending sign-in check.
- R-NEN0F, R-QPEP8, R-JWFRY — refusal refresh, existing offers and duplicate identity protection.
- R-CF9KE, R-X5SGW, R-AN2DN — current connection phase, progress marks and question-scoped chimes.
- R-AF6SM, R-KMQPJ, R-B9GGV, R-F2WFM, R-M1XH1 — normal connection acceptance and acknowledgement deadlines.
- R-Q11V7, R-6DKB4, R-R70J7, R-07KG1 — unchanged SSH access, transport policy and private helm state.

### Must change

In the PR changing each behavior, edit the following clauses in summary and detail together, retaining unrelated
qualifications. Check history, record lasting decisions in the owning HISTORY, update enforcement references and run
`python3 -B scripts/spec-for check`. These edits follow directly from the adopted behavior. The wording is proposed.

- R-SWJ9D currently says “A sessions sign-in question open during provisioning's Attach keeps its own deadline: Attach
  waits for it, then gives the supervisor its ordinary 30 seconds; a cancelled or expired question ends the run with
  Sign-in needed.” Replace that clause with “Provisioning's Attach waits without interrupting a prompted sessions SSH
  sign-in, even if it was already underway and its question has closed. SSH keeps its own deadlines. The supervisor gets
  its full 30 seconds once sign-in succeeds. Cancellation, expiry or sign-in failure after a question ends the run with
  Sign-in needed. Ordinary retries keep their limits.”
- R-CGPVE currently says “SSH preflight has its own deadline (20 seconds for sessions, 15 for setup), replaced by two
  minutes per SSH question; after an answer, SSH has at least that ordinary time again. Expiry after a question ends the
  attempt and stops automatic retries.” Replace that clause with “SSH preflight starts with 20 seconds for sessions or
  15 for setup. Each question or notice gets two minutes, except that replacement browser-check links share the first
  link's deadline. After an answer or a notice ending while SSH continues without another link, SSH keeps the longer of
  the remaining question time and its ordinary allowance. Expiry before any question or notice is an ordinary failure.
  Expiry afterwards ends the attempt and stops automatic retries.”

### Concern checks

Existing SSH only. Opened `CONTRACT/hosts-connection.md` and the client, manager and provisioning contracts for
credential lifetime and cancellation. Only the internal service wait changes. No new connection, trust, credential or
destructive decision. Keep R-CGPVE detail, enforcement and history unchanged. Its summary correction records the
existing deadline. In R-SWJ9D retain the noninterruption clause and clarify the detail. The wait covers the same
sessions sign-in through authentication, including the time between questions and after the last answer. A question or
notice can open and close between Attach's observations. The service window starts when that sign-in succeeds. An
unprompted attempt, a reused master, an ordinary redial or a change in reported progress does not renew it. SSH's own
deadlines are R-CGPVE.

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
