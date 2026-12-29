# Should a second supervisor restart after a backup restore still require Delete and Replace confirmation?

- Outcome: tentative
- Reserved: yes, skips mandatory post-restore Delete and Replace confirmation and can stop a running agent
- Asked by: triage of trailing-second-cold-supervisor-start-restored.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Suppose someone restores an older backup of the host supervisor's database while a built-in chat session (with no extra
terminal tabs) that was restarted after the backup is still running. On its first start after the restore, the
supervisor picks up the newer live launch and records it in its database, while holding an in-memory mark meaning "still
waiting for this restored chat's first status" so that Delete and Replace still ask for confirmation even when "Skip
session confirmations" is turned on.

If that agent is temporarily slow to answer and the host's supervisor restarts a second time before that first status
arrives, the in-memory mark is gone. The supervisor then reports the session as ordinarily waiting for status. With
"Skip session confirmations" turned on, clicking Delete (single or bulk) or Replace runs immediately without asking and
kills the live chat agent.

The choices were:

- save the "waiting for first post-restore status" mark in the supervisor's database across restarts until the agent
  reports status or is confirmed gone;
- accept a second supervisor restart before first status in Farhelm's written rules, treating the session as ordinarily
  waiting for status like any other restart;
- do nothing.

## As the user

I restored an older backup of a host's supervisor database while a chat restarted after that backup was still running.
That agent has not answered yet, the host's supervisor restarts a second time during recovery, I have confirmations
turned off, and I click Delete or Replace on the unknown-status session before the agent reports back. The session is
deleted without the extra post-restore confirmation.

## Decision

Recommended: accept a second supervisor restart before first status in Farhelm's written rules. If the host's supervisor
restarts again before a restored post-backup chat reports its first status, the session reverts to ordinarily waiting
for status until the agent reports status or is confirmed gone, as after any other restart.

What remains: if all five conditions coincide—a restored supervisor database backup, a chat restarted since that backup,
an agent slow to answer across a second supervisor restart, confirmations turned off, and a Delete or Replace clicked
while the session shows unknown status—Delete or Replace runs without asking. This limit is avoidable by persisting the
mark in the supervisor's database, and the majority judged it small because a typical user would not plausibly hit this
combination (and whenever the session list still shows the backup's stale ended state, the host already refuses to kill
a live agent).

Persisting the mark in the database was turned down by the majority because changing the supervisor's saved database
format and clearing that flag on every status path is disproportionate for a vanishingly rare coincidence when the user
has already turned confirmations off.

## Why

With "Skip session confirmations" turned on, Delete already skips confirmation even when an agent is plainly working, so
what is lost here is an extra warning about unreliable status rather than normal protection. In addition, when the
desktop app still holds the backup's stale `Exited` state, the supervisor's `DeleteGuard::NothingAlive`
(`only_if_agent_ended`) check already refuses to kill a live agent.

This also matches existing product rules: `CONTRACT/session-status-row.md` (`R-A2A3P`) already specifies that even a
permanently refused session counts as merely waiting for its status after a supervisor restart rather than persisting a
refusal flag in SQLite. Fixing this edge case requires a permanent SQLite schema migration on the supervisor's
`sessions` table to persist `awaiting_first_state` and clear it reliably on every status or exit path (roughly 120 to
180 lines), compared with a ~10-line specification clarification.

## Where the members differed

In Round 1, A and C chose Option B confidently while B chose Option A confidently. After the debate—which verified the
`R-A2A3P` rule for refused sessions across restarts and the `DeleteGuard::NothingAlive` protection on stale `Exited`
rows—A and C held Option B confidently, while B lowered its confidence to unsure but stayed on Option A. B's best
argument against Option B is that repeated supervisor restarts during backup recovery are correlated rather than
independent accidents, and unlike a refused session (which a restarted supervisor can reassess from scratch), saving the
newer launch in the database removes the evidence that the backup described an older run.

## Members' answers

### A, first answer

#### As the user

I restored an old backup of Farhelm's database on a host. A chat that was restarted after that backup is slow to
respond, Farhelm on the host restarts a second time before it answers, and I delete that chat with confirmations turned
off. I can't picture this happening to me. If it did, I asked to delete the session and it was deleted.

#### Decision

Accept it and write it down: if the host's Farhelm restarts again before the restored chat reports its status, the chat
counts as simply waiting for its status, as after any restart.

#### Why

It needs a restored backup, a slow agent, a second restart, confirmations turned off, and a delete in the remaining gap.
The harm is also smaller than it sounds. With confirmations off, Delete doesn't ask even when an agent is plainly
working. What is lost is an extra warning that the status is unreliable, and the user did ask for the delete.

