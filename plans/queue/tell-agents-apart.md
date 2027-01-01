# Tell a session's agents apart

## Goal

A session has had one agent for its whole life, so Farhelm can treat anything an earlier or later launch left behind as
that agent's. Once Replace keeps the session, that stops being true: after a crash, or after an older database is
restored, Farhelm could bring back the conversation of an agent that was replaced. This plan gives an agent that
replaces another one an ID of its own, which the session and the agent's host both carry, and makes recovery and Restart
go by it. It also makes both work when the leftovers are of the other kind, a terminal agent's in a session that now has
a chat or the reverse. It is milestone 4 of `efforts/replace-agent-in-place.md`. Read the whole brief first, including
"Telling the agents apart", "Details that are easy to get wrong" and "After milestone 3".

Nothing users see changes. No session can have had two agents yet, so every existing session and every running agent
carries on as before.

Accepted when:

- Each session stores the ID of its current agent, or none for the session's first agent, which is every agent there is
  today. Each new agent host carries the same.
- A launch is adopted, and its conversation or history used, only if it is the session's current agent's. Every other
  launch is found only to clean it up, or to say that something may still be running.
- A session's Restart deals with leftovers of both kinds, in all four combinations of what the session is now and what
  was left, within the limits each kind's Restart has today.
- A later launch of another agent that Farhelm finds is never taken over and never hidden. While its host is there, the
  session shows as unknown, Restart is refused and Delete works, with the same questions as today.
- Restart recovers from a crash and from a restored database as it does today when there has been only one agent.
- Nothing is added that only a future Replace would call.

## Decisions already made

Settled with the maintainer:

- The session keeps its ID when its agent is replaced. A launch counts as the current agent's only if what it carries
  about its agent is equal to what the session has. Comparing launch numbers isn't enough, since a failed Replace uses
  one up.
- After an older database is restored, a later launch of the same agent is adopted as today. A later launch of another
  agent isn't: the session shows as unknown, Restart is refused, and Replace and Delete still work. The app's Replace
  works by deleting today, so it needs nothing of its own here.
- One milestone is planned at a time. Don't start on milestone 5 and don't prepare code for it.
- Each PR is reviewed by a fresh Opus agent at high effort and, in addition, by a fresh GPT 6.3 Astra agent at high
  effort.
- No release note for this plan. The effort gets one when it is finished.

Planner's choices, which a reviewer may challenge:

- **A random ID tells agents apart, not the number of the launch at which each began.** The brief first had that number.
  Two agents can get the same one: restore an older database together with its launch files while the newer agent's
  terminal host keeps running, and the next Replace uses that agent's launch number again. A later start of the
  supervisor would then take the old host for the new agent's. An ID never repeats, and nothing needs to know when an
  agent began. A session with two live hosts that claim the same launch still shows as unknown, on purpose: the ID keeps
  Farhelm from taking the wrong one, and R-SS40A stays as it is.
- **The ID is in the host's tag, not in the launch record.** The tag is a few bytes that a host keeps for as long as it
  runs and hands back when asked. The brief first had it in the launch record on disk. Every use of the ID in this plan
  needs a host that answers, both kinds of host carry a tag, its format already expects new versions, and a terminal
  host that is found without its record is still told apart. Neither launch record format changes.
- **Old Farhelm versions can still read every host this plan can produce.** A session's first agent has no ID and its
  tag is written as today. Nothing but a test makes an ID yet.
- **Listings don't carry the ID yet.** Nothing would read it. Milestone 6 adds it for the app, and shows it in
  `farhelm agent sessions`, together with the instructions that tell agents to use it.
- **Making an ID for a new agent, and putting the old one back after a failed start, belongs to milestone 5,** whose
  code is the first to change it. Here Create stores none and Restart keeps what is there.
- **Startup ends no more hosts than it does today.** See "What stays as it is".
- **A terminal session that stands for a later chat has no terminal,** instead of a placeholder that Delete would have
  to make an exception for. See section 3.

## Implementation outline

### The code today

All in `crates/farhelm-supervisor/src/`. Each launch of a session has a number, `generation`, that only goes up. A
launch leaves up to three things: the session's row in the database, a launch record in the launch directory that names
the host's socket, and the running host, whose tag names the session and the generation.

- `hosts/tag.rs`: the tag, its versions and its golden fixtures.
- `store.rs`: the sessions table and the schema ladder. `begin_relaunch_named`, `abort_relaunch` and
  `adopt_later_launch` move a row between launches.
- `service/core/host_handover.rs`: matches a terminal agent's row to a host at startup. `later_launch` looks for a
  launch after the row's, `newest_recorded_earlier` and `earlier_at_address` for one before it, and `superseded` decides
  which replaced hosts startup ends.
- `service/core/direct_agents.rs`: the same for a chat, in `later_direct_launch`, `find_recorded_launch_host` and
  `live_at_address`, and its Restart's `settle_earlier_agent_hosts`, `read_newest_settled_host` and
  `end_earlier_agent_hosts`. `tag_is_adoptable` is in `direct_agent/runtime.rs`.
- `service/core/host_restart.rs`: a terminal Restart's `settle_outstanding_launches`.
- `service/session_hosts.rs`: Delete, which already reads both kinds of launch record and ends both kinds of host.

What goes wrong with two agents: all of these compare the session and the generation and nothing else. And each kind of
session misreads the other kind's launch record. `later_launch` and `later_direct_launch` stop looking when they meet
one and leave the row as it is, even if that agent is running. Both Restarts refuse, calling the record damaged.

### 1. Store and tag the agent's ID

