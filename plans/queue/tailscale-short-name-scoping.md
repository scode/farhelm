# Scope short Tailscale host names to your own tailnet and guide unmatched-name fixes

You are the executing agent for this plan. Run it unattended, start to finish, under `plans/AGENTS.md` and
`plans/.agents/executing.md`. This file is self-contained: it holds the goal, the settled decisions and the steps. The
planning conversation is not available to you.

## The goal

A Tailscale host in Farhelm can be entered by a short name such as `dev`. Today that short name matches a machine in any
tailnet the user can see, including one that belongs to somebody else. The machine it matches decides which SSH host key
Farhelm trusts and which machine receives the sign-in answers, so a short name must only ever mean one of the user's own
machines. Separately, when no machine matches, Farhelm says only that nothing matched. A user whose host broke because
Tailscale knows the machine under another name gets no help finding that name.

Build these two changes:

1. A short name finds only a machine in the user's own tailnet. A machine from another tailnet needs its full Tailscale
   name or its Tailscale IP, and the refusal says so and shows the full name to enter when Farhelm knows it. There is no
   opt-in and no confirmation prompt.
2. A refusal for a name that matches nothing explains where to find the name or IP Tailscale uses, and lists the user's
   own machines that report the old name, for the user to verify. Farhelm never connects to one of them on its own.

### Acceptance criteria

- A short name that Tailscale assigned to exactly one machine in the user's own tailnet resolves to it, also when a
  machine in another tailnet has the same short name.
- A short name that matches only machines outside the user's own tailnet is refused before SSH runs. The refusal
  explains the requirement and names the full Tailscale name (or Tailscale IP, when there is no name) where available.
  Entering that full name or IP resolves the machine.
- A short name that fits several of the user's own machines is still refused, naming candidates.
- When Tailscale assigns names but its status does not say which tailnet is the user's own, every short name is refused,
  asking for a full name or IP and showing matching full names to verify.
- On a network whose control server gives no machine a DNS name, reported hostnames keep working as short names, except
  for machines Tailscale's status marks as belonging to another tailnet.
- An unmatched name or IP gets guidance on where to find the assigned name or IP. An unmatched short name, or an
  unmatched full name in the user's own tailnet, also lists the user's own machines reporting that hostname, presented
  as unverified.
- When a short name matches another tailnet's machine by assigned name and also one of the user's own machines by
  reported hostname, the refusal names both.
- Candidate lists are short, escaped and marked when cut. No refusal carries Tailscale's status JSON or keys.
- `R-8NGCK`, `R-SD8RV` and `R-S6JK2` say what the code now does, in the wording under "Spec compliance".
- The covered TODO entry is gone from `TODO.md`, and the existing unreleased changelog fragment describes the result.

### Out of scope