The rules already accept nearly the same thing: when Farhelm has given up on reading an agent and then restarts, that
session counts as merely waiting until Farhelm gives up on it again.

The fix would change the database format and add a saved flag that has to be cleared correctly in every case. That is
lasting complexity for something nobody is likely to meet.

#### What the user would still run into

Delete or Replace goes ahead without a question in that one situation. This is avoidable by saving the flag, which takes
a database change. A typical user would never encounter it.

#### Doubts

None that would change the answer. If another change to that part of the database were being made anyway, adding this
would be cheaper.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I restored an old backup on a host, and I'm sorting through my chats with confirmations turned off. One chat restarted
after that backup hasn't answered yet, and Farhelm on that host restarts again. I delete the chat and it goes without a
question. I asked for the delete and turned questions off, so I'd be surprised only if I had been counting on that
warning.

#### Decision

Accept it and write it down: after another restart, a restored chat that hasn't reported its status counts as simply
waiting for its status, like any other chat after a restart.

#### Why

This needs a restored backup, a chat restarted since that backup, an agent slow to answer, a second restart before it
does, confirmations turned off, and a delete in that gap.

The harm is limited too. With confirmations off, Delete doesn't ask even when the agent is plainly working. The user
loses an extra warning, not their usual protection. If the list still shows the chat as ended, Farhelm refuses to delete
a live agent.

The rules already treat a chat that Farhelm has given up on reading the same way after a restart. Saving a flag for this
case alone would make two similar situations differ, at the cost of a database change and a flag that must be cleared
correctly every time.

#### What the user would still run into

In that one situation, Delete or Replace goes ahead without the extra question. This is avoidable by saving the flag. A
typical user wouldn't meet it.

#### Doubts

B is right that repeated restarts are more likely while someone is recovering from a problem. If agents often took
minutes to answer after a restore, I'd reconsider.

#### What changed

Nothing. B's best argument is that restoring a backup and restarting several times go together. That makes one of the
coincidences likelier, but the agent must still be silent across both restarts, with confirmations off and a delete in
between. B also says the maintainer chose this warning. They did, but they also asked for such exceptions to stay rare
and justified, and they already accept the same gap for unreadable chats.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I've restored a backup to recover from a problem. Some chats survived and I'm sorting out which ones I still need. If a
chat was restarted after the backup, the old information about it could be completely wrong.

I wouldn't know how many times Farhelm had restarted its service during recovery. I'd expect the warning about possibly
ending live work to survive that process.

#### Decision

Remember that the recovered chat hasn't reported its first status yet, across as many supervisor restarts as necessary.
Keep asking before Delete or Replace until Farhelm gets that status or establishes that the agent is gone.

#### Why

This is an unusual combination of events. But restoring a backup is supported recovery, and repeated restarts while
investigating a problem are quite plausible together. The consequence can be ending live work without the warning the
maintainer explicitly chose for this recovery case.

Farhelm already saves the fact that it found a newer launch. Saving that fact without remembering that its status
remains unknown makes the next start mistake the recovered launch for an ordinary one.

Record both facts together. The extra database migration is justified here. Keeping the warning only in the desktop app
would miss a recovery that happens while the app is closed.

#### What the user would still run into

If the recovered agent takes a long time to answer, Delete and Replace keep asking. Farhelm genuinely lacks reliable
information about that run. The user can still choose to proceed.

Ordinary reconnects after the first status should retain their existing behavior.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### B, final answer

#### As the user

I've restored a backup and am trying to sort out which sessions survived. Farhelm has found a chat that was restarted
after the backup, but it still can't tell me what that agent is doing.

If Farhelm needs another restart during recovery, I wouldn't expect that to change whether it warns me before
potentially killing the agent.

#### Decision

Remember that the recovered chat hasn't reported its first status across supervisor restarts. Keep asking before Delete
or Replace until the agent reports or Farhelm establishes that it's gone.

#### Why

The backup describes a different run. The maintainer specifically confirmed that this invalidates the old status until
Farhelm hears from the newer agent.

A supervisor that previously refused an agent can reassess that refusal from scratch after restarting. Here, recording
the newer launch removes the evidence that the backup described an older one. The next supervisor cannot reconstruct
that distinction.

The database change needs careful handling, but the information belongs alongside the recovered launch. Save both
together and retire the warning when the new run supplies reliable evidence.

#### What the user would still run into

A slow or unreachable recovered agent can keep triggering confirmations. Farhelm genuinely lacks reliable information
about that run. The user can still proceed.

