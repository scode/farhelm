# History: crates/farhelm-supervisor/src/service/sweep

Read before changing or removing a cited rule; nothing here is a current rule.

## Replacing a lost agent

- 2027-01-01 (R-1P2ZG, R-JTD92, R-FYA95) The maintainer's decision to allow replacement of a lost agent (R-FWBYQ) needs
  unconditional Delete's ability to end a silent host. That consent covers only agents. A connection can displace a tab
  even without a shutdown request, so the supervisor has to exclude held sockets first.

## Stop consent

- 2027-01-02 (R-JGQCF, R-EY962, R-DCQ1C) The maintainer confirmed that an approval doesn't carry over to the next agent
  in the same session. A Stop card without target details is the exception. The supervisor needs to check too, since the
  agent can change after the helm sends the request. See R-1K60C.

- 2026-12-28 (R-JGQCF) The maintainer chose to reject new messages once Stop finds an idle chat agent. Otherwise a
  message could start work during the stop and lose it without consent. A failed stop must let the user try again if the
  sweep has not finished. See `trailing-guarded-desktop-stop-accept-turn.md`.

- 2026-12-28 (R-JGQCF) The maintainer accepted the existing limit on Stop because removing a live tab's private socket
  corrupts Farhelm-owned state (R-EQ4P1). Only a Stop requiring zero tabs checks for hidden tabs. A Stop that counted
  another tab can end the hidden live shell too. See triage outcome `trailing-stop-end-older-live-shell.md`.

- 2026-12-26 (R-JGQCF, R-EY962) The maintainer chose to check again on the host. Work can start after an idle row
  supplied the target for Stop or Stop and suspend. The working check is independent because consent to close tabs says
  nothing about that work. Older supervisors would ignore the guard, so it requires protocol 128.

## Systemd scopes

- undated (R-8QR2Y, R-00GZB, R-Q7DTB, R-YR8KD, R-JYC0E): per-launch `systemd-run --user --scope` containment arrived in
  milestone M3; the wrapper's in-place exec (the terminal's process tree, exit codes and liveness checks see the
  unwrapped shape) was audited on systemd 255; source: I0456.39.
- 2026-09-30 (R-EJ80N, R-YR8KD): decided that teardown on a recorded scope waits out the one-minute re-probe interval
  after a timed-out probe instead of probing again for each request; source: I0456.22.
- 2026-12-23 (R-EJ80N, R-YR8KD, R-QTPAC): decided that Delete waits out that minute too when no scope is recorded, since
  it asks the manager for the session's scopes either way. This replaces the limit to recorded scopes in the 2026-09-30
  decision, for Delete only. A second definite "no" had been final for the supervisor's life, and Delete had asked again
  only for a session with a recorded scope, so a tab's scope could be skipped on a check that failed once. After a
  definite "no", Delete now always asks again, and other teardown does whenever a scope is recorded; source: the
  maintainer's decision of 2026-10-02 in the `TODO.md` entry "Require a systemd user manager on Linux, with no fallback"
  and planning answers of 2026-12-23, plan `require-systemd-linux`.
- 2026-12-23 (R-EJ80N, R-YR8KD): decided that Restart checks again at once, even within that minute, which replaces the
  2026-09-30 decision for Restart. Waiting made a user who had just fixed the host wait for nothing, and one Restart
  costs at most one check of 15 seconds; same source.
- 2026-12-23 (R-YR8KD, R-8QR2Y): decided that creates and tab opens follow Restart and check again after any failed
  check. Until then a time-out let that launch run without a scope, and a definite "no" did the same for every launch
  until the supervisor restarted. No launch runs without one now, so a cached "no" would only keep a repaired host
  broken; same source.

- 2026-12-26 (R-V4D35, R-EJ80N, R-YR8KD): a tab whose tag had never been read counted as unscoped. Closing such a tab
  now has to account for a possible scope as well as run the portable sweep. An absent derived scope says nothing about
  how the shell started. This extends the 2026-12-23 decision to probe again after a definite negative and wait a minute
  after a timeout. See the planning answers for `close-and-delete-frozen-shell-tabs`.

## The supervisor and its own sweep

- 2026-12-24 (R-SRER9): the maintainer decided that a sweep passes over the supervisor running it, and that on Linux
  stopping a session's scope still ends a supervisor started inside it. Until then the sweep had no protected process at
  all, and a supervisor the desktop app started from inside a session could be stopped or frozen by that session's Stop
  or Delete; source: planning answer `service-spares-itself`, plan `app-starts-and-explains`.

## The macOS marker residual

- undated (R-80D5P, R-W3ZFV): the alternatives for closing the macOS platform-binary residual, as they looked when the
  session-ID membership channel was chosen and deferred, are in `lore/2026-07-27-m2-process-tree-stop.md`; source:
  I0457.7.

## Undeletable sessions

