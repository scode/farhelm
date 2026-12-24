# Cap tunnel connections at 256, the Mac app's localhost tunnels included

## Goal

The TODO entry:

> **Cap the Mac app's own localhost tunnels.** Recipe tunnels are capped at 64 tunneled connections per host, but the
> relays the helm opens for the desktop app's localhost tunnels take no permit, so their number is unbounded
> (`crates/farhelm-supervisor/src/service/tcp_relays.rs`, around the relay start). Asked for by the maintainer on
> 2026-11-08 while planning the chunk-size change.

The maintainer's answer when this was planned:

> Assuming this is the number of connections, let's put a cap so that we're consistent, but 64 is very low. Let's make
> it 256 at least.

The assumption holds: the existing 64 counts TCP connections being carried at once, not tunnels or ports (ports have
their own limit of 32, `MAX_TCP_TUNNEL_PORTS`, which stays).

There are two kinds of tunnel. **Outbound tunnels** (a recipe's, or an ordinary SSH host's) start on the host: a program
there connects to a port and the helm dials the destination. They are capped at 64 today, on both sides. **Localhost
tunnels** start in the Mac app: the browser connects to `127.0.0.1` and the helm relays to the session's host. They have
no cap.

Acceptance criteria:

- One host's outbound tunnels carry up to 256 connections at once. The next one is closed at once and works again when a
  slot frees.
- One host's localhost tunnels, all its sessions together, carry up to 256 connections at once. The next one is closed
  at once, the ones already open keep working, the tunnel stays in the pill's list, and a freed slot is usable again.
- Filling one kind does not block the other, and filling one host does not block another host.
- Refusing a burst of tunnel connections does not itself disconnect the host.
- On a Mac, neither the app nor a supervisor runs out of file descriptors on the way to 256.
- The log says when a host's connections are being refused, without one line per connection and without a URL.

## Decisions already made

- **One number, 256, for every kind of tunnel.** The maintainer asked for consistency and "256 at least". Keep the one
  constant, `MAX_TCP_TUNNEL_CONNECTIONS` in `crates/farhelm-proto/src/lib.rs`. No setting and no second constant.
- **Separate budgets for the two kinds, each per host.** A shared budget would let a busy program on a host lock the
  user out of the page they just opened, or the reverse.
- **Localhost tunnels are counted in the helm only.** The helm accepts these connections, so it can count them exactly.
  A supervisor has one owning helm (R-PKF9T), trusts it (R-BN9KY), and accepts these relays from nobody else (R-TC4QA,
  R-FFT4P), so a second count there would protect nothing. Outbound tunnels keep both sides, because there the host is
  the side the helm does not trust.
- **At the cap, close at once and log; show nothing in the app.** Outbound tunnels already behave this way, and a
  localhost tunnel's other per-connection failures (R-PSNSB) also show only as a failed request in the browser. Waiting
  for a slot instead would look like a hung page.
- **Refusals wait for room in the send queue instead of ending the host connection.** This is needed before the number
  goes up. The helm sends to a supervisor through one queue of 64 frames. Today a refusal that finds it full disconnects
  the whole host, terminals included (`refuse_unadmitted_tcp_tunnel`). When many tunneled connections end together, each
  one queues a close frame, and the programs behind them may reconnect while those closes still hold the helm's slots:
  the queue is full and the pool is empty at the same moment. That is possible at 64 and about four times worse at 256,
  even with both sides on the same number. This was found by reading the code, not by reproducing it.
- **Raise the soft open-file limit on macOS, in the app and in the supervisor.** Nothing in the product raises it today:
  there is no `setrlimit` call, launchd plist key or systemd unit setting. macOS starts apps and launchd jobs with a
  soft limit of 256 (documented widely, not measured for this plan) and an unlimited hard limit. Every tunneled
  connection costs one descriptor, so 256 of them cannot fit. Raise it to 10240 (`OPEN_MAX`, the most macOS documents
  `setrlimit` as accepting) or the hard limit if that is lower. It needs no privileges.