**The database.** Add a column to `sessions`, in a new schema step: text that may be null, and is null for every
existing row. Null means the session's first agent. `agent_instance` is a suggestion. Avoid `agent_id`, which means a
sub-agent in hook reports, and `agent_generation`, which already means something else in `service/grid_stream.rs`.
Create inserts null. Nothing in this plan updates it: opening a launch for Restart, undoing one and moving a row to a
later launch all leave it alone. Put it in the stored session and in whatever Restart already passes to the code that
starts a host. The session's entry in memory carries it too. The retry of an unavailable terminal needs it there, and so
does every chat runtime that is opened or reopened, because the tag it expects is what a host's tag is compared with.
Update everything that pins the schema number, and add a migration test and fixture as earlier steps have.

**The tag.** The agent role gets the same optional ID. An agent without one is written exactly as today, as version 1.
One with an ID is written as version 3, which is version 1's layout for an agent followed by the ID, written like the
tag's other IDs. Reading is strict, as for the others: version 3 is only for an agent and always has an ID. An agent's
tag in version 1 reads as having none. Version 1 and 2 fixtures don't change. Add version 3's. Writing a tag that
reading would refuse is an error. Claim each version 3 fixture in `crates/farhelm-supervisor/src/hosts/CONTRACT.md` and
add its directory to the `mixed` list in `crates/farhelm-supervisor/CONTRACT.md`, as for version 2. No check notices if
that is missing.

**Every launch writes the session's agent ID, if it has one, into its host's tag,** terminal and chat, Create and
Restart. Restart reads it from the same stored row it takes the generation from, under the lock it already holds.

### 2. Use it: whose launch is this?

There are two questions, and the code has to keep them apart.

- **"May this be cleaned up?"** is asked by Delete, settling before a Restart, ending hosts, and the startup retry after
  a failed Restart of a deleted session. Each of these keeps exactly the check it has today, and none of them compares
  the ID. The checks differ on purpose. Delete takes any host of the session, tabs included, the retry takes one exact
  launch, and `superseded` takes only launches before a confirmed one. Don't merge them.
- **"Is this the session's agent?"** is asked before adopting a host or using its conversation or history. It needs the
  generation rule that the caller applies today and, in addition, the same agent ID, or none on both sides. Put that
  comparison in one function that these callers share.

Go through every use of `HostRole::Agent` outside tests and decide which question it asks. Say in the PR description
which ones you counted as which. `HostRegistry::agent` keeps finding a launch's host by session and generation alone, so
that two hosts claiming one launch stay an error (R-SS40A). Its callers compare the ID on the host that was found. In
particular:

- `tag_is_adoptable`, `earlier_at_address`, `probe_placeholder`, the match of a row to its own launch's host,
  `live_at_address` and `recover_unconfirmed_direct_launch` ask the second. If the ID differs there, treat the host like
  one with the wrong launch in its tag today: leave it alone, take no older host instead, and show the session as
  unknown or unavailable. It takes a damaged database, or launch files that were restored along with an older one. If
  the scan finds only one terminal host at the row's own launch and its ID differs, make the placeholder for that host's
  socket at once, before looking for earlier launches, and keep the session unconfirmed through both reloads. That host
  may have no record, and then nothing else leads Restart or Delete back to it. `tag_refusal` calls every refused agent
  a later launch. Give this case a reason of its own. Delete still ends such a host (`delete_ends_host`), since its tag
  names the session.
- `live_without_records` asks both. Only its choice of the row's own host compares the ID. Its check that no newer host
  is live counts every agent's hosts (R-6EKEX).
- `superseded`, `earlier_at_address` and `probe_placeholder` share `earlier_agent_of` today. All but `superseded`
  compare the ID.
- A retried Create asks whether launch 0 happened (`direct_launch_evidence`, `host_launch_evidence`). Launch 0 is always
  the first agent's, so nothing changes there.
- `newest_recorded_earlier` takes a host only if it is the session's own agent's. Another agent's earlier launch is
  passed over only if its host is gone. A live one ends the search with nothing adopted, like any host there that
  doesn't match today, and so does a record or host it can't read. Otherwise startup would adopt an older host and then
  end this one as superseded, which nobody has approved (R-7NVTN).
- `read_newest_settled_host` picks the newest settled host of the session's own agent. Hosts of other agents are
  settled, swept and ended like the rest. Their history, undelivered messages and conversation are never read, and
  whether they look busy doesn't count: whoever replaced that agent had already agreed to stop it, and Farhelm stopped
  it before it recorded the next one.

### 3. A later launch of another agent

"Later" means a higher generation than the row's, which today only a restored older database leaves. The search stays
newest first, passing over launches whose host is gone and whose starter has ended. What changes is what happens at the
first one that isn't gone:

- the same agent's: as today;
- another agent's: don't adopt it and don't move the row. Treat it like a later launch that can't be read today
  (R-6EKEX): the session shows as unknown, in memory only, and no older host is taken instead.

If all later launches are gone, the session is judged by its row, as today.

What counts is whether the **host** is gone, not the agent. A terminal's host stays after its agent has exited, so a
session can be in this state although nothing is working in it. That is intended. The maintainer's decision makes no
exception for it.

The search finds what it finds today: for a terminal agent's session, launches with a record and hosts that the terminal
scan reads, and for a chat's session, launches with a record. A later launch with neither stays unnoticed, as today.
That happens when the launch files are restored along with the database: the newer launch's record is gone, the terminal
scan doesn't see a chat's host, and a chat's session looks only at records. The maintainer's decision is about what
Farhelm finds. Don't add a scan to find more.

**What the session holds meanwhile.** For a later terminal host in a terminal session, the placeholder names that host's
socket, as today. A later **chat** in a terminal session leaves the session with no terminal at all, which is how a chat
session in this state already looks. Don't give it the placeholder that points at the directory of all terminal hosts.
Delete refuses that one twice (`placeholder_socket`, and again when `SessionHosts::end` runs). Letting it through would
be worse: the check that the agent has ended skips startup placeholders and looks only at terminal hosts
(`can_defer_main_probe`, `placeholder_agent_running`), so a Delete that was only allowed for an ended agent would stop a
working chat. Without a terminal, `terminal_less_launch_may_be_live` already refuses such a Delete, and a confirmed
Delete settles the chat by its record. Neither needs a change.

