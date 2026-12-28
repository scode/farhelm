# Test direct Claude before exposing it in Farhelm

## What the maintainer requested

Turn the first two pieces of "Planning boundary for Claude" in the direct-agent effort into executable engineering work,
checked against today's Codex and Antigravity integrations. The intended product uses the user's existing Claude
installation and subscription on a trusted ordinary host. The maintainer accepted a separate TypeScript SDK helper. This
investigation should answer whether that design is viable. A reproducible negative result is useful. A mock cannot
establish subscription entitlement, actual billing or classifier behavior.

Keep the implementation in developer fixtures. No shipping code, launcher, new agent kind, saved identity, protocol or
database changes, SDK distribution, UI, private CLI protocol, real accounts, paid prompts or changes to terminal Claude.
No fallback to API billing. Shipping and real-account checks need separate approval. Any later subscription launch needs
the effort's account-risk decision before launch or resume, including unattended paths. Preserve that prerequisite even
if all probes pass.

## Engineering and evidence

Read the linked effort's Direct Claude design through Planning boundary for Claude. Recheck current public SDK types and
documents against the selected pair. Compare the direct_agent driver, runtime, checkpoint and Codex and ACP adapters in
crates/farhelm-supervisor/src. Record reuse opportunities, including input identity, lost history, questions, child
attribution, reported settings versus requested ones and current prompt-setting work. Do not depend on unlanded changes.
Keep evidence divided into what the real SDK did, what the scripted peer proved and what remains unknown.

### 1. Prove one denial first

First PR: take the smallest joined path through the setup below. Start cold, verify no user prompt yet, send one prompt,
hold a Write callback, disconnect the client, reattach and deny. Count one denial, one tool error at the provider, no
file write and no duplicate input. Distinguish a live callback from cold resume. If an incompatibility prevents this,
finish independent checks that explain it and report the incompatibility instead of building around it. Build the two
matrices on that path in separate small PRs, then record the evidence.

### 2. Exercise the launch profile

Add a reproducible opt-in fixture under `scripts/claude-host-proof`. On 2026-12-28 the maintainer approved downloading
the pinned pair in disposable setup and running the isolated test with dummy credentials and only local loopback during
the run. Use a pinned TypeScript SDK and one matching unmodified CLI patch, recording versions, hashes and runtime.
Fetch the pinned base image, runtime and locked dependencies during setup only. Check executable and dependency
provenance. Resolve explicit trusted paths outside the sample project. Stage the SDK's matching executable in disposable
setup, verifying the actual pair instead of resolving PATH. Use rootless Podman or Docker with network disabled and
loopback available. Run the test client, checkout-built Farhelm, helper, provider and both sinks inside that same
isolated environment. Mount only required build inputs and pinned dependencies read-only at their build paths (or build
inside for absolute binary paths), never host secrets, sockets or real home. Verify egress denial before the query.
Refuse to substitute proxies. Follow .agents/machine.md for naming and teardown. Use disposable system policy and no
real keychain or host profiles. No downloads at launch, inherited package search, preload or use of the operator's
installation state. Give reproduction and cleanup steps. Use a disposable home, config, working directory and minimal
child environment. Keep the test process environment unchanged. Deny nonlocal egress before starting the child. Use
dummy credentials, an ephemeral loopback Messages endpoint and inert markers only. Never read personal settings, run
real hooks or touch the live install.

Exercise the real Farhelm launch shim and controlled wrapper with the fixture as its child. Follow
`crates/farhelm-supervisor/src/launch.rs` and the wrapper tests. In the Rust integration test below, construct the real
typed LaunchSpec with protocol_stdio, dummy session and no trust mutation. Use protocol_stdio_command to park the pipes
before the controlled login shell and internal launch shim. The script supplies only fixture commands and data. Use the
checkout-built farhelm internal agent-stdio before internal launch, derive the status path from the private spec path
and put the user wrapper in bash -c in argv. Do not confuse it with the scope wrapper. Compare direct invocation and
wrapped runs, including noisy shell startup and changed HOME. Wrap the helper, and compare wrapping only the executable
for preflight drift. Keep provider traffic and diagnostics off protocol stdout. Test cold initialization without input,
then a literal slash-prefixed prompt, follow-up and cold resume with changed appended instructions. Check markers in
actual local requests, original context and exactly one current instruction block. Check prompt UUIDs. Record merged or
unsolicited results if seen.

