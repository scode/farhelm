# History: crates/farhelm-supervisor/src/hosts

Read before changing or removing a cited rule; nothing here is a current rule.

## Replacing an agent

- 2027-01-01 (R-NNGTQ, R-9K9QQ, R-KQHJK) A lost agent can have a host no runtime holds. In-place Replace inherits
  unconditional Delete's checks on the directory, the tag and the child so it can reach the same processes, even when
  the host gives no usable answer.

- 2027-01-01 (R-KQHJK) Switching agent kinds doesn't change which child can outlive a host. In-place Replace needs the
  same pinned roots on stop and on rollback as Restart.

## Terminal activity

- 2026-12-26 (R-ZF624) A drag away and back can finish between samples. The runtime reports which request took effect
  and how many times the emulator changed size so the ticker can ignore a passive redraw without hiding a command typed
  after the drag. The host's size at adoption lets a replacement runtime preserve the effect of input even when the
  previous runtime ended before the next sample. Source: post-resize activity TODO (pf-107), plan
  `session-activity-and-status-follow-ups`, PR 1, following `viewer-resize-counts-as-agent-activity.md`.

## Agent hosts

- 2027-01-01 (R-9K9QQ, R-KQHJK) A chat session can have terminal launch records even on a supervisor that skipped
  terminal discovery. Looking up one such socket still requires the directory check. Either Restart can have to sweep
  the other kind of host's child. A second connection could take over a different process, so keep the one used for the
  pin until shutdown. Source is plan `tell-agents-apart`.

- 2026-12-08 (R-9Q4QD, R-YQ6Q2, R-M3TA9, R-ZRHFN, R-R8SFF, R-R41GB): agent hosts got their own socket directory,
  `<state dir>/agents`, held to the rules of `hosts`, and `stop-terminal-hosts` kept its name and command line while it
  began stopping the hosts in both directories, which made exit 0 stronger as R-Y439T allows. Callers now run it when
  either directory exists, so a state directory with agent hosts and no `hosts` no longer skips the stop. `agents/` plus
  an 8-character name is exactly as long as `supervisor.sock`, so the socket-length bound for agent hosts is "never
  longer" where the terminal hosts' is "shorter"; source: plan directly-integrated-harnesses-acp, PR 1.
- 2026-12-09 (R-B2T5W): the stop path, `end_host_at` and the verified signal's re-check of a socket now offer protocol
  version 1 in `Hello` and accept only `Welcome` for it, rather than the terminal client's own version. Both were 1
  already; the change is that the stop path no longer follows the terminal client when its version moves, because the
  agent host's contract pins `Hello` offering 1 then `Shutdown` as the exchange every version of either host answers
  alike (`crates/agent-host/CONTRACT.md`, R-6Z86Z); source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-B2T5W): the stop path's lifecycle connection wrapped the terminal client's connection, so it decoded the
  host's answers with the terminal host's data codec of this build's protocol version. It is now a client of its own
  (`hosts::lifecycle`) with a fixed version-1 codec for `Hello`, `Welcome`, `Shutdown` and `Goodbye`, sharing only the
  connect rules and outcome classes, so a later protocol version cannot change what the stop path sends or how it reads
  the answer. The rule now cites the terminal host's half of the guarantee too (`crates/terminal-host/SPEC.md`,
  "Connections and version negotiation", "Change policy"), beside the agent host's; source: second review of PR 1 of
  plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-9Q4QD): the rule's title became "The private socket directories", since it has covered `agents` beside
  `hosts` since agent hosts were added; source: second review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-12 (R-9K9QQ): the rule had covered only the scan, while a direct agent's host is found by its row's address or
  its launch record and the reload reached it without any check. It now holds an agent host reached by name to the same
  socket-directory check before every contact and before its recorded first stage is fenced, and says a refusal leaves
  the host unavailable, never gone. Only the runtime retries by itself; cleanup and launch records wait for a later
  trigger, since new retry machinery there, such as a start-up sweep, needs approval under R-7NVTN; source: plan
  agent-run-cleanup, PR 01, and its review.
- 2026-12-12 (R-T7E3N, R-QQJMH): an agent host was found again only at the socket its session's row recorded, so one
  whose launch was never confirmed in the row was not found at all. It is now also found through the matching launch
  record while the row awaits confirmation with an empty address, still without scanning the agent directory; source:
  plan agent-run-cleanup, PR 02.
- 2026-12-12 (R-NNGTQ): an unconditional Delete went ahead over a direct agent host whose tag was foreign or unreadable
  and refused it only after teardown. Such a host now stays untouched, and every Delete refuses before teardown when it
  is a recorded host no runtime holds or the session's runtime found it foreign or cannot read it, since an agent host
  has no adopted process for the verified signal; the runtime's host is otherwise judged by its status, and an
  unreadable terminal host is unchanged; source: plan agent-run-cleanup, PR 03, and its review.
- 2026-12-12 (R-K6QFQ): enforced by tests that a refused Delete never takes the session runtime's host over, watching
  the runtime's link rather than connecting; source: plan agent-run-cleanup, PR 03 review.
- 2026-12-12 (R-KQHJK): the rule covered terminal hosts only, so Stop, Restart and Delete of a directly integrated agent
  swept with no root and, on a launch with no scope, missed the agent's unmarked foreground tree; its detail's first
  paragraph also named only Stop and Delete for the pinned root and Stop and Restart for a leftover child, and now names
  all three for both. An agent host's child is now pinned the same way: by the runtime at each adoption before it
  reports itself connected; over the verified connection for a recorded host no runtime holds (Delete's, and a Restart's
  earlier launches, whose connection is kept while the sweep runs and the host shut down over it afterwards); and over
  the connection a failed Restart's new host is ended over. A runtime reopened on its host after a Restart that did not
  complete or a failed Delete keeps the closed runtime's pin until it adopts again; a runtime that never adopted its
  host, or a host that stops answering before its child is read, gives no root; source: triage of
  `trailing-direct-agent-missing-child-sweep-root`, plan agent-run-cleanup, PR 04, and its review.
