# Document local prompt files and retries after lost replies

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7369, #7377. They are the scope of this plan.

- **Document prompt file names and lost replies.** Keep the CLI unchanged. Document the local Unix exception for
  --prompt-file and distinguish safe listings from possible duplicate effects after connection loss. From plan
  `agent-cli-errors-and-help`.

## Proposed implementation and verification

One spec-only PR. Check crates/farhelm/src/main.rs resolve_prompt_files, the readers it calls, existing parse-order
tests, and the lost-link tests in crates/farhelm-supervisor/src/service/agent_relay.rs against the text. No change to
parsing, diagnostics, approvals, session behavior, manual, message types or retry logic.

In CONTRACT/global.md R-039HR retain the general refusal, forbid acting on substituted bytes, and explicitly exempt the
exact local Unix file name used by --prompt-file. Require UTF-8 text. A diagnostic can replace invalid bytes for
display. Record the confirmed exception in spec-lore/HISTORY.md. In CONTRACT/agent-cli-launch.md R-CJ1T5 give the same
rule for create, ordinary spawn and template writes, retaining stdin and usual limits. The hidden agent prompt parser
uses the same path exception without enabling that command. No extension to attachments or launch folders.

In crates/SHARED/agent-relay.md R-ZTKTN replace the overstatement at the end with the queued connection loss cases from
R-66SF7, keeping the ten-minute fence and link retirement. Mutations get Timeout and require checking first. Say what
sessions can and cannot establish after a launch. Listings, links and notify keep Unavailable. Qualify the R-8K281
summary and heading to cover both duplicate effects in its detail. Preserve R-56C4C answer expiry and keyed retries.
Validate the specs and formatting. Remove the TODO in this PR. Leave the effort brief for review, reassess there via the
delivery report. No other findings in scope.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/agent-prompt-path-and-retry` after claiming. Follow plans/.agents/outside-files.md. If it
exists read the whole log, check it against VCS and open PRs and resume. Otherwise start fresh. Record consequential
decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-agent-prompt-path-and-retry-watchdog.json` in the executing checkout's parent, outside the record. Follow
that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log handles,
delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the earlier sampler
via its recorded handle or verified status PID before replacing it.

Prove delivery on fresh scratch files at five-second intervals with synthetic alert, sampler death and a stall after two
samples. Stop the trials. Start observe before sample. In Codex use separate skillette-codex-wake-on-exit runs with
--exit-on-event on observe. Acknowledge and rearm on events. In Claude Code use paired 30-minute Monitors and rearm both
together. If unavailable or verification fails, log why and run sample in the background with explicit check at launches
and boundaries. Without Deno pause launches. Sample every 60 seconds at default disk and memory thresholds. Watch
checkout, home, system temp, status directory and scratch. Restart with any additional filesystem used for worktrees or
builds.

Run check immediately, before each workload and at boundaries. Pause launches on shortage or monitor failure. Address
alerts by freeing owned finished work or stopping the responsible worker. Recover dead or stale monitors without
duplicate writers, check again and resume only when healthy. Log unresolved failures and follow the skill's retry
limits. Stop owned monitors at close.

### Scope and review

The requested behavior and the rules below bind the work. The outline is a proposal. Resolve routine choices within
scope and log them. Remove needless machinery. Before a substantial departure, or another round of repeated fixes to one
component, get a fresh independent reassessment at your own model and effort. Supply the request, decisions, outline,
current diff, proposed departure, reason, rejected simpler alternative and private findings path. Use this charter.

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

Keep delegated work within the outline. Have delegates report dependencies and incomplete work before building any
unapproved mechanism. Continue independent work. A scope expansion, weaker guarantee, dropped requirement or decision
only the maintainer can make without an agreed fallback requires blocking under plans/.agents/executing.md step 10.
Never ask in conversation, even for optional work. Put observations and possible follow-ups in the report. Neither a
review nor the log authorizes a change.