- 2026-12-26 (R-M9NRD, R-JTD92, R-JGQCF, R-1P2ZG) The maintainer approved the override rules in planning
  `durable-launch-records-and-force-delete`. A hung host could hide a damaged record, so the supervisor distinguishes
  refusals only after checking for anything that would defeat both overrides. An unreadable record then takes precedence
  over a known process the supervisor cannot query or a failed run it cannot identify. An ended-agent guard on an
  unconfirmed launch with no terminal needs a read-only check because settling can end the first stage. See
  `spec-lore/HISTORY.md`, "Destructive consent".

- 2026-12-12 (R-1P2ZG): a recorded agent host whose socket directory is refused joined the list of host states that keep
  a session undeletable, since Delete no longer contacts such a host or takes the refusal for a gone host (R-9K9QQ); it
  lasts until the directory is private again; source: plan agent-run-cleanup, PR 01, and its review.
- 2026-12-24 (R-1P2ZG): the maintainer approved correcting the rule's last sentence, which said that deleting a session
  in a sandbox or container never carries consent to stop its agent while the row shows Error. R-399SH and the app limit
  that consent only for a directly integrated agent's Error whose agent is not shown as ended, where R-9BG71 limits it.
  Source: triage outcome `trailing-r-1p2zg-contradicts-ended-direct-error-delete.md`, plan `rules-terminal-and-agents`.

## Direct agents in Delete's preflight

- 2026-12-12 (R-QNMRT, R-FYA95, R-1THJK, R-JTD92, R-75GZX): Delete had read a direct agent's launch records only after
  the sweep, so a guarded Delete never counted an earlier run still alive in a recorded agent host, and a record it had
  to refuse (unreadable, a refused socket directory, a host of another session) was found only after uploads, processes,
  tabs and the runtime were gone. Every direct-agent record is now checked before teardown with the terminal records,
  the active runtime kept in place and its own host judged by its status; every other verified host is shut down over
  the connection that checked it, and one found gone after that shutdown was not confirmed counts as ended. An earlier
  run still alive refuses a Delete whose consent covered only an ended agent or the failed run on screen, with or
  without tabs, and the refusal names a Restart as the way out where one would be accepted. The terminal-only rules (the
  verified signal, a new connection for a host with no adopted process) now say so, and an unreadable recorded agent
  host no runtime holds refuses every Delete; source: triage of `trailing-direct-agent-delete-skips-recorded-hosts`,
  plan agent-run-cleanup, PR 03, and its review.
- 2026-12-12 (R-1P2ZG): a recorded agent host no runtime holds that does not answer usefully or whose tag is not the
  session's, and one whose tag the session's runtime found foreign or cannot read, joined the list of states that keep a
  session undeletable. They already kept the session before, but only after teardown had run (the last session of a
  disposable environment was instead sealed and destroyed with it). An earlier direct run still alive now keeps the
  app's Delete of a session outside a disposable environment, and a Replace's deletion of the original, refusing while
  the row shows an ended agent or a failed run, until a Restart ends it where one would be accepted, or that run's agent
  exits; source: plan agent-run-cleanup, PR 03, and its review.
- 2026-12-12 (R-EEMBV, R-JTD92): a direct runtime's host whose tag the runtime found foreign or cannot read (a newer
  Farhelm's) refuses every Delete before teardown, and so does a runtime held back by a refused socket directory, rather
  than a Delete with consent to stop the agent going on; source: plan agent-run-cleanup, PR 03, and its review.
- 2026-12-12 (R-PEZB3): Delete pinned a child as a sweep root only for terminal hosts; it now does so for each verified
  agent host no runtime holds, over the connection its tag was read on, and refuses when such a host says its child runs
  but the child cannot be read. The pin happens in the preflight, right after the tag check, so that a host dying before
  the sweep (whose end then counts as done) still leaves its child's identity behind. Enforced by a test with unmarked
  trees; source: triage of `trailing-direct-agent-missing-child-sweep-root`, plan agent-run-cleanup, PR 04.
- 2026-12-12 (R-E9QT5): the rule named only the child a runtime pinned at adoption. Recorded agent hosts no runtime
  holds are now pinned too, over the connection Delete verified them on, and the rule names both; source: review of PR
  04 of plan agent-run-cleanup (triage of `trailing-direct-agent-missing-child-sweep-root`).
- 2026-12-14 (R-FYA95, R-JTD92, R-1P2ZG, R-75GZX): an agent host had no adopted process for the verified signal, so a
  stopped or wedged one kept its session undeletable even unconditionally, and Delete counted an agent host ended on its
  `Goodbye`. The runtime now keeps the host process it adopted; an agent host counts as ended only once its process or
  socket is gone (R-SCC4F), and one that refuses `Shutdown` or lingers gets the verified signal to that process. A
  recorded agent host that does not answer usefully but whose process is known is refused by a guarded Delete and
  signalled by an unconditional one, as a terminal host is; the runtime's own host, when the runtime never adopted it,
  is signalled once the runtime has closed by an unconditional Delete only, and any other Delete that gets that far
  keeps the session for a retry; one answering with another session's tag or a tag this build cannot read is still never
  touched; source: triage of `trailing-direct-agent-delete-cannot-signal-stopped-host`, plan
  direct-agent-supervisor-lifecycle, PR 01, and its spec review.