- **Sessions inherit the raised limit** (maintainer, 2026-12-23). Terminals and agents started after the update can open
  more files than before, up to their hard limit, which is what many people set by hand on a Mac. Keeping them at the
  old limit would take a recorded starting value, a hook in every host start and an ordering rule in the app, for no
  program known to need it.
- **Not the launchd plist.** `SoftResourceLimits` would change a plist whose loaded copy must match the planned one
  (R-8P7CR) and would not help the desktop app.
- **Linux is left alone.** The usual soft limit of 1024 has room for one supervisor's 256 connections in each direction.
  The Linux desktop app, which holds every host's connections, would need about four busy hosts to reach it. That is
  accepted.
- **Protocol version.** The number is not on the wire, but a supervisor at 256 talking to a helm at 64 would make the
  helm refuse most of a burst, so it is behavior the two rely on (R-BHMV9). At planning, `PROTOCOL_VERSION` is 114 and
  no release tag contains it, so no bump is needed. If a release tag contains the version on main (fetch tags, then
  `git tag --contains` the commit that set it), PR 3 bumps it. Check when PR 3 is written, again before delivery, and
  again at landing, even when the landing's spec-compliance review is skipped. That is routine (R-Y8JWQ), not a
  question. Put the landing check in the delivery report, so that the landing monitor sees it.

## Implementation outline

**Refusals.** In `crates/farhelm-helm/src/client/tcp_relays.rs`, dropping an unused `TcpTunnelAccepted` already does the
right thing: a task holds the event's permit and waits to send `RejectTcpTunnel`. Reuse it. Give `SupervisorClient`
(`crates/farhelm-helm/src/client.rs`) a second semaphore of the same size, `tcp_tunnel_refusals`, closed beside
`tcp_tunnel_admission` in `fail_all`. `refuse_unadmitted_tcp_tunnel` (which now needs `self: &Arc<Self>`) takes a permit
from it, builds a `TcpTunnelAccepted` with that permit and `reject_on_drop: true`, and drops it. Only when that
semaphore is empty does it warn and `retire()` as today. A correct supervisor never gets there: it holds one of its own
256 permits for every accepted connection that has not been answered. The demultiplexer still never waits (R-PG6P2).

`deliver_tcp_tunnel` refuses in three places. Two of them have no permit and use the new path. In the third, where the
receiver went away after the check, the event already holds an admission permit and refuses itself when dropped, so just
drop it and delete the code that disarms it. Three comments become false and need correcting: the doc of
`refuse_unadmitted_tcp_tunnel`, the comment in that third branch, and the one on
`unclaimed_accepts_are_refused_and_receiver_does_not_retain_client`.

**Open-file limit.** A new file `crates/farhelm-supervisor/src/open_files.rs`, public because the desktop crate (which
already depends on this one) calls it too:

- a pure function from the current soft and hard limits to the new soft limit, or none when there is nothing to raise;
- `raise_soft_limit()`, which does nothing except on macOS, sets the new limit and logs old and new at info. A failure
  logs a warning and startup goes on.

Choose the platform with `cfg!(target_os = "macos")` inside the functions rather than `#[cfg]` on them, so that a Linux
build compiles and lints all of it. The `libc` calls exist on both.

Callers: `run_supervisor` in `crates/farhelm/src/main.rs`, before it calls `service::run`, and `DesktopBootstrap::start`
in `crates/farhelm-desktop/src/lib.rs`, before it starts either the local supervisor or the embedded helm. Both already
have logging by then. A supervisor the app starts inherits the raised limit, finds nothing to raise and logs nothing.

**The cap for localhost tunnels.** Also in `client/tcp_relays.rs`. `RelayGuard` already has a `_permit` field, which
`relay_accepted_tcp` fills and `relay_stream` (behind `relay_tcp`, which every localhost connection goes through) leaves
empty. Give `SupervisorClient` one more semaphore of `MAX_TCP_TUNNEL_CONNECTIONS`, `localhost_relays`, closed in
`fail_all` with the others. `relay_stream` calls `try_acquire_owned` on it before `prepare_tcp_relay` and stores the
permit in the guard, whose `Drop` already keeps it until the close frame is queued. Without a permit it returns an
error, which drops the socket. The first refusal on a host connection logs a warning naming the cap and the host, whose
id the client holds in its agent origin (`refuse_agent_request` reads it the same way); later ones log nothing. Warn
only when the permits have run out (`TryAcquireError::NoPermits`): a closed semaphore means the host disconnected.