Code that reads a terminal session without a terminal as ended has to be told otherwise. Two places are known:

- `reconcile_host_rows` must record nothing for it: no exit, no launch failure found in a file, no interrupted checkout
  preparation. That holds for both reloads and for the retry after the launch folder couldn't be listed.
- The startup check for checkouts that are still in use (the caller of `host_may_remain`) must count it as possibly
  running.

Look for others. Opening a terminal tab is refused there and can stay that way. The status already comes out right,
because it goes by `LaunchRecovery`.

**Restart refuses** if settling finds a host that answers, belongs to the row's own generation or a later one, and isn't
the session's own agent. Nobody replaced such an agent, so nobody agreed to stop it (R-9BG71). That is a refusal like
the others in the settling step: nothing has been stopped or ended, though the starter of an unfinished launch may have
been fenced. Decide it from what settling finds at that moment and not from what startup remembered, because that agent
may have ended since. Settling must not end any host before it has checked all of them, which is how both do it today.
The message says in plain words that another agent was started in this session after the one it shows, that nothing was
restarted, and that the user can choose Replace or delete the session. It says that the agent may still be running only
if the host doesn't report that it has exited. Don't suggest trying again unless waiting can help. A terminal session
with a later terminal host already refuses earlier, because its terminal is unavailable. Leave that refusal as it is.

**Delete has to work** in this state once the user has agreed to stop the agent. A Delete or a Replace from the app that
was only allowed for an ended agent goes by what it does today for an unconfirmed launch (R-9BG71, R-QNMRT). With a
later terminal host in a terminal session it is refused while that host's agent runs. Once the host reports that the
agent has exited, it goes ahead and ends the host. In the other three combinations the session has neither a terminal
nor a runtime to ask, so it is refused either way. A Replace requested by an agent refuses every unconfirmed launch
(R-0RPAD). Leave that as it is.

### 4. Leftovers of the other kind

What a leftover is comes from its own launch record, never from what the session is now. A launch of the other kind is
always another agent's, because Restart can't change the kind (R-VE4WN). So its ID needn't be compared.

Before the code fences the starter of a launch of the other kind or connects to its host, it checks that kind's socket
folder (R-9K9QQ). `settle_launch_record` doesn't, so a chat's Restart does it before it settles the first terminal
record. A folder that is refused refuses the Restart, with nothing fenced.

The code never connects to a socket that a runtime or an open tab already holds, because a new connection takes the host
over (R-K6QFQ). A damaged or wrong record can name any socket. For a chat's socket, `reconcile_host_rows` collects the
ones that are held. For a terminal's, a Restart can use `held_terminals`, which reads the sessions on the map. At
startup those aren't there yet, so leave out the sockets that `attribute_host_rows` was given as adopted, those of the
tabs, and those of the terminals that this pass has just adopted (`row_hosts`).

**At startup.** `later_launch` and `later_direct_launch` stop treating the other kind's record as the end of the search.
They ask what that launch's host is doing, the way that kind is asked today without signalling anything: if it is gone
and its starter has ended, pass it over. Otherwise section 3 applies. For a chat's record, `find_recorded_launch_host`
answers that. For a terminal's record in a chat session there may have been no scan, because it is skipped when no
session has a terminal agent. Look up that one socket as `probe_placeholder` does, with a scan limited to it
(`ScanOptions`, `only`) and `by_named_socket`, and check that the launch's starter has ended. Don't scan the whole
folder. `newest_recorded_earlier` passes over a chat's record only once that launch is gone. Otherwise the search ends
with nothing adopted, as in section 2. A chat has no search for earlier launches at startup.

**The row's own generation** can have the other kind's record too. Undoing a failed start keeps the new launch number,
and a chat's failed start keeps its record. If the row also has no address, because its last run was never confirmed,
`named_socket` reads that record as a damaged one, and the session is stuck after the next start: unknown, with both
Restart and Delete refused. Such a record never names the row's host. If its launch is gone, treat the row as one whose
own launch never started a host, so that the search for an earlier launch runs. If it isn't, the session shows as
unknown without a terminal, as in section 3, and its Restart refuses while that host answers. Once the host is gone,
Restart settles the record like any other leftover. `host_may_remain` and `host_agent_anchor` share `named_socket`.
Check that they get the right answer. Do the same for a chat's row without an address and a terminal's record
(`find_recorded_launch_host`, `reloaded_error_has_no_host`). A row with an address goes by the address, as today.

**When a terminal agent restarts.** `settle_outstanding_launches` also takes chat records, under the same limits as
terminal ones: only after the held host's launch, or all of them when no host is held. This is the normal state after a
chat failed to start in a terminal session, since such a failure leaves its record for the next Restart on purpose.

- Accept a launch that is gone, or a host whose tag names this session, the agent role and the record's generation.
  Anything else refuses, with nothing stopped.
- If the host answers, section 3 decides first: at the row's own generation or later, Restart refuses. For an earlier
  one, pin its agent for the sweep and keep the connection.
- Add the scope of every settled chat launch to the sweep, also when its host is gone, as `sweep_before_direct_restart`
  does for a chat. Something that the agent started may still run there.
- After a confirmed sweep, end the host over the kept connection and remove the records. Remove none before, since the
  record is what leads the next attempt back to that scope. Startup would never end a chat host, so leaving it running,
  as is done for terminal hosts here, would leave it until Delete. If its end can't be confirmed, log it and keep the
  record: its agent has been swept, and a terminal's Restart doesn't wait for an old host today.

Terminal records keep today's treatment here, including the known bug with their scopes
(`trailing-restart-newer-scope-work.md`).

