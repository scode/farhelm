# Follow-ups after making restored backups keep newer work

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of restored-backup-keeps-newer-work
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When Farhelm detects a database incompatibility (such as a database from a newer version) and you restore an older
backup, recent changes keep your newer attachments, discover agents you restarted after the backup was taken, and refuse
to act on sessions whose newer launch cannot be read. Six follow-up questions came out of reviewing what landed:

1. **OMP post-restore notification blaming an older conversation reporter:** For OMP agent sessions, Farhelm uses a
   helper (its conversation reporter) to track which conversation the agent switches to so Restart can resume the right
   one. When you restore an older backup while an OMP session you restarted after that backup is still running, Farhelm
   intentionally stops accepting those conversation-switch updates until you restart the session, because the
   verification record for that launch lived in the replaced database. The notification gives the right recovery steps
   (Restart or Replace with), but it reuses a message blaming an older version of the conversation reporter—which is
   false here. Should Farhelm leave the reused message as it is, or reword it so it states truthfully why updates are
   refused?
2. **Unreadable past-launches folder at startup:** To avoid missing an agent restarted after a restored backup, the
   host's background service now reads its folder of past agent launches at startup. If that folder cannot be read (for
   example after a permission mistake or disk error, even with no restored backup), Farhelm cannot rule out a newer
   running agent for any session, so every session on that host—including actively running agents and sessions that
   ended days ago—shows as unknown until the next service start. While the folder is unreadable, Stop, sending prompts,
   Restart, and Delete are all blocked. Even after you repair the folder, sessions remain stuck showing unknown until
   you restart the background service—and once the folder is readable again, pressing Restart on a chat session (a
   directly integrated agent, rather than a terminal agent) that is still stuck as unknown is no longer blocked and
   stops a working agent without asking (keeping chat history). Should Farhelm leave this host-wide block as it is,
   narrow the blast radius so reachable running agents keep working while ensuring Restart asks before stopping a
   working chat agent, or keep blocking every session on the host while the folder is unreadable while adding automatic
   recovery once readable and the Restart confirmation?
3. **Damaged launch record locking a session as unknown:** When Farhelm starts or restarts an agent, it writes a launch
   record before updating its database—so a power loss right then (or restoring an older backup when a later launch
   record was damaged) can leave a damaged record newer than the database. Farhelm now shows that session as unknown
   instead of interrupted and refuses Stop, Restart, and Delete until someone finds and removes that internal file by
   hand—and the error tells you to try again, which never helps. Should Farhelm leave this manual cleanup in place, fix
   the root cause by writing launch records durably to disk so power loss cannot leave a damaged file and recovering
   automatically after a reboot (with clear guidance for any remaining refusal), or only improve the error message while
   keeping the permanent lockup?
4. **Stale status when a newer chat agent answers once then stops responding:** After restoring an older backup, if a
   chat agent (a directly integrated agent) from a newer Restart answers Farhelm's first check at startup and then stops
   responding a moment later when Farhelm connects to it, Farhelm records the newer launch internally but leaves the
   session list showing whatever old status was in the backup (such as ended) until the next service start, without
   retrying the connection. Should Farhelm leave this stale status as it is, or keep using the newer agent it already
   reached, drop the backup's old status right away, show unknown until the newer agent's status is known, and retry
   automatically?
5. **Leftover files from a crashed post-backup launch colliding with a new run:** Farhelm numbers each run of a session
   in order so it can tell which agent is newest. Because a restored older backup has an older run counter, if a Restart
   that happened after the backup crashed or failed to start and left files behind on disk, the next Restart after the
   restore can reuse that exact same run number. Those leftover files can then collide with the new run, causing Restart
   to fail on an already-existing file—or letting the new agent start while a leftover failure note from the old crash
   later causes Farhelm to mark that running agent as having failed to start. Should Farhelm leave this collision risk
   as it is, advance each new Restart past the highest number used by any surviving launch file on disk for that
   session, or replace sequential run numbers with random identifiers?
6. **Anything else needed beyond items 1 through 5:** Considering everything that landed in this backup-restore work
   beyond the five questions above, does anything else need a fix or follow-up?

## As the user

1. I restored an older backup while an OMP agent session I had restarted since was still running. A notification tells
   me it was started with an older conversation reporter, even though I did not upgrade or downgrade anything and
   started that session with this exact version of Farhelm. Restart or Replace with fixes the session, so I am not
   stuck, but blaming an older version sends me looking for an installation problem that does not exist—right when I am
   already recovering from a database issue.
2. My server's background service starts during a permission mistake or temporary disk problem affecting Farhelm's
   folder of past agent launches. I never restored a backup, yet every session on that host turns unknown—including
   agents that are working right now and sessions that finished last week. I cannot stop agents, send prompts, restart,
   or delete old sessions. Even after I fix the folder, nothing comes back until I realize I have to restart the
   background service manually. Worse, once the folder is readable again while a chat session is still stuck as unknown,
   pressing Restart interrupts a working agent without asking.
3. My laptop battery dies or a host loses power right after I start or restart a session. When the machine comes back
   up, that session is stuck as unknown and refuses Stop, Restart, and Delete—even though I know nothing from before the
   power cut can still be running. Rebooting again does not fix it, the error tells me to try again, and nothing tells
   me which internal file I would have to remove by hand to get my session back.
4. After restoring an older backup, a chat agent I had restarted since is still working, briefly answers Farhelm at
   startup, and then hiccups a moment later. The session list keeps showing "ended" from the backup until the host's
   background service restarts again. Believing the agent finished, I might start another agent on the same files or
   press Restart and cut off work that is still running.
5. After recovering from a crash and restoring an older backup, I press Restart on a session whose post-backup Restart
   had failed. Either Restart fails with a confusing error about an internal file already existing, or it succeeds and
   later—after the next service start—marks my live agent as having failed to start using the old crash's leftover
   failure note. I have no clear way to tell whether my agent is healthy or safe to restart.
6. With items 1 through 5 addressed, restoring a backup keeps my attachments, reconnects agents restarted since the
   backup, asks before stopping working agents, survives power loss, and avoids launch collisions. One surprise remains:
   sessions I created completely after the backup disappear from the list while their agents keep running
   unseen—potentially editing files or spending money—and the restore prompt that sent me to the backup never warned me
   about that. Kept attachment folders from those post-backup sessions also stay on disk until removed manually.
   Separately, two automated safety tests added by this work check less than they claim (which I never see directly, but
   rely on so later updates do not break these protections).

## Decision

1. **OMP post-restore notification blaming an older conversation reporter — confident:** Fix this in a small follow-up
   by rewording the notification so that whenever Farhelm cannot verify which conversation reporter an OMP session
   started with, it says so truthfully instead of blaming an older version, while keeping the existing Restart and
   Replace with guidance (and reserving the older-version wording for when Farhelm actually sees an older reporter).
   Leaving the inaccurate wording as it is was turned down because messages should not give a false diagnosis.
   - _Limits:_ Until you run Restart or Replace with, Farhelm still cannot track conversation switches in that running
     OMP session, and Restart may return to an earlier saved conversation if you switched conversations after the backup
     (necessary, because the replaced database held the verification record needed to trust reports from that launch).
     The message does not specifically say "because you restored a backup" (avoidable by saving an extra restore flag;
     small, because the truthful explanation and recovery steps are the same either way).
2. **Unreadable past-launches folder at startup — tentative:** All three council members reject leaving the host-wide
   lockup and unasked Restart stop as they are, and all three agree that Restart must check whether a previously unknown
   chat agent (a directly integrated agent) is actively working before stopping it and ask first if it is. Beyond that,
   each member favored a different combination across two axes:
   - _Blast radius (2–1 for narrowing):_ Two of three members recommend narrowing the blast radius so running agents
     Farhelm can still reach keep working normally instead of turning every session on the host unknown (one of those
     two still keeps ended or unanswered sessions unknown while the folder is unreadable, while the other does not turn
     sessions unknown merely because the folder is unreadable). The third member recommends keeping every session on the
     host unknown while the folder is unreadable (since an earlier agent can still answer while a replacement launch is
     starting), explaining the temporary block, and relying on automatic recovery once the folder is readable again.
   - _Automatic recovery (2–1 for auto-recovery):_ Two of three members (the blast-radius majority member who keeps
     ended or unanswered sessions unknown, plus the third member) recommend having Farhelm recheck the folder
     automatically after startup so unknown sessions recover on their own once the folder is readable again, without
     requiring a manual service restart. The other blast-radius majority member skips automatic rechecking after startup
     because Restart and Delete already refuse while the folder is unreadable and the new Restart confirmation protects
     recovered chat agents.
   - _Limits:_ While the past-launches folder remains unreadable, starting, restarting, and deleting sessions still
     fail, and ended sessions or sessions whose agents cannot be confirmed as running stay unknown under the narrower
     automatic-recovery variant (necessary, because Farhelm cannot safely read or write launch records). Without
     automatic recovery after the folder is repaired (the other majority member's variant, which does not turn sessions
     unknown merely because the folder is unreadable), in the rare combination of a restored backup, a restarted chat
     agent, and an unreadable folder at that exact start, a chat session whose newer launch went unseen shows the
     backup's old status until Restart (which now asks if it is working) or the next service start (avoidable by
     rechecking the folder automatically after startup; small according to that member because hitting that stale chat
     status requires three rare conditions at once, while the other two members want automatic recovery). Under the
     dissenting host-wide approach, healthy running agents on the host remain blocked until the folder is readable again
     (avoidable for reachable running agents under the majority view; small according to the dissenting member once
     recovery is automatic).
