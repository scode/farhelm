# After the user confirms, what if something changes before Farhelm gets to it?

- Outcome: confident
- Reserved: yes, the user can lose a terminal or a snapshot
- Asked by: triage of three findings about changes between confirming and carrying out
- Commit: 18aa078e2f2dc8613d75801b7d21501c6e4a89ee
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Some work waits after the user confirms it. Sessions on the same host are handled one after another, and a sandbox takes
a while to shut down. In three rare cases something changes in between:

1. The user replaces several sessions. One has a terminal tab, and the question said it would close. The user had asked
   for a second terminal there earlier, and Farhelm had said that the host didn't answer. While the session waits, that
   terminal opens after all. Both terminals close. (If a session had no terminal when the user confirmed and gains one,
   Farhelm leaves it alone and says so.)
2. The user restarts several sessions, one of which had failed. While it waits, an agent or a script restarts it, and it
   fails again. Normally Farhelm notices and leaves the session alone. If the user has filtered the list so that the
   session isn't shown, Farhelm doesn't notice and restarts it again, in the same conversation.
3. The user deletes a sandbox (a rented cloud machine). The question says that its snapshots, saved copies of the
   machine, are deleted too, except any that a recipe uses as the starting point for new sandboxes. While the sandbox
   shuts down, the user switches such a recipe to another starting point. Its old snapshot is then deleted for good.

The choices were to keep this behavior and write down why; to go by how things were when the user confirmed, which means
leaving both sessions alone and keeping the snapshot; or to do that only for the session with the late terminal.

## As the user

I tell Farhelm to replace a session and close its terminals. If one more terminal turns up there before its turn, I
expect it to close too. I'd be more puzzled if the session were left behind.

## Decision

Keep today's behavior in all three cases and write down the reason for each.

1. The terminals close, because the user agreed to end this session and its terminals.
2. The session is restarted, because it is still failed and its conversation continues. Farhelm goes on leaving a
   session alone when it can see the change. Noticing it for a session that isn't shown was not worth the work, since a
   second restart does so little harm.
3. The snapshot is deleted, because no recipe uses it any more.

What the user could still run into: work started in the late terminal is lost, a session is restarted a second time, and
a recipe can't be switched back to the deleted snapshot. All three are avoidable and were considered small, because each
needs two related actions in a short time. Going by the moment of confirming was turned down. It would leave behind a
session that the user asked to replace, and a snapshot that no recipe uses and that keeps costing money.

## Why

In each case the result is what the user asked for. Skipping a session because of a late terminal would also make
Replace differ from Stop and Delete, which close it as well. Protecting the second failed run completely needs a change
to how the app and the host talk to each other.

## Where the members differed

A and C chose this from the start. B first wanted to skip the session in cases 1 and 2, because the user can already
switch to the late terminal and start working while the session waits. That is the best argument against the decision. B
changed its mind in the debate: someone working in the terminal that was there all along runs the same risk, so
protecting only the late one would be arbitrary. All three agreed on the snapshot throughout. A and C would reconsider
the terminal if sessions often wait for minutes, and then for Stop and Delete too.

The triage page first asked about all three cases in one abstract question, which the maintainer rejected as unreadable.
It then asked about each case separately. The council wasn't asked again, because its answer covered each case.

## Members' answers

### A, first answer

#### As the user

I tell Farhelm to replace several sessions and agree that their terminals will close. If one more terminal turns up in
one of them before its turn, I'd expect it to close too. I wouldn't start working in a session I had just told Farhelm
to replace. If it were skipped, I'd wonder why.

If a failed session fails again before my restart reaches it, I still want it restarted.

If I delete a sandbox and then stop using its snapshot, I'd expect the snapshot to go as well.

#### Decision

Keep today's behavior in all three cases, and write down why.

#### Why

In each case the result matches what I asked for.

- **Case 1** needs a terminal that was reported as unanswered, another terminal already open there, a queue, and me
  typing into the late one within that wait. The rule's current reason no longer holds once the question is answered, so
  it needs a new one: the user has just agreed to end this session and its open terminals.
- **Case 2** loses nothing I'd miss. The failed process ends and the same conversation resumes.
- **Case 3** follows the question's own words, "except any that a recipe uses". Keeping the snapshot would leave a
  charge nobody tracks, which the maintainer declined in a related case.

Option B adds a protocol change for problems nobody has reported. Option C is cheap, but it protects work that is
unlikely to exist, and it would leave Stop and Delete behaving differently from Replace.

#### What the user would still run into

- **A late terminal closes with the session.** This is avoidable with option C, but a typical user wouldn't have started
  anything in it.
- **I can't switch the recipe back to the deleted snapshot.** This is avoidable by keeping it, at the cost of stray
  charges. It takes a change of mind within about a minute of confirming the deletion.

#### Doubts

If queued replacements often wait for minutes, someone might really start using that terminal. Option C would then be
worth its cost, and should cover Stop and Delete too.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I've told Farhelm to replace a session and close its terminals, and its row shows that this is under way. If another
terminal turns up there, I'd expect it to go too. I wouldn't start work in it.

