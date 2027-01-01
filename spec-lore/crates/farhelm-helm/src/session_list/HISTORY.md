# History: crates/farhelm-helm/src/session_list

History behind the rules of the helm's session list and viewer marks. Read before changing or removing a cited rule;
nothing here is a current rule.

## Serving the list

- undated (R-327YV, R-44NN4, R-DS2K6, R-MTH87, R-JM7BE, R-JZ83D, R-NPGCW): versions 8 through 13 of the session list
  were cursor-paginated at the REST layer on top of a cursor-paginated wire, with per-order ordering columns and
  host-leading indexes in `helm.db` (schema 11 and earlier), a Rust-side title fold cut to 128 characters with a batched
  backfill, a byte budget as a second page cut, a matching-count cache keyed to a store generation, and a client-side
  "underfilled listing" predicate. All of it existed because sorting by mutable keys under pagination lets a row cross
  the cursor between two pages. Helm schema 13 dropped the ordering columns and their indexes and added the per-host cap
  flag; source: I0536.5
- undated (R-327YV, R-44NN4, R-DS2K6, R-MTH87, R-JM7BE, R-JZ83D, R-NPGCW, R-CPAG8): helm schema 29 removed the retired
  archive column and stripped the retired member from valid object payloads; malformed and non-object payload bytes were
  left untouched so the migration did not turn pre-existing corruption into invented data; source: I0536.7
- undated (R-1CGAR, R-2K9Y4, R-7P4ZT): helm schema 65 removed the global bare-id unique index, and with it contested-id
  handling; source: I0538.4

## The session cache

- 2027-01-01 (R-PR742) An authoritative unknown can now mean the supervisor found another agent (R-6BT3F). Keeping the
  backup's cached exit would hide work that Delete could stop.
- undated (R-0QZ1T, R-TA3J8): `last_work_started_at` was added within protocol version 20 under the additive rule, with
  no version bump; source: I0335.3
- undated (R-2WM17, R-DGZFS): recording create and restart replies' `unknown` verbatim once answered a successful
  restart with a badge saying the helm had no idea, for a session it had definite knowledge about a moment earlier;
  source: I0541.3
- 2026-12-12 (R-BW23J): the `grok-build` plan made the helm withdraw, on read, a cached Resume offer whose stored launch
  fails the restart-compatibility check, so a host that was offline through the upgrade does not show an old Grok row as
  resumable; the landing's spec review recorded the rule, which the plan had added without one.
- 2026-12-22 (R-PR742, R-DGZFS): the merge kept a cached status against every `unknown`, so a session whose agent host
  the supervisor refused for good would have stayed Exited in the list even once the supervisor reported `unknown`; the
  rule now covers only provisional unknowns, and one marked authoritative replaces the cached status; source: the
  maintainer's triage of `trailing-exited-unusable-direct-agent-delete-deadlock` and planning answers of 2026-12-22 for
  the `exited-unusable-direct-agent-unknown` plan.