- 2026-12-12 (R-4TBST): the child's pid was a kill root only while the host reported the child alive, as well as while
  the pid kept its pinned start identity. The first condition is dropped, so a child that outlived a host killed
  outright is rooted too (R-KQHJK): the pinned identity alone decides; source: review of PR 04 of plan agent-run-cleanup
  (triage of `trailing-direct-agent-missing-child-sweep-root`).
- 2026-12-13 (R-KQHJK): a Restart's pin over a verified connection was said to cover the earlier launches it settles.
  With no runtime it now settles the current launch's host too (R-BQ832), so the detail names the launches it settles,
  every one but the runtime's; source: triage of `trailing-direct-agent-restart-skips-current-gen-settle`, plan
  agent-run-cleanup, PR 05.
- 2026-12-14 (R-NNGTQ): the reason an unreadable agent host refused every Delete, that it had no adopted process for the
  verified signal, no longer holds: an unconditional Delete now ends a recorded agent host that does not answer usefully
  under R-JTD92, as it ends an unreadable terminal host. A foreign or unreadable agent-host tag still refuses every
  Delete before teardown; source: triage of `trailing-direct-agent-delete-cannot-signal-stopped-host`, plan
  direct-agent-supervisor-lifecycle, PR 01, spec review.
- 2026-12-22 (R-NNGTQ): the rule said a process identity kept after a failed retry cannot identify what serves the
  socket now, and so made a no-tabs Delete settle the socket. It no longer needs to know: Delete ends the process it
  adopted and leaves the socket's current peer alone, which is what R-FYA95 asked for already. The maintainer accepted
  the gap that comes with not looking: if that peer is a shell tab, its shell keeps running after the session is gone
  (R-9BG71); source: triage of `trailing-readoption-placeholder-drops-adopted-process`, plan
  `readoption-placeholder-adopted-process`.
- 2026-12-24 (R-NNGTQ): every guarded Delete had refused over an unreadable tab host. A Delete whose warning covered all
  tabs now ends one whose handle still holds its adopted process, both when the guard looks and when the kill root is
  taken; checking only the first would have refused a tab that went silent in between, which the same consent covers;
  source: plan deletes-finish-or-say-why, PR 6, and `spec-lore/HISTORY.md`, "Destructive consent".
- 2026-12-25 (R-KQHJK): a create whose agent host may be left after its start failed ended that host without reading it,
  so the sweep had no root and an agent that hid its marker was missed where no scope holds it. The maintainer had such
  rare cases fixed where Farhelm would leave an agent running unseen. The host's child is now pinned before the host is
  ended, as a failed Restart's is, and a session kept afterwards keeps the child for its Restart and Delete. Unlike a
  Restart, a create still ends a host whose child cannot be read: it has no earlier run to go back to, and Delete
  refuses while such a host stays (R-1P2ZG); source: triage of `failed-direct-create-skips-pinning-agent`, plan
  direct-history-survives-restart, PR 4.
- 2026-12-26 (R-KQHJK): a host that stopped answering before its child was read still gives no root (2026-12-12). A
  failed Restart now counts cleanup as unconfirmed if that host answered with the session's tag and then disappeared.
  One already gone when rollback first looked is unchanged. The 2026-12-25 decision to end a failed create's host even
  with an unread child now includes the verified signal to the process that answered the tag check if it stops answering
  afterwards. Source is the failed-start cleanup TODO, plan `chat-restart-and-helper-cleanup`, PR 2.
- 2026-12-25 (R-NNGTQ, R-9K9QQ): the maintainer revised the 2026-12-24 ruling to accept a tab's launch record and
  verified socket peer when Delete's warning covered the tabs. The 2026-12-12 directory check for hosts reached by name
  covered only agent hosts because terminal discovery checked the directory on its scan. Delete reaches terminal hosts
  by name too, without a scan. It must check the directory before fencing a start or contacting the socket. See
  `spec-lore/HISTORY.md`, "Destructive consent", and the planning answers for `close-and-delete-frozen-shell-tabs`.
- 2026-12-26 (R-KQHJK, R-NNGTQ, R-9K9QQ): Close and Stop's tab close use the same verified host identities and private
  directory check as Delete. The child pinned at adoption roots even a close that began while the tab still answered,
  since the host can fall silent during the close. A startup placeholder can keep a child pinned by an earlier runtime
  even when the platform supplied no host process identity. See the planning answers for
  `close-and-delete-frozen-shell-tabs`.

## Shell tab numbers

- 2026-12-26 (R-30NDZ, R-263MH): a tab's host already keeps its tag across supervisor restarts. The maintainer chose to
  keep the tab's number there too. A supervisor that only reads version 1 shows numbered tabs as unavailable but leaves
  them running. Agents still write version 1. Source is the approval of `shell-tab-numbers-guard-and-wording`.

## Agent IDs

- 2027-01-01 (R-30NDZ, R-263MH) A later launch than the one in a restored database can belong to a replacement agent.
  The generation alone cannot tell the two agents apart. Version 3 puts the replacement's ID in the host's tag, so it
  stays with the running agent even if the launch record is lost. The session's first agent still writes version 1.
  Source is the design in plan `tell-agents-apart`.