If I asked for a failed session to be restarted and it failed again in the meantime, I'd still want it restarted.

#### Decision

Keep today's behavior in all three cases, and write down the reason for each.

#### Why

- **Case 1:** I agreed to end this session and its open terminals, and one more doesn't change what I wanted. Skipping
  it would leave me with a session I asked to replace and a message to puzzle over. The written reason needs correcting,
  because it covers only the time while the question is open.
- **Case 2:** the session is still failed, and the same conversation resumes. A complete fix needs a protocol change to
  protect a process that has already failed.
- **Case 3:** all three of us agree. Keeping the snapshot could leave a charge nobody tracks.

#### What the user would still run into

- **A late terminal closes with its session, along with anything I started in it.** This is avoidable by skipping
  sessions that gained a terminal. It would bother me only if I had begun work in a session already waiting to be
  replaced, which a typical user wouldn't do.
- **A session that failed again is restarted again.** This is avoidable with a protocol change, but it's what I asked
  for.
- **I can't switch a recipe back to a deleted snapshot.** This is avoidable by keeping it, at the cost of stray charges.
  It takes a change of mind during the cleanup.

#### Doubts

Case 1 is the closest call, because the skip would be cheap. If people do keep working in sessions that are waiting, add
it for Replace, Stop and Delete together.

#### What changed

Nothing in my choice. B's strongest point is that I can switch to the late terminal and start investigating once the
question closes. That is possible, and it's why the written reason must change. But it needs a late terminal, another
one already open, a queue, and me working in a session I just gave up. The new facts also show that Stop and Delete
close a late second terminal too, so fixing only Replace would make similar actions differ for no reason I could guess.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I start a batch, then a terminal I thought had failed to open finally appears. I switch to it and start investigating.
Losing that shell because I agreed to close a different one would surprise me.

If I restart a failed agent separately, filtering the sidebar shouldn’t determine whether my earlier batch restarts it
again.

When deleting a sandbox, I’d understand that a recipe protects its base while it uses it. I’d want to know when that
protection ends before switching bases.

#### Decision

Skip a queued replacement that gained a terminal and a queued restart whose failed run changed, even if the session is
hidden. Explain the skip and keep the mark. Delete snapshots according to which bases recipes use when cleanup reaches
them, and say so in the deletion question.

#### Why

Once the question closes, I can select an existing terminal while the batch waits. The argument for accepting a late tab
while the question holds the keyboard no longer applies. Compare tab identities so closing one and opening another
cannot disguise the change.

The app can already recognize a different failed run. Filtering can erase that knowledge. Carrying the expected run
through to the supervisor costs a protocol change, but gives the same protection when the app never saw the intervening
restart.

Snapshot protection serves a different purpose. It keeps saved recipes usable. Preserving every abandoned base could
leave me paying indefinitely for snapshots Farhelm no longer tracks.

#### What the user would still run into

Changing a recipe during cleanup can permanently remove the option to switch back. Avoiding that would require retaining
and accounting for former bases. It takes a base change involving that particular sandbox during cleanup, so I’d accept
it with clear wording.

#### Doubts

The newer agent has already failed and Restart resumes the conversation. I’m less certain that protecting that process
warrants a protocol change.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

I tell Farhelm to replace several sessions and acknowledge that their terminals will close. If a delayed terminal
appears in one of those sessions, I might be surprised to see it, but I wouldn’t expect it to survive replacement. I’d
be more puzzled if the session remained behind.

If I restart a failed agent separately and it fails again, I still want my batch to get that conversation going.

When I stop using a snapshot as a recipe’s base during cleanup, I want to know whether I can count on keeping it.

#### Decision

Keep today’s behavior in all three cases. Explain that replacement closes the session’s open terminals and that sandbox
cleanup protects snapshots still used as recipe bases when cleanup reaches them.

#### Why

The user already agreed to close terminals in that session. A first terminal introduces a consequence the user never
accepted. A second introduces another instance of the consequence they did accept.

Protecting only newly listed tabs would leave someone who started work in an existing tab during the same wait equally
exposed. Stop and Delete would also behave differently.

Restart still resumes the same conversation, and the supervisor checks whether the session remains eligible. A protocol
change to distinguish two failed runs buys little here.

Keeping abandoned snapshots could leave continuing charges nobody tracks.

#### What the user would still run into

A late shell can close with work in it. A hidden session can undergo another restart. A former recipe base can disappear
permanently. Freezing tab and run identities and retaining former bases could prevent these outcomes. The first two
require overlapping actions on an already pending session. The third requires changing that particular base during
cleanup. I’d accept these limits.

#### Doubts

None.

#### What changed