Compare ordinary human input with client_composed on slash and @ text, nested instructions and skills. Leave steering
and background interrupt semantics for the conversation plan. Never infer steering, context inclusion or task survival.
Use two isolated sinks and check for zero prompt bytes at the unintended one, including settings redirects and
credential changes between turns. Record leaks of synthetic markers as failed profiles. Login status alone proves no
future route.

Start with trust unresolved or off. Refuse before project code or a query can run. Include home and ancestor exclusions.
With synthetic trusted settings vary user, project, local, managed where available, and empty sources, hook and MCP
markers, missing login, conflicting provider settings, wrapper overrides, absent binary and version skew. Use positive
controls so absent markers mean something. Separate fixture refusal from SDK behavior. Distinguish what can be checked
before a request from late initialization metadata. If the route cannot be proved, record the profile as unavailable.
Compare bare and default startup. Exercise default and auto, unavailable auto, model change losing auto, a policy denial
without callback and an explicit child denial. Do not infer Guarded from a flag, silent approval or the absence of a
callback. Capture unsupported cases as such with evidence.

### 3. Lose the reader while Claude waits

Place the client in `crates/farhelm/tests/claude_host_proof.rs`. Follow agent_host_entry.rs for the built farhelm
internal agent-host, private sockets and cleanup. Reuse terminal_host_support::eventually. Use existing dependencies and
leave the host crate and entry test alone. Use one versioned TypeScript helper with two backends, the pinned SDK and a
scripted Query with barriers. Use the same framing, sequence, receipt and snapshot code with both. The Rust test starts
the host and checks independent observations at the provider or scripted backend. Keep both runs opt-in and out of
ordinary builds' runtime dependencies. Use a finite startup deadline separate from callback waits. Reject incompatible
versions and oversized messages before action. Check runtime line and SDK input ID limits for the selected pair. Model
one long-lived query with a pending child decision. Use the public codec and real process, Info, Read and checkpoint
offsets. Replace the supervisor-side client mid-tool, reopen from its checkpoint and count actual effects at the peer.
Compare with the existing real-supervisor restart, permission, gap and wrapper cases in
`crates/farhelm/tests/e2e/direct_agents.rs`. Run those controls separately. Label which process was replaced in each
test.

Use existing agent-host tests for transport guarantees. Only exercise their consequences for a waiting decision here.
Split frames across reads and checkpoints, interleave stderr, force journal eviction and exercise input backpressure.
Distinguish host byte acceptance, helper receipt and SDK outcome. Send a prompt, then a correction while a child waits.
Disconnect before and after writing an answer and after application before receipt. Repeat the same command on the same
live generation. Reject stale generations and conflicting repeats. Require at most one application, exactly one when
delivery is established and no automatic resend after an ambiguous loss. Count by generation, sequence, prompt and
request identity, including two identical texts. Keep decisions and interrupt serviceable under load. Bound pending
bytes, retained receipts and snapshot data and test at and beyond limits. Restore after a gap at an event boundary, race
withdrawal with restoration and reject stale answers. Preserve missing history. An incomplete snapshot, lost receipt or
helper death must never create an actionable stale approval. Record unknown when necessary. Only the disposable helper
can demonstrate recovery from its own still-live request after a gap. Flag in the findings that restoring a decision
this way in the product would require revisiting R-2G0T3.

Exercise adoption across client replacement on the existing v1 host (inherit its compatibility tests, no older helper
exists), and kill the helper with descendants present. Distinguish host shutdown from cleanup by the session owner.
Check exit, sockets and descendants under bounded waits, with teardown even on failure. A host exit does not prove
descendant exit. The maintainer authorized boat workers for this Linux check on 2026-12-28. Use one worker per
.agents/boat.md. Lease it and use exec to run the scripted case inside it over SSH to localhost as prepared by the boat
bootstrap. Drop that SSH connection, reconnect and finish. Release the lease and take down the owned pool afterward.