A host has one live client, and every relay ends when that client closes, so a count per client is a count per host and
nothing has to carry over a reconnect. `tunnels.rs` does not change. A connection still looking up its host is not
counted: that is a few local database reads, so the excess is brief.

**Out of scope:** a setting for the number, a notice in the app, a supervisor-side budget for localhost tunnels, a
different send queue, raising limits on Linux, and the TODO entries "Tunnels from remote sessions on Linux" and "Make
auto-tunneling safe".

## PRs

1. **`fix: keep the host connected when tunnel refusals back up`**
   - Changes `client.rs` and `client/tcp_relays.rs` in the helm as outlined.
   - Spec: R-8GDN4, the refusal sentences (below).
   - Tests, next to the existing backpressure tests in `client/tcp_relays.rs`: with the send queue full, an acceptance
     past the cap leaves the client connected and its refusal is sent once the queue drains; with the refusal semaphore
     empty as well, the client is retired.
   - Changelog fragment, `kind: fixed`: a burst of connections through a recipe's tunnel could disconnect the host.
2. **`fix: raise the open-file limit on macs`**
   - Adds `open_files.rs` and its two callers.
   - Spec: the two new open-file rules and the manifest claim for the new file (below).
   - Tests, on every platform: the limit calculation (already high enough, hard limit lower, unlimited hard limit). No
     test changes its own process's limit.
   - Changelog fragment, `kind: changed`: on a Mac, new terminals and agents can have more files open at once than
     macOS's default allows.
3. **`feat: allow 256 connections through a host's tunnels`**
   - Sets the constant to 256 and corrects its doc comment, which says "recipe" only and "per helm": it is one host's
     limit. The comment cites R-8GDN4 rather than restating it, and PR 4 adds the localhost rule to it. Updates the test
     that pins the value. Bumps the protocol only if the decision above says so.
   - `host_cap_counts_pending_and_admitted_sockets_across_connections` opens a real socket pair per permit, which at 256
     needs over 512 descriptors. Give it a small budget instead (`claim` already takes the budget as an argument) and
     keep everything it asserts.
   - Spec: R-8GDN4, the numbers, and its history entry.
   - Changelog fragment, `kind: changed`: the number.
4. **`feat: cap the mac app's localhost tunnels`**
   - Changes `client.rs` and `client/tcp_relays.rs` as outlined.
   - Spec: the new localhost-tunnel rule (below).
   - Tests in `client/tcp_relays.rs`, beside the existing ones and with their `peer()` fixture, taking most permits
     directly instead of opening 256 sockets: past the cap a new relay fails without sending anything to the host and
     its socket closes, while an open one still carries bytes; ending a relay lets the next one start; a relay cancelled
     before the host answers returns its permit; a full localhost budget leaves outbound tunnels working, and the
     reverse.
   - Extends PR 3's changelog fragment rather than adding a second one, and removes the TODO entry.

## Validation

What matters is the tests listed above, plus the existing tunnel tests in the helm and supervisor crates and
`crates/farhelm/tests/e2e/tcp_relays.rs`, whose behavior must not change. No 256-connection load test is needed: the
constant only sizes semaphores and one channel.

A Linux session cannot show that a real Mac process starts at 256 and ends at 10240. Do not wait for a Mac and do not
block on it. Rely on the platform-independent tests and on Linux compiling the same code, and put this check in the
delivery report as not done, for whoever tries the build on a Mac:

- the app's log, and a remote Mac's supervisor log, each show the open-file limit being raised, with the old and new
  values (the supervisor the app itself starts logs nothing, since it inherits the raised limit);
