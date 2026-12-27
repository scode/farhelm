# Show early host output in provisioning reports

## Settled request

- **Show early host output in provisioning reports.** For Setup, Update and Uninstall on SSH and Tailscale, distinguish
  status 255 after output before command start. Prefer specific SSH failures, retain ordinary timeouts and confine a
  short stdout excerpt to the in-app report. From plan `ignore-remote-shell-startup-banners`.

## Implementation and acceptance

In crates/farhelm-helm/src/provisioning/backend.rs, both failed handshake paths call SystemBackend::probe_ssh_failure.
Keep observed 255 a transport failure. A typed nested_session_failure, command-start evidence (stderr.command_started or
startup.matched()), actual connection or login errors and applicable probe_sign_in_unavailable guidance retain priority.
Do not assert a failed login from 255 alone after a greeting. Retain stderr.diagnostic() including unfamiliar errors,
and the literal status. Plain diagnostic stderr alone is insufficient reason to drop the greeting. Avoid a second SSH
stderr parser. Show concrete evidence ahead of generic advice, and avoid claiming to know why SSH exited.

For ordinary SSH including Tailscale, use the existing RemoteRoute::may_show_setup_stdout eligibility,
StartupState::failure(false) and startup.excerpt() from ssh/startup_banner.rs. Reuse BackendFailure::startup for
readable early EOF and overflow with observed 255. Keep forced binary replies out of shell advice and quotes. No
marker-only fragment, silence, skipped greeting or post-marker data qualifies for the new excerpt. No extra wait for a
natural exit after overflow. Leave the existing bounded broken-pipe drain and ordinary timeout paths alone.

Preserve is_startup_failure() through wrappers. Offline Uninstall in provisioning/service.rs otherwise replaces the
probe failure with not_connected(). Keep the app path via rendered_for_app and provisioning_error, including
revalidation progress. Display, Debug, wrapped error chains, automatic Update logs, agent replies and environment
failures never get the excerpt. Do not duplicate the app formatter. Leave CommandResult::resolve_remote_status and
installed_version alone. Generalizing to arbitrary commands would alter the handling of transport errors and risk the
Tensorlake readiness retry. Session connections have their own command-detail and timeout rules.

### Tests