The strongest argument was that someone knowingly working in a session awaiting replacement faces the same risk in its
original terminal. Protecting only the late one would be arbitrary. I also gave too much weight to the identity of a
second failed process when the requested conversation still resumes.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I confirm replacing several sessions after being told one of them will lose its open terminal tabs. While it waits
behind earlier sessions on the same host, an earlier timed-out New terminal finally opens a second tab there, and both
tabs close when its turn comes. Or I bulk-restart failed sessions, filter one out, another tool restarts it and it fails
again, and my Restart ends that second failed process to resume the same conversation. Or while a deleted sandbox shuts
down, I switch a recipe away from one of its snapshots, and cleanup then deletes that now-unused snapshot. In the third
case I actually prefer deleting the unused snapshot rather than paying for it; in the first two, the overlap is so
contrived that I cannot picture losing real work.

#### Decision

Keep today's behavior for all three cases—acting on state as it is when each item's turn comes—and document the rule and
its reasons clearly.

#### Why

For case 3, checking recipe bases when the sweep runs is better for the user: sparing a snapshot no recipe uses anymore
leaves an untracked, billed snapshot behind, matching the 2026-12-28 precedent. For case 2, the session is still failed
and resumes the same conversation with no lost work; fixing it requires a protocol change for a three-coincidence race.

For case 1, once the user confirmed replacing a session knowing its terminal tabs will close, losing typed work requires
four coincidences together: a timed-out New terminal succeeding late, on a session that already had a tab, while waiting
in a same-host batch queue, and the user typing real work into a session already showing a pending Replace. Moreover,
bulk Stop and Delete share the same per-host queue in `bulk.rs`, and a GUI-only check (Option C) still misses tabs
opening during dispatch or while filtered. Keeping "no tabs vs. tabs" as one uniform rule across Stop, Delete, and
Replace avoids extra state and inconsistency.

#### What the user would still run into

- A late second tab on a waiting Replace (or bulk Stop/Delete) closes with the first; a hidden failed session restarted
  elsewhere that fails again is restarted again; switching a recipe off a snapshot during sandbox shutdown deletes that
  snapshot so you cannot switch back. None is fundamentally required—preventing them takes freezing shown tab IDs (plus
  supervisor support for dispatch/filtered rows), adding a failed-run precondition to Restart (a protocol change), and
  freezing spared snapshots at click (risking orphaned billing). None is something a typical user would plausibly run
  into and be bothered by.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I confirm replacing several sessions after being told their open terminal tabs will close. While one waits its turn on
the same host, a previously unanswered New terminal finally opens a second tab there, and both close when its turn
comes. Or I bulk-restart failed sessions, filter one out, something else restarts it and it fails again, and my Restart
ends that second failed process to resume the same conversation. Or while a deleted sandbox shuts down, I switch a
recipe away from one of its snapshots, and cleanup deletes that now-unused snapshot. In the third case I want the unused
snapshot deleted rather than billed; in the first two, the result still matches what I asked for and loses no real work.

#### Decision

Keep today's behavior in all three cases—acting on state as it is when each item's turn comes—and record the rule and
its reasons.

#### Why

All three members agree on case 3: checking recipes when cleanup runs prevents orphaned, billed snapshots, and the
existing deletion wording is already plain. For case 2, the newer agent has also failed and Restart resumes the same
conversation without closing tabs or stopping working agents; paying for a protocol change—or an incomplete app-only
tracker that still misses restarts while filtered—isn't justified.

For case 1, the user already consented to ending that session and its open terminal tabs, and its row shows a pending
Replace. Losing typed work requires four coincidences at once: an earlier unanswered New terminal succeeding late on a
session that already had a tab, during the queue wait, and the user starting meaningful work in a session they just
confirmed replacing. Bulk Stop and Delete share the same queue and also close a late second tab, and an app-only check
still misses unlisted or in-flight tabs. Keeping "no tabs vs. tabs" uniform across Stop, Delete, and Replace is cleaner
and consistent.

#### What the user would still run into

- A late second tab on a waiting Replace (or Stop/Delete) closes with the first; a hidden failed session restarted
  elsewhere that fails again gets restarted again; switching a recipe off a snapshot during sandbox shutdown removes the
  option to switch back. None is fundamental—preventing them requires freezing shown tab IDs across bulk actions (plus
  protocol support for unlisted tabs), a Restart failed-run protocol precondition, and freezing spared snapshots at
  click (risking stray charges). None is something a typical user would plausibly hit and be bothered by.

#### Doubts

If queued replacements routinely wait minutes on slow hosts, someone could plausibly start using a late terminal; an
app-level tab check would then need to cover Stop and Delete too.

#### What changed

Held Option A, confident, with small limits. Member B's strongest argument—that once the dialog closes, a user could
switch to a late terminal and start investigating—doesn't outweigh that the user just confirmed closing that session's
tabs while its row shows a pending Replace, that Stop and Delete have the same queue behavior, and that an app-only
check still misses unlisted tabs. On case 2, even Member B doubts a protocol change is worth protecting a second
already-failed process.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason. In triage they were asked about each case separately and chose to keep today's
behavior and write it down in all three. B's suggestion to also explain the snapshot rule in the question for deleting a
sandbox was not part of the chosen option.