Try scripted recovery on the designated Mac over Tailscale. Use a disposable home and controlled startup on both
platforms, an isolated temporary checkout and owned processes only. No CI dispatch, remote installation or live state.
If Rust or the TypeScript runtime is missing on the Mac, leave that test unverified. Omit the Mac name from logs,
reports, PRs and the brief. For privacy the planner left the Mac alias as one line in the owner-only file named
claude-host-proof-mac-d2663414 one directory below the Farhelm scratch root. Use only a unique regular file owned by the
executing user with that name and no group or other access. Read it as a single host name, never as shell. If
unavailable, do not guess another destination. SSH checks remote process lifetime. Keep the real SDK in isolated Linux.
Record exactly which platform cases ran. Missing infrastructure leaves that platform unverified and ineligible for
rollout. Do not claim a passing matrix from skipped tests.

### 4. Make the proof repeatable through the drift runner

The maintainer wants these checks alongside existing manual drift tests. Add a dedicated
`python3 -B scripts/run-harness-drift.py --claude-host-proof` invocation. Use the same helper with both backends.
Document it beside credential_delivery in docs/harness-drift-tests.md. The normal runner probes or upgrades the user's
CLI even for some tests without login. This experiment needs an exact staged pair and no host profile. Dispatch before
ordinary discovery, environment preparation and upgrades. Reject combinations with category, harness, list or upgrade
flags. Keep default, all, listing and installed-agent behavior unchanged. Leave the new Rust tests ignored by ordinary
runs. Provide a scripted-only path for remote lifetime checks that needs neither Claude nor an account. Use the existing
recorder and distinguish failure from inability to run. Test dispatch, invalid mixes, exit propagation and absence of
upgrade, login and vendor calls with stand-ins in scripts/test-run-harness-drift.py. Never run the regular vendor suite
under this authorization.

### 5. Report limits

Open the findings with the difference between an artificial endpoint with dummy credentials and the intended
subscription profile, which would have to reject those overrides. Even a full pass cannot clear that route. A real
Claude supervisor driver and its own checkpoint restoration remain untested until the conversation plan.

Follow root testing rules, recorder, test-authoring guidance, targeted nextest and static checks. Use deterministic
barriers and deadlines. Document commands and opt-in prerequisites in .agents/validation.md and .agents/run-all-tests.md
with the new checks. Keep ordinary tests independent of installed Claude and accounts. In the last PR remove the
assigned TODO and write sanitized results, versions, failure cases, platform gaps, reproduction instructions and open
questions under a dedicated findings heading naming claude-host-proof in the linked brief. Run
`python3 -B scripts/todo-picker.py check`. Attempt both tracks and the joined case. The maintainer asked to finish all
feasible work even if a test environment cannot be obtained. Deliver runnable fixtures, verify all available paths, and
list missing tests, reasons and exact rerun steps as follow-ups in the report. Never substitute an unsafe run or count
an unavailable platform as a pass. Recommend the next conversation slice only if both proofs hold. Otherwise say which
evidence or design change is needed first.

## Running this plan

First confirm the nearest Git worktree (including a .git file) or jj workspace containing the session belongs to
`scode/farhelm`. All project paths start there. On mismatch stop without writing even a log or trying an outer checkout.
The goal must start inside the project. Resolve the absolute path to log.md in the directory printed by
`cargo xtask records path plan/claude-host-proof` and immediately invoke `agent-resumeable` on it. Start fresh only if
absent. Otherwise read it all, reconcile with the claim, open PRs, checkout and latest decisions and resume where work
stopped. Follow `plans/.agents/executing.md`, "Executing one plan", including the independent resume check.

### Resources

Immediately after resume and before delegating, start your own resource monitors. Resolve the scode-build-goal skill's
scripts/watchdog with realpath. Put farhelm-plan-claude-host-proof-watchdog.json in the executing checkout's parent
directory outside the record. Sample every 60 seconds with a --path each for checkout, home, system temporary directory,
status directory and session scratch. Restart with added worktrees and build paths on other filesystems. Use default
alerts for free disk below 5 GiB (a quarter on volumes below 20 GiB) or below both 10% and 20 GiB, and available memory
including cgroups below both 10% and 4 GiB. Expect another alert per further quarter lost and one on recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

### Scope and review

