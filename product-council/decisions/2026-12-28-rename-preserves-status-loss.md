# Should renaming a reconnecting chat preserve a permanent status-loss warning?

- Outcome: confident
- Reserved: yes, clearing the permanent status-loss mark bypasses mandatory Delete and Replace confirmation and stops a
  running agent
- Asked by: triage of rename-reverts-status-loss.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

With "Skip session confirmations" turned on, you have a built-in chat session (with no extra terminal tabs) whose agent
is still running while Farhelm reconnects to it. Normally, if the host's supervisor decides it can no longer read that
agent's saved state—marking the session's status as permanently lost—Delete and Replace still ask for confirmation even
with confirmations skipped.

If you rename the session right as the supervisor marks status permanently lost, the rename reply (which started a
moment earlier while status was still temporarily unknown) can finish arriving after the status-loss update. Today,
Farhelm applies that late rename reply by overwriting the "status permanently lost" mark back to "temporarily waiting
for status" until the next session-list refresh from that host. Until that refresh, clicking Delete (single or bulk) or
Replace runs immediately without asking and ends the running agent.

The choices were:

- preserve the "status permanently lost" mark when applying a late rename reply on the same supervisor connection (still
  clearing it if the supervisor itself restarts and re-checks the session from scratch);
- accept this narrow rename race in Farhelm's written rules;
- do nothing.

## As the user

I have confirmations turned off and am organizing sessions after reconnecting to a host. I rename one chat so I can
identify it, then delete or replace it moments later. Because Farhelm has permanently lost track of what that agent is
doing, I expect the same mandatory warning whether I renamed the session a second ago or left its title alone. Renaming
a session should never downgrade a safety warning.

## Decision

Preserve the "status permanently lost" mark when applying a late rename reply on the same supervisor connection, so
Delete (single or bulk) and Replace keep asking for confirmation. A fresh supervisor restart still clears the mark so
the new supervisor can re-check the session from scratch.

What remains:

- After an actual supervisor restart, a session whose status was permanently lost still temporarily counts as waiting
  for status until the new supervisor checks it again. Saving that permanent-loss mark across supervisor restarts would
  avoid that, but was turned down as a separate issue outside this rename fix; it is small because it matters only if
  the user acts right after a supervisor restart before the re-check finishes.
- If a rename reply crosses a restart, the user could see one extra confirmation before the next refresh. This is
  avoidable, small, and errs on the safe side.

Accepting the race in Farhelm's written rules was turned down because writing down an exception costs about as much as
the fix while leaving an odd rule where renaming a session silently weakens a safety check.

## Why

A rename changes only a session's title; letting a late rename reply clear a permanent status-loss mark violates a
mandatory confirmation for no good reason. The timing window is very narrow, which would rule out a complex fix, but the
change is tiny (roughly 30 to 60 lines with tests) with no schema, protocol, or UI complexity.

In `crates/farhelm-helm/src/session_cache.rs`, `retain_provisional_status` already copies `status`, `restart_settling`,
and background-work flags when a mutation reply carries provisional `Unknown`, and simply omits `unknown_authoritative`
(the store path shares the same omission). Keeping `unknown_authoritative` with the retained status on same-connection
replies closes the hole cleanly while letting full refreshes after a supervisor restart clear it normally.

## Where the members differed

All three chose Option A confidently in the first round, so there was no debate. The best argument against fixing
it—raised by Member A—is that the coincidence is vanishingly rare and only happens with confirmations turned off, so the
fix is justified only because it is essentially a one-line omission in existing status-retention code; A would drop it
if the change grew beyond that.

## Members' answers

### A, first answer

#### As the user

I can hardly construct this. I have confirmations turned off. I rename a chat in the same instant that Farhelm
permanently loses track of its agent, then delete it before the list refreshes. It is deleted without a question. I
turned questions off and asked for a delete, so I'd probably shrug. With that setting on, Delete doesn't ask even when
the agent is visibly working. What I'd miss is being told that Farhelm no longer knew what the agent was doing.

