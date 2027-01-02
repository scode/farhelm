# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`restart-spares-other-terminals`](reports/restart-spares-other-terminals.report.md) landed 2027-01-02 in #7633: Keep Restart from cutting off an open terminal tab when a session's launch record is damaged: refuse the Restart when a record names a terminal that a tab or another session holds.