Use jjstack for a linear stack of small reviewable draft PRs. Follow plans/.agents/executing.md steps 5–12, starting on
main@origin or resuming this plan's own rebased stack. Stay on that base. Use
`plan/agent-prompt-path-and-retry/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections. Keep
claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording,
changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in
the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

Leave the effort brief, Status, direction, decisions, its review section and new TODOs to plan review. Stay within the
selected guidance and usability work. Leave changes to running work, permissions and user data for separate review. In
the delivery report reassess what this resolves elsewhere, whether a shared control would help and how much to take on
next, including stopping.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9 keep the exception tied to the explicit decision and reconcile both rules.
- R-765KA, R-0GZCQ, R-6AS5M keep refusals and diagnostic display separate from the path acted on.
- R-GB5BP, R-T5BK9, R-QHSGV, R-WB4DB preserve parse order, stdin, hyphen syntax and template text.
- R-HTJXG, R-83CE3, R-D5BQ2, R-P4V7C, R-26DT9, R-2Q33Z, R-EA1D2, R-MT5QX, R-716X2 preserve prompt limits, eligibility,
  approvals and one-time use.
- R-JWP00, R-5T1E8 keep agent prompt hidden and disabled.
- R-ZZXEG, R-A2BX8, R-ZD671, R-6TQQR preserve taught syntax and output.
- R-S6GA7, R-Y967T, R-GX2TV, R-J2N01 keep started work independent of the reply.
- R-XMMNT, R-091E8, R-4TE2D, R-MZC01, R-AHEN3, R-QDESX preserve fence duration, teardown and verb classification.
- R-66SF7, R-56C4C, R-JMKA8, R-87DJZ, R-PR9D0, R-5910C keep delivery failure, queued disconnect and answer expiry
  separate.
- R-R73TB, R-MBTTZ, R-9972H, R-HPPNW, R-V6QWK, R-M2GWR keep mutation uncertainty, phase and transport boundaries.
- R-RJET0, R-GXX3A preserve the blocked mark and possible alert.
- R-H9FC0, R-G98D3, R-R1PFW, R-MTH87, R-2RPHB, R-M4ZPY, R-583WC keep listings distinct from proof of prompt receipt.
- R-ZEPEX, R-76B1T, R-9W2C0, R-9XRNS, R-WAKXR, R-H61H7, R-3VCPS, R-NZY6Z, R-452P4, R-73PH3, R-SCFE9 preserve keyed retry
  scope, lifetime, refusal and replay.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.

- CONTRACT/global.md R-039HR. Category 2, explicitly approved 2026-12-30. The current “Paths that are not valid UTF-8
  are unsupported: every surface that meets one refuses it with a clear message naming the path as well as it can, and
  nothing ever silently converts one into a different path.” becomes “Refuse a path that isn't valid UTF-8 with a clear
  message naming it as well as possible. One exception applies on Unix. The CLI opens the exact local path supplied to
  --prompt-file even when the name isn't valid UTF-8. The text must be UTF-8. A diagnostic may replace undecodable
  bytes, which can make names look alike. Never use the displayed replacement as a path.” Change “Paths must be valid
  UTF-8” to “Path encoding and the local --prompt-file exception”. Add to detail “The exception applies only to reading
  the local prompt file (R-CJ1T5). It covers the path including its parent folders.” Keep the general refusal examples.
  In spec-lore/HISTORY.md add “2026-12-30 (R-039HR, R-CJ1T5) The maintainer confirmed a narrow exception to the
  2026-10-01 refusal. On Unix --prompt-file opens the exact local path and requires UTF-8 text. Errors can display
  distinct names alike. Source is the review of agent-cli-errors-and-help in efforts/user-experience-tweaks.md.”
- CONTRACT/agent-cli-launch.md R-CJ1T5. Feature clarification, approved in the same decision. Replace “agent create and
  ordinary spawn accept --prompt or --prompt-file (mutually exclusive, - is stdin); templates carry the same prompt
  field” with “agent create, ordinary spawn and agent template create and edit take either --prompt or --prompt-file for
  the same prompt field. A lone - for --prompt-file reads stdin. On Unix the CLI uses the exact local path even for a
  non-UTF-8 name (R-039HR). File and stdin text must be UTF-8. The hidden agent prompt parser shares this file handling
  and the command stays disabled.” Keep the existing mutual exclusion detail and add “Only the text goes into the
  request. A file error may show the name with undecodable bytes replaced.”
- crates/SHARED/agent-relay.md R-ZTKTN. Correction under R-66SF7, explicitly requested. Keep the ten-minute rule. Append
  to its summary “Queued requests still waiting for a reply follow R-66SF7. For a lost launch reply see the session
  check below.” Replace “whereas ending the connection makes every pending upcall on it resolve as the
  delivered-outcome-unknown ending the relay already speaks” with “whereas retiring the link ends the wait for other
  queued requests under R-66SF7. Mutations get Timeout with an unknown outcome and advice to check first. Listings,
  links and notify get Unavailable. Listings are safe to repeat. A retry can open a page or send a blocked alert twice.
  After a lost launch reply, check farhelm agent sessions for the new session before retrying. Its presence can't show
  that the agent read the prompt. Its absence needn't mean the launch failed. A blind retry can start a second session.
  The usual keyed retry rules still apply.” No claim that the CLI prints this explanation.
- crates/SHARED/agent-relay.md R-8K281. The 2026-12-24 link decision stands. Both duplicate effects follow from the
  existing detail and 2026-12-30 approval. Replace “Unavailable means a retry is free” with “When Unavailable can mean a
  repeated action”. Replace the summary's “nothing holds the request, so a retry is free” and link-only qualification
  with “ErrorKind::Unavailable normally permits a free retry (cases in detail). After queueing, losing the helm
  connection gives a mutation Timeout instead. Listings keep Unavailable and are safe to repeat. Links and notify also
  keep Unavailable, but retrying can open a page or send a blocked alert twice.” For consistency start the detail with
  “ErrorKind::Unavailable normally means nothing is holding the request” in place of “The relay's failure vocabulary is
  two kinds, split by whether a retry is free. ErrorKind::Unavailable means nothing is holding the request”. Keep the
  cases and qualifications that follow.

### Concern checklist

- R-3BX7G no message, version, stored launch or fixture change.
- R-6D400 no host protocol, replay, checkpoint or adoption change.
- R-RDJKN no fetch, release-site or feedback change.
- R-ZM4W8 no persisted field, default or restart change.
- R-QMPWJ no change to what an old session can pass back or reach.
- R-C5698 no installer, updater, Mac bundle or published artifact change.
- No CLI, taught output, terminal, network, credential, trust, destructive action or harness/provider branch change. No
  UI action to serialize.

## Release note

No release note needed.