Work directly in no-workhorse mode. Never activate, load or follow scode-galaxy-brain or scode-model-routing. Stop any
active routing under the required planning override. No lower model or effort for implementation. Same-model,
same-effort helpers are fine where useful, with separate workspaces for concurrent writers. The resume, blocked question
and report readers, spec and wording reviews required by `plans/AGENTS.md`, "Sub-agents this file requires", and the
designated PR reviewer are exempt. Use scode-harness-shellout for unavailable native models.

Before a substantial departure or repeated repairs, have a fresh reader at your own model and effort reassess the need.
Give them the request, decisions, outline, diff, proposed change, motivation, simpler alternative ruled out and a
private findings path. Apply this charter.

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

Keep delegates within the outline. Return unapproved dependencies unimplemented with checks and gaps at handoff. Log
consequential choices and alternatives as DECISION. Remove unnecessary machinery while meeting the goal. Never ask in
conversation, even for optional work. Decide routine forks and log them. For expanded scope, weakened guarantees,
missing required evidence without an agreed fallback or a required authorization, continue independent work then block
under step 10. Reviews and log entries grant no permission. Put context and follow-ups in the report.

Use jjstack for a linear stack of small drafts on main@origin or this plan's own resumed PRs per step 6. Use
`plan/claude-host-proof/<nn>-<short-name>`. Keep that base through delivery. Correct the owning PR even on resume.
Follow step 9 before each push. Never edit plans, website docs or screenshot scenarios, mark ready or merge. Apply root
AGENTS.md "Tests and validation", "Conventional Commits" and "Changelog fragments".

Before finishing each PR, require one fresh Opus high reviewer. Give the checkout root, range, acceptance criteria,
private findings file and verbatim test-authoring checklist where applicable. Review correctness, missed cases,
invariants, design fit, simplicity and idiomatic code. Report in descending severity with file, quoted code, problem and
smallest fix. Change nothing else or VCS state. Resolve findings before moving on.

Finish when all drafts together satisfy the evidence requirements and latest Decisions and pass review. Then follow step
11 for the whole stack and delivery. Reassess the effort in the report with a recommendation to proceed, narrow or stop.
Leave Status, direction, prior decisions, Review of claude-host-proof and new TODOs to plan review.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-QDBET, R-5HAG9 — Keep TypeScript in developer tooling outside shipped Rust components.
- R-48XTJ — No shared harness-specific dispatch.
- R-K9N6P — Require public documentation for each capability and meaning.
- R-WT484, R-8YPZK, R-M19G2 — Check licenses and provenance. Keep prohibited source and git dependencies out.
- R-AC1JV — Keep diagnostics off protocol stdout.
- R-JZ3D1, R-AZJV7 — Signal only owned processes from this run.
- R-6HKFY — One tooling run at a time per checkout.
- R-RCF9H — Never handle real subscription credentials.
- R-X654M — No new product traffic. Keep the SDK experiment offline except isolated loopback.
- R-20YJ5, R-M6VSZ — Keep fixtures out of shipped binaries and the host independent.
- R-WKWRY — Keep all-target Clippy green.
- R-B7SE2, R-J8PDG — Preserve owned-host cleanup and leave real vendor configuration alone.
- R-ZBF29, R-HRGEV — Park the pipes before the login shell and restore at shim exec.
- R-6G6MQ, R-TP897 — Use bash -c for wrapper text and direct exec for unwrapped argv.
- R-MV2N4, R-HWJTJ — Enter the intended directory and distinguish shim failure from child exit.
- R-FNSZQ, R-7T27V, R-B3W16, R-Q3EPQ, R-ZS64S — Use the built host with absolute paths and one Spawn. Host readiness
  establishes exec only.
- R-6338B — Protect the socket directory and keep secrets out of host argv and environment.
- R-W8GJX, R-QKWRB — Verify child, streams, host and descendants separately.
- R-02TNB, R-G7KCV — Count both pipes in one offset, retain stream identity and surface gaps.
- R-7ZG3F, R-00SKY — Adopt from Info and Read at checkpoint offset. Compare checkpoint sequence before skipping a
  restore.