- Any opt-in, confirmation prompt, or automatic reconnection to a candidate machine.
- GUI layout, panels, dialogs or controls. The existing error surfaces already show and escape this text.
- Database, protocol or stored-format changes, and any migration of hosts already saved under a short name.
- The other Tailscale items in `review_feedback_queue/`: `signed-out-tailscale-called-not-running.md`,
  `tailscale-switch-breaks-plain-ssh-host.md` and `offline-tailscale-machine-not-named.md`. This plan fixes none of
  them.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`, referred to below as the checkout the
executing session runs in. That checkout is the nearest Git worktree or jj workspace containing the session's working
directory (a `.git` file counts as well as a `.git` directory). Never try an enclosing checkout after the nearest one
fails the check.

Your first action is to confirm that one of the nearest checkout's remotes points at `scode/farhelm`, comparing host,
owner and name, so SSH and HTTPS URLs both match, with or without `.git`. If none does, stop before the resume protocol
and write nothing, the log included. Report that the goal has to be started from a checkout of the project.

Every repository path in this file is relative to that checkout's root.

## Working log and resume protocol

The working log is the plan's record, `plan/tailscale-short-name-scoping`. After you hold the claim, run
`cargo xtask records path plan/tailscale-short-name-scoping` from the checkout's root. The log is `log.md` in the
directory it prints. `plans/.agents/outside-files.md` has the rules for records, including when they are pushed. No log
is ever created beside the checkout.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with the absolute path of that
`log.md`. If the log already exists, read all of it and resume where the previous session stopped, checking it against
reality (version control state, the plan's open PRs, `queue status`) instead of starting over. If it does not exist,
this is a fresh start. A resume also runs the resume check in `plans/.agents/executing.md`, "Executing one plan",
step 7.

Log major design decisions as they happen with a scannable `DECISION` label, along with the alternatives considered. An
unlogged decision is effectively a hidden one.

## Execution mode: no-workhorse

The user requires no-workhorse mode for the whole run:

- Never send a unit of your own work to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active when the
  run starts, this file is the user's instruction to stop it.
- Sub-agents at your own model and effort are fine when they are likely to finish the work sooner without costing
  quality. That is your call. Concurrent agents that might conflict can work in separate worktrees or jj workspaces
  whose results you merge back. You own the stack and every PR.
- A sub-agent whose model is not available natively is launched through the `scode-harness-shellout` skill.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rule
against delegating work. Launch them as that section says:

- the resume check;
- the cold read of a Blocked question, and the cold read of the delivery report;
- the spec-compliance review (`.agents/spec-compliance-review.md`);
- the final user-facing text review (`.agents/user-facing-text-review.md`), on the model that file hard-codes.

The PR review gate runs at the model and effort demanded under "Review gate". A scope reassessment runs at your own
model and effort.

## Resource watchdog

Mandatory. Start it right after the resume protocol and before the first delegation or slow build, and keep it for the
whole run. An unattended run fills disks and memory with build output, and a full disk or an OOM kill ends it with no
other signal.

**The script.** Use the Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill. Resolve it at run time
from wherever your harness has that skill installed, with symlinks resolved, and record the resolved path in the log. Do
not write a watchdog of your own. Its module docs describe each subcommand's output.

**What it watches.**

- The status file is `farhelm-plan-tailscale-short-name-scoping-watchdog.json` in the parent directory of the executing
  checkout, derived as `scode-build-goal`'s "Placing the files" describes. It never goes in the record's directory.
- Pass each of these to `sample` as a `--path`: the executing checkout's root, the home directory, the system temporary
  directory, the directory holding the status file, your scratch directory, and any worktree or build directory the run
  later creates on another filesystem (restart the sampler with it added).
- The interval is 60 seconds.
- Keep the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, when smaller
  than 20 GiB), or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10% available while
  also under 4 GiB. It reports a shortage once, again each time the resource loses another quarter, and once on
  recovery.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every printed line is a notification and a quiet sample prints nothing. The observer prints `STALE` once the status file
is two sample intervals old, which catches a sampler that hangs without exiting. Whenever either is re-armed or
restarted, stop the other and arm both again, observer first, then run `check`. An expiry notice is routine. A monitor
that exits is a monitoring failure.

**Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Arm the observer first
(`watchdog observe --status <file> --exit-on-event`), then the sampler with the same arguments as in Claude Code, as two
separate runs. Then run `check` and carry on. The observer goes first because it relays only events recorded after it
started. The sampler never exits on purpose, so its run wakes the session only if it dies. The observer exits with
status 10, printing the event, on the first event or on a heartbeat going stale. On that callback, acknowledge it, arm a
fresh observer, run `check` and act. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any
alert in that run's `stdout.log`, and arm a new sampler. Stop your own runs only through their handles. Wake-ups arrive
when a turn ends and only in an interactive session with a connected client. A `codex exec` session uses the fallback.

**Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler run with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed.

Stop the throwaway runs afterwards.

**Fallback.** When the harness has neither mechanism, or verification fails, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at boundaries. Do not poll the status file on a timer,
do not lengthen the interval, and do not count a process-exit notification as delivering alerts from a sampler that is
still running. Without `deno` there is no watchdog at all, which counts as a dead monitor: launches pause until it is
installed.

**Acting on it.** Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a
delegate returning, a PR finished, a handoff).

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Stop launching
  delegates, remove finished worktrees and build caches this run owns, wait for or kill the delegate most likely
  responsible, and resume launches only once `check` passes. When nothing this run owns can free enough, log the
  shortage as a blocker and keep launches paused. A disk alert that cannot be cleared means giving the claim back, per
  `plans/.agents/executing.md`, "Executing one plan". Never touch another agent's files or processes to free space.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses new launches until monitoring is restored and `check` passes. Stop a hung sampler before starting a new one, so
  two never write the same status file. A sampler that dies again before writing a sample, or a source that stays
  unreadable after a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need nothing beyond that `check`.

**Lifecycle.** Record the monitor handles, the status and watched paths and the delivery mechanism in the log, and carry
the watchdog's state in every handoff note. If the status file's heartbeat is still fresh at the start of a session, an
earlier session's monitors are still running: stop them through the handles in the log where that works, otherwise kill
the `pid` the status file names, then start your own. Ignore callbacks from runs this session did not arm. A resumed
session runs `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop
the monitors when the plan closes.

## Requirement sources

The four sources below carry different weight. Only the first two are the user's. A reviewer may challenge anything in
the fourth.

### 1. The covered TODO entry, verbatim

> - **Scope short Tailscale host names to your own tailnet and guide unmatched-name fixes.** Resolve short Tailscale
>   host names only to machines belonging to your own tailnet, requiring the full Tailscale name or Tailscale IP for
>   machines shared from another tailnet and explaining that requirement (showing the full name to enter where
>   available) when a short name matches only a shared machine, without adding an opt-in or confirmation prompt.
>   Alongside this, add careful replacement-name guidance to unmatched Tailscale host refusals: explain where to find
>   Tailscale's assigned name or IP and surface candidate machines reporting the old name for the user to verify,
>   without ever connecting automatically. From plan `trust-stays-with-its-machine`.

### 2. Maintainer decisions

These were settled at planning. Do not reverse them.

