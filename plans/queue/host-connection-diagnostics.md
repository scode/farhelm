# Show why a host connection failed

## Goal

A Tailscale status command exited 0 but printed “The Tailscale GUI failed to start: Cannot run Tailscale GUI. Another
instance is already running.” The app showed a JSON parse error after two separate Details actions. Make the real host
connection failure inspectable and copyable in one click. Cover the commands involved in connecting, including
unexpected stdout on success. Keep the cause visible while retrying. Leave unrelated setup commands, desktop PATH
recovery and the existing Tailscale CLI mode fix alone.

## Settled choices

The maintainer wants the actual error as in a terminal, including unfamiliar errors. They chose “Show SSH’s actual error
every time” even after a password or verification code prompt. They accepted that SSH itself can print sensitive text.
They chose only the clicked host with global Details off. The approved text below supersedes the old cutoff. No launch,
trust, authentication or retry policy change. Opus 5.5 high per PR, no release highlight.

## Implementation outline and acceptance

### PR 1. Keep the last failure with the host

Extend the helm’s existing command observation, host manager and pushed host view. Retain the last completed failure in
memory through backoff and both manual and automatic retries, separate from the current stage. Clear on success, removal
or a different target or incarnation. Replace on a new failure or distinct refusal. Keep dedicated states and remedies,
including ownership, local socket, environment and version failures. Give the step and whether SSH ran for it.
Distinguish sign-in from dialing the supervisor. SSH starting proves neither authentication nor contact with a
supervisor.

Keep the local diagnostic alongside guarded host status. Include changes to that evidence when publishing a refresh,
including a new retry ladder or an intervening question. The manager logs failures and session refusals reuse
`last_error`, so neither can carry the new private details.

Extend Tailscale’s existing preparation and status command and the manager’s SSH failure detail. Include actual command
evidence as approved below. Inspect unexpected stdout even on success, preserving unfamiliar errors. Distinguish error
text from status data and protocol frames. No allowlist of familiar messages. Keep SSH’s existing line cap, escaping,
evidence precedence, remote start advice and independent logging budget. Exclude expected negative master checks and
errors recovered within a successful attempt.

Include Podman place and status commands that prevent a connection. Preserve public probe reasons and the SSH session
limit hint even on the last identity read. Keep manager environment, identity proofs and structured data private.
Expected absence is a status. Preserve all status and identity checks. Exclude unrelated build, provisioning and
credential operations.

For a failed host connection, use the interactive child's existing stderr drain even after a prompt. Carry the bounded
error and observed exit status through the Sign-in needed path. Keep the answer path separate. Never add the answer,
keep it to scrub output, or feed the new GUI text to tracing, persistence or agent refusals. Isolate the new detail from
generic logged errors. Keep the new type’s Debug safe and avoid printing containing payloads. Preserve the existing
post-question cutoff for other uses such as provisioning. Preserve the successful master check even after an error.
Account for a failed final check and a missing master after exit 0. Use the existing bounded tail without interpreting a
sign-in exit as a remote supervisor exit. A cancellation or expiry is identified only when known. Preserve explicit
retry and its durable freeze. After restart the freeze alone cannot explain the failure. Reuse transient host data and
the in-build GUI channel, updating both ends together. No supervisor wire or database change.

### PR 2. Open the failed host directly

Build on `show_attention_host`, `HostsPanel::reveal` and the existing evidence view. Both the attention row and its
Details action open Hosts with the selected failure in view, even when scrolled away, folded progress or global Details
off would hide it. Preserve menu focus, the filter, acknowledgement and the global preference. Keep that row’s failure
exposed through retries without expanding others. Keep only the disclosure choice locally, independent of one-shot
scrolling. Keep existing attention precedence. Use the normal Copy control and clipboard ordering for exactly the
displayed diagnostic. Preserve ordinary diagnostics for session-owned hosts. In Hosts and on the unavailable session
card, describe sign-in accurately. Include actual SSH errors where available. If there is no text, show known status or
cause. With no evidence say sign-in did not finish. Never deduce a bad password or an unanswered prompt from exit 255 or
the frozen state.