- 2026-12-14 (R-PEZB3, R-QNMRT, R-FECXS, R-FYA95, R-DMQQK, R-1P2ZG): retired R-PEZB3, which counted a recorded host
  tagged for the session as a live agent of any launch generation in Delete's guard. Delete and Replace now end a
  verified leftover run in a recorded host no runtime holds instead of refusing their ended-agent or failed-run consent
  over it (`CONTRACT/destructive-consent.md`, R-9BG71, maintainer-confirmed 2026-12-13). Its two lasting obligations
  moved: a tab-role recorded host still counts as an open tab (R-FECXS), and every verified unheld recorded host still
  has its child pinned as a sweep root and is shut down over its checked connection (R-QNMRT, R-FYA95, R-DMQQK). R-1P2ZG
  no longer lists a live earlier direct-agent run, or the Restart it named as the way out, among the states that keep a
  session undeletable from the app; an earlier agent host that does not answer usefully still does; source: plan
  `delete-leftover-agent-runs`, PR 01.

retired: R-PEZB3

- 2026-12-25 (R-E9QT5): the child of a session that a directly integrated agent's failed create kept came only from that
  create's runtime. A create whose agent host was never adopted now pins the child too, over the connection it ends the
  host over (R-KQHJK); source: triage of `failed-direct-create-skips-pinning-agent`, plan
  direct-history-survives-restart, PR 4.

## Processes of other users

- 2026-12-24 (R-1P2ZG, R-5FYAM): the sweep dropped a root it had validated when the process was another user's, because
  the process listing held only this user's. It now keeps it, which makes a session whose agent runs through `sudo` and
  outlives its terminal undeletable until someone ends that program. Delete ends the hosts before it gives up, so this
  stays the rare case. Source: triage outcome `unscoped-stop-misses-sudo-processes.md`, plan
  `agents-start-behind-wrappers`.

## Handles that kept their adopted process

- 2026-12-22 (R-MARCS, R-JTD92, R-EEMBV, R-1P2ZG, R-FECXS): the rules said nothing about a handle whose runtime ended
  after a failed reconnect, and the code took it for a startup placeholder: Delete settled its record and judged, or
  signalled, whatever served the socket by then, against R-FYA95. Such a handle now counts as the runtime holding its
  socket, for a terminal and a tab alike, so its record is not settled and the refusals over an unusable host or another
  terminal's host don't apply to it. For a tab that reads gone, settling its record was what found a host still running,
  so R-FECXS now says a guarded Delete refuses while that host may run; source: triage of
  `trailing-readoption-placeholder-drops-adopted-process`, plan `readoption-placeholder-adopted-process`.
- 2026-12-24 (R-FECXS, R-JTD92, R-1P2ZG): a guarded Delete refused over any tab whose host could not be read. Under a
  warning that covered the tabs it now ends one whose handle holds an adopted process, since the user agreed to close it
  and nothing else is signalled. A tab known only from its record keeps refusing when the agent must have ended, because
  the process at its socket is not known to be the tab's; R-1P2ZG now lists that as a state only a Delete while the
  agent runs ends. Close stopped advising "deleting the session ends it" for such a tab; source: plan
  deletes-finish-or-say-why, PR 6, and `spec-lore/HISTORY.md`, "Destructive consent".
- 2026-12-25 (R-FECXS, R-JTD92, R-FYA95, R-1P2ZG, R-JGQCF): the maintainer revised the 2026-12-24 ruling that the
  process at a recorded socket could not be attributed to the tab. The tab's launch record plus the verified socket peer
  suffice, even if the terminal's tag cannot be read. A guarded Delete whose warning covered the tabs can use the same
  verified signal as an unconditional Delete. Matching a failed run had bypassed the tab checks under that warning. It
  now authorizes stopping that run while keeping the same host checks as for an ended agent. See `spec-lore/HISTORY.md`,
  "Destructive consent", and the planning answers for `close-and-delete-frozen-shell-tabs`.

## Host records at startup

- 2026-12-14 (R-CKFZJ): a record-only session's agent-host launch record had stayed for good, since the agent-host
  reclaim only counted it as known; it is now removed once its host is confirmed gone, as a terminal host's record is;
  source: triage of `trailing-direct-agent-startup-reclaim-and-record-handling`, plan direct-agent-supervisor-lifecycle,
  PR 06.
- 2026-12-26 (R-CKFZJ): The maintainer approved clearing records of earlier boots before reload during planning for
  `durable-launch-records-and-force-delete`. A start can crash after recording the boot but before removing the files.
  Conversely a database restored from an earlier boot can make a restart look like a reboot while live sessions still
  depend on their records. So every start compares the boot in each record's name with the host's current boot.
