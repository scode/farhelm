# Farhelm: global principles

NOTE: Everyone reads this file in full. It holds what applies across the whole repository and cannot be routed by path:
engineering principles, the "not a bug" review policy and cleanup rules (outcomes that are accepted and must not be
reported or engineered against), and the concern triggers, questions to ask of any change because what they guard can be
affected from anywhere. Product behavior is in `CONTRACT/` (`CONTRACT/global.md` is read in full too); one module's
rules are in its own files, which `scripts/spec-for <paths>` lists.

Specs are not build plans: sequencing, milestones and PR breakdown live elsewhere. A rule gives its reason in one line
where the reason is known; dated decisions and retired designs are in `spec-lore/HISTORY.md`.

## Summary

**Authority and decisions**

- R-STXSN: Where a module spec and a product part disagree about observable behavior, the product part governs, and the
  conflict is surfaced, not silently resolved.
- R-SMCM7: A maintainer-confirmed decision records intended behavior and accepted tradeoffs confirmed directly with the
  maintainer, not proof that the code satisfies it; unconfirmed rules stay just as authoritative.
- R-F64VS: Before a change that conflicts with a maintainer-confirmed decision, an agent raises the conflict with the
  maintainer, unless the user's instruction clearly and intentionally overrides that decision.
- R-4DGJ9: When a maintainer-confirmed decision changes, its detailed contracts elsewhere in the tree are reconciled as
  well as the decision's own rule.
- R-JF35D: A change to a command, subcommand or flag a user types updates every rule that names it, in product parts and
  module specs alike, in the same change.

**Engineering principles**

- R-QDBET: Farhelm uses Rust and tokio in one cargo workspace except for small assets run by other programs on the
  session host (the Pi and OMP reporters and the Claude (Farhelm) SDK adapter). Policy, state and display stay in Rust.
- R-5HAG9: The GPUI desktop app runs no non-Rust code and bundles no runtime. The host assets in R-QDBET travel as data.
- R-48XTJ: Per-harness and per-provider behavior is decided by exhaustive dispatch in the places the harness and
  provider maps list; shared code never branches on individual harnesses or providers.
- R-K9N6P: Direct agent integrations use only interfaces documented and intended for that use. Leave unsupported
  capabilities unavailable. For display only, Codex may use the latest call's reported total as a proxy for context used
  in the same usage report's model window (R-GB1W8). The field meanings for this calculation may rely on OpenAI's public
  implementation. For display only, Codex may also use the recomputed estimate reported inside a verified manual
  compaction, with the window from that report. The meaning and ordering of those fields may rely on OpenAI's public
  implementation. No other exception follows.
- R-Y8JWQ: Choose the right wire design first, then bump the helm–supervisor protocol version if needed; never treat a
  protocol bump as a design downside or distort a wire shape to avoid bumping.
- R-S6GA7: Once the helm or a supervisor accepts a state-changing request, the server owns the work: a client that goes
  away loses the reply, never part of the work (limits in detail).
- R-CWTPV: A handler that a disconnect can leave half done is fixed by moving its execution onto a server-owned task,
  not by adding cleanup or recovery code at each step.
- R-PKF9T: Design for exactly one owning helm per supervisor: no code, state or protocol for sharing a supervisor or
  session between helms or moving one, no choice justified by multi-helm correctness, and policy (approvals,
  permissions, templates, host settings, catalogs) lives in the owning helm.
- R-6DMQT: When a supervisor must pick a helm connection to send something to, it picks the owning helm's; which
  connection a terminal is attached through says nothing about ownership.
- R-KT45S: The helm believes a supervisor only about effects confined to that supervisor's own host; anything reaching
  further happens only where the spec grants it, and arriving on a supervisor connection adds no authority.
- R-R73TB: An error code at one level of abstraction is never equivalent by default to one at another level; translate
  across levels only by case-by-case reasoning recorded where the translation happens.
