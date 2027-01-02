# History: crates/farhelm-supervisor/src/service/core

Protocol changes, migrations and vendor observations behind the rules of the supervisor's lifecycle verbs and report
admission. Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2027-01-01 (R-VE4WN, R-C0AHZ, R-3J0VK, R-KA324) An in-place Replace starts a new agent in the same session. The launch
  needs Create's checks, including the seal and any named Codex thread's goal. The session being replaced can't compete
  with its own launch. A failed undo keeps the new agent, so reading the old host again as Restart does would show the
  wrong conversation.

- 2027-01-01 (R-E8RX5, R-8G7M0) An in-place Replace can change the saved launch. A late report from the previous agent
  can't change what the new one should open, but even an identical launch can be another attempt by now. The store
  compares the launch number.
- undated (R-KA324, R-RG0ME, R-K2W85) Codex can start spending on a goal before the next prompt. Checking by resuming
  would already allow that work. The maintainer required a separate metadata read and consent for an active or unknown
  goal. Consent still can't establish that a thread exists. Even a thread whose first turn was accepted can be missing
  on disk. See decisions 2 and 6 of `direct-agent-codex`.
- undated (R-F9K19, R-W5NN8, R-X4A5H) The maintainer chose to withdraw the old Restart target before anyone can see a
  new Codex (Farhelm) conversation. Codex can issue an ID for an empty thread it never saves. Accepting the first user
  turn suffices for capture even though Codex gives no flush guarantee. A later Restart can fail visibly. Falling back
  to the conversation the user cleared is worse. Source is decision 6 of `direct-agent-codex`.
- 2026-12-08 (R-XV9Y4): the maintainer decided that after a fresh Claude start whose new run never reports, offering no
  Restart is preferred but not mandated, and keeping the old capture (each Restart starts fresh again) is permitted,
  settling the open question between I0446.6 (keep the old capture) and P0433.10 and P0213.2 (no report, no Restart);
  the supervisor keeps the old capture, which stays allowed; source: maintainer decision 2026-12-08
- 2026-12-08 (R-XV9Y4, R-S249S): the maintainer allowed the preferred behavior if it proved simple, and it did: every
  fresh Claude start now clears the old capture through the named restart's clear and abort path, so a new run without
  an accepted report offers no Restart; the kept capture is no longer permitted; source: maintainer decision 2026-12-08

## Restart only resumes

- undated (R-F9K19, R-28TJF, R-8J5JV, R-AB6EZ, R-JB9SF): protocol 37 removed the `mode` field from `RestartSession` and
  from the agent relay's `Restart` verb, with `RestartMode` itself; the fresh relaunch of the stored invocation and the
  verbatim run of a placeholder-free resume command are gone. Tests of restart mechanics that once restarted a plain
  command fresh bind a conversation through a test seam instead (R-JYCGP); source: I0840.5, I0841.3
- undated (R-F9K19, R-AB6EZ): launch kinds (protocol 39) added the `no_resume_command` offer and made a resume command
  carry `{conversation}`; source: I0840.2, I0840.6

## Restart with and named starts

- undated (R-QN0AS): protocol 30 carried a compiled structured bundle in `RestartSession` instead of a `SessionLaunch`;
  protocol 39 replaced it with the `with` replacement launch; source: I0846.1, I0846.2
- undated (R-K6R66): protocol 89 added the named selector to the agent create request; source: I0852.6
- undated (R-8637G): protocol 83 let a full-authority create or restart request opt in to writing the Grok and
  Antigravity hook files; source: I0450.21
- 2026-12-13 (R-8G7M0): moved unchanged to this module's CONTRACT from the INTERNALS of its `vendor` child module, where
  the spec split of the same day had put it with the report-admission rules. The direct-agent Restart rules
  (`CONTRACT/sessions-restart.md`, R-BPTZ2; direct_agent INTERNALS, R-BQ832) rely on this comparison to stop a relaunch
  after a clear's conversation was recorded, and a dependency's INTERNALS is not routed to reviewers of those rules;
  source: spec-compliance review of plan clear-and-restart, PR 02.
- 2026-12-24 (R-C0AHZ): the maintainer decided on 2026-12-24 that a failed restart keeps the old conversation. Which
  launch survives is unchanged; what is new is that a directly integrated agent's session still reads its previous host
  when the database refuses the undo; source: triage outcome `refused-restart-undo-wedges-session.md`, plan
  failed-restart-keeps-conversation, PR 02.

## Session info

- undated (R-NMG3V): protocol 79 added `SessionInfo::terminal_missing`; source: I0818.4

## Report admission

- undated (R-X0ZC7, R-EFH4B): vendor observation: Codex 0.162.0 was run for two actual turns around `/clear`. Both Stop
  callbacks named existing root transcripts, clear changed both runtime and path, and the old header remained intact;
  source: I0439.23
- undated (R-XEC2N, R-SQ07F, R-5QE7A, R-CBRGN): vendor observation: Muse Code 1.4.14 was checked with offline
  echo-provider and interactive runs. `SessionStart` fires at the first prompt, with the current UUID at `session_id`
  and source `startup` or `resume`; `Stop` carries the current UUID and no source. `/clear` and `/new` change the UUID
  immediately but defer the next `SessionStart` to prompt submission. The hook runs directly below the stable Muse
  process in the observed runs. Native reminder children in that same process emitted `SubagentStart` and
  `SubagentStop`, with `subagent_id` and `child_session_id`; their UUIDs did not appear in the subscribed parent
  `SessionStart` or `Stop`. That evidence covers the observed reminders, not every native child or side chat; source:
  I0447.7
- undated (R-YAMBZ): the OMP version-1 mirror was flipped in the same change as the per-kind predicate, since flipping
  alone would have denied every OMP report; source: I0453.2