In provisioning.rs, a_startup_exit_is_neither_absence_nor_an_unreadable_version currently requires both the probe and
installed-version check to hide the greeting at 255. Split that expectation. Retain the 75 and 3 checks. Reuse
ScriptLauncher::with_startup, startup_output_reaches_manual_update_but_not_automatic_update_logs with trace capture,
offline_uninstall_keeps_startup_failures_at_probe_and_inspection and
confirmed_uninstall_keeps_the_startup_excerpt_during_revalidation. Exercise a prepared Tailscale probe as well as
user-config SSH. Check status, stderr, useful advice, escaping, NUL, clipping, no marker/status records, no
authorization of installation or removal. Keep coverage of concrete SSH evidence, silence, a skipped greeting, command
already started, ordinary timeout after output, mux refusal, withheld environment output and fixed secret failures. In
backend.rs reuse LoginShell and a_probe_transport_failure_after_login_keeps_the_exit_and_diagnostic. Use stand-ins and
deterministic observations.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/explain-ssh-probe-output` record with `cargo xtask records path plan/explain-ssh-probe-output` and invoke
`agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile with
the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-explain-ssh-probe-output-watchdog.json` in the parent directory of the executing checkout, outside the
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
Never build on another plan or rebase mid-run or before delivery. Use `plan/explain-ssh-probe-output/<nn>-<short-name>`.
Restructure the owning PR, including earlier runs, instead of stacking corrections. Apply step 9 before each push. Never
mark ready or merge. Only the queue script changes plan state. Leave `plans/`, docs pages and screenshot specs
untouched.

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

- R-R73TB, R-0GZCQ, R-BN9KY, R-07RYQ, R-H3RQE. Explain the observed failure, preserve operational evidence and escape
  host text. Keep private output out of logs and agent replies.
- R-D97SY, R-N62D5, R-WSWT6. Keep the marker, prefix limit, successfully skipped output, payload boundary and
  forced-command behavior. The SSH transport failure still wins. R-18MN3 and R-V5KSH concern session connections and
  remain unchanged here.
- R-3WMEJ, R-Q7XMP, R-6E396, R-4B4CD, R-HG9BC. Keep mux and socket diagnoses, ordinary probe options and Tailscale peer
  verification.
- R-2TYD7, R-6GT58, R-AY3TB, R-TXR86, R-XWR3K, R-36WYV. Preserve tagged command status, signal precedence, completed
  hello and skew. A failed probe never proves absence.
- R-TVFTQ, R-4V8Y6, R-FPR86, R-V0PFN, R-P5MAK, R-3ZEX9, R-C8FF5. Discovery and revalidation still gate all changes. An
  offline retry needs positive absence.
- R-6WP69, R-ZCG2R. Keep the usual reports and failure progress.
- R-48XTJ, R-EF0DR, R-9AFPY, R-9242Z, R-SGMFC — Use route eligibility, preserve forced-command diagnosis and protect
  interactive errors.
- R-FQ3VN, R-B9B3D, R-HMDVC, R-G0382 — Preserve peer and key checks, including at Uninstall.
- R-WAPH7, R-9T0QR, R-H2BKR, R-4G4QQ, R-7AFVB, R-X4H7J, R-RZVT2 — Keep timeouts, hello, socket evidence, reach checks,
  stopped-service requirements and remedies distinct.
- R-V13MW, R-MBRDM, R-YFS7C, R-ZXJSR — Preserve preflight, deadlines, signal priority and automatic Update reporting.
- R-ADE27, R-3Y1Y9, R-7KPFS, R-BHA03, R-V21EK, R-N9C6S — Keep errors out of saved warnings and use the existing escaped
  host text and direction isolation.

### Must change

Replace only the quoted spans. Keep all other clauses and existing enforcement citations. Add the regression test
citations where appropriate. These are settled diagnosis changes. No new disclosure surface or weakening of a security
rule. The R-XTWEW and R-D97SY history accepts the forced-command gap and the provisioning history gives no conflicting
decision.

- R-7WGKD in crates/farhelm-helm/src/provisioning/CONTRACT.md, summary. Current “After the session-limit and SSH exit
  255 diagnoses, explain remaining startup noise and advise silencing it.” Proposed “Keep specific SSH failures first.
  For a supervisor probe on an ordinary SSH host, including Tailscale, report early startup text even on an otherwise
  unexplained SSH exit 255. Other SSH exits 255 retain priority. Explain startup noise and advise silencing it.”
- R-7WGKD detail. Current “An SSH session limit (R-3WMEJ) or other SSH exit 255 wins.” Proposed “An SSH session limit
  (R-3WMEJ) or other specific SSH failure wins. Exit 255 remains a transport failure. If an ordinary SSH or Tailscale
  supervisor probe received startup text without evidence that the command started, report that text with an otherwise
  unexplained 255 and the host’s stderr. Keep the excerpt in the app alone. In every other case SSH exit 255 wins.”
- R-XTWEW in CONTRACT/hosts-connection.md, summary. Current “Other failures explain without quoting.” Proposed “When
  checking for a supervisor during Setup, Update or Uninstall on an ordinary SSH host, including Tailscale, report
  startup text before command start even on an otherwise unexplained SSH exit 255. Specific SSH failures take
  precedence. Other failures explain without quoting.”
- R-XTWEW detail. Current “A connection or login failure and a container host's SSH session limit take precedence.”
  Proposed “A specific connection or login failure and a container host's SSH session limit take precedence. During an
  ordinary SSH or Tailscale provisioning probe, exit 255 alone after early text does not establish that login failed.
  Keep the status and error text and show the short stdout excerpt only in the app.”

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