### Evidence

In the owning PRs exercise an actual fake Tailscale command returning the GUI error on stdout and exit 0 through the
one-click path with a blocked retry. Check visible text, status, command, stage, Copy and the unchanged switch with
multiple hosts. Cover unknown messages, truncation, escaping, credentials, non-error data, retry replacement and
clearing. Exercise SSH before and after a question, including a synthetic echo, an unrelated error, silent exit,
cancellation, expiry and restored state. Check the displayed output and prove the new details do not leak into logs,
stored state or agent replies. Keep setup’s previous behavior. Feed the host data produced by the fake command through
to the GUI test. Building its input from the expected error would miss regressions in the helm. Use existing fixtures
without real networks or modifying the test process environment.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/host-connection-diagnostics` after claiming. Follow `plans/.agents/outside-files.md`,
"Files outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the
whole log and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off.
Follow `plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any
later decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-host-connection-diagnostics-watchdog.json`
in the executing checkout's parent directory outside the record. Reconcile an earlier fresh sampler first. Stop it via
recorded handles where possible or its verified status PID before starting your own. Never run two against one file.
Record paths, handles, delivery method and running state in the log and each handoff. Ignore unrelated callbacks.

Run `observe --status <file>` first and `sample --status <file>` second. Sample every 60 seconds with one `--path` each
for checkout root, home, system temporary directory, status directory, session scratch and any additional worktree or
build on another filesystem (restart to add it). Keep default thresholds. Disk alerts below 5 GiB (a quarter on disks
smaller than 20 GiB) or below both 10% and 20 GiB. Memory including cgroup alerts below both 10% and 4 GiB. Expect
another alert at each further quarter lost and one on recovery.

- In Claude Code use paired 30-minute Monitors. Treat every line as a notification. Rearm both on expiry or restart,
  observer first, then check. Unexpected exit is a failure.
- In connected Codex use separate `skillette-codex-wake-on-exit` runs, observer with `--exit-on-event`, then sampler.
  Check and keep working. Acknowledge each matching callback at turn boundaries. Rearm an observer on exit 10. On STALE
  also stop the hung sampler by handle, inspect its output for alerts and restart sampling. Sampler exit is a failure.
  Use owned handles to stop both on close.
- Before real monitoring each session verify with fresh scratch files and `--interval 5` through the same mechanism.
  Prove `--synthetic-alert` delivers ALERT, killing a test sampler by its recorded PID reports exit, and an observer
  started before a `--stall-after 2` sampler reports STALE within two intervals of the missed sample. Stop the test
  runs. If verification fails or neither method is available (including one-shot Codex), log why and use a plain
  background sampler with boundary checks. No timed polling or longer interval.

Run `check --status <file>` after arming, before each workload launch including on resume, on delegate returns, at PR
boundaries and at handoff. ALERT, WORSE or shortage pauses launches. Free owned gated workspaces and caches, wait for or
stop the responsible delegate, and check again. STALE, ERROR, unexpected exit, missing Deno or unreadable data also
pause launches until monitoring works and check passes. Stop hung samplers before restarting. Log unresolved shortages
or repeated startup or read failures as blockers and leave launches paused until the next natural boundary. RECOVERED
and FRESH need only a check. Stop owned monitors at close.

### Scope and delegation

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active, stop
that mode under the repository's explicit no-workhorse instruction. Never send your work to a weaker model or lower
effort. Consider same-model, same-effort agents for independent work where useful, isolating conflicting writes in
separate worktrees or jj workspaces and integrating yourself. Use native agents or `scode-harness-shellout` when the
demanded model is unavailable natively. You own the stack. The required resume check, cold reads of blocks and reports,
spec-compliance and user-facing text reviews in `plans/AGENTS.md`, "Sub-agents this file requires", and the review gate
below retain their own requirements.

Before a substantial departure or another round of repeated repairs to the same component, reassess necessity with a
fresh reader at your own model and effort. Reuse a suitable independent checkpoint. Give the request, decisions,
outline, current diff, proposed change, reason, simpler alternative ruled out and a private findings path. Use this
charter.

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

Keep delegated tasks within the outline. Have agents report new dependencies, checks and incomplete work without
building unapproved mechanisms. Decide in-scope forks including close reuse decisions after reassessment. Remove
unnecessary machinery. Follow the agreed scope if narrowed and remove excluded work and gates. A scope increase,
weakened guarantee or omitted requirement needs an agreed fallback or explicit decision. Neither a review nor the log
grants approval. Continue independent work, then block under step 10 when required. Never ask questions or offer
optional work in conversation. Decide and log or block. Report caveats and possible follow-ups.

### PRs and review

Use `jjstack` and steps 6–11 of "Executing one plan". Build a linear stack of small coherent draft PRs on the step 6
base from `main@origin` or this plan's own resumed PRs only. Stay on that base through delivery. Use
`plan/host-connection-diagnostics/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed
work. Avoid temporary churn. Follow root `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and
validation" and the instructions for touched paths. Give test reviewers the full test-authoring checklist. Keep tests
from changing the runner's environment. Leave the live installation, website docs and screenshot specs alone. Never edit
`plans/` by hand. Remove the covered TODO in the last PR.

Before finishing each PR require one fresh-context **Opus 5.5 at high effort** reviewer. Supply the actual checkout
root, range or bookmark, acceptance criteria and private findings file. Give this charter. Review correctness including
bugs, missed cases, invariant breaks and wrong behavior against acceptance criteria. Assess design fit, simpler
alternatives and idiomatic code in each language. Write findings to the named file, most severe first, with path, quoted
code, problem and smallest fix. Change nothing else and touch no VCS state. Address findings before moving on.

Check claim and push records before each bookmark push. Never mark ready or merge. Done means the open PRs together meet
the goal and latest decision, each through its review gate. Follow step 11 for the whole stack, required wording review
and report, then close per step 12.

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-SMCM7 — Record only an actual confirmation.
- R-F64VS — Surface conflicts with confirmed decisions.
- R-4DGJ9 — Reconcile any changed confirmation with its other contracts.
- R-KT45S — Remote text grants no authority.
- R-48XTJ — Keep provider decisions exhaustive at the existing owners.
- R-R73TB — Classify exits only within their evidenced layer.
- R-YNDD0 — Preserve host-attributed tracing.
- R-AC1JV — Keep logs off protocol stdout.
- R-X0VQ2 — Preserve the reconnection trail.
- R-0GZCQ — Show a concrete actionable cause.
- R-KJ5VF — Share disclosure and copy behavior.
- R-039HR — Preserve path refusal and never act on display conversions.
- R-2N1JJ — Keep other hosts responsive.
- R-CZJE4 — Contain failures to their host.
- R-S4PS3 — Preserve cross-host security even under hostile input.
- R-0T985 — Preserve the local Unix account boundary.
- R-569FE — Protect against hostile output and ordinary mistakes.
- R-BN9KY — Keep untrusted text and secret redaction independent of sender trust.
- R-8E43S — Keep the local reopen-app remedy separate from evidence.
- R-JHRV0 — Include session-owned hosts.
- R-SD8RV — Keep real destinations behind aliases outside details.
- R-8NGCK — Keep current node resolution.
- R-FQ3VN — Preserve key verification and actionable refusals.
- R-J6JCW — Changing Tailscale still reconnects with existing guards.
- R-NEN0F — Keep identity mismatch explicit.
- R-JWFRY — Name a duplicate's other entry.
- R-QPEP8 — Preserve ownership refusal and Take over.
- R-8E8QE — Keep the rail's current phase.
- R-HJNNB — Keep bounded retries and periodic recovery.
- R-72Z0W — Keep the global evidence switch and shared menu.
- R-Q9DND — Hiding Hosts leaves operations running.
- R-V0EFW — Show SSH questions.
- R-REZPK — Preserve askpass and Tensorlake's no-prompt rule.
- R-K0SBY — Freeze after questions, retry earlier failures normally.
- R-1DB87 — Preserve question controls.
- R-1664T — Respect manual and automatic question focus.
- R-HHDYN — A host cannot compromise other hosts.
- R-JY959 — Preserve the existing logging allowance only.
- R-Q4HRN — Preserve session state and global Details choice.
- R-VQBJT — Header details switch remains unpersisted.
- R-84SW3 — Existing navigation back to Sessions still works.
- R-6SPBZ — Hide the attention list while in Hosts.
- R-TK8NV — No automatic opening.
- R-6V03Q — Opening Hosts acknowledges warnings.
- R-13RXQ — Acknowledgement retains diagnostics.
- R-0JGEP — Keep running updates folded.
- R-7RRYK — Preserve success folding and failure expansion.
- R-ZCG2R — Preserve setup and uninstall folding.
- R-7PNC1 — No new working-row action.
- R-9ZQ3Y — SSH questions keep priority.
- R-2CZJV — Preserve progress and required-update precedence.
- R-9Z36J — Connecting alone requires no attention row.
- R-JPHQX — Existing problems still offer Details.
- R-FAQTN — Keep ordinary retries quiet.
- R-6KH77 — One row per host.
- R-M37S7 — Preserve menu invalidation on movement.
- R-7M61P — Keep last-read state on registry refresh failure.
- R-CF9KE — Avatar reports the live phase.
- R-PQK43 — Preserve ordinary diagnostics even without an avatar.
- R-07RYQ — Escape host-supplied display and accessible names.
- R-ZTSHZ — Keep compared identities unambiguous.
- R-4MRGE — Remote-supplied commands get no trust.
- R-Q11V7 — Keep SSH authentication unchanged.
- R-XJC7V — Never disclose or repurpose the Tensorlake key.
- R-75P3H — Preserve gateway identity and proxy handling.
- R-XYM7C — Keep API keys out of ordinary errors and logs.
- R-1JGRX — Copy supersedes a pending file copy.
- R-3FK26 — Clipboard failures remain silent.
- R-SPM3V — Keep the working-clipboard assumption.
- R-4YZ96 — Copy keeps the window responsive.
- R-08DR0 — Keep the unreachable card's diagnosis, remedy and metadata.
- R-5Z5D9 — Refuse without queueing under existing exceptions.
- R-4S0RT — Preserve deletion progress, failure and Retry.
- R-G9KB0 — Copy acts on the shown target.
- R-J5DDH — Rebuild from the helm on reconnect.
- R-KD04V — Drop transient disclosures on UI reset.
- R-R6TZG — Make warnings and status accessible.
- R-1AA63 — No focus theft by a retry.
- R-8E0C9 — Respect intervening input.
- R-2A0B1 — Preserve startup question focus.
- R-AMC9A — Keep later questions waiting except existing handoffs.
- R-1V053 — Keep pending questions reachable.
- R-W4PPP — Keep scroll regions keyboard accessible.
- R-HHRNV — Retain macOS button navigation.
- R-4J7VJ — Give Copy hover help.
- R-C3KTG — No GUI dependency on the helm.
- R-07KG1 — Use the existing GUI boundary.
- R-1CA9Z — Route each GUI concern through its owner.
- R-T2TN6 — Keep automated GUI coverage.
- R-8MRC4 — No GUI threads, sleeps or system clock.
- R-4K6V3 — No detached feature tasks.
- R-G645K — No callback unwraps.
- R-F8C4B — Use foundation modules.
- R-SAMRN — Key controls by domain identity.
- R-RQX27 — Inject test dependencies.
- R-HSMRA — No external waits on GPUI's test scheduler.
- R-T7BJX — Render and drain outside updates before assertions.
- R-VE9DD — Use real text metrics for layout-dependent tests.
- R-9CBSD — Test focus reactions in active harness windows.
- R-A9CWW — Allow flexible evidence text to shrink.
- R-PJQMQ — Keep the local host's only remedy.
- R-D7K2G — Keep form lifetime and automatic opening guards.
- R-VBSGD — Share status with the rail.
- R-1WSEW — Preserve routine environment transition handling.
- R-936S3 — Dismiss only optional updates.
- R-EQYJ5 — Preserve environment and credential problem classification.
- R-7KPFS — Retain HostText typing.
- R-BHA03 — Use the escaping element.
- R-3K9DF — Never save escaped presentation as a host value.
- R-V21EK — Isolate host text direction.
- R-N9C6S — Compose host values via HostSentence.
- R-95RYK — Escape help and accessible descriptions.
- R-NJES0 — Label, help and role the Copy button.
- R-CEG08 — Use shared click activation.
- R-KB6F9 — Count every clipboard write.
- R-ZXHK1 — Keep theme tokens and component goldens.
- R-WEG51 — Keep help at the sidebar edge.
- R-J71VR — Use only the focus coordinator.
- R-4XB1H — Preserve nearest focus reveal.
- R-57V6P — Use `focus_control` for a deferred page result.
- R-895Y0 — Decline stale focus moves.
- R-PQZHY — Use pushed state.
- R-TA0MY — Follow the current store after reset.
- R-H800G — Keep no private GUI copy of shared error data.
- R-4NHYT — Never branch on refusal prose.
- R-542A7, R-DG7E9, R-AGKEP, R-2K0SM, R-Y54PP — preserve ladder, single retry, re-probes, freezes and revival.
- R-NCM7A, R-H7FQC, R-H1KS5, R-VDBMV, R-PGBW2, R-YFKMM — preserve entry and current target, atomically publish state and
  client.
- R-6Y9YG, R-Z4DX3, R-D77PC, R-CGPVE, R-TJX56, R-X35DS — preserve deadlines, stage evidence and cancellation.
- R-PY2WX, R-S0XTZ, R-GZX6D, R-M7MR8, R-57E84, R-BZN5Z, R-AXV8P — preserve independent bounded relay, internal evidence,
  escaping and attributed logs.
- R-H2BKR, R-XWR3K, R-V5KSH, R-18MN3, R-WAPH7, R-9T0QR, R-NH767 — preserve evidence precedence, exit categories,
  uncertainty and exact or descriptive remote remedy.
- R-QG53M, R-2CT9W — keep local socket evidence separate from the app's reopen remedy.
- R-1CMJN, R-9RGY3, R-MX1T3, R-ZE16Y — protect answers, waiting and durable freezes.
- R-RRYM6, R-17698, R-Q2R2Z, R-RKE1Q, R-R1GH5 — preserve prompt ownership and focus.
- R-4B4CD, R-B9B3D — preserve Tailscale discovery, CLI mode, bounded resolution and trust checks.
- R-7NBWR, R-N7N6P, R-QMF7T, R-SKG2F, R-07TAA, R-J37MS, R-S63TE, R-VE1SC, R-G3SZD, R-Q7XMP — preserve route, SSH
  arguments and unshared diagnosis.
- R-A4PAR, R-YAGP2, R-3WMEJ — preserve local versus nested container evidence and session-limit hints.
- R-SD2SR, R-R2288, R-CMWQX, R-YZ5FS, R-7KD19, R-Z8CBT, R-MB905, R-3RFY3 — preserve provider evidence and fallback.
- R-0GR9Q, R-H9ZJQ, R-C2J4H — keep provider decisions in exhaustive homes.
- R-K156Q, R-6E0GJ, R-DRFP1, R-FS03P, R-VHDXM, R-9WKD8 — preserve dedicated states and guards.
- R-SRMYE, R-AF6SM, R-KMQPJ, R-GC02T, R-7H7DZ — preserve hello and skew refusal.
- R-85V5V, R-SCV1R, R-1QASV, R-KC3RE, R-6DFVM, R-51PNZ, R-TD045 — preserve refusal equivalence, stale metadata, trust
  and confidentiality.
- R-3FF5Q, R-EH422, R-HV1DK, R-1QVQG, R-AHFM9, R-AW509 — preserve whole host updates and independent sessions.
- R-G048R — Short names can coincide. Use them only for display. Never select a host by one or save a derived alias.
- R-NY7J3 — A superseded file copy keeps its skipped status semantics.
- R-4QMTF, R-8AQQD, R-AXZPT — Use standard controls and focus scrolling.
- R-NY4Y2, R-PFA82, R-SHJD9, R-ZE775 — Read current pushed host data. Keep only the disclosure choice locally.
- R-RMDS0 — Keep command data out of agent discovery JSON.
- R-JB20V, R-DCX45 — Keep the session, query and warning evidence intact.
- R-TNNA4, R-X5SGW — Keep the live phase and latest registry qualification.
- R-CM77P, R-1JGF5, R-J21MP — Keep folded progress and access to the full error.
- R-BTJAS, R-236HN, R-8VXDR, R-S21X7, R-AYWDD, R-XJVWX, R-GE1TY, R-H9CKS, R-TH874, R-J1X1F — Preserve attention
  ordering, precedence, cues and menus.
- R-1X954 — Preserve proportionate desktop hardening against compromise and impersonation.
- R-AN2WP, R-6DKB4, R-R70J7, R-2RE4K, R-D2FPQ — Preserve transports, key handling and SSH options.
- R-9KBGZ — In a compared identity show only graphic ASCII except `<`, `(` and `)` literally. Escape spaces and give
  compact forms their full names.
- R-XWXS5 — A control constructor’s visible description counts as its hover help.
- R-DKCFE — Keep attention rows scrolling within the lesser of 280 px and 45% of the column height, with heading and
  actions reachable.
- R-3G09N — Only the layer manager draws overlays.
- R-35JH4 — Unsolicited work opens no layer over the user’s work.
- R-SH3DN — Close an overlay when its subject disappears. Movement alone keeps it open.
- R-231M2, R-QT6FT, R-FY6S1, R-0NXFM, R-SJP4K — Preserve route, sign-in and container diagnostics.
- R-DZNEH — Keep Tailscale resolution and CLI behavior.
- R-FP9RZ, R-PBV73 — Retain separate refusals, aliases and remedies.
- R-JS8RW, R-RACCN, R-359X4, R-M3X3G — Keep path remedies separate and protect secrets.
- R-T7Y68, R-V13MW, R-SWJ9D — Maintain provider and setup boundaries.
- R-59V36, R-17MA0, R-APDH7, R-TNCXY — Keep GUI updates ordered and protocol ownership unchanged.
- R-SGMFC — Limit SSH error lines to 128 raw bytes each before bounded escaping. Keep current stderr out of live
  progress.
- R-5MTN3 — Keep the diagnostic on one shared host-view type in farhelm-proto.
- R-W88EW — On cancellation kill the SSH process group before closing the helper connection.
- R-8G6T1 — Keep the 45-second version-skew re-probe.
- R-R1PFW — Project agent discovery from the existing listing without the GUI diagnostic.
- R-ZXKT0, R-NJ35R — Discard stale evidence on retarget or removal.
- R-X9NQB, R-Y6P3D, R-M8TK3 — Preserve update actions and dismissal.
- R-A3JGM, R-15A3P, R-W45YC — Preserve version distinctions.
- R-SDPP7 — Bound the last failure.
- R-6HYTC — Preserve unshared sign-in limitations.
- R-8HBF7 — Keep one ordinary actor for the environment.
- R-YVY2M — Interpret Podman command output at the provider boundary.
- R-JXS9S — Use the provider's status result.
- R-98BXK — Keep unknown answers separate from unanswered checks.
- R-K6QAM — Preserve every environment state and its reason.
- R-BJG4Y — Never dial an unknown state.
- R-JXX48 — Preserve the single start and explicit Resume on failure.
- R-EKE6Y — Reading details schedules no probe.
- R-PD32Z — Keep readiness and its feed notifications separate from connection failure.
- R-B0FVE — Use the place's local or SSH base route.
- R-A7PQ3 — Discard checks against superseded settings.
- R-5AQEC — Preserve same-shell verification.
- R-M94MJ — Only proven command results count as Podman answers.
- R-PZCF1 — Missing proof leaves status and cleanup unanswered.
- R-PPSYS — Keep the one refresh on identity mismatch.
- R-2CNX9 — Preserve the absolute path and environment scrub.
- R-FV4SS — Keep the manager's proxy values private.
- R-45WQF — Session-owned containers keep Hosts and attention without a rail icon.
- R-CWJ7Q — Keep runtime eligibility independent of new-work refusal.
- R-0H1RR — Identify local exec separately from exec through SSH.
- R-8HYVR — An unverified container remains unanswered.
- R-S51VJ — Preserve old bindings without recorded identities.
- R-27AG8 — Show start failure and Resume on the unavailable card.
- R-4Z3DG — Keep credentials out of logs and arguments.
- R-N7GHQ — Clipboard and probe work cannot block other hosts or sessions.
- R-STXSN, R-765KA — Follow the product part and its specific exceptions. Surface a conflict.
- R-7NVTN — No new startup sweep or lock.
- R-AXJCJ — Keep diagnosis available without a terminal.
- R-7RVP9, R-X654M, R-9TEP1 — Keep the same links and outbound connections.
- R-3SF5E — Preserve the supervisor’s hello and actual version on mismatch.
- R-R9RPJ — Terminal traffic stays independent of slow host work.
- R-PKRT6, R-E8CPJ, R-ADKGZ — Preserve ordinary diagnostic access and restricted listing for sandbox and container
  hosts.
- R-3B3G0, R-0H0EZ — Keep the one automatic start. Stopped stays distinct from Suspended.
- R-XJNJ2 — Preserve creation-time proxy inheritance.
- R-RVVD7, R-GF2M4 — Keep focus and scrolling on the unavailable card. Preserve the existing question exceptions.
- R-01W00, R-QTZK0 — Keep accessible status and hover help consistent and help positioned at the visible control.

### Must change

#### Approved on 2026-12-19

In PR 1 implement the data boundary, including sign-in, and update the two rules below with matching detail and
headings. Keep this exception paired with its implementation. In PR 2 complete disclosure and add the combined display
and Copy rule. Record approval with IDs in spec history in the corresponding PR. Use the approved wording verbatim.

R-9242Z in `crates/farhelm-helm/src/client/INTERNALS.md` currently says “The interactive command's output after the
first question is discarded, because the remote exchange can echo an answer back.” Replace it with the following.

> For a failed host connection, show interactive SSH’s error text in the local GUI and Copy even after the first
> question. Use the same bounds and escaping as for other SSH errors. Keep this output out of logs, persistent state and
> agent replies. Continue discarding post-question output for other uses.

R-9AFPY in `CONTRACT/hosts-connection.md` currently says “Answers to sign-in questions are sent to SSH without being
stored or logged.” Replace it with the following.

> Farhelm sends answers to SSH without saving, logging or adding them to diagnostics. If SSH itself prints an answer in
> its error text, that text can appear in the local GUI and in what the user copies. Farhelm does not keep answers to
> search for them in command output.

New command rule in `CONTRACT/hosts-connection.md` (no current rule). Keep both paragraphs in the summary or explicitly
cover the exception there.

> When a local command prevents a host connection, Hosts shows which step failed, whether SSH started for that step, the
> executable and arguments, the exit status when available and the command’s actual error text. Include unexpected text
> on standard output even on exit 0. Show unfamiliar errors too. Bound the excerpt, mark truncation and escape control
> characters. Copy gives the user the same diagnostic.
>
> Omit credential values Farhelm supplies. Do not append the process environment, dump Tailscale status or SSH
> configuration, or quote protocol data as an error. Show SSH’s actual error even after a sign-in question. Preserve the
> other protections for secrets. A user’s own script can print sensitive text in its errors. Farhelm does not try to
> infer every secret in arbitrary text. Keep the new command details out of agent replies and logs. The existing SSH log
> relay is unchanged.

#### Direct consequences of the request and existing contracts

PR 1

- In the helm client CONTRACT add the missing dependencies on `crates/farhelm-helm/src/manager`,
  `crates/farhelm-helm/src/environment` and `crates/farhelm-proto/src/gui_api`.
- In the manager CONTRACT, R-SKZ9H currently goes from “**version-skew**” to “**identity-mismatch**” and ends the
  environment list at “Podman's distinct stopped/start-failed state”. Insert “**owned-elsewhere** when another helm owns
  the host (R-QPEP8, R-Y54PP).” after version skew and add “Environment hosts also have **deleting**, including a sealed
  host whose deletion failed (R-9WKD8).”
- In Tensorlake INTERNALS, R-DCCVX, replace “Why: a host's failure text is ssh's stderr tail, and OpenSSH logs a
  server's disconnect reason below `ERROR`.” with “OpenSSH logs the server's disconnect reason below `ERROR`. Host
  connections keep that evidence for diagnosis. R-SGMFC limits what reaches the user.” Align the local comment in
  `tensorlake/ssh.rs`. Keep log levels unchanged.

PR 2

- Pin the new command rule by its minted ID in `crates/farhelm-helm/src/sessions/CONTRACT.md` via `implements_rules`.
  Its agent refusals share the host error path and must exclude GUI-only evidence.
- Add beside R-HJNNB in `CONTRACT/hosts-connection.md` (no current rule) “For a failed host connection, Hosts identifies
  the failed step and whether SSH started for that step. Within the running helm the last failure stays available
  separately from current progress through backoff and automatic or manual retries until the connection succeeds, a new
  failure replaces it or the target changes.” Detail “SSH can run during sign-in before the helm opens the supervisor
  connection. Starting SSH alone establishes neither login nor contact with a supervisor.”
- In `CONTRACT/hosts-ui.md` keep R-QSNZS “Details, or a press on a row outside its button, shows Hosts with that host's
  row in view and its menu toggle focused; the session filter is unchanged.” Append to summary and detail “The target's
  last connection failure, if any, comes into view even with the details switch off and stays exposed through retries.
  The switch keeps its setting.” Preserve acknowledgement and manual opening.
- Keep R-NBDPZ “Every expanded host row shows phase words (Connected included); actions open from the row or avatar
  menu; details show per-row facts (list in detail).” Append to summary and detail “Hosts offers Copy for the connection
  failure as displayed, including when opened from the attention list.”
- In the GUI hosts CONTRACT declare the existing launcher/launch dependency and add missing pins R-08DR0, R-1JGRX,
  R-3FK26, R-SPM3V, R-4YZ96 and R-PQK43.

### Concerns

- R-3BX7G — The in-build GUI host view carries new transient data. Check the GUI API and helm-client contracts together.
  No cross-version supervisor wire, framing, hello or fixture format change.
- R-6D400 — No running host, adoption, replay or checkpoint change.
- R-RDJKN — No site fetch or feedback change.
- R-ZM4W8 — No persistent field or restart change. Only the existing freeze survives.
- R-QMPWJ — No new launch path or input to running or resumed sessions.
- R-C5698 — No installer, bundle, updater or release layout change.
- No agent CLI or terminal change, new connection, credential exchange, trust decision, destructive action, lock or
  sweep. No new harness or provider branches.
- Disclosure does change. Checked `CONTRACT/security.md`, `CONTRACT/global.md`, `CONTRACT/hosts-connection.md`, client
  sign-in, GUI host text and logging rules. The exception applies only to external error text displayed locally and
  copied by the user.

## Release note

No release note needed.
