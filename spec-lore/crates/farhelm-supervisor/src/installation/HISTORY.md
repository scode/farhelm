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
