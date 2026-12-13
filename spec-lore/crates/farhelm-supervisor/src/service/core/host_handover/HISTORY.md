# History: crates/farhelm-supervisor/src/service/core/host_handover

Decisions and retired designs behind the rules for terminals across supervisor restarts. Read before changing or
removing a cited rule; nothing here is a current rule.

## The startup reclaim

- undated (R-AVBFC, R-ZS4XF): the maintainer approved the startup reclaim of orphaned terminal hosts, recorded with the
  terminal-host design as the user's decision "Approve startup reclaim", as an exception to the rule against start-up
  sweeps (R-7NVTN); the source gives no date; source: I0021.1
- 2026-11-02 (R-S3JXN): decided, as a logged decision of the change that added the reclaim, that a session or tab counts
  as known by its launch records too, not only by the database; source: I0021.2
- 2026-12-12 (R-ZBTJ4): the rule said the agent-host reclaim runs after the reload "has started a runtime for every
  `agent_host` row". Once the reload recovered unconfirmed launches through their launch records (R-1PMHJ), an
  unconfirmed row whose recovery stayed unresolved got no runtime. The rule now names the rows that get one (a confirmed
  address, or an unconfirmed launch whose own-generation host the reload verified) and says which unadopted hosts the
  reclaim leaves (a tag naming a known session, of any generation, or one that cannot be read, R-45HRB); no change to
  when the reclaim runs; source: plan agent-run-cleanup, PR 02, and its review.

## The orderly stop

- 2026-11-04 (R-32BBS): accepted that extreme cumulative resizes on a quiet terminal can exhaust the host's journal
  without making a checkpoint due, losing terminal history on a later recovery; source: I0262.10

## The old private tmux server

- undated (R-X6Y2C): releases before terminal hosts ran every terminal in a private tmux server per state directory, and
  later releases kept those old terminals running beside terminal hosts; source: I0280.1
- undated (R-VVMEA): the maintainer chose to start anyway when ending the old terminals fails and treat old sessions as
  ended, accepting that a Restart could then start a second agent beside one still running; source: I0281.8