#### Doubts

The combination of circumstances is exceptionally narrow. I could see accepting the exception if maintaining the
additional persistent state proves substantially more complicated than anticipated.

#### What changed

A and C correctly narrow the danger. An old Exited display still protects the running agent, and the user has
deliberately skipped ordinary confirmations. That lowers my confidence. I still favor preserving the warning because
repeated restarts during troubled recovery are related events, and the maintainer expressly chose protection until the
newer agent reports.

Option: A Confidence: unsure Limits: necessary

### C, first answer

#### As the user

To hit this, I would have to restore an older backup of a host's supervisor database while a chat session restarted
after that backup is still running, have that agent be slow to report its first status, have the supervisor restart a
_second_ time before that status arrives, have **Skip session confirmations** turned on, and click **Delete** or
**Replace** on that unknown-status session before the agent answers. Almost no user will ever line up all five
conditions; if it happened while my list still showed the session as ended, the host's ended-agent check already refuses
to kill the running agent anyway.

#### Decision

Accept in Farhelm's specification that if a supervisor restarts a second time before a restored post-backup chat reports
its first status, the session reverts to ordinary waiting-for-status until the agent reports status or is confirmed
gone.

#### Why

Option A requires ~120–180 lines plus a permanent supervisor database schema migration and cleanup lifecycle solely to
survive a double supervisor restart inside a post-backup startup window. That violates weighing likelihood against
inherent complexity: five unusual conditions must coincide, the user opted into skipping confirmations, and the spec's
existing ended-agent guard still blocks deletion whenever the UI falsely shows `Exited`. Documenting the limit in the
specification (~10 lines) keeps the rules honest without adding schema complexity for a vanishingly rare coincidence.

#### What the user would still run into

If all five conditions coincide while the row shows unknown status, Delete or Replace proceeds without asking, just as
during an ordinary supervisor restart. Persisting the flag in the supervisor database (Option A) would avoid this, but a
typical user will not plausibly encounter a double supervisor restart before first status immediately after a database
backup restore.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I restored an older backup of a host's supervisor database while a chat restarted after that backup was still running.
For this gap to bite me, that agent must be slow to report its first status, the host's Farhelm must restart a _second_
time before that status arrives, I must have **Skip session confirmations** turned on, and I must click **Delete** or
**Replace** on that unknown-status session right then. If my session list still showed the backup's stale "ended"
status, the host already refuses to kill the live agent; otherwise I see an unknown-status session and have opted into
skipping confirmations.

#### Decision

Accept in Farhelm's specification that if the host's supervisor restarts a second time before a restored post-backup
chat reports its first status, the session reverts to ordinary waiting-for-status until the agent reports status or is
confirmed gone.

#### Why

Persisting `awaiting_first_state` requires a permanent supervisor SQLite schema migration and column lifecycle for a
narrow multi-step coincidence. With **Skip session confirmations** on, Delete and Replace already skip confirmation even
when an agent is plainly working, and when the GUI still holds the backup's stale `Exited` status, the supervisor's
`DeleteGuard::NothingAlive` (`only_if_agent_ended`) check already refuses to kill the running agent.

This also matches existing product rules: `CONTRACT/session-status-row.md` R-A2A3P already specifies that even a
permanently refused session reverts to ordinary waiting-for-status after a supervisor restart rather than persisting a
refusal flag in SQLite. Updating the spec (~10 lines) keeps the rules honest without lasting database complexity.

#### What the user would still run into

If all five conditions coincide while the row shows unknown status, Delete or Replace proceeds without asking, just as
during an ordinary supervisor restart. Persisting the flag via a database migration (Option A) would avoid this, but a
typical user will not plausibly hit a double supervisor restart before first status after a database restore.

#### Doubts

None.

#### What changed

Held Option B (`confident`, `small`). Member B's best point—that repeated service restarts during backup troubleshooting
are more plausible than random double crashes—makes the scenario slightly less remote, but does not outweigh the schema
migration cost given that stale `Exited` is already server-guarded, the user opted into Skip confirmations, and R-A2A3P
already resets permanently refused sessions across supervisor restarts without DB persistence.

Option: B Confidence: confident Limits: small

## Maintainer review

The maintainer agreed on 2026-12-28:

> Again, somebody "restoring" a supervisor database is a complete violation of everything. This is effectively arbitrary
> manipulation of the environment that Farholm owns and is completely unsupported, and we do not add a bunch of
> complexity for it.

In triage they chose "Accept a second supervisor restart before first status in the specification". The majority
recommended nothing beyond the chosen option.