- **Short-name rule (`R-8NGCK`): confirmed, with its four edges.** (1) If Tailscale assigns names but the user's own
  tailnet cannot be determined, short names are refused. (2) On control servers that assign no names, machines from
  another tailnet are still excluded from short names and need their Tailscale IP. (3) Candidate hints include only
  machines in the user's own tailnet, or nameless machines not marked as another tailnet's, and they also run when a
  full name in the user's own tailnet no longer matches. (4) When a short name matches both another tailnet's assigned
  name and one of the user's own machines' reported hostname, the refusal names both, so Farhelm never nudges the user
  only toward a foreign machine.
- **Aliased hosts (`R-SD8RV`): widen the existing exception** to all four refusals that name candidates (several
  matches, only a shared machine, unknown own tailnet, and an unmatched name that the user's own machines report). The
  same message appears everywhere the error does: Add host, Host settings, Hosts, setup, Update, Uninstall, session
  cards and refusals to agents. Splitting the text per surface was considered and declined.
- **Container hosts (`R-S6JK2`): the larger known gap is accepted.** A container host with no recorded machine and
  account, saved under the short name of a shared machine, cannot be restored by a rename. **Forget this host** is the
  way out.
- **All spec updates that follow from this plan are authorized.** That covers the three edits under "Must change". An
  unlisted rule change that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", still blocks.
- **Execution mode, review gate and release note** are settled as their sections here state.

### 3. Binding repository constraints

- The rules under "Must honor" below. The ones that shape the design most are `R-FQ3VN` and `R-B9B3D` (refuse before SSH
  runs), `R-H3RQE` and `R-GZX6D` (bounded, escaped, no status dump), and `R-569FE` and `R-BN9KY` (what a remote machine
  says about itself is untrusted).
- `AGENTS.md`: "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation" and
  "Claude Code shell commands". Follow them as they stand when you run.
- `.agents/test-authoring.md` for new and changed tests. No test may modify the environment of the process running it.
- `website/AGENTS.md`, "Regular changes do not edit docs pages".
- `plans/AGENTS.md`, "Trivial fixes go in the work, not the report".

### 4. Planner-proposed implementation choices

These serve the requirements above and stay open to a better idea within the same scope. Log a departure as a DECISION.

- **Work inside `Status::resolve`.** Every caller (live connections, Add host, setup, Update, Uninstall and the
  container address check) already reaches it through `TailscaleSshAccess::prepare` and `resolve_peer`. One change there
  gives all of them the same behavior and the same message, with no caller changes.
- **How to find the user's own tailnet.** Read `CurrentTailnet.MagicDNSSuffix`, then the older top-level
  `MagicDNSSuffix`, then whatever follows the first `.` in `Self.DNSName`. Trim surrounding dots, skip empty values, and
  compare without regard to ASCII case. Upstream documents the second as the deprecated name of the first. This order is
  local mechanism, so it belongs in the docstrings of `tailscale.rs` and not in the spec.
- **How to tell a machine is outside it.** A machine shared with the user carries a DNS name in the other tailnet, so
  the suffix is what identifies it. Upstream's `ShareeNode` flag on a peer means something different: the peer belongs
  to somebody one of the user's machines was shared with. Such a peer is outside the user's own tailnet too, so treat
  either signal as "outside". Do not describe `ShareeNode` in comments as marking machines shared with the user.
  "Belongs to another tailnet" is true in both cases, which matters when you write the refusal.
- **Networks without DNS names.** There the flag is the only signal Tailscale's status gives. The planner knows of no
  control server that assigns no names and still shares machines between tailnets, but did not verify that. If it turns
  out to matter, it is a negligible edge of the approved rule text rather than a new decision: say it in the report.
- **Candidate formatting.** Reuse `crate::manager::peer_text_capped`, which already escapes, cuts on a character
  boundary and marks the cut. The client module already depends on the manager module. Show at most two distinct
  addresses per list, the number today's refusal shows, then `and N more`.
- **An unaddressable peer is not a candidate.** Today's `Peer::display_address` falls back to the reported hostname when
  a peer has neither a DNS name nor an IP. Suggesting that hostname as a destination would send the user in a circle, so
  the replacement returns nothing for such a peer.

## Implementation outline

One PR. Both halves of the work change the same function, the same rules and the same changelog fragment, so splitting
them would only have the second PR rewrite the first.

The change is roughly 120 to 200 lines without tests (a planning estimate, not a target). It adds no persistent state,
no subsystem and no new dependency. It extends the parser and resolver in `crates/farhelm-helm/src/ssh/tailscale.rs` and
reuses:

- `Status::resolve`, `resolve_peer` and `status_failure` in that file, the single refusal path;
- `peer_text_capped` in `crates/farhelm-helm/src/manager.rs`, for escaping and cutting.

`destination_host`, which checks the shape of what the user typed without asking Tailscale, stays separate and
unchanged. Which tailnet a machine is in is only known from the live status.

### PR 1: `fix: keep short Tailscale host names inside your own tailnet`

Bookmark `plan/tailscale-short-name-scoping/01-own-tailnet-names`.

**Step 1: the status model.** In `crates/farhelm-helm/src/ssh/tailscale.rs`:

- Add `current_tailnet` (optional, with its `MagicDNSSuffix`) and the top-level `MagicDNSSuffix` to `Status`, and
  `ShareeNode` to `Peer`. All default when absent, since older Tailscale versions and other control servers leave them
  out. A JSON `null` for `CurrentTailnet` is valid too.
- Add a helper that returns the user's own tailnet suffix in the order above, or nothing.
- Add a helper that splits a peer's assigned DNS name into its first label and the rest.
- Replace `Peer::display_address` with one that returns the assigned DNS name, else the first Tailscale IP, else
  nothing.
- Add one small formatter for candidate lists: distinct addresses, at most two, each through `peer_text_capped`, then
  `and N more`. The result is already quoted, so interpolate it as is rather than with `{:?}`.

**Step 2: resolution.** Exact Tailscale IPs and exact full DNS names keep working for every machine, whichever tailnet
it is in, and still refuse when more than one machine matches. Then, for a short name:

| Situation                                                                  | Result                                                                                                                                                           |
| -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Names assigned, own tailnet known, one own machine assigned the name       | Resolve to it, whatever other tailnets hold                                                                                                                      |
| Names assigned, own tailnet known, several own machines assigned the name  | Refuse as ambiguous, naming own candidates                                                                                                                       |
| Names assigned, own tailnet known, only outside machines assigned the name | Refuse: short names are for your own tailnet, enter the full Tailscale name or IP. Name the outside candidates, and own machines reporting that hostname, if any |
| Names assigned, own tailnet known, nobody assigned the name                | Refuse as unmatched, with guidance and own machines reporting that hostname, if any                                                                              |
| Names assigned, own tailnet unknown                                        | Refuse every short name: Farhelm cannot tell which machines are yours. Ask for a full name or IP, naming machines assigned that short name, if any               |
| No names assigned to any machine                                           | Match the reported hostname among machines not marked `ShareeNode`: one resolves, several are ambiguous                                                          |
| No names assigned, only `ShareeNode` machines report the name              | Refuse, asking for the Tailscale IP and naming it where available                                                                                                |
| No names assigned, nobody reports the name                                 | Refuse as unmatched, with guidance                                                                                                                               |

For an unmatched full name or IP, give the same guidance. When the full name is `<label>.<own suffix>`, also list own
machines that report `<label>`. This is the host saved as `dev.tail.example` that Tailscale has since renamed to
`dev-1.tail.example`. For another tailnet's full name or an IP, list no candidates.

"Own machines reporting that hostname" always means: not marked `ShareeNode`, with either an assigned name in the own
tailnet or no assigned name at all, and with an address to show. Everything else is left out, so that a machine in
somebody else's tailnet cannot put itself in the user's replacement hints by choosing a hostname.

**Step 3: refusal wording.** Write for someone running Farhelm:

- Say where to look for the assigned name or IP: Tailscale's machine list, or `tailscale status`.
- Present machines that only report the name as unverified, and tell the user to check them in Tailscale before changing
  the host's address.
- Put the explanation and the instruction before the candidates. The host manager cuts a refusal at 1024 bytes
  (`PEER_TEXT_CAP`), and `peer_text_capped` applies its cap before escaping, so a name full of control characters can
  grow past its cap. With candidates last, a cut costs a candidate rather than the instruction.
- Choose the per-candidate caps so that ordinary names always fit in full: 253 bytes, the longest DNS name, when there
  is one list, and tighter (128 bytes was the planning figure) when the refusal carries two.

**Step 4: tests.** They go beside the existing ones in `tailscale.rs`, on JSON fixtures. `FIXTURE`'s two `race` machines
have suffixes other than its own machine's, so they are now outside machines and `requires_one_node_with_a_key` no
longer tests ambiguity. Change the fixture so that it covers both ambiguity within the own tailnet and a name held only
outside it. Cover:

- an own machine resolves when an outside machine has the same short name, by suffix and by `ShareeNode`;
- a short name held by one or several outside machines is refused with the explanation and their full names, and the
  full name and the IP both resolve;
- the order of the three suffix sources, surrounding dots, letter case, and absent or null fields;
- the refusal when names are assigned and no suffix can be determined;
- guidance and candidates for an unmatched short name and for an unmatched full name in the own tailnet, with outside
  machines, `ShareeNode` machines and unaddressable machines left out, and nothing resolved;
- the overlap case, with both sides named and the whole refusal within 1024 bytes for names of ordinary length;
- a network with no DNS names: reported names still work, `ShareeNode` machines do not match and are refused with their
  IP;
- candidates capped at two plus `and N more`, long names marked as cut, control characters escaped;
- a refusal made from a large status through `status_failure` carries no status JSON, no keys and no peers beyond the
  capped candidates, in both its public text and its private detail;
- the widened alias exception (`R-SD8RV`): the candidates are in the public text of each of the four refusals, which is
  the text that aliased hosts show and agents receive. Put it in `tailscale.rs`, or beside
  `a_refusal_about_an_aliased_host_keeps_its_address_and_sign_in_output_back` in
  `crates/farhelm-helm/src/agent_requests.rs` if it needs the whole path.

**Step 5: specs, in the same PR.** Make the three edits under "Must change":

- `CONTRACT/hosts-connection.md`: `R-8NGCK` (summary, detail and `enforced_by`) and `R-SD8RV` (detail and
  `enforced_by`).
- `CONTRACT/environments-containers.md`: `R-S6JK2`'s known gap.
- `spec-lore/HISTORY.md`: record the maintainer's three confirmations (`R-SMCM7`), dated by the planning PR that added
  this plan, with this plan's slug as the source and what each one supersedes. Read the existing entries for these rules
  first. The one from 2026-12-25 says a rename brings a container host back, which this plan narrows.

**Step 6: the changelog fragment.** `releasing/changelog.d/tailscale-assigned-names.md` describes the unreleased work
this plan follows up. Edit that fragment rather than adding a second one (`AGENTS.md`, "Changelog fragments"). It has to
cover the own-tailnet scope, the need to change a saved short name of another tailnet's machine to its full name or IP,
the better refusal, and the container hosts that a rename cannot bring back. Check its existing sentences too: the one
promising that a rename in Tailscale restores such a host is no longer true for every host. If the fragment is gone when
you start (a release consumed it), write a new one.

**Step 7: TODO and review queue.** This is the plan's last code PR, so it removes the covered entry, "Scope short
Tailscale host names to your own tailnet and guide unmatched-name fixes", from `TODO.md`. The entry cites no
`review_feedback_queue/` items and planning found none that this work fixes. If what you build does fix a queued item,
remove or narrow it in this PR per `review_feedback_queue/AGENTS.md`.

**Step 8: small fixes nearby.** The docstring of `peer_text_capped` says its only other caller is gone. It is already
out of date, and this work adds another caller, so correct it here.

Optionally leave a short factual note in `website/docs-notes.d/` saying that the pages on adding a remote host and
managing hosts describe short Tailscale names without the own-tailnet limit. Facts and pointers only.

Finish with a documentation pass over every touched file. Comments cite rule IDs instead of restating what a contract
promises.

### Validation

Choose checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md` and `.agents/validation.md` when you
get there. The planner expects these to be enough: the `farhelm-helm` tests selected by `test(/tailscale/)` (plus any
`agent_requests` test you add) through `scripts/record-test-run.py`, clippy on `farhelm-helm` with all targets and
warnings denied, the test-sleep check, `scripts/spec-for check`, the changelog format check, and formatting. Nothing
here calls for the full workspace suite, GUI goldens or a live Tailscale connection. Never use the maintainer's own
Farhelm install for any of it.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review at your own model and effort
with the charter below. Give it the TODO entry, the maintainer's decisions, the outline, the current diff, and the
proposed departure: what changed, why it is necessary, and which simpler alternative was ruled out. Name the private
findings file in the prompt.

A new parser, a stored record of tailnets, a second message channel for some surfaces, a compatibility layer, a new
mechanism that does an existing one's job, or a generalization the outline did not plan can all signal such a departure.
These are examples, not a blacklist. Repeated corrective reviews of the same component also require reassessing whether
it is needed before another repair round. Reuse an existing review that can answer the question rather than scheduling
periodic ones, and do not review every helper.

The charter:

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

A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the
agreed scope: decide it after the reassessment and log it as a DECISION. Anything beyond the agreed scope follows
"Unattended fallback". Give any sub-agent a bounded unit within the outline. An unapproved new mechanism is outside its
task: it leaves that part unimplemented and reports the dependency, with checks and incomplete work stated honestly.

## PR discipline

- Use the `jjstack` skill. The stack's base is `main@origin`, or this plan's own open PRs on a resume, never another
  plan's PRs. Set it up per `plans/.agents/executing.md`, "Executing one plan", step 6, and stay on that base: never
  rebase onto `main@origin` mid-stack or before delivery. The landing monitor does the one careful rebase.
- Bookmarks are `plan/tailscale-short-name-scoping/<nn>-<short-name>`.
- PRs are drafts and stay drafts. Never mark one ready and never merge one.
- Before every push of a plan bookmark, do what step 9 of that section says: confirm the claim is still yours, and push
  the records first.
- Correct a PR by restructuring it, not by stacking a correction on top. That applies to every open PR of this plan,
  including ones an earlier session built.
- The outline has one PR. If you need a second, no code may be added in one and deleted in the next, and step 7 of the
  outline moves to the last code PR.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one page a code plan may touch,
  `custom-agent-contract.md`, does not apply here.
- PR titles and commit messages, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits",
  "Changelog fragments" and "Tests and validation".

## Review gate

Before finishing any PR, have its changes reviewed by one fresh-context agent on `opus` at `high` effort. This is an
explicit demand for that model and effort. Launch it natively, or through `scode-harness-shellout` when your harness
cannot reach that model. It is a single agent with the charter below, not a swarm.

The prompt carries the charter in full, the root of the checkout you run in, the commit range or bookmark to review, the
file the findings go to, this goal file with its `## Decisions`, and the full text of `.agents/test-authoring.md`, since
the PR changes tests. The reviewer has no other context.

The charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. Finish this gate before starting the PR's spec-compliance review, so that code
fixes do not invalidate that one.

The final user-facing text review runs once, at step 11 of `plans/.agents/executing.md`, "Executing one plan", because
this plan changes refusal text people read. It comes after the spec-compliance review and before the report.

## Unattended fallback

Nobody is watching this conversation. Never ask the maintainer anything in it: no direct question, no harness question
tool, no approval or plan-mode prompt, no optional offer or menu of next steps, and no turn that ends waiting for a
confirmation. Every fork goes one of two ways:

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its `## Decisions` and the specs, log it as a DECISION with the alternatives, and carry on. Remove
  planner-invented machinery that turns out to be unnecessary when the requested behavior and repository constraints
  still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and is not covered here is not yours to authorize, and neither a review finding nor a
  decision log authorizes it. Finish the independent authorized work, push what is consistent, then block per
  `plans/.agents/executing.md`, "Executing one plan", step 10.

Things the maintainer should know, optional extras and possible follow-ups go into the delivery report as statements,
each saying why it was left over. An optional idea is never a reason to stop, ask or block. Do not send a notification
for a block or a delivery. The landing monitor picks both up from the queue.

If a later `## Decisions` entry reduces the scope, treat the removed obligations as gone and take out the code and
checks that served only them.

## Done criterion

The goal is achieved when every PR of this plan exists, open and unmerged, and has passed its review gate, and the
latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is your closing step after that
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12). It is not part of the goal.