**When a chat restarts.** `settle_earlier_agent_hosts` also takes terminal records, all of them, as it does chat
records. Settle each with `settle_launch_record`, which a terminal's Restart uses, and not with Delete's
`settle_recorded_host`. Delete may end a host that doesn't answer, and it accepts a tab. A Restart may do neither
(R-9QPBX). So accept the same two cases as above, refuse anything else, and refuse a host that answers at the row's own
generation or later. The running program is pinned for the sweep, the launch's scope is added to it, and the host is
ended after the sweep together with the others. If its end can't be confirmed, refuse as for a chat host. Records of
tabs stay out of both Restarts.

Reuse what is there. `read_delete_records` already sorts records into the two kinds. What is missing is one reader that
says "a terminal's, a chat's, gone or damaged" for a path. Extract that and let Delete, both Restarts and the startup
lookups use it. `remove_records_naming` in `host_restart.rs` needs it too: it reads all of the session's records after
ending a terminal host, and should skip a valid chat record instead of warning about damage. Each caller keeps its own
treatment of a missing file, a damaged one and a folder it can't read, with today's messages. For a chat's host, take
the check and the pinning out of `settle_earlier_agent_hosts`, and the ending out of `end_earlier_agent_hosts`, so that
a terminal's Restart can use them. Don't build a common type for both kinds of host.

### What stays as it is

- **Startup ends the same hosts as today:** replaced terminal hosts of sessions whose agent is in a terminal. A terminal
  host left behind in a session that now has a chat is ended by that session's next Restart or Delete. Extending the
  startup step would need the maintainer's approval (R-7NVTN).
- **A chat host older than a terminal's held host** is left to Delete, as a terminal's Restart leaves older terminal
  hosts alone (R-R68CG). Its agent was stopped by whatever replaced it.
- Messages and the protocol, except for two new texts: the reason in `tag_refusal` and the Restart refusal in section 3.
  No user can meet either before milestone 6. Both still go through the user-facing text review
  (`plans/.agents/executing.md`, step 11). No version goes up except the database's and the tag's.
- Which conversation a Restart of the same agent resumes, every existing refusal and its text, and the order of checks.
- Known bugs in this area are in `review_feedback_queue/`. Read `trailing-restart-newer-scope-work.md`,
  `trailing-earlier-host-displace-newer-unsaved.md` and `trailing-refused-restart-loses-creation-pin.md` first. Don't
  fix them here, and don't make them worse.

### Going back to an older Farhelm

The new schema step means that an older supervisor refuses the database, as after every earlier step (R-BPV4V). Going
back takes a copy of the state from before the update, as it always has (R-K25S1). Nothing else gets in the way: hosts
started by this build are readable by older ones, because none of their agents has an ID. Say both in the first PR's
description.

### Tests

Two agents in one session can only be made up: a row with one agent ID or none, a host whose tag carries another, and
launch records of either kind. Real hosts that the tests start are fine for it, and both kinds have fixtures that take a
tag. Follow `.agents/test-authoring.md`. Cover at least:

- the migration, with an existing session at a generation above 0, which gets no agent ID;
- version 3 tags: fixtures, each malformed case, and that an agent without an ID is still written byte for byte as
  version 1;
- two hosts claiming one launch with different agent IDs, neither of them none, which stays an error;
- only one host claiming the row's own launch, with a different ID and no record, and an older host of the session's
  agent behind it: unknown after both reloads, the older one not taken, Restart refused, and a confirmed Delete that
  ends it;
- an unavailable terminal whose socket later answers with another agent's ID stays unavailable;
- Restart keeps a session's agent ID, also through a failed start and its undo, and tags the new host with it, for a
  terminal and a chat. Use a made-up ID;
- a host without an agent ID is adopted by a session without one, which the existing recovery tests should already show;
- a later launch of another agent, in all four combinations of kinds, with its host running: an authoritative unknown
  (R-PR742), the row unchanged in the database after both reloads, no older host taken, Restart refused with every host
  still running, a Delete that requires an ended agent refused with nothing ended, and a confirmed Delete that ends it.
  For a later chat in a terminal session, also with a launch failure file for the row's own launch;
- the same with that agent exited and its host still there, for a later terminal host in a terminal session: still
  unknown and Restart still refused, but a Delete that requires an ended agent goes ahead and ends the host, as today;
- the same with that later host gone before the supervisor starts: the session is judged by its row and can be
  restarted;
- the checkout claim of a terminal session that stands for a later chat is kept;
- a later terminal host of another agent that has no record, found by the scan;
- a gone launch of the other kind with a live one behind it, which shows that the search goes on;
- a later launch of another agent with an even later one of the same agent, and the reverse: the newest that isn't gone
  decides;
- the launch folder can't be listed, and both the row's own host and a newer host of another agent run: unknown, and
  neither is adopted;
- the earlier-launch fallback passes over another agent's launch whose host is gone and takes the same agent's behind
  it. If that host is live, a terminal's or a chat's, nothing is adopted and no host is ended;
- a chat's Restart doesn't carry history from a newer leftover of another agent;
- the other kind's record at the row's own generation with its host gone, with and without an address in the row: after
  a supervisor restart, Restart and Delete each work, and without an address the earlier terminal is found;
- the same with its host still answering, which takes made-up state: Restart refuses and that host keeps running;
- a terminal's Restart sweeps the scope of a chat launch whose host is gone, and keeps its record if the sweep fails;
- a terminal's Restart with a chat host still running, and a chat's with a terminal host still running, both from
  launches before the row's: its agent is stopped, its host ended, its record removed, and terminal tabs keep running.
  For the first, the session holds no terminal, or one from before the chat's launch;