- R-RVEBF: A database may hold several materialized representations of the same data; writers keep them consistent by
  updating them together in one transaction, and readers may rely on that consistency.
- R-RJVZX: Session IDs must not inject log lines or disguise themselves in logs with invisible or direction-changing
  characters; meet this the simplest way (rejecting non-printable-ASCII IDs, or the logger's escaping).

**Logging**

- R-YNDD0: Farhelm logs with `tracing` everywhere, with `tracing-subscriber` env-filter semantics; the intended shape is
  spans carrying session and host ids, so the required diagnostic trails come from structured context.
- R-AC1JV: Processes log to stderr, never to stdout, and the starter picks where stderr goes; a terminal or agent host
  logs nothing once ready, and the supervisor that drives it logs what happens to it.
- R-R9AQJ: File logging and a `--log-level` flag are intended but not built; today verbosity comes only from
  `RUST_LOG`-style environment (accepted gap).

**Licensing**

- R-WT484: No GPL-family code (GPL, AGPL, LGPL) enters the tree, as a dependency or as copied or closely paraphrased
  source; MPL-2.0 code is allowed only as an unmodified dependency (Zed crates and the copying gap in detail).
- R-8YPZK: Agents read GPL or other copyleft source only in an isolated research agent that reports back general
  approaches and no source details; code adapted from a permissive source carries a comment linking to it.
- R-973H7: Every binary that links code ported or derived from another project carries that project's license notice,
  however small the part.

**Tests and tooling**

- R-JZ3D1: Development tooling assumes a single-user machine with no hostile local accounts; within one run it may
  signal a process number it recorded and may recognise its own files and processes by naming convention.
- R-6HKFY: A checkout runs one harness or tooling command at a time; tooling need not tolerate overlapping runs in one
  checkout (a running docs preview is not a second run).

**Not a bug: review policy**

- R-Y07XH: Where a maintainer-confirmed decision accepts alternative outcomes and prefers the simpler implementation,
  every named outcome is acceptable, and reviewers must not flag one as a defect.
- R-WT3JB: Sanity checks between representations are optional and their absence is not a bug; add no overhead only to
  detect hypothetical corruption, and a review finding names a concrete writer, migration or transaction defect
  (exceptions in detail).
- R-SDPP7: The helm may keep a fixed amount of metadata about a supervisor indefinitely, even while it is unavailable;
  only accumulation without bound over time is a leak.
- R-1A2AX: Defending against state growth from a malicious or buggy supervisor that selectively leaves requests
  unanswered is not required (exceptions in detail).
- R-AZJV7: For now, losing a process-number reuse race inside a short, bounded window is accepted in the supervisor, the
  helm, tests and scripts; carrying a bare process number across unbounded waits or async work, or storing it, is not
  (development tooling's looser rule within one run: R-JZ3D1).

**Leftovers and cleanup**

- R-CH45P: Files left behind are not a leak when bounded by a fixed amount, grown only by a rare explicit user action,
  or removed by the next attempt at the same operation or the next start of the process that owns them; that last case
  is no reason to choose a start-up sweep.
- R-NVVVC: When quitting leaves temporary files or other resources behind, the default fix is to clean them up on the
  quit path, even when the quit skips the code that normally cleans up.
- R-7NVTN: In the user-facing product, do not add or widen a start-up sweep for leftovers (crash and force-quit
  leftovers included) or inter-process locking or ownership markers without the maintainer's approval for the specific
  case (existing and approved mechanisms in detail). It does not apply to maintainer tooling.

**Concern triggers**

- R-3BX7G: Ask of every change: does it change what an older or newer helm or supervisor sends or accepts (messages,
  framing, the hello, the grid and direct-agent streams, stored launches)? If so, read the contracts in detail.
- R-6D400: If a change alters how running terminal or agent hosts, client tags, hello negotiation, adoption/replay, or
  stored snapshots/checkpoints read across builds, read `crates/terminal-host/SPEC.md` (and
  `crates/agent-host/CONTRACT.md` for agent hosts or shared frames) plus the contracts in detail.
- R-RDJKN: Ask of every change: does it change what the app or helm fetches from get.farhelm.io or farhelm.io, or what
  the feedback endpoint accepts? If so, read the contracts in detail.
- R-ZM4W8: Ask of every change: does it change what survives a restart, or what an older or newer build reads back (a
  schema, a file format, a state-directory layout, the meaning of stored data; a changed default counts)? If so, read
  the contracts in detail.
- R-QMPWJ: Ask of every change: could a session started by an older farhelm, or a resumed conversation, hand this build
  something it no longer accepts, or reach a path this change moves or deletes? If so, read the contracts in detail.
- R-C5698: Ask of every change: does it change what the installer writes, what the updater or uninstall reads, what a
  release publishes, or what an older installer or app expects to find? If so, read the contracts in detail.

## Rules

### R-STXSN: Product parts govern observable behavior

The parts under `CONTRACT/` define what the product does; module CONTRACT and INTERNALS files record how the code
delivers it. When the two disagree about something a user can observe, the part is the intended behavior. Raise the
conflict (with the maintainer, or as a block in an unattended flow) rather than quietly editing either side to match the
other.

enforced_by: review

### R-SMCM7: What a maintainer-confirmed decision is

A confirmation only distinguishes direct confirmation from indirectly inferred intent; every other rule stays
authoritative. In this tree a rule is maintainer-confirmed when a history entry under `spec-lore/` that cites it records
the confirmation. R-F64VS and R-Y07XH apply to those rules.

enforced_by: review

### R-F64VS: Conflicts with maintainer-confirmed decisions are raised first

A general request to implement a feature is not such an override. In an unattended run, raising the conflict means the
blocking path the run's flow describes.

enforced_by: review

### R-4DGJ9: Changing a confirmed decision reconciles its detailed contracts

Maintainer-confirmed decisions are defined by R-SMCM7. Grep the rule's ID to find the rules, code and tests that cite
it.

enforced_by: review

### R-JF35D: The command-line surface changes together with its mentions

The command line a user actually types (command names, subcommands and flags) is named in more than one place: the
module that implements it and the product parts that describe it, the `agent-cli-*` parts and others. Changing a command
means updating every one of those mentions in the same change, so they stay in sync. Grep the command or flag across
`CONTRACT/` and the module spec files to find them.

enforced_by: review

### R-QDBET: Rust, tokio, one workspace

This covers the supervisor, the helm, the command line and the UI. The Claude adapter translates calls to and events
from the official TypeScript Agent SDK.

Why: One language across supervisor, helm, CLI and UI maximizes shared types and lets one test suite exercise real
components; tokio because the chosen web stack (axum, tungstenite) lives there, and no exotic async need justifies
anything else.

enforced_by: review

### R-5HAG9: No non-Rust runtime code in the desktop app

The session host supplies the runtime for each asset in R-QDBET. The desktop app never evaluates those assets.

enforced_by: review

### R-48XTJ: Exhaustive per-harness and per-provider dispatch

The dispatch lives over the harness kind and the provider kind; the harness map in
`crates/farhelm-supervisor/src/agent_kind/mod.rs` and the provider map in `crates/farhelm-helm/src/environment/mod.rs`
list where each per-harness or per-provider decision is made, and a new capability goes where they say. Shared code does
not write `kind == X`, `matches!` over specific harnesses or providers, or a `_` arm over them: each of those hands a
new harness or provider whatever the branch does for the ones it does not name. Adding a harness or provider must
require a decision at every exhaustive match.

Source: the repository's agent instructions ("Code rules") and the module map's root notes; no old spec unit.

enforced_by: review

### R-K9N6P: Direct agent integrations use documented interfaces only

For every directly integrated harness, including ACP agents, use only interfaces the provider documents for third-party
clients for the purpose at hand. This includes discovery, authentication, optional features and fallback paths. Check
the contract for the operation, fields and meaning relied on. A documented hook that returns free text gives no
guarantee about the structure of that text. An observed payload, a public source file or a passing probe alone cannot
establish support.

Where a provider documents support for a protocol, use that protocol's specification for standard operations and respect
capability negotiation. Harness-specific extensions and mode semantics need their own provider documentation.

For display only, Codex may use the latest call's reported total as a proxy for context used in the same usage report's
model window (R-GB1W8). The field meanings for this calculation may rely on OpenAI's public implementation. For display
only, Codex may also use the recomputed estimate reported inside a verified manual compaction, with the window from that
report. The meaning and ordering of those fields may rely on OpenAI's public implementation. No other exception follows.

Except for the Codex display calculations above, if the contract is missing or unclear, leave that capability
unavailable. Never fill the gap with a private endpoint, replayed client traffic, scraped screens, undocumented
transcript or state formats, or parsing human-readable output as a machine protocol. This rule governs direct
integrations. Existing terminal-mode behavior is specified separately.

When existing behavior rests on an unverified assumption, raise it with the maintainer before changing that behavior.
Don't extend the dependency or weaken permission checks while resolving it.

Why: Depending on a harness's private implementation risks breaking on upgrade and stepping outside the provider's
permitted use.

enforced_by: review

### R-Y8JWQ: Protocol bumps are not a design downside

Make the right wire and behavior decision first, then bump `PROTOCOL_VERSION` whenever `R-GHG95`, `R-BHMV9` or `R-62WE3`
require it. Never treat the need to bump the helm–supervisor protocol version as a downside of a design choice or a
reason to invent sentinel values, auxiliary validity flags, deferred variants or contorted wire shapes just to stay on
the current version.

Why: Updating remote hosts is already part of an ordinary Farhelm upgrade (`R-HECB1`). Avoiding a bump buys nothing
meaningful and leaves permanent protocol debt behind.

enforced_by: review

### R-S6GA7: The server owns accepted work

The work runs on a task the server owns, not on the task serving the client's connection, and that connection's handler
only waits for the result. A client that disconnects, reloads or is cancelled loses the reply, never part of the work.
This applies wherever a connection's task can be cancelled:

- helm HTTP and WebSocket handlers, which the web framework drops when the client goes away;
- supervisor request handlers, which are aborted after a grace period when the helm's connection closes;
- the helm's answers to agent requests relayed by a supervisor, whose read-only answers are aborted when that
  supervisor's connection ends.

Supervisor Stop and Delete run this way, so disconnect cleanup cannot strand a frozen process tree.

Limits: the rule does not ask for work to outlive the process doing it; surviving a helm or supervisor restart is each
operation's own recovery rules' concern. Nor does it forbid deliberate cancellation: an explicit cancel, such as a
Delete interrupting an upload, is part of the action's own logic, not a side effect of a connection closing.

If another Farhelm takes over the host while an accepted Delete waits its turn on the supervisor, the Delete still runs
under the new owner, subject to its original guards. The new owner gets no warning that a Delete is pending. This is
accepted because the user authorized that exact Delete.

Why: Dropping an async task stops it at whatever step it had reached while blocking work handed to other threads still
finishes, so a multi-step handler would be left half done by a disconnect, in a state nothing later repairs (R-CWTPV).

Coverage: the test pins the helm HTTP case; supervisor handlers, relayed agent requests and Stop and Delete are review.

enforced_by: test:crates/farhelm-helm/src/middleware.rs::ownership_layer_finishes_mutation_after_caller_cancellation,
review

### R-CWTPV: Move execution, do not patch each step

Dropping an async task stops it at whatever step it had reached, while blocking work already handed to other threads,
such as a database transaction, still finishes. A handler written as a sequence of steps (commit a change, then
reconcile running state with it; mark a host busy, then start the job that clears the flag; start killing a process
tree, then relaunch) is therefore left half done by a disconnect, in a state nothing later repairs. Tolerating that with
cleanup or recovery code at each step is the wrong fix.

enforced_by: review

### R-PKF9T: One owning helm per supervisor

Beyond the product rule that one helm owns each supervisor and every session on it (R-JBJRM), this is its engineering
consequence. Do not justify a choice by multi-helm correctness: "this is the rule that stays correct if several helms
connect" is not a reason. Several helms per supervisor is ruled out by policy rather than left open, so there is only
one right helm to ask, and which session a helm displays says nothing about which helm that is. Take over is not such
sharing: it transfers the whole host from one owner to the next. Individual sessions stay with their supervisor, and the
host serves only one helm at a time.

Policy lives in the owning helm: its approvals, permissions, templates, host settings and catalogs stay with that helm,
so the supervisor never has to reconcile policy from more than one helm.

This does not reach a supervisor's many connections from its one owner: per-connection state and the guards that keep a
reconnecting helm's overlapping connections apart stay, and they are not multi-helm accommodations (R-QRXHP).

enforced_by: review

### R-6DMQT: The supervisor sends to the owning helm

enforced_by: review

### R-KT45S: Trust in a supervisor is scoped by effect

A supervisor is believed about things that affect only its own host: which of its sessions sent an upcall, that one of
its sessions exited, what its terminals show. Beyond its own host means another host's sessions, another supervisor, the
helm's machine, or the helm's own state such as settings and credentials. The grants are the agent verbs any agent may
use, each carried out only once the user approved it or the requesting host's "Run farhelm commands from this host
without asking" setting is on; their limits, including those on an agent's host add, edit and remove (R-M5KBT), are in
part `agent-cli-approvals`.

Why: A lie about effects confined to its own host damages only that host, where the supervisor already has full
authority.

enforced_by: review

### R-R73TB: Error codes do not cross abstraction levels by default

The same name or number does not carry the same meaning once it crosses a layer: a supervisor's
`ErrorKind::Unauthorized` says a session-scoped peer asked for something outside its slice, while the helm's HTTP 401
tells a client its device credential was not accepted. A blanket mapping from one layer's codes to another's is
forbidden, even when every current code happens to line up.

enforced_by: review

### R-RVEBF: Materialized representations stay transactionally consistent

For example, a session's full JSON record alongside columns extracted for lookup, filtering or ordering. This is an
accepted implementation choice: writers derive mutually consistent values and update them together in the same
transaction. Good test coverage of those writes and of the relevant migrations establishes the invariant.

enforced_by: review

### R-RJVZX: Session IDs in logs

Rejecting IDs outside plain printable ASCII is acceptable; choose it when it is simpler. There is no requirement to
accept or carry arbitrary Unicode session IDs through the system. Safe escaping by the configured logging formatter also
satisfies the rule, without a separate escaping helper at each call site. Do not add duplicate escaping or new
infrastructure where the logger already provides it. The rule concerns session IDs; it is not a general validation
framework for every externally supplied value.

Coverage: the hook test pins the hook log; the session-reference test pins control characters at the helm's ingress;
other log sites are review.

enforced_by: test:crates/farhelm/src/hook.rs::payload_values_cannot_smuggle_line_or_direction_controls,
test:crates/farhelm-proto/src/session_ref.rs::empty_control_and_dot_suffixes_are_refused, review

### R-YNDD0: tracing everywhere

The trails are the ones the global part requires (R-X0VQ2): creation, PTY lifecycle, attachment transfer, reconnection
and resume.

Why: tracing is the ecosystem standard, and span context is the cheap way to make "logs are available for X" a property
of the architecture instead of a discipline.

enforced_by: review

### R-AC1JV: Logs go to stderr

The systemd journal for a setup-managed supervisor, the terminal for one started by hand, and `supervisor.log` in its
state directory for the desktop app's detached supervisor, because that supervisor outlives the app whose stderr it
would otherwise share. A terminal host's standard streams are on `/dev/null` once ready (`crates/terminal-host/SPEC.md`,
"Start and readiness"), and so are an agent host's (R-Q3EPQ).

Why: Under `farhelm internal stdio` the process's stdout is the protocol channel, so a stray line there corrupts frames.

enforced_by: review

### R-R9AQJ: File logging is not built

The intended shape is file logging under ~/.local/state/farhelm/logs/ with rotation (tracing-appender) and a
`--log-level` flag. The desktop supervisor's `supervisor.log` (R-AC1JV) is stderr redirection, not this file logging.

enforced_by: review

### R-WT484: No GPL-family code; MPL-2.0 only unmodified

Zed's crates other than `gpui`, `gpui_macros`, `gpui_platform`, `gpui_util`, `gpui_tokio` and `scheduler` are assumed
GPL unless checked, and so are Zed's keymap and settings JSON. cargo-deny enforces the dependency half: `deny.toml`
holds a license allowlist without GPL, AGPL or LGPL, and denies every git source because cargo-deny cannot check a git
repository's license (R-M19G2). Accepted gap: copying cannot be caught by a tool, so the review gate asks.

Coverage: `deny.toml` covers dependency licenses; copied or paraphrased source, MPL modifications and the Zed crates are
review.

enforced_by: lint:deny.toml::[licenses], lint:deny.toml::MPL-2.0, review

### R-8YPZK: Handling other projects' source

enforced_by: review

### R-973H7: Ported code carries its license notice

enforced_by: review

### R-JZ3D1: Development tooling assumes a single-user machine

Development tooling is the test harnesses, the capture and recording scripts, deflake, the docs preview, the agent
records tool and the plans tooling. It need not defend against hostile other local accounts: a secret in a process's
arguments, an X display without authentication, or a race with another account's symlink are accepted. Within one run,
tooling may signal a process number it recorded earlier in that run without rechecking it; keeping a number across runs
(a daemon's process-number file, for example) is not accepted. Tooling may recognise its own files and processes by
naming convention, such as a run's private path in a command line or the demo recorder's still-image names, and may act
on whatever matches.

Why: process numbers are very unlikely to wrap around in the few seconds a typical test holds one (R-AZJV7). Longer runs
carry more risk. Single-user development tooling accepts it because rechecking process identity throughout the harnesses
and scripts would complicate them for little benefit.

enforced_by: review

### R-6HKFY: One tooling run per checkout

This covers the test harnesses, screenshot and video capture and publishing, deflake and similar tooling. The docs
preview server, which one agent leaves running beside its own commands, is not a second run in this sense. Keeping
concurrent agents in separate checkouts is the maintainer's responsibility.

enforced_by: review

### R-Y07XH: Accepted alternative outcomes are not defects

Every named outcome is explicitly acceptable, not an unresolved specification gap. Reviewers must not require additional
machinery solely to select another accepted outcome. The decision's firm boundaries still hold: the allowance does not
extend to unrelated behavior or override other requirements.

enforced_by: review

### R-WT3JB: Consistency checks are optional

Sanity checks comparing representations that should agree are encouraged where they are extremely trivial and add no
meaningful performance cost or implementation complexity. They are optional, and the absence of such a check, or unequal
coverage of these checks across read paths, is not itself a bug. Do not add repeated decoding, extra queries, recovery
machinery or other overhead merely to detect hypothetical corruption of correctly maintained transactional data.

A review finding names a concrete writer, migration or transaction-boundary defect that can violate the invariant,
rather than asking every reader to re-prove it.

Exceptions: this reliance on internal transactional writes does not remove validation requirements at external input
boundaries, and it does not excuse an established write-consistency bug.

enforced_by: review

### R-SDPP7: Fixed supervisor metadata is not a leak

Retention duration alone is not a leak or a bug. The distinction is whether state accumulates without bound over time,
not whether an unavailable supervisor's metadata eventually expires.

enforced_by: review

### R-1A2AX: No defense against a supervisor that withholds replies

For example, a supervisor may keep a connection alive while leaving some requests unanswered, retaining their
reply-routing bookkeeping. The lack of special cleanup, timeouts or quotas against growth under that behavior is not a
bug; spend no implementation complexity on it.

Exceptions: this does not excuse unbounded accumulation during ordinary operation with a correctly behaving supervisor,
or failure to perform the specified cleanup when a connection is retired or a host is removed. The broader acceptance of
denial of service by a malicious or arbitrarily broken host (R-S4PS3) stands; this example does not narrow it.

enforced_by: review

### R-AZJV7: Process-number reuse inside a short window

Code that signals or adopts a process by its number may lose the race in which that process exits and the kernel hands
the number to an unrelated process within a short, bounded window: between reading a number and checking it, between
reaping a child and signalling its group, while a watchdog fires just as its child finishes, or during a polling loop of
at most a few seconds. The supervisor's start-time revalidation narrows these windows without closing them. Development
tooling has a looser rule within a single run (R-JZ3D1).

The acceptance is deliberately interim. It stops review findings about such windows until two questions in `TODO.md` are
settled: whether requiring a systemd user manager on Linux lets the number-based walk go there, and what process cleanup
should promise on macOS.

Why: Reuse inside such a window is vanishingly unlikely (Linux hands numbers out in order up to `pid_max`, millions on
current systems; macOS's range is about 100k), and modern Unix software ordinarily relies on exactly that.

enforced_by: review

### R-CH45P: When leftover files are not a leak

Such files need no extra cleanup machinery. An example of a rare explicit user action is switching the release download
source. As with retained supervisor metadata (R-SDPP7), the line is accumulation without bound over time during ordinary
operation. The next-start case describes cleanup that already exists; it is not a reason to choose a start-up sweep over
cleanup on quit (R-NVVVC).

enforced_by: review

### R-NVVVC: Clean up on quit

The desktop app's Quit, for example, ends in a hard exit that runs no destructors; the fix there is to run that cleanup
on the quit path.

Why: The quitting process knows exactly which resources are its own; a sweep at the next start has to work out whether
another running process still owns what it finds, which is where locks, ownership markers and compatibility cases come
from.

enforced_by: review

### R-7NVTN: No start-up sweeps or inter-process locking without approval

Do not add or widen a sweep that reclaims leftovers at a future start-up, and do not add or widen inter-process locking
(lock files, advisory locks, ownership markers or anything else that coordinates between processes) or similar machinery
to tell a live owner's resources from abandoned ones; either needs the maintainer's approval for the specific case
first. Leftovers from crashes and force-quits, which cleanup on quit cannot reach, stay uncovered by default, and a
sweep for them is such an addition. Existing start-up cleanups and inter-process locks specified by module contracts —
such as attachment reconciliation, repository-cache sweeps and flocks, spare-claim and leftover build-artifact cleanup,
archived-checkout trash startup recovery, vanished-session launch-spec cleanup, and the supervisor state-directory and
installation locks — remain in place and are not violations (see also R-CH45P); adding a new one, or widening an
existing one, still needs approval for that case. Approved case by case, as start-up sweeps: the terminal-host startup
reclaim (R-AVBFC), ending a superseded agent terminal host on reload once a later launch is confirmed (R-SC37A), the
startup retry of failed Restart cleanup after a session's deletion (R-TTSY5), the installer's clearing of a killed run's
staging and trash folders at its next run (R-1172X), the startup sweep's removal of an unknown or superseded launch's
hold marks (R-RNNTW), the agent-host startup reclaim (R-45HRB), which mirrors the terminal-host one, and the clearing,
before the reload, of host launch records whose file name carries another boot of this host (R-CKFZJ). The desktop app's
supervisor record (R-5CNBG) is approved as an ownership marker between processes.

The rule is meant only for the user-facing product. It does not apply to maintainer tooling.

enforced_by: review

### R-3BX7G: Concern trigger: supervisor wire

Read the CONTRACT of `crates/farhelm-proto` and of its grid, direct-agent and launch submodules, the agent-relay and
agent-credentials shared contracts under `crates/`, and part `durability-and-upgrades`. For a change to the direct-agent
stream, also read the CONTRACT of the helm's sessions module (`crates/farhelm-helm/src/sessions`) and the CONTRACT and
INTERNALS of the desktop app's direct-agent module (`crates/gui/farhelm-gui/src/direct_agent`).

Source: the module map's `[[trigger]]` entries, the concern-trigger layer of the spec-tree design the maintainer
approved; no old spec unit. The automatic diff signals (paths, changed-line patterns) are in `CONTRACT/index.md`.

Coverage: `scripts/spec-for --diff` fires the trigger; the grid fixture test pins only the grid stream's format;
answering the question is review.

enforced_by: check:scripts/spec-for --diff,
test:crates/farhelm-proto/src/grid_tests.rs::valid_fixtures_decode_and_encode_back_to_the_same_json, review

### R-6D400: Concern trigger: terminal and agent host wire

Read the CONTRACT of the terminal host, of the supervisor's hosts module and of `crates/farhelm-terminal-emulator`, the
running-sessions shared contract, and part `durability-and-upgrades`. A change to the terminal host's kinds or frames
also reads `crates/agent-host/CONTRACT.md`, whose R-6Z86Z reserves kind ranges that bind the terminal host too. For an
agent host, read its CONTRACT (which holds its whole wire contract) and the terminal host's, whose connection frames it
shares.

Source: the module map's `[[trigger]]` entries, the concern-trigger layer of the spec-tree design the maintainer
approved; no old spec unit. The automatic diff signals are in `CONTRACT/index.md`.

enforced_by: check:scripts/spec-for --diff, review

### R-RDJKN: Concern trigger: release site and web

Read the release-site shared contract, the CONTRACT of the website module, of the helm's notices module and of the
desktop app's updater module, and parts `app-updates` and `feedback-announcements-help`.

Source: the module map's `[[trigger]]` entries, the concern-trigger layer of the spec-tree design the maintainer
approved; no old spec unit. The automatic diff signals are in `CONTRACT/index.md`.

enforced_by: check:scripts/spec-for --diff, review

### R-ZM4W8: Concern trigger: persisted state

Read the CONTRACT of the helm's and the supervisor's store modules, and parts `durability-and-upgrades` and
`settings-and-preferences`. A changed default counts because it changes what stored data means without changing any
format.

Source: the module map's `[[trigger]]` entries, the concern-trigger layer of the spec-tree design the maintainer
approved; no old spec unit. The automatic diff signals are in `CONTRACT/index.md`.

enforced_by: check:scripts/spec-for --diff, review

### R-QMPWJ: Concern trigger: running sessions

Read the running-sessions shared contract, the terminal host's and the agent host's CONTRACTs, and part
`durability-and-upgrades`. For a directly integrated agent, a running agent host holds a checkpoint an older build wrote
(R-AE47K): read the supervisor's `direct_agent` CONTRACT too.

Source: the module map's `[[trigger]]` entries, the concern-trigger layer of the spec-tree design the maintainer
approved; no old spec unit. The automatic diff signals are in `CONTRACT/index.md`.

enforced_by: check:scripts/spec-for --diff, review

### R-C5698: Concern trigger: installer and updater layout

Read the Mac bundle layout, updater-installer and release-site shared contracts, and parts `install-local` and
`app-updates`.

Source: the module map's `[[trigger]]` entries, the concern-trigger layer of the spec-tree design the maintainer
approved; no old spec unit. The automatic diff signals are in `CONTRACT/index.md`.

enforced_by: check:scripts/spec-for --diff, review
