# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`split-restart-first-half`](reports/split-restart-first-half.report.md) landed 2027-01-01 in #7581, #7583: Separate the questions only Restart asks from dealing with leftover processes and stopping the old agent, in both kinds of Restart, so that Replace can use the second part.
- [`compact-estimate-followups`](reports/compact-estimate-followups.report.md) landed 2027-01-01 in #7590, #7591: accept Codex >= 0.180.0 post-compaction estimates and add real-Claude `/compact` Podman driver check