- `ulimit -n` in a new shell session prints the raised number, on the Mac itself and on a remote Mac.

If the logged old value is already well above 256, nothing is wrong. The change is then only unnecessary there.

## How to run this plan

This section is addressed to the session executing the plan. `plans/.agents/executing.md`, "Executing one plan", governs
claiming, pushing, blocking, delivering and closing; where it and this section differ, it wins.

**Checkout.** The goal runs inside a checkout of `scode/farhelm`: the nearest Git worktree or jj workspace containing
the session's working directory, with a remote that points at that GitHub repository. Confirm that first. If it is not
one, stop before anything else, write nothing, and say that the goal must be started from a checkout of the project.
Every repository path here is relative to that checkout's root.

**Working log and resuming.** The working log is `log.md` in the plan's record, `plan/localhost-tunnel-cap`. After
claiming the plan, `cargo xtask records path plan/localhost-tunnel-cap` prints the record's directory
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that log's
path. If the log exists, read it all, check it against the open PRs and the version-control state, and carry on from
there. If it does not, this is a fresh start. Record progress as it happens, and log every consequential design choice
as a `DECISION` entry with the alternatives considered.

**Execution mode.** No-workhorse. No unit of this work goes to a weaker model or a lower effort than the executing
session's own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active, this plan is the maintainer's instruction to stop it for this run. Sub-agents at the session's own model and
effort are fine where they finish the work sooner without costing quality, in separate worktrees or jj workspaces if
they could conflict; the executing session merges their results and owns the stack and every PR. Exempt from the rule
about models are the review gate below and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
spec-compliance review and the user-facing text review among them. A sub-agent whose model the harness cannot launch
natively goes through `scode-harness-shellout`.

**Resource watchdog.** Before the first delegation or build, start the `scripts/watchdog` script from the
`scode-build-goal` skill's own directory (path with symlinks resolved), and keep it running until the plan closes. Its
status file is `farhelm-plan-localhost-tunnel-cap-watchdog.json` in the parent directory of the executing checkout.
Resolve all paths to absolute ones when starting it.

- Run `watchdog sample --status <file>` with `--path` for the checkout, the home directory, `/tmp`, the status file's
  directory, the session's scratch directory, and any worktree or build directory on another filesystem. Keep the
  default 60-second interval and alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool first, then the sampler under a second
  Monitor, both at the maximum timeout, and re-arm both together when either expires. In Codex, run
  `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, and arm a fresh observer after each event. Then run
  `watchdog check --status <file>`.
- First prove the mechanism in each session on throwaway status files with `--interval 5`: `--synthetic-alert` must
  deliver an `ALERT`, a killed sampler must be reported as an exit, and `--stall-after 2` must produce `STALE`. If the
  harness has neither mechanism or it fails this test, log that, run the sampler as a plain background process, and rely
  on `check`. Never poll the status file on a timer. Without `deno` there is no watchdog, and launches wait until it is
  installed.
- Run `check` before every new workload and at natural boundaries. On a shortage, launch nothing new, remove worktrees
  and build output this run owns, stop the delegate most likely responsible, and resume only when `check` passes. On a
  monitoring failure, pause launches until monitoring is restored; stop a hung sampler before starting another.
- Record the monitor handles and paths in the log. A resumed session stops an earlier session's monitors (through the
  logged handles, or the `pid` in a status file whose heartbeat is fresh) before starting its own.

**Stack and PRs.** Build a linear stack of small, reviewable draft PRs with the `jjstack` skill, on `main@origin` or on
this plan's own open PRs when resuming, never on another plan's PRs. Bookmarks are
`plan/localhost-tunnel-cap/<nn>-<short-name>`. Do not rebase onto `main@origin` during the run or before delivery. When
a PR needs correcting, restructure it rather than adding a correction on top; that includes this plan's PRs from an
earlier run. Never mark a PR ready and never merge. Never edit `plans/`. Commit messages, PR text, changelog fragments,
documentation passes and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and
validation", and the files they name.

**Review gate for every PR.** Before a PR is finished, have its changes reviewed by one fresh-context agent on Opus at
high effort (`opus`, `high`). This model and effort are the maintainer's explicit demand. The reviewer starts with none
of the executing session's conversation. Give it the checkout root, the PR's commit range, this plan file, a findings
file in the scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

When a PR changes tests or fixtures, also give it the full text of `.agents/test-authoring.md`. Resolve the findings
before moving on, and before launching a spec-compliance review of the same PR.

**Scope reassessment.** Before building anything that departs substantially from the implementation outline (a new
subsystem, persistent state, compatibility layer or protocol, a second mechanism for a job an existing one does, or a
generalization the outline does not plan), and before a third round of fixes to the same component, get a fresh-context
review at the session's own model and effort. Give it the request, the decisions, the outline, the current diff, what
would change and why, the simpler alternative ruled out, a findings file, and this charter:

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
> product files or version-control state.

**Unattended fallback.** Nobody is watching this run. Never ask the maintainer anything in conversation: no question
tool, no optional question, no offer of more work, no turn that ends waiting for a confirmation. Every fork goes one of
two ways:

- A routine choice within the agreed scope is decided, logged as a `DECISION`, and built. That includes dropping
  planner-invented machinery when the requested behavior and the rules still hold.
- A material expansion of scope, a weakened guarantee, a required behavior left out, or a rule change that needs the
  maintainer and that `## Spec compliance` or a `## Decisions` entry does not approve is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish the independent work first. A review finding or
  a logged decision never authorizes one of these.