- a chat host older than the terminal the session holds: a Restart leaves it alone and Delete ends it;
- a record that names a held tab's socket, or a host of another launch, and a terminal host that doesn't answer: the
  Restart refuses, and that host keeps running and connected. Also start the supervisor with a terminal record in a chat
  session that names the socket of another session's terminal: that terminal stays connected;
- a refused socket folder of the other kind, in both directions: Restart refuses with no starter signalled and no host
  contacted, and startup shows the session as unknown and leaves the host running;
- a damaged record of each kind still refuses with today's message.

Put cases that differ only in kind in one table where the fixtures allow it. Two existing tests change on purpose:
`a_later_launch_of_the_other_kind_leaves_a_terminal_session_as_it_is`, which is named in R-PJ6RK's `enforced_by` line
and needs a new name, and the `OtherKind` case of `the_newest_later_direct_launch_that_is_not_gone_decides`. The hosts
in both are gone, so their sessions should still end up as their records have them. Every other existing test of Create,
Restart, recovery and Delete should pass with no change beyond filling in the new field. Anything more has to be
explained before it is accepted.

### PRs

Two, in this order:

1. **Store the agent's ID and go by it within one kind of agent.** Sections 1 to 3, for launches of the session's own
   kind.
2. **Handle leftovers of the other kind.** Section 4, and section 3 for them. Removes the TODO entry "Tell a session's
   agents apart".

Use `refactor:` as the type, since nothing users see changes. Neither needs a changelog fragment. Each PR edits the
rules that it makes false. The first one's new text for R-6BT3F may speak only of another agent of the same kind, and
the second widens it. If the first PR is too large to review, split the storing and tagging off as a PR of its own. Its
description then says that nothing reads the ID until the next.

### When to stop and think

Run the scope reassessment before building a new scan of a whole folder, a new lock, a state to remember beyond the row,
the tag and `LaunchRecovery`, or a type that covers both kinds of host. The plan needs both PRs. If the second can't be
built within these limits, or only by changing what the product does, that is a block and not a reason to deliver half.

## Requirement sources

- **The maintainer's request**, for the effort: "can we have a single implementation that just does this, that we try to
  get right, that is reused by all three of restart, replace, and replace with?" and "I want to schedule one plan at a
  time and re-visit after each". For this plan, the TODO entry named above and the decisions marked as settled.
- **The repository:** the rules under "Spec compliance", and `AGENTS.md`, "Code rules" (no branches on a particular
  harness in shared code, and no design chosen to avoid a version bump).
- **The planner's choices** are everything else in the outline. Challenge them if they get in the way.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/tell-agents-apart`. After claiming the plan, run
`cargo xtask records path plan/tell-agents-apart` from the checkout root and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check, invoke the
`agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where the previous holder
stopped, checking its claims against the repository and the plan's open PRs, which win. If it doesn't exist, this is a
fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing, blocking, delivering and
closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine where they finish the work
sooner at the same quality. Agents that could conflict may use separate worktrees or jj workspaces whose results you
merge back. You own every PR.

Exempt from the rule against delegating: the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists
(the resume check, the cold reads, the whole-stack spec-compliance review and the user-facing text review), the per-PR
review gate and the scope reassessment review. A model with no native sub-agent type is launched through
`scode-harness-shellout`.

### PR discipline

Use the `jjstack` skill, on `main@origin` or on this plan's own open PRs when it resumes, never on another plan's.
Bookmarks are `plan/tell-agents-apart/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking a correction
on top, including PRs that an earlier run built. PRs stay drafts. Never mark one ready and never merge. Follow
`AGENTS.md` for commit messages and validation. Never edit `plans/`, the docs pages under `website/src/content/docs/` or
`scripts/docs-shots/`.

Leave `efforts/replace-agent-in-place.md` to plan review entirely: its `Status:`, direction, decisions, findings, open
questions, any `## Review of tell-agents-apart` section, and new TODOs for the effort.

### Review gate

Before a PR is finished, have it reviewed by two fresh-context agents that don't see each other's findings: one Opus at
high effort and one `gpt-6.3-astra` at high effort. These models and efforts are demands, and every PR needs both. Retry
one that can't be reached. Never substitute another model or deliver without both. If one stays unreachable, treat it as
an operational failure or a block, as `plans/.agents/executing.md` says. Give each the checkout root, the commit range,
this file's path, a findings file of its own, the full text of `.agents/test-authoring.md` pasted into the prompt, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Sessions that have had one agent must behave
> exactly as before: compare the old and the new path for startup, Restart, Stop, Delete and a retried Create, for a
> terminal and a chat, and report any difference. Then assume a session that has had two agents, in all four
> combinations of terminal and chat, and try to make Farhelm adopt, resume or show the wrong one, lose track of a
> running one, or end a host it hasn't identified. Consider crashes between any two writes, a restored older database, a
> restored older state directory, damaged records, and hosts that don't answer. Check for every use of an agent's tag
> that it asks the right one of the plan's two questions. Check every changed test for a weaker assertion. Apply the
> whole of `.agents/test-authoring.md`, supplied here verbatim, to the tests. Report findings to the named file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

Address what they find before moving on.

### Scope reassessment

Before a substantial departure from the outline (an abstraction over both kinds of host, a new scan, lock or stored
state, a change to what Stop or Delete may end, anything listed under "When to stop and think"), run a fresh-context
review at your own model and effort. Give it the request, the decisions, the outline, the current diff, and the proposed
departure: what changed, why it's necessary, and which simpler alternative was ruled out. Do the same when the same
piece keeps failing review, before another round of repairs. Its charter:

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

A reviewer can't authorize a change to product behavior.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's `scripts/watchdog`
and keep it running until the plan closes. Follow that skill's "Resource watchdog" section in full for your harness:
observer first and then the sampler, the proof on throwaway status files, `check` before every launch of a build or
agent, what to do on an alert or a stale monitor, the fallback, and stopping it at the end. Resolve these yourself,
since this file holds no absolute paths:

