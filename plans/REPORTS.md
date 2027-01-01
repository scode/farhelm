# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`agent-replace`](reports/agent-replace.report.md) landed 2027-01-01 in #7558, #7560, #7563: Let an agent replace another session with a fresh one in the same folder and checkout.