3. **Damaged launch record locking a session as unknown — confident:** Plan a follow-up (grouped with an existing queued
   item on power-loss durability for terminal tabs and agent sessions) to write launch records all the way to disk
   before continuing so power loss cannot leave a damaged file behind, automatically recover after a reboot when nothing
   from before the reboot can still be running, and explain clearly what is wrong and how to recover for any refusal
   when the machine has not rebooted since. Leaving manual file removal in place or only improving the error message was
   turned down because ordinary power loss should never leave a session permanently stuck until the user deletes
   internal files by hand.
   - _Limits:_ If a launch record created since the last reboot is damaged on disk (for example by a disk fault, with no
     reboot since), Farhelm must still refuse Stop, Restart, and Delete until a reboot or manual removal, now with clear
     guidance (necessary, because Farhelm cannot verify from a damaged record from the current boot whether its agent is
     still running). Writing launch records durably all the way to disk adds a brief disk wait when starting an agent
     (necessary for durability; small, expected to be unnoticeable).
4. **Stale status when a newer chat agent answers once then stops responding — confident:** Fix this in a small
   follow-up: once Farhelm finds the newer chat agent at startup, keep that discovered agent instead of discarding it
   and looking it up a second time, drop the backup's old status immediately, show the session as unknown until the
   newer agent reports its status, and keep retrying the connection automatically if the agent stops answering—without
   requiring a service restart. Leaving the stale status as it is was turned down because showing "ended" for a live
   post-restore agent directly contradicts the promise of this work and the fix removes a duplicate startup lookup
   rather than adding complexity.
   - _Limits:_ While the newer chat agent stops answering, the session remains unavailable and shows as unknown until
     contact returns (necessary, because Farhelm cannot tell what an unresponsive agent is doing; unlike before, it
     recovers automatically when the agent answers again).
5. **Leftover files from a crashed post-backup launch colliding with a new run — confident:** Fix this in a small
   follow-up: whenever Restart opens a new run of a session, give it a run number higher than any surviving launch file
   left on disk for that session, without advancing the session to a dead launch beforehand (so the session's current
   agent and status stay untouched until you press Restart). Leaving the collision risk as it is was turned down because
   a leftover failure note from a crashed post-backup launch can cause Farhelm on its next startup to mark a live,
   running agent as having failed to start. Replacing sequential run numbers with random identifiers was turned down
   because Farhelm relies on run-number ordering to identify the newest agent and clean up older files, and running
   agents keep running across Farhelm upgrades with their existing numbered records.
   - _Limits:_ None beyond the unreadable-folder refusal already covered in item 2 (while the past-launches folder is
     unreadable, Restart is already refused).
6. **Anything else needed beyond items 1 through 5 — tentative:** All three council members agree unanimously and
   confidently on tightening the two weak automated safety tests added by this work alongside the follow-ups for items 2
   through 5 so they verify Stop and Restart refusals (not just Delete) and confirm the safety refusal itself actually
   ran rather than passing after an earlier failure. All three also agree no separate follow-up is needed for kept
   attachment folders. On unlisted post-backup sessions, the council split:
   - _Majority recommendation (two of three members):_ Leave the warning about sessions created after the backup to the
     existing queued follow-up on improving the restore prompt's wording, without adding in-app surfacing for unlisted
     running agents—because surfacing sessions missing from the database is a new feature that adds substantial
     complexity for a rare recovery state.
   - _Dissenting recommendation (one of three members):_ Expand that queued restore-guidance follow-up so Farhelm not
     only warns before restoring, but also visibly surfaces surviving unlisted agents (both terminal and chat agents) in
     the app with practical instructions for identifying and safely stopping them, without building a dedicated stop
     control or reconstructing missing sessions.
   - _Limits:_ Sessions created entirely after the backup stay unlisted while their agents keep running, and the restore
     prompt does not yet warn about them (avoidable: pre-restore wording is already queued separately, and surfacing
     confirmed survivors in the app is avoidable under the dissenting member's expansion; the majority considers leaving
     out in-app surfacing small because it requires a backup restore and the pre-restore warning covers the surprise,
     whereas the dissenting member wants confirmation of which agents actually survived). Kept attachment folders from
     post-backup sessions stay on disk until removed by hand or until you switch back to a newer database (avoidable by
     adding a cleanup screen; small, because retaining files is safer than losing them in a rare recovery path).

## Why

1. The maintainer already ruled in `2026-12-24-messages-tell-the-truth.md` that untrue messages get the smallest
   correction that makes them true, without guessing a cause Farhelm cannot know. In `vendor/omp.rs`,
   `row.omp_reporter_asset` is `None` both for post-restore adopted launches (`adopt_later_launch` clears it) and for
   unrecorded or failed-write launches, while `Some(old_name)` identifies a genuinely older reporter. Splitting `None`
   from `Some(old_name)` in `ReporterMismatch` and updating the prose in
   `crates/farhelm-supervisor/src/service/notifications.rs` takes about 15 lines with no schema migration or extra
   restore flag, and keeps the recovery advice accurate whether or not a saved conversation exists to resume.
2. Leaving every session on a host unknown until a manual supervisor restart turns a single broken internal directory
   into a lasting host-wide outage, and stopping a working direct agent unasked contradicts the goal of this work. All
   three members agreed that checking working status in direct-agent Restart (`read_newest_settled_host` /
   `read_host_run`, which already replays the live agent host's state before stopping it) is small and closes the
   `R-ZHVGQ` unasked-stop gap both for folder errors and for a single unreadable newer chat agent. On the blast radius,
   Members A and C argued for containment (`2026-12-24-one-failure-stays-contained.md`): Restart
   (`settle_outstanding_launches`, `settle_earlier_agent_hosts`) and Delete (`session_hosts`) already list `launch/` via
   `launch_records_of` and fail closed while it is unreadable, and an actively running recorded launch (or terminal host
   matched by tag in `HostRegistry::scan`) keeps healthy sessions usable without violating `R-1PMHJ` (which forbids
   scanning direct-agent sockets without launch records). Member A also favored automatic recovery for the remaining
   unknown sessions once `launch/` becomes readable again, while Member C skipped a post-startup reload loop to avoid
   concurrency complexity with active requests (`R-S1W5K`). Member B maintained that failing closed while `launch/` is
   unreadable is safer—because tests show an earlier terminal and a newer launch can coexist while a replacement is
   starting—and that automatic recovery clears the host-wide outage once the directory is repaired without guessing.
3. Locking a session permanently after an ordinary power cut forces manual deletion of private files inside Farhelm's
   state directory. Terminal, direct-agent, and tab launch records all use `write_private_file`
   (`Tier::AtomicPublication`), which skips file and directory `fsync` even though `farhelm-common` already provides
   `write_durable_sync`. `review_feedback_queue/power-loss-makes-session-undeletable.md` already tracks this root cause
   across tabs and agents, so handling all three together avoids duplicate work. Combining durable writes (preserving
   non-overwrite publication) with boot-scoped launch records—such as encoding the boot ID in the filename or a per-boot
   directory so even a zero-byte file is provably pre-reboot and cannot be confused with a post-reboot launch after a
   restored backup—lets startup clear pre-reboot damage automatically while keeping the same-boot refusal with clear
   recovery instructions.
4. Showing "ended" for a live post-restore chat agent misleads the user into starting a competing agent or interrupting
   active work, and the cause is a self-inflicted redundant probe rather than an unavoidable race. In
   `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `later_direct_launch` calls
   `find_recorded_launch_host`, receives a verified `RecordedLaunchHost::Matched(host)`, discards `host`, and returns
   only `LaterLaunch::Found(generation)`. After `move_row`, `reload_sessions_with_hosts` calls `reloaded_launch_host` to
   probe the exact same socket a second time; if that second probe fails, no `DirectAgentHandle` runtime starts (so
   nothing retries) and `unknown_authoritative` stays false, letting `session_cache` keep the pre-restore `Exited`
   status until the next supervisor start. Passing the verified `RecordedHost` straight through (as
   `host_handover::later_launch` already does for terminal hosts) simplifies startup in about 20 lines, starts a
   retrying runtime immediately, and marks the moved row's status authoritatively unknown until that runtime catches up.
   `review_feedback_queue/unreadable-terminal-keeps-old-status.md` does not cover this path because it addresses
   terminal handles whose `Unavailability::may_pass` is false rather than a direct-agent row with no retrying runtime.
5. The supervisor's launch-file layout depends on every launch getting a fresh generation number (`write_private_file`
   hard-links specs and fails with `EEXIST`, `create_launch_marker` uses `create_new`, and `sweep_launch_dir` only
   cleans `generation < *current`, leaving post-backup files behind). Worse than a one-time Restart error, startup
   recovery reads `<id>.<gen>.status` via `read_launch_sentinel` before checking terminal liveness and persists a failed
   verdict that can outrank a live running agent until the next Restart. Because Restart already holds the session's
   lifecycle claim and settles in-flight launches (`settle_outstanding_launches` / `settle_earlier_agent_hosts`) before
   calling `begin_relaunch_named`, passing the highest generation seen across all surviving `<id>.<gen>.*` files for
   that session (not just `.host`) as a floor takes about 20 lines, touches no files on disk, cannot disturb a starting
   launch, and lets the next startup's `sweep_launch_dir` clean up the older leftovers. Replacing monotonic integer
   generations with random UUIDs (Option C) breaks the ordering embedded in running `HostRole::Agent { generation }`
   tags (which outlive releases) and used throughout recovery.
6. All three members agreed that the two weak tests introduced in `#6182` (`assert_shows_unread_launch` exercising only
   Delete instead of Stop and Restart, and a refusal test that can pass without reaching its intended failure step)
   should be tightened alongside the Q2–Q5 fixes (`2026-12-24-tests-that-cannot-fail.md`), and that kept attachment
   folders (`R-FGZ0Q`) and unreachable failed-create attachments need no follow-up. On unlisted post-backup sessions
   (`R-QGMNC`), Members A and C noted that `review_feedback_queue/database-mismatch-advice-incomplete.md` already covers
   warning users before restoring, whereas surfacing rowless sessions in the app requires new protocol and UI work for
   sessions with no title, directory, or settings—a separate feature rather than a repair of what landed. Member B
   pointed out that startup already discovers surviving unlisted hosts (logging a warning for terminals and silently
   leaving verified direct agents running) and argued that extending the queued restore-guidance item to report those
   confirmed survivors in the app with instructions to identify and stop them gives users actionable confirmation
   without needing a dedicated stop button.