- the status file is `farhelm-plan-tell-agents-apart-watchdog.json` in the parent directory of the executing checkout;
- the watched paths are the checkout root, the home directory, the system's temporary directory, the status file's
  directory, your scratch directory, and any worktree or build directory on another filesystem;
- the interval is 60 seconds, with the script's default alert levels.

On a shortage, launch nothing new, remove build leftovers and worktrees this run owns, and wait for `check` to pass.

### Decisions and questions while running

Log every decision that could reasonably have gone another way in the working log, labeled DECISION, with the
alternatives.

Nobody is watching. Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
routine forks within this scope and log them. Something only the maintainer can decide is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). A need to change what the product does is one, and so is
being unable to build the second PR (see "When to stop and think"). Finding a bug isn't. Things worth knowing and
possible follow-ups go in the report.

### Validation

Choose checks per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. At least, for each PR: Clippy with
warnings as errors on the crates it touches, and the existing tests of host tags, the store and its migrations, Create's
retries, Restart, host handover, chat agents and Delete, in the supervisor and in `crates/farhelm/tests/`. Other crates
build agent tags in their tests, so build the whole workspace's tests. Run the supervisor's whole test suite and the
end-to-end suite once on the finished stack, because this code decides what every session gets back after a supervisor
restart. Run them through `python3 scripts/record-test-run.py` and inspect the output for `SKIPPED`. Also run
`python -B scripts/check-test-sleeps.py` when tests change, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, and `dprint check` on the changed files.

### Done