Things the maintainer should know and possible follow-ups go into the report as statements.

**Done.** The goal is achieved when every PR listed above exists as an open draft and has passed its review gate, the
stack together meets the acceptance criteria, the last code PR removes this plan's TODO entry, and the latest
`## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

### Must honor

Tunnels in the helm:

- R-05VEM: deleting or replacing a session, and shutdown, still close its listeners and relays, full or not.
- R-6VNWV, R-Z0J91: consent alone authorizes publishing a tunnel; the cap adds no other path.
- R-YMWAA: revoking consent closes every listener and relay before replying.
- R-056D0: no tunnel URL in the new log lines.
- R-71PG1, R-QHW81: the listener's address, port choice and socket options do not change.
- R-8K2DW, R-C5RDQ, R-PSNSB: listeners outlive disconnects and refusals; each connection finds its host afresh.
- R-N6T5H: the mutation gate never covers relay traffic, so taking a permit does not use it.
- R-RNSFG, R-0FQEB, R-4BWD2: raw TCP to loopback, opened by the helm only, with an unauthenticated listener.
- R-14Z7Z: the tunnel notice keeps covering list reads, closes and opens; a refused connection is none of these.
- R-0GZCQ: every failure surfaces; the silent close at the cap is a narrow exception stated in its own rule.
- R-YNDD0, R-AC1JV: the new log lines go to stderr through `tracing` and say which host they are about.

Outbound tunnels and the wire:

- R-DP4DG, R-37Z8X: the helm picks destinations; a permit grants none.
- R-V1HRE, R-W6A8Z, R-BWV30: port claims and their 32-port limit, and who owns them, do not change.
- R-FFT4P, R-TC4QA: sessions still cannot open or manage relays.
- R-JSYXV, R-4B8XT: a relay owns its socket and slot, cancellation included; channel ids are not reused.
- R-PG6P2: the demultiplexer never waits; a refusal waits in its own task.
- R-XKS48: an agent refusal that cannot be queued still ends the host connection. This plan does not change that.
- R-58HTW, R-RMEXQ, R-01V2W, R-A265B: waiting refusals end with the connection and never keep a dead one alive.
- R-EZG5K, R-J4A4R, R-V21RX: dials and relays stay within the helm's own limit, an unknown port is refused without a
  dial, and an unreachable destination fails only its own connection.
- R-YQ1ZW, R-1WFYD, R-M1NZM, R-YRG4X, R-A7FSF, R-NVBSA: chunk sizes, windows, queues and priorities stay, so more relays
  do not put more bulk data ahead of a keystroke.
- R-BHMV9, R-62WE3, R-JS9B1, R-HECB1, R-Y8JWQ, R-NY8B8: bump the protocol only as decided above.

Trust and scale:

- R-CZJE4: one host's connections do not use up another host's slots.
- R-BN9KY, R-PKF9T, R-1A2AX, R-S4PS3: the helm keeps its own outbound limit; no new defense against a hostile host.

Starting processes:

- R-V1563, R-WEQAE: the app's supervisor still starts detached and is reused as before.
- R-XDD1K: no new work after the supervisor binds its socket.
- R-8P7CR, R-JWNW2: the launchd plist and the host's configuration are not touched.

### Must change

The maintainer approved one clause on 2026-12-23: that sessions on a Mac inherit the raised limit, in the new supervisor
rule. Nothing else needed approval: the number and the cap are what was asked for, no security boundary moves, and the
rest are module rules that record the mechanism. The executor mints IDs with `scripts/spec-for new-id` and writes each
rule's `enforced_by` from the tests it adds.

**R-8GDN4**, `crates/farhelm-helm/src/client/CONTRACT.md`, PRs 1 and 3.

Current summary:

> Accepted tunnel connections are capped at 64 on each side: a supervisor-wide budget whose excess sockets close at
> once, and an independent helm permit pool held from event ingress.

Proposed summary (PR 1 adds the last clause, PR 3 changes the number):

> Accepted outbound-tunnel connections are capped at 256 on each side: a supervisor-wide budget whose excess sockets
> close at once, and an independent helm permit pool held from event ingress; a helm refusal waits for the send queue
> rather than ending the host connection (bound in detail).

Current detail:

> A supervisor-wide 64-connection budget covers accepted sockets still waiting for an answer and active accepted relays;
> excess sockets close at once. The helm independently reserves one of its 64 permits at event ingress, keeping it
> through queued events, destination dialing and active relays.
>
> Why: so an untrusted supervisor cannot exceed the helm's bound.

Proposed detail (PR 1 adds the second paragraph, PR 3 changes the numbers):

> A supervisor-wide 256-connection budget covers accepted sockets still waiting for an answer and active accepted
> relays; excess sockets close at once. The helm, for each host connection, independently reserves one of its 256
> permits at event ingress, keeping it through queued events, destination dialing and active relays.
>
> A refusal the helm cannot send yet waits for room in the send queue. As many refusals can wait as there are permits. A
> supervisor that goes past that has broken its own budget, and the helm drops its connection.
>
> Why: so an untrusted supervisor cannot exceed the helm's bound, and so a burst of connections does not itself end the
> host connection (an agent refusal that cannot be queued still does, R-XKS48).

PR 3 also adds to `spec-lore/crates/farhelm-helm/src/client/HISTORY.md`, under "Decisions" and dated the day of the
planning answer: "(R-8GDN4) the maintainer found 64 connections very low and asked for the same limit, at least 256, on
localhost tunnels, which had none; source: the `localhost-tunnel-cap` plan." PR 4 adds the new localhost rule's ID
beside R-8GDN4, and the sentence "Counting the two kinds separately was the planner's choice."

**New rule**, `crates/farhelm-helm/src/client/CONTRACT.md`, beside R-8GDN4, PR 4. No current rule.

Summary:

> The Mac app's localhost tunnels carry at most 256 connections at once per host, counted by the helm across its
> sessions and apart from outbound tunnels (R-8GDN4); one past the cap is closed at once, the app shows nothing, and
> only the first on a host connection is logged.

Detail, titled "Localhost tunnel connections are bounded":

> A connection counts from the moment the helm asks the host for it until its close is queued. The helm alone counts,
> since a supervisor has one owning helm (R-PKF9T) and trusts it (R-BN9KY). The warning for the first refusal names the
> host and the cap. The app shows nothing (a best-effort exception to R-0GZCQ): the browser shows the failed connection,
> as it does while a host is disconnected (R-PSNSB). The listener and its other connections are not affected.
>
> Why: separate caps keep a busy program on the host from locking the user out of their own tunnels, and the reverse.

**New rule**, `crates/farhelm-supervisor/CONTRACT.md`, PR 2. No current rule.

Summary:

> On macOS a supervisor raises its own soft open-file limit at startup, best effort, and the sessions it starts inherit
> it.

The maintainer approved this summary, its clause about sessions included. `enforced_by`: the limit calculation's test,
and `review` for the rest.

Detail, titled "Open files on macOS":

> The new limit is 10240, or the hard limit when that is lower, and never less than the limit found. When it cannot be
> raised, the supervisor logs that and runs with what it has. Other systems' limits are left alone.
>
> Why: macOS starts launchd jobs and apps with a soft limit too low for the tunnel connection cap (R-8GDN4).

**New rule**, `crates/farhelm-desktop/INTERNALS.md`, group "Startup", PR 2. No current rule.

Summary:

> On macOS the app raises its own soft open-file limit, best effort, before it starts the embedded helm, which holds one
> descriptor for every tunneled connection.

Detail, titled "The app raises its open-file limit":

> The new limit, and what happens when it cannot be raised, are those of <the new supervisor rule>. A supervisor the app
> starts inherits the raised limit, and one it reuses has raised its own.
>
> Why: macOS starts apps with a soft limit too low for the tunnel connection caps (R-8GDN4).

`enforced_by`: the limit calculation's test, and `review`.

**Manifest**, `crates/farhelm-supervisor/CONTRACT.md`, PR 2: an `[[owns]]` entry for
`crates/farhelm-supervisor/src/open_files.rs` with tag `permanent`, like the one for `bounded_command.rs`. The directory
is `mixed`, so `spec-for check` fails without it.

### Concern answers

Trigger rules in root `INTERNALS.md`:

- R-3BX7G (supervisor wire): yes. No message changes, but each side may now hold more connections than an older peer
  expects. Opened the CONTRACTs of `crates/farhelm-proto` with its grid, direct-agent and launch submodules, of the
  helm's client and of the supervisor's service modules, the agent-relay and agent-credentials shared contracts, and
  `CONTRACT/durability-and-upgrades.md`. The version decision above follows from R-BHMV9 and R-JS9B1: builds that share
  a version must work together, and a new version means updating the hosts (R-HECB1).
- R-6D400 (terminal and agent host wire): no. Hosts are started as before and inherit the supervisor's limit. Read
  `crates/terminal-host/SPEC.md` in full. It bounds the host's own descriptors and says what happens when they run out;
  a higher inherited limit changes neither, and the same goes for R-44FSA in the agent host's CONTRACT.
- R-RDJKN (release site and web): no. Nothing fetched or served changes.
- R-ZM4W8 (persisted state): no. Nothing is stored.
- R-QMPWJ (running sessions): no. A running session's host keeps its limit and its protocol.
- R-C5698 (installer and updater layout): no. No installed file changes, the launchd plist included.

Path-independent questions in `.agents/spec-compliance-review.md`:

- What an older or newer component sees: yes, as for R-3BX7G. Same contracts. No snapshot fixture pins the number.
- What survives a restart, or what a running session needs after an update: no. The counts are in memory and belong to
  connections that end with the process.
- Installer, updater, Mac bundle, release site: no.
- CLI surface, or what an agent sees in its terminal: the CLI does not change. On a Mac, `ulimit -n` in a session
  started after the update prints a higher number. No contract describes it today; the new supervisor rule does.
- Outbound connection, credential flow, trust decision, destructive action: no. The connections are the ones the user
  already allowed; there can be more outbound ones and fewer localhost ones.
- Per-harness or per-provider branch: no. The one platform branch is inside `open_files.rs`.

### During execution

The spec-compliance review runs on every qualifying PR and on the whole stack before delivery
(`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides when it is repeated. Each edit under "Must change" is made in the PR named there. A rule
change this section does not list is a block if it needs the maintainer.

## Release note

No release note needed.
