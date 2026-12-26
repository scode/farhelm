# What is left to do after keeping failed sessions with unconfirmed cleanup?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of failed-create-keeps-session
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When starting a session fails after its agent began running and Farhelm cannot confirm that everything stopped, Farhelm
now keeps the new session in Error status so Delete can retry cleanup. Two questions came out of reviewing what landed:

1. **Five-second wait on very early Antigravity (Farhelm) launch failures.** Beyond the original plan, when an
   Antigravity (Farhelm) session fails right after starting—before Farhelm has identified the agent process—cleanup now
   waits up to five seconds to identify it so it can stop the agent on hosts without systemd scopes (such as Macs).
   While waiting, other new sessions and some Deletes or Restarts on that host can be delayed up to five seconds, and a
   tiny timing window right at the five-second mark could still miss an agent that strips the environment variable
   Farhelm uses to recognize a session's processes and also ignores the stop signal. The change also updated Farhelm's
   written cleanup rules to document this wait. Keep the wait and those rule updates as-is, or plan a follow-up to
   change them?
2. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. An Antigravity session fails right after I start it. A brief pause so Farhelm can find and stop the agent cleanly is
   much better than removing the session while a hidden agent keeps working in my folder.
2. Farhelm tells me it could not confirm that everything stopped and tells me to delete the kept session to retry
   cleanup. When I open that session and press Delete (or choose Replace), the confirmation dialog tells me the agent
   "failed and has ended", contradicting the error message right beside it.

## Decision

1. **Five-second wait on very early failures (tentative — recommend keeping it as-is):** all three members agree the
   bounded five-second wait and the rule updates documenting it should stay, because on a healthy machine the wait
   finishes in milliseconds and avoids leaving unnecessary failed sessions behind. Two members favor leaving the tiny
   deadline window alone unless that code is edited later, because hitting it requires an early failure, no systemd
   scope, a five-second stall, and an agent that both strips Farhelm's session environment variable and ignores stop
   signals. The third member favors a small follow-up to close that deadline window now. Other operations on the host
   can wait up to five seconds longer in that rare failure (avoidable only by reworking launch coordination, small), and
   that tiny deadline window stays open (avoidable by reordering two checks, small).