## Spec compliance

The spec-compliance review ran on the drafted plan, in two shards. Its lists are joined here. The three rule changes
needed the maintainer, and the maintainer confirmed them.

During execution, run the review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. As long as this
stays a one-PR plan, one review commissioned for both scopes satisfies both steps. Whether a fix needs another pass is
decided by `.agents/spec-compliance-review.md`, "Repeating a review", and by nothing in this file. Verified local text
and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.

A rule change that is not listed under "Must change" and that needs the maintainer (`.agents/spec-compliance-review.md`,
"Rules that need the maintainer") is a block. Any other unlisted rule change is made in the same work and reviewed on
its merits.

### Must honor

- `R-569FE`, `R-BN9KY` (`CONTRACT/global.md`): treat remote and foreign-tailnet machines and self-reported hostnames as
  untrusted. Never connect automatically to an unverified candidate, and never let a foreign-tailnet machine place
  itself in the user's replacement hints.
- `R-0GZCQ` (`CONTRACT/global.md`): give concrete, actionable refusals everywhere Tailscale resolution fails.
- `R-AN2WP`, `R-Q11V7`, `R-6DKB4`, `R-R70J7` (`CONTRACT/security.md`): preserve SSH transport, authentication through
  the user's SSH config, provisioning over SSH, and disabled SSH forwarding and command overrides.