- R-6Z86Z, R-WBBN6, R-P9XSW, R-R745N, R-BEYC2, R-D5JYH — Use the existing v1 codec, takeover and lifecycle.
- R-2EFTN, R-650Q4 — Reconcile accepted and written positions before any replay. Preserve uncertainty about application.
- R-44FSA — Respect v1 limits under backpressure.
- R-NVVVC clean up when quitting.
- R-HC5E9 keep internal commands hidden.
- R-FXNS8 supply dummy session credentials and socket.
- R-V1J5W account for inherited Bash startup controls.
- R-9GVWJ put wrapper text in LaunchSpec.argv.
- R-RRTQ6 preserve live turns through supervisor restart.
- R-VVYHG keep bounded in-memory history and expose gaps.
- R-2G0T3 preserve exact live requests and retire stale authority.

### Must change

None. The approved experiment adds only opt-in developer tooling and disposable fixtures. No product rule changes. Apply
the whole-stack review in `plans/.agents/executing.md`, "Executing one plan", step 11 and
`.agents/spec-compliance-review.md`, "Repeating a review". Block for an unlisted change needing the maintainer. Verified
local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.

### Concern checks

No changed helm or supervisor wire (R-3BX7G), permanent host contract (R-6D400), release or feedback traffic (R-RDJKN),
persistence (R-ZM4W8), earlier session paths (R-QMPWJ) or packaging (R-C5698). The agent-host and terminal-host
contracts and running-sessions rules apply unchanged. Checkpoint bytes belong to disposable test clients. No user CLI,
PTY, UI waits, shared harness branches or shipped dependencies change. Network, trust, credentials and cleanup apply
only in tests. Follow global, agent-credentials, launch and agent-host contracts for dummy data, private sockets, owned
processes and teardown.

## Release note

No release note needed.

## Decisions

### 2026-12-28: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-28 (claim 7027fc).
>
> Farhelm cannot yet promise that a direct Claude session will send prompts only to the intended service. In an isolated
> test, synthetic prompts reached a second local endpoint. No real account or external service received them. The
> proposed integration remains unavailable.
>
> The approved study uses a separate helper and dummy data. If a viewer disconnects while Claude waits for permission to
> write a file, the user loses sight of the question. In the first test, a replacement client recovered that question
> and denied the write once. We still need to check whether a reconnect after missing part of the conversation could
> show a stale question or apply an answer twice. The remaining launch study calls for further attempts to redirect
> prompts and credentials, which I cannot carry out. That leaves routing unverified even if the recovery tests pass.
>
> Should we narrow the study to denial, recovery and defensive startup checks, or pause the whole study? I recommend
> narrowing it. That preserves useful evidence about pending decisions after a disconnect while leaving the subscription
> route unavailable. Pausing avoids more work on a design whose routing guarantee remains unresolved. Neither choice
> authorizes real accounts, billing tests or a product launch.

The maintainer's answer:

Answered on 2026-12-28 by the landing monitor on the maintainer's behalf. This applies instructions already in this
plan, so it didn't go to the product council.

Narrow the study and finish it. The maintainer asked to finish all feasible work and to list the missing tests with
reasons, and called a reproducible negative result useful. The plan also says to record the launch profile as
unavailable if the route can't be proved. Pausing would drop the evidence about pending decisions, which doesn't depend
on routing.

- Record the route as unavailable. Say what was observed: in an isolated test, synthetic prompts reached a second local
  endpoint. No real account or outside service received them. Name the settings that caused it and give the steps to
  reproduce it, so the result can be checked.
- Don't attempt more ways of redirecting prompts or credentials. List each of those checks as not run, with the reason
  and what someone would need to run it. Don't count them as passed or build around them.
- Finish the denial, recovery and defensive startup checks. This includes reconnecting after part of the conversation is
  missing, stale questions, answers sent twice, refusal before any project code runs, and the Linux and Mac cases
  wherever the plan's own conditions allow them. Keep the drift runner entry and the documentation.
- The findings can't recommend starting the conversation work yet, because the plan requires both proofs for that. Say
  which evidence or design change the routing guarantee needs first.

Real accounts, paid prompts, billing tests and a product launch stay unapproved. In the report, include this question
and answer under the possible follow-ups, so the maintainer can ask for the routing checks another way or stop the
study.