The plan is done when every PR exists as an open draft and has passed its review gate, the TODO entry is gone, and the
latest `## Decisions` entry, if any, is satisfied. Then close per `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12. In the report, reassess the effort: say whether Restart still recovers from a crash and a restored
backup as before and what shows it, which two-agent cases are only tested with made-up state, what milestone 5 has to
set or undo for the agent's ID, and anything about going from a terminal to a chat or back that looks harder than the
brief says. Recommend how much to plan next, or stopping.

## Effort

`efforts/replace-agent-in-place.md`

## Spec compliance

Reviewed at planning on 2027-01-01 against `f11f12862`, in three full rounds of four shards each. The last one ended
with one shard clean and three asking for corrections to this file, none of which needs the maintainer. They are made,
and were checked locally against the rules they quote, not by another full round. That includes moving R-XKDVE from
"Must honor" to "Must change".

The execution-time review runs once on the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11),
and `.agents/spec-compliance-review.md`, "Repeating a review", decides whether any of it is repeated. A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

The words beside an ID only say what it is about. Read the rule, since most have exceptions.

- Tags and hosts: R-NFG8B, R-X6EM7 (a tag this build can't read), R-SS40A (two hosts claiming one launch), R-EEMBV,
  R-HADPJ, R-NNGTQ (whose host may be touched), R-K6QFQ (a connection takes a host over), R-EXVER (a terminal's host
  outlives its agent), R-JNRMR (the guard against host scans).
- The database: R-BPV4V, R-ST22X, R-K25S1 (schema steps), R-HSF8C (an empty address), R-D2PVJ, R-N0C8H, R-ZRWZT (what a
  new launch and an undo write).
- Recovery: R-T4JF9, R-WQRM7, R-SBF9G, R-5ZC3K, R-X4J3N, R-45HRB, R-N0Z5E, R-CF6Z6, R-CZ0W6, R-RATX7, R-QGMNC, R-JBGB5,
  R-FHJE0, R-HR1TV, R-DCCV6 (a folder that can't be listed), R-75GZX (lost records).
- Restart: R-5P8S9 (the next launch number), R-SQ6T4, R-C0AHZ, R-H47Y8, R-9QPBX (tabs), R-5S878, R-KZ016, R-NKQG2,
  R-ZHVGQ, R-2AHS7, R-BB0YW, R-TMNM3, R-J75PP, R-M9NRD (a damaged record), R-VE4WN (the kind never changes), R-9BG71,
  R-SBZ3E, R-MSEN9 (no working agent is stopped unasked), R-0GZCQ (what a refusal says).
- Delete: R-9BG71, R-QNMRT (a Delete allowed only for an ended agent), R-0RPAD (an agent's Replace), R-BYFGV, R-FYA95,
  R-JTD92, R-1P2ZG, R-JGQCF, R-DMQQK, R-MARCS.
- What the app shows: R-NMG3V, R-ZW3YM (a terminal session without a terminal gets the recovery card. The Restart it
  offers is refused here with the new message).
- How the work is done: R-4DGJ9 (a changed decision is carried into the detailed rules), R-7NVTN (no new startup sweep
  or lock), R-48XTJ (no branches on a harness), R-QMPWJ (sessions from an older Farhelm), R-TPVZ8, R-JYCGP, R-20YJ5
  (tests).

### Must change

The change to R-6BT3F was settled with the maintainer. The others follow from it or describe the new mechanism. The new
text may be shortened as long as it says the same.

- **R-30NDZ** (what the tag records). Current: "The client tag records the session, the role (agent with its launch
  generation, or tab with …)" and "Agents, and tabs without a number, are still written as version 1, so that an older
  build can read them." New detail: the agent role also records, from version 3, the ID of an agent that replaced
  another one in its session. "A session's first agent has no ID. It and tabs without a number are still written as
  version 1, so that an older build can read them, and a version 1 agent tag reads as having none. Version 3 is only for
  an agent, and always has an ID." New summary: "A host's client tag records the session, the role (agent with launch
  generation and, unless it is the session's first, its agent ID, or tab with tab id, own-scope flag and optional stable
  number) and the spawn time in nanoseconds. Only tabs with a nonzero number use version 2, and only agents with an ID
  use version 3. All others use version 1."
- **R-263MH** and **R-57NB0** (tag versions are permanent and have fixtures). The text stays. Add version 3's fixture
  test to their `enforced_by` lines and to R-30NDZ's. Correct the docs in `hosts/tag.rs` that say only numbered tabs
  need a newer version.
- **R-6BT3F** (an agent restarted after the restored backup). Current summary: "a session whose agent still runs from a
  later Restart shows that agent and its real status, so Restart asks as usual." Add to the summary: "A later launch of
  another agent is never taken over: while its host may remain, the session shows as unknown and Restart is refused.
  Delete, and Replace in the app, still work (when Farhelm looks again is in detail)." Add to the detail: "A session's
  agent can have been replaced after the backup. Farhelm doesn't bring that newer agent into the restored session, whose
  record describes another one. While the newer agent's host is there, the session shows as unknown and Restart is
  refused, even if that agent has ended, because its host can outlive it. Delete, and Replace in the app, still work and
  end it. If the host goes while the supervisor runs, the session can stay unknown, and Restart can stay refused, until
  the supervisor starts again. If the host is gone when the supervisor starts, the session is judged from the backup's
  record. All this takes a launch that Farhelm can find. If the launch files were restored too, a newer directly
  integrated agent may go unnoticed, and so may a newer terminal agent in a directly integrated agent's session." Also
  limit the sentence "Farhelm drops the backup's status as soon as it finds a later launch of a directly integrated
  agent and keeps trying to reach it" to "a later launch of the session's own directly integrated agent".
- **R-PJ6RK** (matching terminal sessions to hosts). Current: "A later launch that ran the other kind of agent leaves
  the row as it is." New: "A later launch of another agent, which one of the other kind always is, is passed over once
  its host is gone and its starter has ended. Until then it counts as one that cannot be adopted. A record of the other
  kind at the row's own generation, left by a start that was undone, is judged the same way and never names the row's
  host." Every match of a host to a row by its tag also needs the same agent ID, or none on both sides. The summary
  follows.
- **R-X4F82** (the host at the row's address). Current: "A host at the row's `terminal_address` tagged for the same
  session's agent at an earlier generation is the row's own". New: only if it is also tagged for the session's current
  agent (R-30NDZ).
- **R-HQJ57** (converging from both generations' records). Current: "the host of the newest earlier generation that has
  an agent launch record is taken as the row's terminal" and "a host whose tag names its launch moves the row to that
  launch". New: the newest earlier generation of the same agent, passing over other agents' launches whose hosts are
  gone, and a later launch moves the row only if it is the same agent's. In both searches another agent's launch whose
  host isn't gone, of either kind, ends the search with nothing adopted. The condition that the row's own generation has
  no record means none of its own kind, and none of the other kind that isn't gone. New summary: "Terminal-host startups
  converge from both generations' launch records (taking the session's own agent's newest earlier only if the current
  launch has no record, or only a gone one of the other kind, and skipping only gone hosts); unconfirmed direct-agent
  reload/retry recovers only a verified current-launch match (R-1PMHJ; detail). Reload first moves a direct agent's row
  to its newest later launch that is not gone, if its tag verifies that launch's recorded host as the session's own
  agent's."
- **R-XKDVE** (a gone host is not enough). Current summary: "a gone socket alone does not let startup reopen an earlier
  terminal." New: "a gone socket alone does not let startup reopen an earlier terminal, except where the record is the
  other kind of agent's, which only a start that was undone leaves (R-PJ6RK)."
- **R-6EKEX** (hosts that can't be used). Current: "For a later launch still starting or resisting reading, adoption or
  a row move, both reloads show authoritative unknown." New: also for a later launch of another agent whose host isn't
  gone. A terminal agent's session that stands for a directly integrated agent's launch, a later one or one at the row's
  own generation, has no terminal handle. In the summary: "Its unavailable handle (none where a terminal agent's session
  stands for a directly integrated agent's launch) records nothing durable", the rest unchanged. "Restart carries
  readable transcripts" gets the exception that Restart refuses while another agent's host from the row's own generation
  or a later one answers, and never carries its transcript. "Terminal agents also require a scan finding no newer live
  host" gets "of any agent".
- **R-8F034** and **R-PR742** (which unknown is authoritative). Current: "an unreadable later host or launch folder
  (R-6EKEX)". New: "an unreadable later host or launch folder, or a later launch of another agent (R-6EKEX)", and the
  same in R-PR742's summary and detail, before the last item of its list. No message changes.
- **R-A2A3P, R-CR7XB and R-4MQ7F** (when a last known status isn't reliable). Each lists the same causes, the last one
  being that the supervisor "found a later launch of a directly integrated agent awaiting its first state". New, in
  R-A2A3P's summary and in the details of the other two: "found a later launch of another agent (R-6EKEX) or of a
  directly integrated agent awaiting its first state". R-A2A3P's detail says the same of such a session. The app already
  asks before it stops an agent in every such case.
- **R-T57RJ** (checkout claims at startup). Current: a claim is released only when the row has no terminal and no socket
  file remains at the path it names. Add: and the session doesn't stand for a launch of another agent that may still
  run. Such a session keeps its claim even without a terminal and with its own host gone. Name the test.
- **R-Y0HXW** (what Stop's refusal names). Current detail: "and Restart, which settles it too where Restart is offered."
  New: "except that Restart refuses while another agent's launch may be what is running (R-6BT3F)." The message stays.
  Correct the comment in `handle_stop_session` and the docs of `UNCONFIRMED_LAUNCH_STOP_REFUSAL` and
  `terminal_less_launch_may_be_live`, which say the same.
- **R-C34JG** (naming an unsaved conversation). Current: one "read from an earlier launch's agent host", and in the
  detail from "an earlier or unconfirmed launch". New: of the same agent.
- **R-BQ832** (a chat's Restart). Settling covers the session's terminal launches too, settled and ended as their own
  kind. The transcript comes only from a host of the same agent. Restart refuses, with nothing stopped, while another
  agent's launch at the row's own generation or a later one has a host that answers. Hosts of an agent that was replaced
  are never read, so whether they look busy isn't checked: whoever replaced that agent agreed to stop it, and it was
  stopped before the next one was recorded. The detail says that a refusal suggests trying again, and names Delete only
  for a host tagged for another launch or a tab. Add the exception: a refusal over another agent's launch names Delete
  and the app's Replace, which both can end that host, and suggests trying again only where waiting can help.
- **R-KTME5** and **R-E956A** (where a chat's transcript comes from). Current: "the newest recorded host still running"
  and "the newest settled host's". New: of the session's current agent.
- **R-RZ3CE** (Restart settles newer starts first) and **R-R68CG** (earlier records aren't Restart's). Both kinds of
  record count. A terminal's Restart also sweeps the scope of each directly integrated launch it settled. It ends that
  launch's host and removes its record once the sweep is confirmed, since startup never does. An end it can't confirm
  leaves the record to Delete. An earlier record of a directly integrated agent is left to Delete alone. R-RZ3CE's
  summary ends: "A start that cannot be settled, or another agent's host of the row's own launch or a later one that
  still answers, refuses the Restart with nothing stopped (how in detail)." Its detail, after "rooted (at its pinned
  child) into the agent's stop": "unless the host is another agent's and its launch is the row's own or a later one,
  which refuses the Restart instead (R-6EKEX)".
- **R-KQHJK** (what the sweep starts from). Current: Restart pins recorded agent hosts "for the launches it settles
  (every one but the runtime's, so with no runtime the current launch's too)". New: "for the launches it settles (a
  directly integrated agent's: every one but the runtime's, so with no runtime the current launch's too; a terminal's:
  those R-RZ3CE names)". Add: "A recorded terminal host that a directly integrated agent's Restart settles is pinned the
  same way, and ended over that connection after the sweep."
- **R-9K9QQ** (the socket folder is checked first). Current: it covers a terminal host no runtime holds when Delete or a
  tab close settles it. New: also when a directly integrated agent's Restart settles one, and when startup looks up a
  terminal launch record in such an agent's session. New summary: "A missing socket directory means no hosts. A refused
  directory shape fails scans and blocks every agent-host contact or first-stage fence. It also blocks settling or
  looking up a terminal host no runtime holds by Delete, by a tab close, or in a directly integrated agent's session by
  Restart or startup. The host stays unavailable (never gone) until the directory passes again (detail)." Name the new
  tests of a refused folder in `enforced_by`.
- **R-SC37A** (replaced terminal hosts). Add that one left in a session whose agent is now directly integrated isn't
  ended at startup. That session's next Restart or Delete ends it. To the sentence about an agent host that a crash left
  running, add that in a session whose agent is now in a terminal, Restart ends one only if its launch is later than the
  held host's or no host is held, and otherwise only Delete does.
- **R-KMFRF** and **R-1PMHJ** (adopting a chat's host). Current: "The host's tag must name this session's agent at the
  row's launch generation or an earlier one" and "its host's tag must name the session and that launch generation". New:
  and the session's current agent. Where R-1PMHJ says that a reload brings a row up to its newest verified later launch,
  that is its own agent's newest.
- **New rule,** in `crates/farhelm-supervisor/src/store/CONTRACT.md`, "Session launches". No current rule. Text: "Schema
  48 stores in `sessions` the ID of the session's current agent, or none for the session's first agent. Create stores
  none, and existing rows have none, since no earlier release could change a session's agent. Restart, its undo and
  moving a row to a later launch keep it. A launch is the current agent's only if its host's tag (R-30NDZ) carries the
  same ID, or none where the session has none. The launch at which an agent began can't stand in for the ID: once an
  older database and its launch files are restored, two agents can begin at the same launch generation." Summary:
  "Schema 48 stores the ID of the session's current agent, none for its first. A launch is that agent's only if its
  host's tag carries the same ID or both have none (R-30NDZ)." Use the schema number that is free when the plan runs.

Update each rule's history and `enforced_by` lines as the spec instructions say. The maintainer's decision on R-6BT3F
(2026-12-31) goes in `spec-lore/HISTORY.md` (R-SMCM7). Also update the module docs that describe the same things
(`hosts/tag.rs`, and "What identifies a row's host", "Finding the hosts again", "Launches later than the row's" and
"Superseded agent hosts" in `host_handover.rs`, and the docs of `LaunchRecovery`, `tag_is_adoptable` and `tag_refusal`).
"Finding the hosts again" says that a session never holds no terminal for an unavailable host. A later chat in a
terminal session is now the exception. The docs cite the rules and don't restate them.

### Concerns

- Older or newer components (R-3BX7G): no message changes. One more cause of an existing unknown status.
- Running hosts and their formats (R-6D400): yes. A new tag version. Hosts attach no meaning to tags, every tag written
  before this stays readable, and version 3 isn't written outside tests yet.
- What survives a restart (R-ZM4W8): yes. A new column and schema step, covered above.
- Sessions from an older Farhelm (R-QMPWJ): yes. Neither their hosts nor their rows have an agent ID, which means the
  session's first agent. They are adopted, restarted and deleted as before.
- The release site (R-RDJKN) and installing or updating (R-C5698): no.
- Commands or output that agents see, outbound connections, credentials, trust: no change.
- Destructive actions: yes. Restart can now end hosts of the other kind that an earlier launch of the same session left.
  They are ended only after their tag was checked and their agent swept. No session can have such a host yet. What
  Delete asks before it stops an agent doesn't change.
- Branches on a particular agent or provider: none. Terminal and chat are told apart by the launch record.
- Short UI operations: not applicable, since there is no UI.

## Release note

No release note needed.
