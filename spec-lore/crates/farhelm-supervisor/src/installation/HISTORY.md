# History: crates/farhelm-supervisor/src/installation

Read before changing or removing a cited rule; nothing here is a current rule.

## Maintainer decisions

- 2026-10-11 (R-1172X, R-7NVTN): the maintainer approved, as part of the race-free installer design, clearing a killed
  install run's staging, trash and marked lock folder at the next run, a start-up sweep the cleanup-on-quit rule
  otherwise rules out, because an install that is killed or loses power has no quit path to clean up on; source:
  I0736.11.
- 2026-10-24 (R-3WG6J): accepted that an unmarked old-installer lock folder refuses an update the app's updater starts
  and shows as a failed check rather than a quiet retry, since it may be a stuck leftover only the user can remove;
  source: I0735.5.
- 2026-10-24 (R-508GF): the maintainer accepted the narrow case where a rebuild killed between moving an app aside and
  checking it lets the next run's cleanup delete an app Finder put there meanwhile, rather than answering it with
  durable records of what was approved; source: I0738.4.
- 2026-10-24 (R-RNNTW, R-7NVTN): the maintainer approved the startup sweep's removal of an unknown or superseded
  launch's `.held` / `.launched` marks as a start-up cleanup; source: I0747.6.
- 2026-10-31 (R-5CNBG, R-7NVTN): the maintainer chose `desktop-supervisor.json` as an ownership marker between
  processes, with the Mac supervisor outliving the app; source: I0745.5.
- 2026-12-08 (R-3WG6J): decided on the maintainer's behalf that a marked lock folder left by an interrupted run is
  removed under the kernel lock and the run goes on, as the 2026-10-11 approval of the start-up sweep covers, settling
  the open question between I0735.5 (a marked leftover is removed) and I0717.6 (a lock folder left by an interrupted run
  refuses); source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product
  judgment
- 2026-12-08 (R-B7QRR): the maintainer accepted that another local account can take the installation lock on
  `~/Applications`, as the root module's R-1FC7C records, with no code change; source: maintainer decision 2026-12-08

## The orderly stop's hold wait

- 2026-12-14 (R-PZH2F): any closed direct-agent runtime had settled the wait, including one the stop itself closed at
  publication while its window was still starting, so the stop stopped waiting for exactly the launches it had just left
  running. Only a runtime closed because its launch failed or its session was deleted settles it now; source: triage of
  `trailing-direct-agent-host-connection-and-shutdown-bugs`, plan direct-agent-supervisor-lifecycle, PR 07.