2. **Anything else (tentative — recommend dropping "and has ended" from failed Antigravity Delete and Replace
   prompts):** two members recommend removing the claim that the agent "has ended" from Delete and Replace prompts for
   failed Antigravity (Farhelm) sessions (one as a quick direct fix; the other also tentatively proposing an
   investigation into remembering process identity across a host-service restart on Macs so Delete still finds an agent
   that stripped Farhelm's session environment variable after a restart). The third member recommends doing nothing
   else, arguing that removing "and has ended" blurs the common case of an ordinary ended Antigravity error and
   persisting process IDs across restarts belongs under the existing open question about macOS process cleanup. Delete
   still refuses while systemd does not answer (necessary), a second storage failure when recording the failed launch
   can allow a retry to start a second agent (avoidable only with heavy recovery machinery, small), and a Delete after a
   host-service restart on a Mac relies on Farhelm's session environment variable to recognize surviving processes
   (avoidable only with durable process-identity checks, small).

## Why

- On Q1, Antigravity (Farhelm) connects to its agent host asynchronously, so a post-spawn rollback normally arrives
  while that connection is finishing and waits milliseconds rather than five seconds. Reordering `status().link` before
  `pinned_child()` in `child_to_sweep` is tiny, but two members judged a standalone plan and new test seam
  disproportionate for a four-coincidence microsecond race.
- On Q2, while deleting a tabless kept Antigravity session from the session list skips the confirmation dialog, using
  the open session header's Delete button, the Delete keyboard shortcut, or Replace still shows "The agent failed and
  has ended" right next to an error saying cleanup was not confirmed. Members A and B noted that shorter wording ("The
  agent failed; deleting discards the session:") is accurate in every case without new wire state, whereas Member C
  preferred preserving the distinction for ordinary ended errors. For Mac restarts, A and C noted `TODO.md` already has
  an entry deciding what macOS process cleanup should promise.

## Where the members differed

- **Q3 (five-second wait):** All three agreed to keep the wait and updated rules. Members A and C held Option A (fold
  the one-line check reordering in only if that function is touched later); Member B held Option B (fix the deadline
  window and timing test in a small follow-up).
- **Q4 (anything else):** In round 1, A and C chose Option A while B chose Option B (`unsure`, `Limits: avoidable`) for
  both the "has ended" wording and Mac restart process tracking. In round 2, A moved to B for the wording fix only
  (rejecting the Mac restart investigation), B dropped `Limits` to `small` while keeping both proposals (`unsure`), and
  C held Option A.

## Members' answers

### Q3: A, first answer

#### As the user

I start an Antigravity (Farhelm) session and it fails almost at once, perhaps because the disk is in trouble. The error
may take a few seconds longer to appear. If I start another session on that host at that moment, it may also be slow.
I'd hardly notice, since something is already wrong. I'd mind much more if an agent I can't see kept running and
changing my files.

#### Decision

Keep the wait and the updated rules as they are.

#### Why

The wait ends as soon as Farhelm has identified the agent, so five seconds is the limit and not the usual delay.
Reaching it takes a failed start and an agent process that is slow to answer. The cleanup that follows could already
hold up other starts for longer.

Failing at once without waiting would leave more failed sessions for me to delete by hand, in cases where a brief wait
cleans up properly. The rule changes describe what now happens.

One correction to the question: the code waits on every host, not only those without systemd scopes. That doesn't change
my answer.

#### What the user would still run into

- Other starts, and some Deletes and Restarts, can take up to five seconds longer. Avoiding that would mean changing how
  starts and cleanup take turns. It's too rare to bother a typical user.
- An agent identified just after the five seconds end could be missed. It must also hide its session marker and run
  without a scope. This looks avoidable with a one-line change: look for the agent once more when the connection turns
  out to be ready. I'd include that the next time this code is touched, not as separate work.

#### Doubts

I read the code but ran nothing, and nobody has tried this on a Mac.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

A session fails right after it starts. The error may take a few seconds longer, and another start on that host might
too. I'd accept that so an agent I can't see doesn't keep changing my files.

#### Decision

Keep the wait and the updated rules as they are. Don't plan separate work for the gap at the deadline.

#### Why

Member B is right about the cause. Farhelm looks for the agent, then checks the connection, and a connection completing
between those two steps is misread as "the agent has ended". But if the connection is still unfinished, Farhelm already
treats the cleanup as unconfirmed and keeps the session. Only that instant is open.

To be harmed, I'd need all of this at once: a start that fails after the agent began, no systemd scope, a connection
that takes almost exactly five seconds, and an agent that both hides its session marker and ignores the end signal. No
such agent is known.

The code change is probably one line. A reliable test of that instant and a review make it more than that, so it should
ride along with the next change there. The half-second delay in the existing test is a known weakness, described in its
own comment, and not a reason for separate work.

#### What the user would still run into

- Other starts, and some Deletes and Restarts, can take up to five seconds longer. Avoiding that means changing how
  starts and cleanup take turns. A typical user won't meet it.
- An agent could be missed in that instant. The one-line change would remove this. It's small because of everything that
  must coincide.

#### Doubts

A stray agent is a serious result and the change is tiny, so doing it now would also be reasonable.

#### What changed

Nothing. Member B's best argument is that the gap is avoidable, which is true, but it's too unlikely to justify its own
follow-up.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I start Antigravity on my Mac. Something goes wrong almost immediately, so I try starting another session. I would
notice a five-second pause. I'd be considerably more concerned if Farhelm subsequently told me the launch failed,
removed the session, and left the agent working in my folder.

#### Decision

Keep the bounded wait, but make a small follow-up to close the gap at its deadline. If Farhelm cannot establish whether
the agent stopped, keep the failed session and explain how to retry cleanup.

#### Why

Waiting gives Farhelm a real opportunity to find and stop the agent and its descendants. Giving up immediately can lose
that opportunity permanently. This differs from waiting for a suspending sandbox, where the wait couldn't accomplish the
requested action.

The deadline gap appears avoidable. The cleanup reads the agent's identity and then separately checks whether the
connection succeeded. A connection completing between those observations can make the earlier missing identity look like
proof that the agent exited. The runtime records the identity before publishing a successful connection. Read those
facts consistently, and treat unresolved evidence as uncertain. Test that ordering directly instead of relying on a
half-second delay.

Keep the rule updates describing cleanup and failure classification. The claim that the agent has ended deserves
separate attention in Q4.

#### What the user would still run into

Other operations on that host can wait up to five extra seconds. Removing that delay safely would require separating
cleanup from the coordination protecting concurrent launches and session changes. It takes an unusually early failure, a
slow connection and another operation at the same time. I wouldn't add that complexity.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

An Antigravity session fails to start on my Mac. I try launching something else and have to wait a few more seconds.
That's irritating, but I'd be much more concerned if the first agent continued working in my folder after Farhelm
removed its session.

#### Decision

Keep the five-second limit and the updated rules. Make a small follow-up to ensure that an agent identified as the wait
expires cannot be overlooked during cleanup.

#### Why

The wait gives Farhelm a chance to stop the agent and its descendants before losing the means to identify them. Giving
up immediately would sacrifice that opportunity.

The remaining race combines two observations from different moments. Farhelm can find no identified process, then see
that the connection succeeded and conclude there's nothing to stop. The runtime records the process before announcing
the connection. Checking those facts in the appropriate order closes this particular gap without extending the wait.

I'd also make the delayed-identification test coordinate with cleanup explicitly so it reliably exercises the intended
ordering.

#### What the user would still run into

Other starts and some Deletes and Restarts on the same host can wait up to five additional seconds. This applies even on
hosts with systemd scopes. Avoiding it would require changing how operations coordinate or establishing when cleanup can
safely dispense with the identification. The combination of an early failure, a slow connection and another concurrent
operation makes the delay unusual.

#### Doubts

None.

#### What changed

A and C make a persuasive case that the race is exceptionally unlikely. They also independently identify how little work
it takes to close. An unlisted agent can continue changing files, and the correction adds virtually no complexity.
That's enough to justify fixing it now.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

On macOS (or Linux without systemd scopes), I start an Antigravity (Farhelm) session and something fails right after the
agent starts—for example, a local database error prevents recording the session, or I deleted the session mid-launch. I
want Farhelm to stop everything it started and leave neither a stray background process nor a broken session I have to
delete by hand. A brief pause to identify the agent before cleaning up is much better than leaving a mess behind.

#### Decision

Keep the 5-second wait and the five updated spec rules as-is.

#### Why

Antigravity (Farhelm) connects to its new agent host asynchronously, so a create that fails right after spawn almost
always reaches rollback while that connection is still finishing. On a healthy host the wait takes milliseconds, not 5
seconds, letting rollback cleanly stop the agent and drop the session. Failing unconfirmed immediately instead would
leave a leftover Error session on nearly every such failure. The 5-second cap is reached only when the brand-new local
agent host also hangs, on a path that already holds the host's directory lock for 15 seconds or more during cleanup. All
five unasked rule updates accurately document the agreed behavior and this fix without weakening any promise. The
microsecond race right after timeout expiry in `child_to_sweep` is too rare to warrant a follow-up plan.

#### What the user would still run into

- Other starts, Deletes, and Restarts on the same host can wait up to 5 seconds longer if a new Antigravity host hangs
  during a failed create's cleanup. Avoidable by reworking create's locking or skipping the wait on scoped Linux hosts;
  a typical user won't hit it, as it needs a database error or Delete race plus an unresponsive new host.
- On an unscoped host, if the agent identifies itself in the microsecond after the 5-second timeout, a marker-hiding,
  hangup-ignoring agent could survive unlisted. Avoidable by reordering the link and pinned-child checks in
  `child_to_sweep`; too rare to bother a typical user.

#### Doubts

Reordering the two checks in `child_to_sweep` is tiny enough to fold in if anyone touches that function, though not as a
standalone plan.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I start an Antigravity (Farhelm) session and something fails right after the agent starts—such as a local database error
preventing Farhelm from recording the session, or deleting the session mid-launch. I want Farhelm to stop everything it
started and leave neither a stray background process nor a broken session I have to delete by hand. A brief pause to
identify the agent before cleaning up is much better than leaving a mess behind.

#### Decision

Keep the 5-second wait and the five updated spec rules as-is.

#### Why

Antigravity (Farhelm) connects to its new agent host asynchronously, so a create failing right after spawn almost always
hits rollback while that connection is still finishing. On a healthy machine, waiting takes milliseconds (not 5 seconds)
and lets rollback stop the agent and drop the session cleanly; failing unconfirmed immediately would leave stray Error
sessions on nearly every such failure. The 5-second cap is reached only when the brand-new local agent host also hangs,
on a path whose cleanup already holds the host's directory lock for 15 seconds or more. All five unasked rule updates
accurately describe the agreed behavior without weakening any promise. Reordering the link and pinned-child checks in
`child_to_sweep` would close the deadline race, but a dedicated follow-up—plus adding a new production test seam to
replace a 500 ms delay with a 10x margin—is disproportionate for a race requiring an unscoped host, a post-spawn
failure, a new host stalling for almost exactly 5 seconds, and a marker-hiding, hangup-ignoring agent.

#### What the user would still run into

- Other starts, Deletes, and Restarts on the same host can wait up to 5 seconds longer if a new Antigravity host hangs
  during a failed create's cleanup. Avoidable by reworking create's locking or skipping the wait on scoped Linux hosts;
  too rare to bother a typical user.
- On an unscoped host, if the agent identifies itself in the microsecond after the 5-second timeout, a marker-hiding,
  hangup-ignoring agent could survive unlisted. Avoidable by reading `status().link` before `pinned_child()` in
  `child_to_sweep`; too rare to bother a typical user.

#### Doubts

Reordering the two checks in `child_to_sweep` is a tiny cleanup worth folding in if anyone touches that function later,
though not as its own plan.

#### What changed

Held Option A. Member B is right that the deadline race in `child_to_sweep` is avoidable, and Member A rightly noted the
wait runs on scoped hosts too. Neither justifies a separate follow-up plan and new production test seams for a
four-coincidence microsecond race and a test with a 10x margin.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

A start fails, and Farhelm says it couldn't confirm that everything stopped, so it kept the new session for me to
delete. That's what I want: I can see it, and I know what to do. If deleting fails because the machine is still in
trouble, I try again later.

#### Decision

Nothing else needs to happen beyond Q3.

#### Why

The important part works: a possible leftover now has a visible session, and the message says what to do. The remaining
gaps are rare, already recorded, or both:

- The gap for agents whose host process doesn't start properly is in the review queue, as are the leftover Codex
  settings files. Those files hold no credentials.
- Requiring systemd on Linux is a separate plan that is already claimed.
- The docs pages wait for the next docs refresh, which reads the changelog and written rules itself.
- The one Delete test that failed then passed 13 times, so there's too little to act on.

#### What the user would still run into

- Delete can keep failing while systemd doesn't answer. This is necessary, because Farhelm can't confirm what the system
  won't tell it.
- For a kept Antigravity (Farhelm) session, Delete and Replace can say the agent "failed and has ended" when Farhelm
  isn't sure. Dropping "and has ended" would fix it. Few people would see it, and Delete looks for the agent anyway.
- If the disk also refuses to record the failure, sending the same request again could start a second agent. Preventing
  that would take extra recovery machinery for two failures at once.
- An agent that hides its marker and ignores the end signal could survive a failed start without a session. The queued
  fix would remove that, but no such agent is known.

#### Doubts

The "has ended" wording contradicts the error on the same session. Someone could reasonably want that fixed now, since
it's so cheap.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

A start fails. Farhelm says it couldn't confirm that everything stopped, kept the session, and tells me to delete it. I
open that session and press Delete. The question says "The agent failed and has ended". A moment ago I was told the
opposite, while following Farhelm's own instructions. I'd wonder which is true.

#### Decision

Stop claiming that the agent has ended. For failed Antigravity (Farhelm) sessions that Farhelm lists as ended, Delete
should say "The agent failed; deleting discards the session:", and Replace "The agent failed, but replacing still
discards any conversation the session could resume". Make it a quick direct fix. Nothing else needs a follow-up.

#### Why

The shorter words are true in every case, so Farhelm doesn't need to track anything new. It's two sentences, their tests
and one written rule. The same work already removed "never started" from the other agents' questions because it could be
false.

I wouldn't investigate remembering the agent across a restart of Farhelm's background service. The test member B cites
uses an agent built to hide its marker and ignore the end signal, and nobody has shown a real one. It also takes an
unconfirmed cleanup, no systemd scope, and a restart before I delete. The to-do list already has an entry on what
cleanup should promise on macOS, and this idea belongs there.

#### What the user would still run into

- Delete can keep failing while systemd doesn't answer. This is necessary, because Farhelm can't confirm what the system
  won't tell it.
- After that restart, Delete can miss such an agent and still report success. Storing a safer identity for the process
  might remove this. It's small because it needs that unusual agent and several failures together.
- A second storage failure could let a repeated request start a second agent. Preventing that takes extra recovery
  machinery for two failures at once.

#### Doubts

The plan accepted the "has ended" wording, so the maintainer may already be content with it.

#### What changed

I moved to B for the wording only. Member C says Delete runs at once without showing that sentence. That's true in the
session list, but Delete in the open session's header and its keyboard shortcut always ask, so people following the
error's advice can see it. The fix also doesn't need the extra state C expected. B's restart investigation didn't
convince me.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

A launch fails and Farhelm tells me it couldn't confirm everything stopped. I come back later and choose Delete. Farhelm
now tells me the agent has ended. Which message should I believe?

If Farhelm restarted overnight, I'd still expect Delete to make the same effort to find the agent. Otherwise I could
start another agent in the same folder while the first one continues working.

#### Decision

Fix the misleading Delete and Replace wording now. Plan a follow-up to preserve the ability to identify a failed
launch’s agent across a supervisor restart, and tell the user when cleanup remains uncertain.

#### Why

Farhelm knows that the connection ended. That doesn't establish that the agent ended. The questions can describe the
failure and what cleanup will do without making that claim. Update the two documentation pages at their next refresh.

More importantly, an existing test explicitly demonstrates a successful Delete leaving the original agent running after
a supervisor restart. The explanation about process numbers being reused is incomplete. Farhelm already checks process
start identity and can identify the machine’s current boot. Investigate retaining that combination with the failed
launch, verifying it again before acting, and never relying on a process number alone.

Keep the existing investigation into failures before the agent can be identified. The isolated timing failure and the
leftover profile file don't warrant additional work here.

#### What the user would still run into

An agent Farhelm never identified and cannot recognize afterward may escape cleanup. Reliable identification is
fundamentally required to avoid stopping unrelated work. A second storage failure can also defeat retry protection.
Preventing that would require additional recovery machinery.

#### Doubts

I haven't established whether durable process identification can meet the safety requirements on every supported host.
The demonstrated failure merits investigation before accepting that limitation.

Option: B Confidence: unsure Limits: avoidable

### Q4: B, final answer

#### As the user

Farhelm says my failed launch might still have something running. Later, Replace tells me the agent has ended. I'd
wonder which message to believe.

More importantly, if Farhelm restarts before I follow its instruction to delete the failed session, I expect Delete to
retain its ability to find the agent.

#### Decision

Remove the unsupported assurance that the agent has ended from Delete and Replace. Investigate preserving the ability to
identify a failed launch’s agent across supervisor restarts on hosts without systemd scopes.

#### Why

The existing wording can simply say that the agent failed and explain what the action discards. That remains true for
ordinary failed Antigravity sessions and requires no additional information from the host.

A test explicitly demonstrates Delete succeeding after a supervisor restart while the original agent continues running.
Farhelm already has process start identities and machine boot identifiers. Investigate storing both alongside the
process number and revalidating all three before cleanup. Never act on an old process number alone.

The separate failure before an agent is identified and the leftover Codex profile are already queued. The documentation
corrections can wait for the next refresh.

#### What the user would still run into

Delete must refuse while systemd cannot confirm cleanup. A second storage failure can defeat retry protection, which
would require additional recovery machinery. An agent that was never identified and hides its marker may remain
impossible to distinguish safely from unrelated work.

#### Doubts

I haven't established that preserving process identity across restarts is sufficiently reliable on every supported host.

#### What changed

C correctly narrows the wording problem. Ordinary tabless row Delete asks nothing. That reduces its importance, but the
shared wording is cheap to correct. Neither member addressed the demonstrated loss of cleanup ability across supervisor
restarts. I still think it deserves investigation, although the combination of failures and a restart makes it unlikely
to affect a typical user.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

A session start fails after its agent began running and Farhelm can't confirm cleanup, so it keeps the session as Error
and tells me to delete it to retry cleanup. Once the host is healthy, Delete stops any survivor and removes the session;
retrying before then replays the error instead of starting a second agent. On a kept Antigravity (Farhelm) session,
choosing Replace instead of Delete says the agent "failed and has ended" even though the error said cleanup wasn't
confirmed. That wording is slightly odd, though Replace still sweeps for survivors.

#### Decision

Do nothing else for this plan beyond Q3.

#### Why

Everything else in the report is intended, already tracked, or too rare and minor for another plan. Delete refusing
while systemd stays hung is the point of keeping the session. On a tabless kept Antigravity session, Delete runs
immediately without showing the "has ended" sentence; changing Replace's wording would require new wire state for a rare
corner. The narrow Error descriptions in two docs pages will be picked up by the next docs refresh from the updated
specs and changelog. The 500 ms test delay has a 10x margin against the 5-second wait, the older Delete test passed
13/13 after one timeout on a busy host, and the three skipped install/uninstall tests are unrelated. Pre-existing gaps
(unscoped host-start failures with a marker-hiding, hangup-ignoring agent; a credential-free Codex profile file left
after a Delete race with unconfirmed cleanup) are already queued.

#### What the user would still run into

- Deleting a kept session keeps failing until the host's service manager recovers. Necessary: Farhelm cannot confirm
  cleanup while the manager won't answer.
- Choosing Replace on a kept Antigravity (Farhelm) session (or Delete if it has a tab) says the agent "failed and has
  ended" even though it may still run, though cleanup still sweeps for it. Avoidable by adding listing state for kept
  failed creates; rare and harmless.
- A second local storage failure when recording the failed session can let a retry start a second agent, and an unscoped
  host-start failure with a marker-hiding, hangup-ignoring agent can leave an unlisted process. Avoidable only with
  heavy recovery or start-up-sweep machinery; rare.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

A session start fails after its agent began running and Farhelm can't confirm cleanup, so it keeps the session as Error
and tells me to delete it to retry cleanup. Once the host is healthy, Delete stops any survivor and removes the session;
retrying before then replays the error instead of starting a second agent. If the kept session is Antigravity (Farhelm)
and I delete it from the session header (or via the Delete shortcut) or choose Replace, the dialog says the agent
"failed and has ended" even though the error says cleanup wasn't confirmed. That contradiction is mildly jarring, though
Delete and Replace still clean up any survivor.

#### Decision

Do nothing else for this plan beyond Q3.

#### Why

Both of Member B's proposals cost more than the rare corners they address. First, "failed and has ended" exists to
distinguish ordinary ended Antigravity errors from "failed and may still be running"; dropping "and has ended" blurs
that common case, while distinguishing kept failed creates needs new wire state solely for a two-fault corner where
cleanup still runs regardless. Second, persisting `(pid, start_identity, boot_id)` in SQLite adds schema, migration, and
durable PID-signalling machinery for a five-coincidence case: unscoped host, post-spawn database failure, failed
rollback sweep, a supervisor restart before Delete, and a hypothetical agent that both hides its session marker and
ignores hangup (ordinary agents keep their marker and are still reaped after restart). `TODO.md` already has an open
question on whether macOS PID walks earn their keep; adding persisted PIDs ahead of that decision is premature. The docs
refresh, single Delete test timeout, and queued gaps need no separate plan here.

#### What the user would still run into

- Deleting a kept session keeps failing until the host's service manager recovers. Necessary: Farhelm cannot confirm
  cleanup while the manager won't answer.
- Header Delete, the Delete shortcut, Replace, or bulk Delete on a kept Antigravity (Farhelm) session says the agent
  "failed and has ended" even though it may still run (cleanup still sweeps for it). Avoidable via new listing state or
  blunter wording for all ended Antigravity errors; rare and harmless.
- A second storage failure when recording the failed session can let a retry start a second agent, and on an unscoped
  host a marker-hiding, hangup-ignoring agent can survive an unlisted host-start failure or a supervisor restart before
  Delete. Avoidable only with heavy recovery or durable PID machinery; rare.

#### Doubts

The "failed and has ended" wording genuinely contradicts the adjacent error when using the header Delete button or
Delete shortcut on an open kept Antigravity session.

#### What changed

Held Option A, with one factual correction: checking `delete.rs` showed that while the list row's Delete button skips
confirmation for a tabless kept Antigravity session, the open session header's Delete button and Delete shortcut always
show the "failed and has ended" question. Member B's proposals still didn't change my mind: changing the wording either
weakens the common ended-Antigravity prompt or adds wire state for a two-fault corner, and persisting process IDs across
restarts adds durable PID machinery for a five-coincidence scenario involving a synthetic marker-hiding, hangup-ignoring
agent while macOS cleanup policy is still unsettled in `TODO.md`.

Option: A Confidence: confident Limits: small