- `R-07RYQ` (`CONTRACT/security.md`): host-supplied text in Tailscale refusals the GUI shows outside a terminal stays
  escaped, so invisible and direction-changing characters are visible, accessible names included (`HostText::from_host`
  does this).
- `R-FQ3VN` (`CONTRACT/hosts-connection.md`): verify Tailscale SSH host keys only against the keys Tailscale advertises,
  without touching known-hosts files, with an actionable error when a host cannot be verified.
- `R-H3RQE` (`CONTRACT/hosts-connection.md`): never put Tailscale status JSON or keys in error diagnostics. Bound,
  escape and mark cuts on candidate excerpts, and keep the private command detail out of logs and agent replies.
- `R-ZXKT0`, `R-G12EN` (`CONTRACT/hosts-connection.md`): editing an ordinary SSH host's destination preserves its
  identity and sessions, and Podman route protection stays intact.
- `R-HG9BC` (`CONTRACT/hosts-connection.md`): setup, Update and Uninstall stay on the single verified peer.
- `R-M0M1Z`, `R-B5TAA` (`CONTRACT/agent-cli-launch.md`), `R-8BN70`
  (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`): `destination_host` keeps accepting short node names, full
  Tailscale DNS names and IPs.
- `R-6DFVM` (`crates/SHARED/agent-relay.md`): escape and bound peer-supplied text in agent CLI refusals.
- `R-W79B6` (`CONTRACT/durability-and-upgrades.md`): the possible loss of tracked container and recipe state from the
  larger `R-S6JK2` gap is surfaced to the maintainer. It was, at planning.
- `R-7NBWR`, `R-YFKMM`, `R-J37MS`, `R-X2H20`, `R-DZNEH` (`crates/farhelm-helm/src/client/CONTRACT.md`): keep the single
  host-access representation, per-attempt store resolution, `--` before the destination, the refusal of option-shaped
  destinations, and the propagation of the Tailscale setting unchanged.
- `R-4B4CD` (`crates/farhelm-helm/src/client/CONTRACT.md`): keep the bounded local `tailscale status --json` per SSH
  boundary, `TAILSCALE_BE_CLI=1`, the macOS app fallback order, userspace `tailscale nc`, verification against a private
  known-hosts snapshot, and the test `finds_peers_by_ip_and_name`.
- `R-B9B3D` (`crates/farhelm-helm/src/client/CONTRACT.md`): every unresolved, ineligible, ambiguous, shared-only,
  unknown-own-tailnet or keyless peer stops before SSH runs. Keep the test `requires_one_node_with_a_key`.
- `R-GZX6D`, `R-SGMFC` (`crates/farhelm-helm/src/client/CONTRACT.md`): bound and escape diagnostic copies of peer text
  within the 1024-byte cap, and keep the 128-byte raw stderr cap and no stderr in the live connecting detail.
- `R-NS3AP`, `R-NDRWS`, `R-KT1WH`, `R-HMDVC` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): keep the route-guard
  waits when the Tailscale setting changes, the unnormalized duplicate checks, and peer verification at Uninstall
  confirmation.
- `R-PBV73`, `R-4V6T5`, `R-H7FQC`, `R-KNKQM`, `R-ZC715` (`crates/farhelm-helm/src/manager/CONTRACT.md`): keep alias
  storage, display-name collision checks, the immediate reconnect after a connection edit, retarget durability, and
  checked agent host edits and removals.
- `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): refusal text stays
  wrapped as `HostText` from decode, is rendered through the single escaping and direction-isolating element, and stays
  separate from raw edited destinations.