- 2026-12-24 (R-PR742, R-DGZFS): an authoritative `unknown` got a second cause, a host of a later launch than the
  restored database knows that cannot be read. As a provisional one it would have left the ended status the app last
  showed on screen. It follows from the maintainer's decision that a start recognizes a newer running agent, and extends
  the choice of 2026-12-22 above; source: triage outcome `restart-stops-hidden-working-agent-unasked.md` ("Recognize the
  newer running agent at startup"), plan `restored-backup-keeps-newer-work`.

## Viewer-state tables

- 2026-12-26 (R-DNNJY) Publishing on idle leaves only the same-second and unsampled gaps for quick answers. This follows
  the turn-start TODO (pf-111) and `quick-answer-never-marked-unread.md` in the `session-activity-and-status-follow-ups`
  plan.

- undated (R-5D6N1): `session_pins` has been keyed by `(host_id, session_id)` since helm schema 63 and has had its NOT
  NULL signed `position` since schema 74; source: I0564.1
- undated (R-9J9CJ): helm schema 87 added session groups; source: I0565.1
- undated (R-M52H9): helm schema 105 added `session_blocked`; source: I0563.1
- 2026-12-13 (R-E3168, R-8XAHJ): helm schema 110 added the nullable `session_seen.seen_marked_at`; rows marked before it
  keep a null mark time until their next mark; source: the `notifications-and-activity-status` plan

## Decisions

- 2026-12-08 (R-QFDQ8): the maintainer decided that the terminal clearing path may read an input frame's tag and mouse
  fields while the relay forwards it unchanged, settling the open question between I0563.7 (the terminal path reads only
  a frame's tag and mouse fields) and I0301.1 (the helm relays an attachment's messages without reading them); source:
  maintainer decision 2026-12-08
- 2026-12-08 (R-QFDQ8, R-X79PX, R-4DGJ9): the maintainer approved that on a direct-agent stream the clearing path reads
  only the message's `t` tag, counting a sent prompt, a permission answer and a cancelled turn as the user's own input
  and a mode or setting change as not; this reconciles the same day's decision above (tag and mouse fields) with the new
  stream rather than reopening it; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-11 (R-X79PX, R-QFDQ8, R-4DGJ9): reconciled both rules with the maintainer's approval of the same day's R-KAMR0
  and R-8XZ82 change (root history): on a direct-agent stream, `new_conversation` (a viewer's request for a fresh
  conversation, the `/clear` command) counts as the user's own input beside a sent prompt, a permission answer and a
  cancelled turn, and a mode or setting change still does not; source: maintainer decision at planning of the
  `acp-slash-commands` plan
- 2026-12-13 (R-E3168, R-WYVYZ, R-5PHKR, R-8XAHJ): reconciled the module's seen rules with the maintainer's approval of
  the same day's R-S6QD9 and R-ZYMSN change (root history): the seen record gained the helm's wall-clock mark time,
  which every mark and unmute taken while the host is connected advances and only moves forward, while a write that
  moves only that time wakes no client; source: the maintainer's planning answers of 2026-12-13 for the
  `notifications-and-activity-status` plan
- 2026-12-13 (R-E3168, R-5PHKR): a seen mark records or advances its mark time only while the session's host is
  connected and its latest refresh succeeded, so activity the helm had not fetched cannot read as seen; source: the
  landing monitor's answer on the maintainer's behalf 2026-12-13 to the block of the `notifications-and-activity-status`
  plan, which accepted R-ZYMSN's unreachable-host gap (root history)
- 2026-12-13 (R-5PHKR): a timed unmute dates its mark time by the mute's deadline, not by when the timer ran, which
  after a suspend or a helm restart can be hours later, so output after the mute ended that reaches the helm only after
  the expiry still reads unseen (R-QCJP5); rejected: dating it by the timer's run; source: the
  `notifications-and-activity-status` plan's execution (not a maintainer decision)
- 2026-12-24 (R-5PHKR, R-E3168, R-8XAHJ): the activity a timed unmute records is limited to the deadline as well. Until
  then output from after the deadline that the helm already knew when the timer ran late was marked seen. The stored
  value can now be a time of the helm's clock, so the comparison carries the clock skew R-ZYMSN accepts, and that rule
  names the case; source: triage outcome `late-mute-expiry-marks-later-output-seen.md`, plan `status-follows-the-agent`
- 2026-12-23 (R-X79PX, R-QFDQ8): `respond_question` counts as the user's own input beside a permission answer, whether
  it submits, declines or cancels the question, following the same day's R-KAMR0 and R-8XZ82 change (root history). The
  path does not tell the three apart, since that would mean reading more of the message than its tag; source: plan
  direct-agent-antigravity-questions
- 2026-12-24 (R-X79PX, R-QFDQ8): `stop` replaces `cancel_turn` and counts whatever its target, following the same day's
  R-KAMR0 and R-8XZ82 change (root history). The path doesn't read the target. Source: plan `stop-first-then-clear`.
- 2026-12-24 (R-QFDQ8): the decision to let Escape take back a prompt still on its way folded take-backs into `stop`.
  Both already counted as user input, so reading the tag alone still suffices. Source is the `keep-typed-messages` plan.
- 2026-12-26 (R-PR742, R-DGZFS): a provisional unknown keeps the restart flag with the cached status. Keeping Running
  alone would make the app play the turn-finished sound when startup ends. Source is the restart age and read state TODO
  (pf-108), queue item `restart-startup-marks-session-unread.md` and plan `session-activity-and-status-follow-ups`.
- 2026-12-27 (R-PR742, R-DGZFS) A later launch of a directly integrated agent awaiting its first state is a third cause
  of authoritative unknown. A provisional reply would leave the backup's status on screen. This case clears as soon as
  the agent reports, without restarting the supervisor.
- 2026-12-29 (R-PR742, R-DGZFS) A late rename can carry a status sampled before the supervisor reported permanent status
  loss. A provisional mutation reply now keeps that mark so Delete and Replace still ask before stopping a session. A
  provisional listing can clear the mark after a supervisor restart. Source is the 2026-12-28 triage decision on
  `rename-reverts-status-loss.md`.
- undated (R-PR742, R-DGZFS, R-2WM17) The provisional case left a second race. Rename can carry a definite status and an
  earlier permission reading too. Keep both warnings and request a fresh listing even if the agent really is idle.
  Source is the adopted recommendations in #7274.
- 2026-12-31 (R-X79PX, R-QFDQ8) The maintainer approved counting a forwarded manual compaction just like a clear in the
  `context-after-compact` plan. Asking shows the user attended to the session even if the supervisor refuses. That one
  verdict clears the blocked mark, withdraws held alerts and resets billed-host idle time.