## Where the members differed

- **Q1:** Agreed from the start (all three chose Option B with confidence in round 1; no debate needed).
- **Q2:** In round 1, A chose Option B (do not make sessions unknown because `launch/` is unreadable; fall back to what
  can still be seen) while B and C chose Option C (keep failing closed host-wide while unreadable, add automatic
  recovery once readable, and add the direct-agent Restart working check). In round 2, A narrowed Option B so only
  sessions whose recorded agent answers and is still running stay working while ended or unanswered sessions stay
  unknown until automatic recovery catches up, and adopted the Restart working check. C moved from Option C to Option B
  after checking that Restart and Delete already fail closed via `launch_records_of` while `launch/` is unreadable,
  keeping reachable running sessions working and adding the Restart working check, while skipping a post-startup reload
  retry loop. B held confidently to Option C, arguing that an answering agent does not prove it is the newest (tests
  show earlier and newer terminals can coexist) and that automatic recovery fixes the lasting outage without guessing.
  Best argument against the majority recommendation: while `launch/` is unreadable, an answering earlier agent cannot
  completely rule out a concurrent replacement, and without automatic recovery (C's variant) sessions that do turn
  unknown still wait for a manual restart. Result: 2–1 tentative for Option B, with unanimous agreement on the
  direct-agent Restart working check (and A and B favoring automatic recovery while C skips a post-startup reload loop).
- **Q3:** Agreed from the start (all three chose Option B with confidence in round 1; no debate needed).
- **Q4:** In round 1, B and C chose Option B while A chose Option A (treating it as a rare double-event and expecting
  `unreadable-terminal-keeps-old-status.md` to cover it). After the chair confirmed C's finding that
  `later_direct_launch` discards an already-verified `RecordedHost` and forces `reloaded_launch_host` to probe the same
  socket twice—and B and C showed `unreadable-terminal-keeps-old-status.md` does not cover a direct-agent row left
  without a retrying runtime—A moved confidently to Option B in round 2. Result: unanimous confident decision for Option
  B.
- **Q5:** In round 1, B and C chose Option B while A chose Option A (believing a stale failure report could appear only
  after an agent ended and that another Restart would recover from a filename collision). In round 2, A moved
  confidently to Option B after confirming that startup recovery reads `<id>.<gen>.status` before checking whether a
  terminal agent is alive and can persist a failed verdict over a running agent, while C confirmed Restart already
  settles in-flight launches before allocating a new generation so computing a floor from `launch/` cannot disturb a
  starting launch. Result: unanimous confident decision for Option B.
- **Q6 (chair correction on script comparison):** In round 1, A chose Option B (confident: tighten the two weak `#6182`
  tests alongside Q2; leave unlisted agents to `database-mismatch-advice-incomplete.md`), B chose Option B (unsure:
  expand `database-mismatch-advice-incomplete.md` to warn before restoring and surface surviving unlisted agents in the
  app with a way to identify and stop them, plus strengthen the recovery tests), and C chose Option A (confident:
  tighten the tests opportunistically alongside Q1–Q5 with no separate follow-up). In round 2, C moved confidently to
  Option B adopting A's narrow scope so the two weak tests are explicitly tracked alongside Q2–Q5 while leaving unlisted
  agents to the queued pre-restore warning; B dropped the dedicated stop control while holding confidently to Option B
  with the broader scope of visibly surfacing surviving unlisted agents in the app with instructions to identify and
  stop them. Because all three selected Option B with confidence, the script reported unanimous confident agreement
  (`agreed, all confident`). The chair corrected Q6 to `tentative`: all three agree unanimously and confidently on
  tightening the two weak tests alongside the Q2–Q5 fixes, but they split 2–1 on unlisted post-backup sessions (A and C
  leave the pre-restore warning to the already-queued restore-guidance item without adding in-app surfacing, whereas B
  wants to expand that follow-up to visibly surface surviving unlisted agents in the app with instructions to identify
  and stop them).

## Members' answers

### Q1: A, first answer

#### As the user

I restored a backup, and an OMP session I had restarted since is still running. A notification says it was "started with
an older conversation reporter". I haven't updated anything, so I go looking for a version problem that doesn't exist.
The advice to use Restart or Replace with is right, so I'd get out of it. I'd still want the reason to be true,
especially just after a restore, when I'm reading everything closely.

#### Decision

Reword the notification so it is true in every case that triggers it: Farhelm can't verify this session's conversation
reports, so it no longer follows which conversation the session is in. The recovery advice stays as it is.

#### Why

The maintainer has already agreed that untrue messages get the smallest correction that makes them true, and that
Farhelm says so when it can't know the cause.

This needs no new case. The message appears whenever the saved proof for a launch is missing or names another version. A
restore is one way to get there. A failed write of that proof when the agent started is another, so the current text can
be wrong without any restore. Changing the two sentences fixes all of these at once. Detecting "this was a restore"
would add state for no benefit.

"With the current reporter" should go too, since it implies the old one was outdated.

#### What the user would still run into

- The message doesn't say that the restore caused it. Naming the cause would take an extra saved mark. A typical user
  wouldn't be bothered, because the advice is the same.
- Farhelm doesn't follow the conversation until Restart. This is necessary, because the proof was in the replaced
  database.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I restored a backup and found my OMP agent still working. Farhelm tells me it was started with an older conversation
reporter. I haven't upgraded anything. I'd wonder whether I restored the wrong files, and whether Restart will really
bring back the conversation I'm looking at.

#### Decision

Fix the notification. Say that Farhelm couldn't verify this session's conversation reporter and can no longer follow
conversation changes. Keep the advice specific to whether Farhelm has a conversation it can resume.

#### Why

The important distinction is between the conversation I'm in and the one Farhelm knows about. If those differ, Restart
can take me backwards. The explanation should help me understand that risk.

The same check rejects an older reporter and a launch whose verification data is missing. Wording that describes what
Farhelm couldn't verify works for both. There's no need to remember whether a restore happened just to explain this.
Keep the separate explanation for an installed reporter whose contents actually differ.

That follows the maintainer's decision to make incorrect messages truthful with the smallest correction.

#### What the user would still run into

Until Restart, Farhelm cannot safely follow the running agent's conversation changes. Restart may resume an older
conversation. Without a saved conversation, Replace with starts a new one. The missing evidence prevents Farhelm from
establishing which conversation belongs to this launch. The notification should make those consequences clear before the
user acts.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I followed Farhelm's own recovery advice and restored an older backup while an OMP session I had restarted since was
still running. A notice appears saying the session "was started with an older conversation reporter." I didn't upgrade
or downgrade Farhelm—I started that session minutes ago with this exact version. The Restart and Replace with buttons do
fix it, so I'm not stuck, but a false diagnosis makes me wonder if my installation or OMP extension is broken and erodes
trust right when I'm already recovering from a database problem.

#### Decision

Fix this in a small follow-up so the notice tells the truth: when Farhelm has no record proving which conversation
tracker an OMP session started with, say that Farhelm can't verify it rather than blaming an older version, while
keeping the same Restart and Replace with guidance.

#### Why

The maintainer already set the rule in `2026-12-24-messages-tell-the-truth.md`: fix untrue messages with the smallest
correction that makes them true, and don't guess when Farhelm doesn't know why. In `vendor/omp.rs`,
`row.omp_reporter_asset` is `None` both for restored-backup launches (`adopt_later_launch` clears it) and for
pre-provenance or unrecorded launches, while `Some(old_name)` identifies a genuinely older reporter. Splitting `None`
from `Some(old_name)` in `ReporterMismatch` and wording `None` as "Farhelm can't verify the conversation reporter this
OMP session was started with..." takes ~15 lines, needs no database migration, and makes the message accurate in every
case.

#### What the user would still run into

- Farhelm still stops following that OMP agent's conversation changes until Restart or Replace with. This is necessary
  because the restored backup lacks the launch proof required to trust OMP reports safely.
- The message won't specifically say "because you restored a backup." Avoiding that would require storing a separate
  restored-row flag in the database; few users would care once the message is honest and tells them how to recover.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

Farhelm's service on my server starts while the disk is misbehaving, or after a permissions mishap. Every session there
turns unknown, including ones that finished last week. I can't stop an agent or send a prompt. Even after I fix the disk
nothing changes, and nothing tells me to restart the service. I never restored a backup, so this makes no sense to me.
I'd expect sessions whose agents answer to keep working.

#### Decision

A failed look at the past-launches folder should no longer make any session unknown by itself. Farhelm goes by what it
can still see: agents that answer show their real status and work normally, and the rest show what was last recorded, as
before this plan.

#### Why

One failure should stay contained, which the maintainer has agreed to. This plan made a rare fault host-wide to guard
against something much rarer: a restored backup, a later Restart and an unreadable folder, all at the same start.

The narrower rule is also simpler than retrying. Terminal agents restarted after a backup can still be found, because
each one identifies itself when contacted. Today the code gives up before looking at that. Only directly integrated
agents depend on the folder alone.

Because running sessions keep their real status, Restart asks as usual, and nothing has to recover later. The change is
small: two early exits, one written rule, the release note and tests. A specific newer launch that can't be read should
still show as unknown.

#### What the user would still run into

- After a restore, with the folder also unreadable at that start, a restarted chat agent could show its old status, and
  Restart could stop it unasked. The chat should survive in most cases. Removing this would take a retry. It needs three
  unusual things at once, so a typical user won't meet it.
- While the folder stays unreadable, starting, restarting and deleting still fail. This is necessary, because Farhelm
  can't record or check launches.
- One unreadable newer chat agent can still be restarted unasked once it is readable. That is the existing rule for
  unknown agents, and it is rare.

#### Doubts

I read the code but didn't run it. If the folder fails for a moment more often than I assume, a short retry at startup
would be worth adding.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

Farhelm's service on my server starts during a disk or permissions problem. Every session there turns unknown, including
agents that are plainly still working. I can't stop them or send them anything. I fix the problem and nothing changes,
and nobody tells me to restart the service. Then Restart on a chat interrupts work without asking.

I'd expect the agents that answer to keep working, and the rest to come back once the problem is fixed.

#### Decision

Sessions whose agent answers and is still running keep working normally. The others show as unknown only while the
folder can't be read, and Farhelm looks again by itself. Restart asks before it stops a recovered agent that is working.

#### Why

B and C are right about the two sharp edges, and both should be fixed. Keeping everything closed still goes too far,
because for a running agent there is something better than a guess. Restart stops the old agent before it opens a new
launch, and refuses if it can't confirm the stop. So if the agent of the launch Farhelm has on record is still running,
no later Restart has replaced it.

That needs no reading of the folder. Farhelm already contacts the process named in the session's own record, and the
answer says whether the agent still runs. This holds for terminal and directly integrated agents, and it doesn't need
the forbidden search for chat agents.

Ended sessions have no such proof, so they should wait.

#### What the user would still run into

- Ended sessions, and any whose agent doesn't answer, stay unknown while the folder is unreadable. This is necessary,
  because only that folder can rule out a newer agent.
- Starting, restarting and deleting fail meanwhile. This is necessary, because Farhelm can't record or check launches.

#### Doubts

Looking again while the service is running is the hardest part, since it must not collide with what the user is doing.
If it has to come later, the other two parts are worth landing first.

#### What changed

I gave up letting every session fall back to its recorded status. The others are right that an ended session could hide
a newer agent, and a later Restart could then lose that agent's newer chat history. I also took over automatic recovery
and the Restart question. I kept the exemption for running agents, because their argument that a live agent might not be
the newest doesn't hold when its program is still running.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I open Farhelm and every session on one machine has lost its status. Even yesterday's finished sessions are stuck. I fix
the disk problem and come back, but nothing improves. I try Restart on a chat and discover that I've interrupted an
agent that was still working.

I'd expect Farhelm to notice that the machine is usable again and ask before interrupting work.

#### Decision

Keep sessions unknown while Farhelm cannot rule out a newer agent. Have it retry automatically, restore each session as
soon as it can establish its state, and apply the usual working-agent confirmation before Restart stops a recovered
agent.

#### Why

An incomplete directory listing can omit the newest launch of any session. Even finding a live agent from the backup
doesn't establish that it's the latest one. Guessing which sessions are safe would undo the protection this plan added.

The lasting outage and the unasked stop are separate problems. Closing the app doesn't necessarily restart the
supervisor. And Restart already reads the recovered chat before stopping it, so it has an opportunity to establish
whether work is underway. If it can't establish that safely, leave the agent alone and explain why.

I'd fix both edges without introducing a second inventory of launches or changing the confirmation rule for ordinary
idle sessions.

#### What the user would still run into

A continuing failure to read the whole folder can still block every session on that host. Without trustworthy evidence
of which launches exist, Farhelm can't safely choose one. Once the listing succeeds, an individual unreadable launch
should hold up only its own session.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

A disk problem makes every session on my server lose its status. I haven't restored anything, so I'd be surprised that
even sessions that finished last week are affected. I'd be much more bothered if fixing the disk didn't bring them back,
or trying Restart interrupted a working agent without asking.

#### Decision

Keep sessions unknown while Farhelm cannot establish which agent belongs to them. Retry automatically, explain the
temporary restriction, and apply the usual working-agent confirmation before Restart stops a recovered agent.

#### Why

An agent answering proves that it's alive. It doesn't prove that it's the latest agent for that session. A terminal from
an earlier run can still answer while its replacement is starting. For directly integrated agents, the missing records
can prevent discovery altogether.

The cost of guessing includes sending work to the wrong agent or interrupting work the user couldn't see. Preserving the
transcript doesn't preserve an interrupted turn.

Recovery should reconsider affected sessions once the folder becomes readable, leaving only individually unresolved
sessions blocked. Restart should establish working status before stopping a recovered chat agent, even if automatic
recovery hasn't caught up.

#### What the user would still run into

The whole host can remain affected while its launch records are inaccessible. Avoiding that safely would require another
reliable source of launch ordering and outstanding starts. That seems disproportionate for a failure inside Farhelm's
own storage that now clears automatically after repair.

#### Doubts

None.

#### What changed

A makes a compelling case against a lasting host-wide outage. I still reject using whichever agent answers because the
tests demonstrate that both the old and newer terminals can survive together. Automatic recovery addresses the outage
without guessing.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Suppose a permission mistake or temporary filesystem hiccup makes Farhelm's past-launches folder unreadable when the
host's background service starts. Suddenly every session on that host—even ones that ended last week—turns unknown,
blocking Stop, prompts, Restart, and Delete. Worse, after I fix the folder permissions, nothing recovers until I somehow
realize I have to manually restart the background service. And if I click Restart on an unknown chat session once its
agent is readable again, Farhelm interrupts a working agent without asking.

#### Decision

Keep failing closed while the past-launches folder is actually unreadable, but fix the two sharpest edges: let the
background service recover automatically once the folder is readable again without a manual restart, and have Restart
check whether a previously unknown directly integrated agent is actively working before stopping it, asking first when
it is.

#### Why

Leaving everything stuck until a manual service restart turns a transient or repaired folder error into an indefinite
outage, and stopping a working chat agent unasked contradicts the core goal of this work. Checking working status during
direct-agent Restart is small and clean—`read_host_run` already replays the live agent host's state before stopping
it—and also protects single-agent post-restore cases where the folder was fine. Allowing the supervisor to retry listing
`launch/` and re-evaluate `later_launch_unread` sessions avoids a manual daemon restart. Going further to Option B
(trusting `hosts/` alone to exempt terminal sessions while `launch/` is unreadable) cannot help directly integrated
agents (scanning agent sockets is forbidden by `R-1PMHJ`) and adds fragile partial-trust rules for a host whose broken
`launch/` folder already blocks creates, Restarts, and Deletes.

#### What the user would still run into

- While the past-launches folder remains unreadable, every session on that host still shows as unknown. For directly
  integrated agents this is necessary (Farhelm can't safely scan their sockets). For terminal agents whose sockets are
  readable, it is avoidable by trusting the socket scan alone during an unreadable-folder state, but that requires a
  broken internal state folder and self-heals as soon as permissions are fixed.

#### Doubts

Retrying full discovery after startup touches concurrency with active requests and `R-S1W5K`; if that turns out more
complex than expected, the Restart consent check should still land unconditionally.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

Farhelm's background service starts on my machine while the past-launches folder has a permission mistake or disk
hiccup. I never restored a backup, yet every single session on that host—including running agents and sessions that
ended last week—turns unknown and stops working. Even after I fix the folder, nothing recovers until I restart the
background service. And separately, if a chat agent from a newer Restart was briefly unreadable at startup, pressing
Restart once it becomes readable again interrupts a working agent without asking.

#### Decision

Narrow the blast radius and fix the Restart check: an unreadable past-launches folder at startup should no longer turn
every session on the host unknown—running agents Farhelm can still reach keep working normally—and whenever Restart
reads a previously unknown directly integrated agent before stopping it, Farhelm checks whether it is working and asks
first if it is.

#### Why

Member A's containment argument holds up even better after checking `launch_records_of`: both terminal Restart
(`settle_outstanding_launches`), direct-agent Restart (`settle_earlier_agent_hosts`), and Delete (`session_hosts`)
already list `launch/` and refuse while it is unreadable. Turning every session unknown at startup was therefore not
needed to prevent unasked stops while `launch/` is unreadable—it only broke viewing, prompting, and stopping healthy
running sessions across the whole host. Letting `HostRegistry::scan` continue matching terminal hosts by tag (including
newer launches) and letting confirmed direct-agent rows keep using their sockets keeps healthy sessions working without
needing a complex post-startup full-reload retry loop. Adding the working-agent check in `read_newest_settled_host`
(where `read_host_run` already replays the live agent state before stopping it) closes the unasked-stop bug both for a
single unreadable newer chat agent after a restore and if `launch/` later becomes readable again.

#### What the user would still run into

- While the past-launches folder remains unreadable, starting, restarting, and deleting sessions still fail. This is
  necessary because Farhelm cannot read or write launch records.
- If a user restores an older backup, has a restarted chat agent, _and_ the past-launches folder is unreadable at that
  exact start, that session shows its backup status until Restart (which now checks if it is working and carries the
  chat) or the next start. Avoiding this would require retrying `launch/` discovery after startup; it is small because
  it needs three rare conditions together.

#### Doubts

None.

#### What changed

Changed from Option C to Option B. Member A's argument against making a rare folder fault host-wide persuaded me once I
verified that Restart and Delete already fail closed via `launch_records_of` while `launch/` is unreadable. Keeping the
direct-agent Restart working check from Option C closes the remaining unasked-stop risk without a post-startup reload
retry loop.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

My laptop's battery dies seconds after I start or restart a session. When it comes back, that session can't be restarted
or deleted, now or ever. The error names an internal file and says to try again, which never helps. I know nothing
survived the power cut, so I'd expect Farhelm to know it too. I want to resume the session, or at least delete it.

#### Decision

A power loss should never lock a session. Farhelm saves these records safely before starting an agent, and after a
reboot it ignores records from before it. If a record is damaged without a reboot, Farhelm still refuses, but says why
and what to do.

#### Why

Refusing protects an agent that might still be running. After a reboot none can be, so the refusal protects nothing and
costs the user the session.

The waiting finding `power-loss-makes-session-undeletable.md` already describes this cause and this fix, for agents as
well as tabs. This should be added to that finding, not planned separately. Farhelm already detects reboots at startup.

The exact case in this question is rarer than it sounds. A record newer than the database normally needs a restored
backup as well. The ordinary case, a damaged record for the current launch, needs only the power loss, and that one is
worth fixing.

The wording from C belongs in the same change, for damage that a reboot doesn't explain.

#### What the user would still run into

- A record damaged by a disk fault, with no reboot since, still locks its session until a reboot. This is necessary,
  because only that record says which process may still be running.
- Saving the record safely adds a brief disk wait to each start. It should not be noticeable.

#### Doubts

Nobody has reproduced a damaged record from a real power loss. The missing safe write is confirmed in the code.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

My machine loses power just after I restart an agent. When it comes back, I know that agent can't still be running.
Farhelm won't let me restart or delete the session, even after another reboot. I wouldn't know which of its private
files I could safely remove.

#### Decision

Make launch records durable and provide automatic recovery when Farhelm can establish that the recorded launch cannot
still be running. Cover terminal agents, directly integrated agents and shell tabs together, and explain any remaining
refusal.

#### Why

A momentary failure shouldn't leave a session permanently unusable. Better wording alone would still leave me doing
surgery on Farhelm's files.

The writes already publish a complete file atomically without overwriting an existing one. What's missing is syncing the
file and directory to disk. Preserve that protection against overwriting when adding durability. The existing power-loss
finding covers agent records as well as tabs, so I'd handle them together.

Recovery needs independent evidence. In particular, a reboot since the **backup** doesn't prove that a newer launch
predates that reboot. The newer agent could have started afterwards. Farhelm needs evidence about the record itself, or
a subsequent observed reboot that rules out its survival.

#### What the user would still run into

A damaged record may still block operations until Farhelm can establish that nothing it describes could be running. That
can require a host reboot if the damage destroyed the information needed to check. Farhelm should explain that
distinction and offer a reliable way forward.

#### Doubts

Power loss wasn't reproduced. The missing disk syncs and the consequences of an unreadable record are clear enough to
justify the follow-up.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

My laptop's battery dies or the host loses power right after I start a session or restart an agent. When the machine
comes back up, that session is stuck as unknown. Stop, Restart, and Delete all refuse to touch it—Restart even tells me
to "try again," which never works. Rebooting again doesn't help either, even though nothing from before the power loss
can still be running. The only way out is to find and delete an internal Farhelm file by hand, and nothing tells me
that.

#### Decision

Plan a follow-up that fixes the root cause: write launch records durably so power loss cannot leave a damaged file
behind, automatically ignore or clear pre-reboot launch records after a reboot, and if a record from the current boot is
still unreadable, tell the user what is wrong and how to recover instead of saying "try again."

#### Why

Making users perform manual file surgery inside Farhelm's private state directory after an ordinary power loss violates
reliability at the root, and `review_feedback_queue/power-loss-makes-session-undeletable.md` already identifies the
exact same flaw across terminal, direct-agent, and tab launch records. All three write records via `write_private_file`
(`Tier::AtomicPublication`), which skips both file and directory `fsync`, even though `farhelm-common` already has
`write_durable_sync`. Pairing durable writes with boot-scoped launch records (for example storing the boot ID in the
record's filename or per-boot directory, not only inside the file, so even a zero-byte file is provably pre-reboot and
cannot be confused with a restored backup on the current boot) fixes both power-loss corruption and permanent
post-reboot lockups across all record types. Option C leaves the broken durability and post-reboot zombie sessions in
place.

#### What the user would still run into

- If a launch record from the _current_ boot is corrupted on disk (without a reboot), Farhelm still cannot safely guess
  whether its agent is running and must refuse Stop, Restart, and Delete until a reboot or manual removal, now with
  clear instructions. That is necessary because Farhelm cannot verify a live process from corrupted same-boot metadata.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I restored a backup, and a chat agent I had restarted since is still working. Its process answers Farhelm once and then
not a moment later, so the list says it ended. I'd believe that. I'd probably press Restart, which keeps the chat but
cuts off what the agent was doing. I'd be annoyed, but I can hardly picture this happening to me.

#### Decision

Leave it. The session may show its old status until Farhelm's service on that host next starts, and Restart still brings
the chat along.

#### Why

This needs a restored backup and then a failure in the short gap between two identical checks at one start. Each
affected session goes through that gap once per restore. The loss is at most an interrupted turn, because Restart reads
the newer chat before ending the agent.

A fix isn't large, but it would add another path to startup code that this plan already made considerably more
intricate, along with its own tests.

The general problem, a session that can't be read but keeps its old status, is already waiting in the review queue as
`unreadable-terminal-keeps-old-status.md`. It can happen without any restore. If that gets fixed, a chat session whose
agent was never reached should be covered by the same rule. That is a better place for it than a special case here.

#### What the user would still run into

- A working agent can show as ended, and Restart then stops it without asking. Nothing fundamental requires this.
  Removing it would take marking the session unknown when the second check fails. A typical user wouldn't run into it,
  because it takes a restore and a momentary failure together.

#### Doubts

If the second check failed regularly, for example on a heavily loaded machine, this would be worth fixing by itself. I
found no sign of that.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I restored a backup, and a chat agent I had restarted since is still working. The list says it ended. I'd believe that,
and perhaps start another agent on the same files or press Restart and cut it off. I'd rather see that Farhelm doesn't
know yet, and have it correct itself.

#### Decision

Once Farhelm has found the newer agent, it stays with it. It drops the backup's old status, shows unknown until the
agent's real status is known, and keeps trying to connect without a restart of the service.

#### Why

The second check does nothing useful. Farhelm has already confirmed that this is the right agent, then forgets the
answer and asks again. Passing the first answer along removes a step and closes the gap. The normal connection then
starts, and it already retries by itself.

One more piece is needed. While that connection is being made, the app would keep showing the backup's "ended", because
it normally keeps the last status during a short interruption. Here that status belongs to a different run, so the
unknown has to replace it. Farhelm already has a way to say that.

The situation is rare and the harm is small, but this is the exact promise the plan made, and the fix makes the code
simpler.

#### What the user would still run into

- If the agent stops answering, its session shows as unknown until it answers again. This is necessary, because nobody
  can tell what a silent agent is doing.

#### Doubts

None.

#### What changed

I had assumed that a fix would add another path to intricate startup code. Member C's point about the double check is
correct: I confirmed that the first answer is thrown away and the same process is asked again. With a fix that removes a
step, being rare is no longer a good reason to leave it.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

After restoring a backup I see a chat marked ended. I assume the agent finished, so I might start another agent on the
same files. Finding out later that the first one was still working would make me distrust the session list.

I'd rather see that Farhelm doesn't know yet.

#### Decision

Once Farhelm finds a newer agent, discard the older status. Show unknown until it establishes the newer agent's status,
and retry the connection without requiring a supervisor restart.

#### Why

An answer from the newer agent establishes that the backup describes a different run. Losing contact a moment later
doesn't make the old answer useful again.

The app ordinarily retains its last definite status during a temporary disconnect. That's helpful when the status
describes the same run. Here the supervisor advances the launch number before a second lookup, and a failed lookup can
leave it reporting an ordinary unknown. The app then keeps the obsolete status.

Farhelm already distinguishes an unknown that should replace the cached answer. Use that distinction throughout
recovery, including across the second startup load. Test with an ended status already cached and an agent that answers
only the first check.

This is a narrow correction to the very behavior the plan promised. It also complements the Restart safeguard in Q2.

#### What the user would still run into

The chat can remain unavailable and its status unknown while the agent won't answer. Farhelm can't establish whether the
agent is working from an earlier launch's status. Once contact returns, the session should recover normally.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I restore a backup, see a chat marked ended and start another agent on the same files. The first agent is actually still
working. I'd want Farhelm to tell me that it has lost contact and reconnect when it can.

#### Decision

Use the newer agent Farhelm already identified to start reconnecting. Discard the older status immediately and show
unknown until the newer agent's status is established.

#### Why

The first successful check establishes that the previous status belongs to a different run. Keeping it is misleading
even if the next connection failure lasts only briefly.

Discovery already returns the verified host's address. Passing that through to the normal reconnection machinery avoids
the second discovery check. The runtime must still verify whom it reaches when connecting. While it does that, the app
should discard any status from the previous run.

This also avoids a separate recovery mechanism for the narrow timing window.

#### What the user would still run into

An agent that stops answering can remain unavailable, with unknown status, until contact returns. Farhelm can't
establish its current activity without an answer.

#### Doubts

None.

#### What changed

C identified the redundant lookup, which makes the fix more attractive. I checked A's proposed existing coverage.
`unreadable-terminal-keeps-old-status.md` concerns terminals whose failure cannot clear, whereas this chat can be
perfectly reachable again with nothing attempting to reconnect. Fixing the queued issue as proposed wouldn't fix this
one.

The first lookup retains an address, not an open connection, so removing the duplicate check alone wouldn't settle the
status question.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I restore an older backup while a chat session from a newer Restart is still running. At startup, Farhelm briefly
reaches that newer agent, which then hiccups a moment later. Instead of showing the session as unknown or reconnecting
to it, Farhelm records the newer launch internally and leaves the session list showing "ended" from before the restore
until the next time the host's background service restarts. Seeing "ended" on a live session misleads me about what is
running.

#### Decision

Fix this in a small follow-up so Farhelm keeps the running chat agent it already found during startup instead of
discarding it and checking a second time, starts retrying its connection automatically if it stops answering, and shows
the session as unknown rather than ended until the connection settles.

#### Why

Checking the code reveals this isn't an unavoidable race—it's a self-inflicted double probe. In
`direct_agents::later_direct_launch`, `find_recorded_launch_host` connects to the agent host, verifies its tag, and
returns `Matched(host)`, which the function discards (`Matched(_) => LaterLaunch::Found(generation)`). After `move_row`
updates the database, `reload_sessions_with_hosts` calls `reloaded_launch_host`, probing the exact same socket a second
time. If that second probe fails, no runtime is started (so it never retries) and `unknown_authoritative` is false, so
`session_cache` keeps the pre-restore `Exited` status until the next supervisor start. Passing the already-verified
`RecordedHost` straight through to confirmation and `start_reloaded_runtime` (matching how `host_handover::later_launch`
already keeps the adopted terminal host) eliminates the redundant probe in ~20 lines, starts an actively retrying
runtime, and marking the status authoritative until the runtime first catches up prevents a stale "ended" display.

#### What the user would still run into

- If the agent host stops responding right after startup discovery, the session still shows as unknown until the host
  answers again. This is necessary because Farhelm cannot report live status for an unresponsive agent, and unlike
  before it recovers automatically without a service restart.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

After restoring a backup, a chat session from a newer Restart briefly answers Farhelm at startup and then hiccups
moments later. Farhelm records the newer launch internally, yet the session list keeps showing "ended" from before the
restore until the host's background service restarts. Seeing "ended" on a live session invites me to start another agent
in the same folder or Restart it thinking nothing is running.

#### Decision

Fix this in a small follow-up so Farhelm keeps the verified chat agent it already found during startup instead of
discarding it and checking a second time, starts retrying its connection automatically if it briefly stops answering,
and marks the session as unknown rather than ended until the connection settles.

#### Why

Member A worries this adds complexity to startup and expects `unreadable-terminal-keeps-old-status.md` to cover it.
Checking both facts reverses that conclusion. First, the fix _simplifies_ startup: `direct_agents::later_direct_launch`
currently calls `find_recorded_launch_host`, receives a verified `RecordedHost`, throws it away, and forces
`reloaded_launch_host` to probe the exact same socket a second time. Passing `RecordedHost` straight through (as
`host_handover::later_launch` already does for terminal hosts) removes a redundant IPC round-trip and immediately starts
a retrying `DirectAgentHandle` runtime. Second, `unreadable-terminal-keeps-old-status.md` only covers terminal handles
whose `Unavailability::may_pass` is false; it does not cover a direct-agent row left with `direct == None` and no
retrying runtime. Marking the moved row's status authoritatively unknown until that runtime first catches up guarantees
the old "ended" status is never kept.

#### What the user would still run into

- If the chat agent stops responding right after startup discovery, the session shows as unknown until the agent answers
  again. This is necessary because Farhelm cannot know an unresponsive agent's live state, and the session now recovers
  automatically when it answers.

#### Doubts

None.

#### What changed

Held Option B. Member A's two objections—extra startup complexity and overlap with
`unreadable-terminal-keeps-old-status.md`—don't hold against the code: reusing the already-verified `RecordedHost`
removes a duplicate probe rather than adding complexity, and the queued terminal-status item wouldn't fix a direct agent
left without a runtime.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I restored a backup. A session I had restarted since then had failed to start, and I press Restart again. It fails with
an error about writing a launch file. I press it again and it works. Or it works the first time, and when the agent
later ends, Farhelm wrongly says that it failed to start. I'd be puzzled for a moment and carry on.

#### Decision

Leave it. At worst one Restart fails with a visible error and the next one works, or one ending is described wrongly.

#### Why

It needs a restored backup and also a launch after that backup that went wrong in a way that leaves files behind. The
consequences are small. A failed Restart still uses up its number, so the next attempt gets a fresh one, and the saved
conversation is put back. A wrong "failed to start" can appear only once the agent has ended, never while it is running.

This plan already removed the more likely collision, with files of a newer agent that is still running or has simply
ended.

Skipping numbers already used on disk (B) is the right fix if this ever shows up. It isn't quite trivial, because it
must not disturb a launch that is still starting. Random identifiers (C) would be a large change: Farhelm relies on the
order of these numbers to tell which launch is newer, and that is how it finds restarted agents after a restore.

#### What the user would still run into

- One failed Restart, or one wrong ending, after a restore. Nothing fundamental requires it; removing it would take
  option B. A typical user wouldn't meet it, since it takes a restore plus a launch that failed after the backup, and a
  second press recovers.

#### Doubts

It was found by reading and never reproduced, by the reviewer or by me.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I restored a backup. A session I had restarted after that backup had failed to start. I press Restart, and either it
fails with an error about an internal file, or it works. If it works, things can still go wrong later: after the next
start of Farhelm's service, the session says that it failed to start, although the agent is working in front of me. I'd
have no idea why, and I might delete or restart it.

#### Decision

A new launch always gets a number higher than any that the session's leftover files use. The session's current run and
status don't change until the user starts a new launch.

#### Why

Farhelm's launch files rely on no number ever being used twice, and a restored backup breaks that. A leftover failure
report then counts as the new launch's own.

This is worse than I said before. While the service runs, Farhelm reads such a report only once a terminal agent has
ended. When the service starts, it reads the report before considering that the agent is alive, and saves the session as
failed. That verdict outranks a live agent and stays until the next Restart.

The fix is small. Restart already lists this folder, so it can take the highest number it finds, counting every kind of
launch file. Random identifiers would lose the order that Farhelm uses to find the newest agent.

#### What the user would still run into

None. If the folder can't be read, Restart is refused already, as in Q2.

#### Doubts

I followed this in the code and didn't reproduce it.

#### What changed

I had said that a wrong "failed to start" can never appear while the agent is running. That was wrong. Members B and C
pointed to the leftover failure report, and checking when it is read showed me the case above. A working agent recorded
as failed isn't a small consequence, and the fix is simple.

Option: B Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

After recovering from a crash and restoring a backup, I press Restart. It fails, or the new agent appears to have failed
for a reason that belonged to the previous attempt. I'd have little chance of working out whether it's safe to try
again.

#### Decision

Give each new launch a number beyond those already used by that session's surviving launch files. Keep the session's
actual current run and its status unchanged until a new launch is requested.

#### Why

A crash and a restore can be part of the same recovery. More importantly, the existing design already depends on a new
launch getting filenames that have never been used.

Startup keeps files newer than the database's launch number. The newer-agent search considers host records, but a failed
launch can leave a command file or failure report without a surviving host record. Restart currently takes the next
database number. The code even has a test demonstrating that an occupied command filename makes Restart fail.

Use the highest surviving number as a floor when allocating the next one, including files other than host records. Don't
advance the current session to a dead launch merely because its files exist. The existing ordering also helps Farhelm
find the newest surviving agent, so switching to random identifiers would still require a way to establish that order.

#### What the user would still run into

If Farhelm can't read the launch directory, it may have to defer Restart as in Q2. Otherwise skipping numbers has no
user-visible cost.

#### Doubts

The complete restore scenario wasn't reproduced, but the conflicting filename and the paths that preserve it are
identifiable.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I restore a backup after a crash and press Restart. It fails because of something left behind by an earlier attempt, or
it succeeds and Farhelm later reports the earlier failure against my new agent. I'd have trouble deciding whether the
agent actually started and whether to try again.

#### Decision

Give every new launch a number beyond those already used by that session's surviving launch files. Leave the current
agent and its status alone when determining the next number.

#### Why

Restart already lists the launch folder to account for processes that might still be running. That listing can also
establish the highest number used by any of the session's launch files, including a command or failure report whose host
record is gone.

The change keeps the existing ordering that recovery depends on. It doesn't require changing running agents, replacing
their identifiers or deleting files whose ownership is uncertain.

The failure report deserves particular attention. During ordinary observation Farhelm waits for the terminal to end
before reading it, but startup recovery can apply a saved failure report to a running launch too.

#### What the user would still run into

None beyond the inability to establish launch history while the folder is unreadable, covered by Q2.

#### Doubts

None.

#### What changed

A's point that another Restart normally recovers from a filename collision reduces the severity of that particular
failure. I checked the separate claim that a stale failure report can only affect an ended agent. Startup recovery lacks
that restriction. That strengthens the case for preventing reuse, even though nobody has reproduced the whole sequence.

Option: B Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

I restored an older backup after a database mismatch. One of my sessions had a Restart since that backup that crashed or
failed to start, leaving files behind on disk. Now I click Restart on that session. Because Farhelm reuses the same
launch number as the crashed run, Restart either fails mysteriously on an already-existing internal file, or launches my
session and then wrongly marks it as failed using the old crash's error file.

#### Decision

Fix this in a small follow-up by advancing a session's next launch number past any launch numbers already present in its
launch files on disk whenever Restart opens a new launch, so leftover files from a crashed post-backup run can never
collide with a new one.

#### Why

The supervisor's launch-file design explicitly depends on every launch using a path no earlier launch has used
(`write_private_file` hard-links specs and fails with `EEXIST`; `create_launch_marker` uses `create_new`;
`read_launch_sentinel` reads `<id>.<gen>.status` and will misclassify a reused generation as `Error`; and
`sweep_launch_dir` only sweeps `generation < *current`, leaving post-backup files intact). Option B is tiny (~20 lines):
Restart already lists `<state_dir>/launch/` during settlement, so computing the highest generation across all
`<id>.<gen>.*` files on disk (not just `.host`) and opening `max(row.generation, max_on_disk) + 1` in
`begin_relaunch_named` restores the invariant with zero schema or protocol changes, and lets the next startup's
`sweep_launch_dir` clean up the older leftovers automatically. Option C (non-sequential UUIDs) is a bad fit: monotonic
integer generations are embedded in running host tags (`HostRole::Agent { generation: i64 }`, which outlive releases)
and drive newest-first selection and superseded-launch cleanup throughout the supervisor.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: C, final answer

#### As the user

After recovering from a crash and restoring an older backup, I press Restart on a session whose post-backup Restart had
failed. Farhelm reuses that failed run's launch number, so Restart either fails mysteriously on an already-existing
internal file or starts my agent and later misreports it as having failed to start using the old crash's error.

#### Decision

Fix this in a small follow-up by advancing a session's next launch number past any launch numbers already present in its
launch files on disk whenever Restart opens a new launch, without changing the session's current run.

#### Why

Member A argues this is rare and low-impact, and notes that skipping numbers must not disturb a launch that is still
starting. In the code, Restart already holds the session's lifecycle claim and calls `settle_outstanding_launches` /
`settle_earlier_agent_hosts`—which refuse if any launch is still starting—before calling `begin_relaunch_named`. Passing
the highest generation across all surviving `<id>.<gen>.*` files for that session (not just `.host`) as a floor to
`begin_relaunch_named` touches no files on disk, cannot disturb a starting launch, takes ~20 lines, and restores the
generation-uniqueness invariant that `write_private_file` (hard-link `EEXIST`), `create_launch_marker` (`create_new`),
and `read_launch_sentinel` (`<id>.<gen>.status`, which reload checks before terminal liveness) all rely on. Once the
higher generation is claimed, the next startup's `sweep_launch_dir` cleans up the older leftovers automatically.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Held Option B. Member A's concern about disturbing a starting launch doesn't apply because Restart already settles
in-flight launches before allocating a new generation, and computing a floor from `launch/` does not modify any existing
files.

Option: B Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I followed Farhelm's advice and restored a backup. My newer attachments are still there, and restarted agents show up
correctly. What would still bother me is that sessions I created after the backup are missing from the list while their
agents keep running, and the message that sent me to the backup didn't mention it. The rest of what's left I would never
see.

#### Decision

One small follow-up: repair the two tests that the report says check less than they claim. The missing warning about
unlisted agents matters more to users, but it is already in the review queue and needs no second entry.

#### Why

The plan's main promise is that nothing acts on an agent Farhelm can't read as if it had ended. For terminal sessions,
the shared check in that test tries only Delete, not Stop or Restart. A later change could break either one unnoticed,
and the harm would be a working agent stopped. The maintainer has already agreed to repair tests that have an obvious
fix and protect something that matters. The follow-up for Q2 changes the same code, so this belongs with it.

The warning is covered by `database-mismatch-advice-incomplete.md`. I'd give it priority in triage, because Farhelm
itself sends people to the backup.

I'd leave the rest: attachments of a failed create that can't be reached from the app, the two untested restart
failures, and cleanup of kept attachment folders.

#### What the user would still run into

- Agents of sessions missing from the backup keep running unseen, and the alert doesn't say so. Showing them would take
  a way to list sessions the database has lost; the queued item covers the wording. It takes a restore to get there, so
  a typical user won't.
- Kept attachment folders take up space until removed by hand. That is better than losing them.

#### Doubts

I confirmed the first weak test in the code. I'm relying on the report for the second, which it doesn't name.

Option: B Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I followed Farhelm's advice and restored a backup. Restarted agents show up and my attachments are safe. Sessions I
created after the backup are missing, and their agents may still be changing files or costing money. I'd want to be told
that before I restore. The rest of what's left I would never notice.

#### Decision

Nothing new needs planning by itself. The follow-ups for Q2, Q4 and Q5 should also repair the two tests that check less
than they claim, and the missing warning stays with the finding that is already queued.

#### Why

All three of us want the tests repaired, and differ only in what to call it. I still choose B because the repair has to
be written down somewhere. The shared check for an agent Farhelm can't read tries only Delete, while the promise also
covers Stop and Restart. Q2 changes exactly that behavior.

Member B is right that agents running unseen are the most serious thing left for a user.
`database-mismatch-advice-incomplete.md` already asks for the warning, and I'd put it high in triage. Showing those
agents in the app and offering to stop them is a new feature. The maintainer's rule leaves such agents alone and
unlisted, and this plan put them out of scope. Whether to build it should be decided when that finding is triaged. It
isn't a repair of what landed.

#### What the user would still run into

- Agents of sessions missing from the backup run unseen, and the alert doesn't say so yet. Removing this takes the
  queued wording, and a new list in the app to go further. A typical user won't meet it, because it takes a restore.
- Kept attachment folders use space until someone removes them. A cleanup screen would remove this limit, but keeping
  them is safer than losing files.

#### Doubts

If the queued warning were turned down in triage, I'd want this question reopened, because Farhelm itself sends people
to the backup.

#### What changed

My choice stayed the same, but I narrowed it. Member C is right that the tests don't need separate work, so they go with
the other follow-ups. Member B's case for showing the unlisted agents is a good one, but it belongs in the triage of the
queued finding.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I follow Farhelm's advice to restore yesterday's backup. Yesterday's sessions return, and one even reconnects to its
current agent. I could easily conclude that today's missing sessions have stopped. In fact, an agent I started this
morning could still be editing my files or spending money.

I'd want to know that before restoring, and I'd want Farhelm to tell me if it actually finds one afterwards.

#### Decision

Follow up on the existing database-mismatch advice finding. Warn before restoring that newer sessions can disappear
while their agents keep running, and surface surviving unlisted agents in the app with a way to identify and safely stop
them.

#### Why

The maintainer already decided to leave those agents running. That protects work. It doesn't require keeping their
existence secret.

The current restore instructions cover database files and journals but omit the running agents. Startup can recognize
surviving hosts from their launch records. For terminal sessions it logs a warning, while a verified directly integrated
host can be left running without even that warning. Neither reaches the ordinary user.

I'd reuse that discovery for a recovery notice, distinguishing confirmed survivors from uncertain ones. I wouldn't
reconstruct missing sessions from guesses or automatically remove their attachments. I'd also strengthen the existing
recovery tests alongside Q2–Q5, particularly the checks for unasked stops and failed restarts.

#### What the user would still run into

A backup cannot supply session details recorded only afterwards. Full recovery may require a newer backup. Kept
attachment folders can also occupy space until manually removed. A cleanup interface could address that, but this
requires a restore that leaves sessions unlisted, and retaining the files is the safer default.

#### Doubts

A simple warning is clearly worthwhile. Whether a dedicated stop control justifies its complexity over precise recovery
instructions is a closer call.

Option: B Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

I restore yesterday's backup and find that yesterday's sessions are back. Today's new sessions have disappeared. I could
easily assume their agents stopped, even while one continues editing files or spending money. I'd want a warning before
restoring and a way to find out what's still running afterwards.

#### Decision

Expand the existing restore-guidance follow-up to cover surviving unlisted agents after restoration, including directly
integrated agents. Give users a visible warning and practical instructions for identifying and stopping them safely.
Strengthen the two weak tests alongside the recovery fixes.

#### Why

The existing queue item explicitly asks for wording in the backup advice. That helps before restoring, but it cannot
tell users what actually survived.

Farhelm already identifies some surviving agents that have no corresponding session in the database. It logs a warning
for terminals but silently leaves verified directly integrated agents running. Reporting what it already discovers would
make the warning useful without rebuilding missing sessions or automatically ending anything.

The tests should exercise Stop and Restart as well as Delete, and establish that the intended refusal was actually
reached. Those repairs belong with the related fixes.

#### What the user would still run into

Recovering complete session details may require a newer backup. Stopping an unlisted agent may still require manual
intervention, and retained attachments consume space. Dedicated recovery and cleanup controls could remove those
inconveniences, but they would serve users who restored an older database while newer sessions or files survived.

#### Doubts

None.

#### What changed

A and C persuaded me that a dedicated stop control isn't justified yet. I still favor explicit follow-up beyond the
queued wording because the existing proposal leaves users without confirmation of which agents survived. Extend that
item instead of opening a duplicate.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

With Q1–Q5 addressed, following Farhelm's backup-restore advice keeps my attachments, finds agents restarted since the
backup, protects working agents from unasked Restarts, survives power-loss corruption, and avoids launch collisions. The
remaining gaps are things I was already warned or wouldn't hit in normal use: sessions _created_ after the backup stay
unlisted, kept attachment folders aren't auto-cleaned, and the database-mismatch alert still needs better guidance
(already queued separately).

#### Decision

Nothing else needs a separate follow-up beyond Q1–Q5.

#### Why

Inspecting all three landed commits (`3a3d25296`, `ce34ed330`, `9019ddee2`) shows clean, well-bounded changes with
accurate specs and changelog entries. Every real user-facing rough edge introduced or exposed by
`restored-backup-keeps-newer-work` is already covered by Q1–Q5. Of the other items in the report: unlisted post-backup
sessions (`R-QGMNC`) and manual cleanup of kept attachment folders (`R-FGZ0Q`) are settled, out-of-scope limits; the
incomplete database-mismatch dialog is already tracked in
`review_feedback_queue/database-mismatch-advice-incomplete.md`; stray attachments on a crashed failed create cannot be
triggered through the app UI; and the two slightly narrow tests from `#6182` (`assert_shows_unread_launch` checking only
Delete, and a refusal test not asserting its exact error path) can simply be tightened when the Q1–Q5 follow-ups edit
those same test files rather than spawning separate work.

#### What the user would still run into

- Sessions created entirely after the backup stay unlisted while their agents keep running, and kept attachment folders
  stay on disk until removed manually or the newer database returns; both are deliberate, accepted limits, though the
  mismatch dialog doesn't yet warn about them (avoidable, small here because `database-mismatch-advice-incomplete.md` is
  already queued to fix that wording).
- Two new tests in `#6182` guard slightly less than their comments claim until tightened during the Q1–Q5 follow-ups
  (avoidable, small: no current user impact).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

With Q1–Q5 fixed, following Farhelm's restore advice protects my attachments, finds restarted agents, asks before
interrupting working ones, survives power loss, and avoids launch collisions. I still wouldn't see sessions created
entirely after the backup (their agents keep running unseen), and I'd want the restore prompt to warn me about that
beforehand. I never see automated tests directly, but I rely on them to keep future updates from breaking these
protections.

#### Decision

One small follow-up beyond Q1–Q5: tighten the two weak tests introduced in this plan (`#6182`) alongside the Q2–Q5 fixes
so they actually verify Stop and Restart refusals and confirm the tested failure step is reached. Leave the pre-restore
warning about unlisted running agents to the existing queued item (`database-mismatch-advice-incomplete.md`), and do not
build a new UI to list and stop unlisted sessions.

#### Why

Member A is right that leaving the two weak `#6182` tests as an unrecorded aside under Option A would let them slip,
whereas the maintainer's ruling in `2026-12-24-tests-that-cannot-fail.md` explicitly repairs straightforward test gaps
guarding real safety behavior (`assert_shows_unread_launch` currently checks only Delete, not Stop or Restart, and a
second test can pass without reaching its target step). Bundling those repairs with Q2–Q5 is tiny. By contrast, Member
B's proposal to surface and stop unlisted post-backup sessions in the app requires a new protocol and UI surface for
rowless sessions that have no title, directory, or settings—disproportionate complexity for a rare state already
accepted in `R-QGMNC` once `database-mismatch-advice-incomplete.md` warns users before they restore.

#### What the user would still run into

- Sessions created entirely after the backup stay unlisted while their agents keep running, and kept attachment folders
  stay until removed manually or a newer database returns. Warning users beforehand is already queued in
  `database-mismatch-advice-incomplete.md`; building UI controls to manage rowless sessions would add substantial
  complexity for a rare recovery path (small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B, adopting Member A's focused scope. I already thought the two weak `#6182` tests
should be tightened alongside Q2–Q5, and Option B ensures that work is actually tracked instead of dropped. I did not
adopt Member B's UI for unlisted agents because it adds disproportionate complexity for an already-accepted gap better
handled by the queued pre-restore warning.

Option: B Confidence: confident Limits: small