#### Decision

A late rename reply must not erase the fact that Farhelm has lost track of a session. Delete and Replace keep asking. Do
this only in its simplest form.

#### Why

On rarity and harm alone I would leave this. What tips it is that the fix is extremely simple. When a rename reply says
"status not known yet", Farhelm already keeps the older status it had. It just forgets to keep the "lost for good" mark
that belongs with it. Carrying that over is about a line in one shared place, plus a test. Documenting an exception to
"always asks" would cost about as much and leave a stranger rule behind.

I would skip the special handling for a restarted supervisor. The worst outcome there is one unnecessary question before
the next refresh.

#### What the user would still run into

Occasionally, one unneeded question if they rename or restart a session and delete it before the next refresh. This is
small, and it errs on the safe side.

#### Doubts

If the change grows beyond carrying one mark over, I'd choose B. The benefit doesn't justify more.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I'm organizing several chats after reconnecting to a host. I rename one so I can identify it, then select some for
deletion. One has no status. I can't tell whether its agent is still doing something important.

I expect the same warning whether I renamed that chat a moment ago or left its title alone.

#### Decision

Keep asking before Delete or Replace when Farhelm has lost reliable status, including in a batch and with confirmations
skipped. A late rename must leave that protection intact.

#### Why

A successful rename tells me the title changed. It supplies no reason to believe the agent is safe to end.

The helm already retains a newer status when a delayed reply says status isn't available yet. It loses the distinction
between temporarily waiting and having given up on reading the agent. Both ways the helm keeps session information share
this mistake.

Keep the reason the status is unknown with the status itself when applying that reply. A genuinely fresh supervisor
assessment can still supersede it. This preserves the existing distinction between ordinary reconnection and a known
loss of status without adding questions to every reconnect.

#### What the user would still run into

After an actual supervisor restart, the session can temporarily count as waiting for status again. Preserving a previous
refusal until fresh evidence arrives would remove that gap. It matters only if the supervisor restarts after refusing
the agent and the user acts before it checks again. I'd keep that separate from the rename fix.

#### Doubts

None about the rename decision.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I have **Skip session confirmations** turned on. While a built-in chat session is reconnecting, I rename it. At that
same moment, the host permanently loses the ability to read that agent's saved state. Seconds later I click **Delete**
or **Replace**. Normally Farhelm still asks before deleting or replacing a session whose status is permanently lost,
even with confirmations skipped, but because the rename finished slightly late, Farhelm forgets that warning and kills
my running agent without asking. Renaming a session should never downgrade a safety warning about its status.

#### Decision

Preserve the "status permanently lost" mark when applying a late rename reply on the same host connection, while still
allowing a fresh supervisor start to re-check the session from scratch.

#### Why

A rename changes only a session's title; letting a slightly stale rename reply clear a permanent status-loss flag
silently bypasses a mandatory Delete/Replace confirmation.

The timing window is very narrow, which would argue against heavy work, but the fix is tiny (~30–60 lines) with no
schema, protocol, or UI complexity. In `session_cache.rs`, `retain_provisional_status` already copies `status`,
`restart_settling`, and background-work flags when a mutation reply carries provisional `Unknown`, and simply omits
`unknown_authoritative` (or `do_rename_session` can update only the title on an already-cached row via `edit_session`).
Keeping this scoped to same-connection replies lets full refreshes after a supervisor restart still clear the flag
normally.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

## Maintainer review

The maintainer agreed on 2026-12-28: "Seems like a reasonable default given the estimated complexity of the change. Had
it been significantly complicated, I might have felt this wasn't worth dealing with." In triage they chose "Preserve the
permanent status-loss mark across late rename replies". The council asked for nothing beyond the chosen option (Member A
even suggested skipping special handling for a restarted supervisor if it added complexity, and Member B agreed to keep
supervisor-restart behavior separate).