- `R-9XYC5` (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md`): settings saves that reconnect stay refused while a launch
  is in flight.
- `R-SMCM7`, `R-F64VS`, `R-4DGJ9` (`INTERNALS.md`): the maintainer's confirmations of the three rule changes are
  recorded in `spec-lore/HISTORY.md`.
- `R-WKWRY` (`crates/INTERNALS.md`): clippy with all targets and warnings denied stays green.

### Must change

All three edits are maintainer-confirmed in the wording given. None is routine. All three go in PR 1, whose code makes
the current text false.

#### 1. `R-8NGCK` (`CONTRACT/hosts-connection.md`), maintainer-confirmed

It needed the maintainer because it is a trust decision and because it changes a rule the maintainer confirmed on
2026-12-24.

Current summary:

> The helm resolves a Tailscale host's node through Tailscale on its own machine (including a macOS `Tailscale.app`
> install in `~/Applications` before `/Applications`, with no CLI wrapper on PATH); the destination is a node name (the
> one Tailscale assigned, not one a machine reports for itself; detail for networks without assigned names), Tailscale
> DNS name or Tailscale IP, with an optional SSH login.

New summary:

> The helm resolves a Tailscale host's node through Tailscale on its own machine (including a macOS `Tailscale.app`
> install in `~/Applications` before `/Applications`, with no CLI wrapper on PATH); the destination is a short node name
> in the user's own tailnet (the one Tailscale assigned, failing closed if the local tailnet cannot be determined, and
> never a machine shared from another tailnet or a hostname a machine reports for itself; detail for networks without
> assigned names and refusal guidance), a full Tailscale DNS name, or a Tailscale IP, with an optional SSH login.

Current detail, second paragraph:

> A node name is the first label of the DNS name Tailscale assigned to the node, matched without regard to case. A
> machine chooses the hostname it reports, so that name neither matches nor makes a node name ambiguous, also for a node
> Tailscale lists without a DNS name, which is reached by its Tailscale IP. Only when the control server lists no DNS
> name for any node does the reported hostname serve as the node name. A node name that fits more than one node is
> refused.

New detail, replacing the second paragraph with two:

> A short node name is the first label of the DNS name Tailscale assigned to a node confirmed to belong to the user's
> own tailnet, matched without regard to case. A machine shared from another tailnet never matches a short node name and
> must be entered by its full Tailscale DNS name or Tailscale IP; when a short name matches only a shared machine, the
> refusal explains that requirement and names the full Tailscale DNS name (or Tailscale IP, when unnamed) to enter where
> available, with no opt-in or confirmation prompt. If Tailscale assigns DNS names to any node but the helm cannot
> determine the local tailnet from Tailscale's status, short node names fail closed and require a full Tailscale DNS
> name or Tailscale IP (showing bounded matching assigned full names where available to verify). A machine chooses the
> hostname it reports, so that name neither matches nor makes a node name ambiguous, also for a node Tailscale lists
> without a DNS name, which is reached by its Tailscale IP. Only when the control server lists no DNS name for any node
> does the reported hostname serve as the node name, still excluding machines shared from another tailnet (which require
> their Tailscale IP). A node name that fits more than one eligible node is refused.
>
> When no node matches a Tailscale destination, the refusal explains where to find Tailscale's assigned name or IP and,
> for an unmatched short name or qualified name in the user's own tailnet, surfaces bounded, escaped candidate addresses
> of non-shared local-tailnet (and nameless non-shared) machines reporting the old hostname for the user to verify
> before editing the address, without ever connecting automatically (if both a shared machine's assigned short name and
> a local-tailnet machine's reported hostname match, the refusal names both).

Leave the first detail paragraph (finding the Tailscale app on macOS) alone. Add the new tests in
`crates/farhelm-helm/src/ssh/tailscale.rs` to `enforced_by`.

#### 2. `R-SD8RV` (`CONTRACT/hosts-connection.md`), maintainer-confirmed

It needed the maintainer because it widens a gap the maintainer accepted on 2026-12-24. The summary line stays true and
does not change.

Current text, in the detail's accepted gap:

> When a Tailscale name matches several machines, Farhelm's error names candidates in the same places, because the user
> has to pick one.

New text:

> When a Tailscale name cannot be resolved unambiguously—because it matches several machines, matches only a machine
> shared from another tailnet, cannot confirm which tailnet is local, or matches no assigned name while local-tailnet
> machines report the old name—Farhelm's error names bounded candidates in the same places, because the user has to pick
> or verify one.

Add the candidate-visibility test to `enforced_by`.

#### 3. `R-S6JK2` (`CONTRACT/environments-containers.md`), maintainer-confirmed

It needed the maintainer because it enlarges a known gap accepted on 2026-12-25, with possible loss of tracked state
(`R-W79B6`).

Current text, the detail's known gap:

> Known gap: without a recorded machine and account, a Tailscale host whose registered name is not, or is no longer, the
> one Tailscale assigned is not found by that name (R-8NGCK), and its address cannot be corrected either. Renaming the
> machine in Tailscale to the registered name restores the route, once no other machine holds that name. The refusal
> says so.

New text:

> Known gap: without a recorded machine and account, a Tailscale host whose registered name is not, or is no longer, the
> one Tailscale assigned is not found by that name (R-8NGCK), and its address cannot be corrected either. Renaming the
> machine in Tailscale to the registered name restores the route, once no other machine holds that name; the refusal
> says so. When such an unrecorded host was saved under a short name for a machine shared from another tailnet (or when
> the local tailnet cannot be determined from Tailscale's status), renaming cannot move the machine into the user's own
> tailnet, leaving **Forget this host** as the recovery path.

"The refusal says so" refers to the rename sentence only. The refusal in `crates/farhelm-helm/src/hosts.rs`
(`unrecorded_machine_message`) stays as it is.

### Planning checklist of concerns

Concern triggers in the root `INTERNALS.md`:

- `R-3BX7G` (supervisor wire): no. The lookup runs inside the helm before SSH starts. No message, framing or stored
  launch changes.
- `R-6D400` (terminal and agent host wire): no. Neither host crate nor their adoption and checkpoint formats are
  touched.
- `R-RDJKN` (release site and web): no.
- `R-ZM4W8` (persisted state): yes, narrowly. No schema, file format or default changes, but a stored short Tailscale
  destination can mean less than it did: a host saved under the short name of another tailnet's machine stops resolving
  until its address is changed to the full name or IP. Ordinary SSH hosts keep their identity and sessions through that
  edit (`R-ZXKT0`). Container hosts with no recorded machine and account are left with **Forget this host** (`R-S6JK2`).
  The changelog fragment tells users about the edit. Contracts opened: `crates/farhelm-helm/src/store/CONTRACT.md`,
  `crates/farhelm-supervisor/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md` and
  `CONTRACT/settings-and-preferences.md`.
- `R-QMPWJ` (running sessions): no. Running sessions and resumed conversations are untouched.
- `R-C5698` (installer and updater layout): no.

Path-independent concerns in `.agents/spec-compliance-review.md`:

- What an older or newer component sees: yes, narrowly, for the same reason as `R-ZM4W8`. No wire message, protocol
  version, database schema or pinned fixture (`connection_failure.json`, `host-list.json`) changes. Contracts opened:
  `CONTRACT/hosts-connection.md`, `CONTRACT/durability-and-upgrades.md`, `CONTRACT/environments-containers.md` and
  `crates/farhelm-helm/src/store/CONTRACT.md`.
- What survives a restart, or what a running session needs after an update: no.
- Installer and updater layout, the Mac bundle, the release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no command, flag or parsed output changes.
  An agent acting on an unreachable Tailscale host can receive the new refusal text, escaped and bounded (`R-6DFVM`,
  `R-GZX6D`) and with candidates allowed by the `R-SD8RV` edit.
- An outbound connection, credential flow, trust decision or destructive action: yes. It tightens an existing trust
  decision, which machine a short name means, and adds no connection, credential flow or destructive action. Contracts
  opened: `CONTRACT/hosts-connection.md`, `CONTRACT/security.md`, `CONTRACT/global.md` and
  `crates/farhelm-helm/src/client/CONTRACT.md`.
- A per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names: no.

## Release note

No release note needed.
