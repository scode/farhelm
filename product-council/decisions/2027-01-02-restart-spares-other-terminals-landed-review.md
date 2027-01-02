# Leftovers from keeping Restart away from terminals in use

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of restart-spares-other-terminals
- Commit: 6420e3380dc5e332cb38dd032173d9ab965b3683
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2027-01-02

## The question

Farhelm keeps a small file for each start of an agent that says which terminal it runs in. If that file was wrong and
named a terminal tab you had open, clicking Restart cut you off from that tab. That is now fixed: Restart notices first
and refuses without touching the tab.

1. **Delete.** Deleting a session still has the same fault. If session A's file wrongly names session B's terminal,
   deleting A disconnects whoever is viewing B and then refuses. If B's terminal is also frozen, meaning it has stopped
   answering Farhelm, an ordinary Delete of A can end it, and B's agent and unsaved work are gone. Should Delete stay as
   it is, get the same protection as Restart, be captured for later, or only stop ending frozen terminals?
2. **Anything else.** Does anything else about the safer Restart need to happen?

## As the user

1. You delete a session you are done with while another agent works. You expect the other one to be untouched. If it
   disappeared and lost its work, nothing would tell you that your Delete caused it. But no ordinary action is known
   that makes Farhelm's file wrong, so you will most likely never see this.
2. You click Restart and see that nothing was stopped, what is in the way and what to do, such as closing a tab. In a
   rare case the terminal in the way is one Farhelm isn't connected to, so you can't close it in the app. You then have
   to wait until it ends or reboot the host.

## Decision

1. **Tentative. Change Delete in a small planned follow-up.** All three members chose this, but none was sure it is
   worth doing for a fault nobody is known to have hit. Delete first checks whether another session is using the
   terminal. If so, it refuses without touching it and says what is in the way. It can still end the tabs of the session
   being deleted.
   - _Limits:_ With a wrong file, Delete refuses until the other session's terminal is gone. An automatic repair would
     avoid that and isn't worth building. If the file names a terminal that Farhelm has lost track of and that is also
     frozen, Delete can still end it, because neither Farhelm nor a frozen terminal can say whose it is. Both are small:
     they need a wrong file first. Leaving Delete alone was turned down because the worst result is the silent loss of
     another session's work. Stopping only the frozen case needs the same check, so it saves nothing.
2. **Confident. Leave as landed, no follow-up.**
   - _Limits:_ If a wrong file names another session's terminal that Farhelm isn't connected to, Restart, Replace and
     Delete can stay blocked until that terminal ends or the host is rebooted. A way to override it would remove this.
     The maintainer chose the refusal on 2027-01-02, and it takes a wrong file to get there.

## Why

1. Losing another session's work without a word is worse than what Restart could do, and the maintainer had that fixed
   on 2027-01-01 although it needs the same unlikely wrong file. The fix stores nothing new. It reuses the lookup that
   Restart makes, leaving out the deleted session's own tabs. Closing a tab, deleting a chat session and both kinds of
   Restart already check first. Today's Replace deletes the old session through the same code, so it is covered too. The
   report the maintainer discarded on 2026-11-24 covered only the disconnection.
2. Restart looks at all the files before it touches anything and again just before it connects. The tests on the landed
   version pass. Refusing avoids two agents working in the same folder.

## Where the members differed

1. At first A chose to leave Delete alone, because no ordinary action leads there, while B and C chose the fix. In the
   debate A moved to the fix, since the maintainer had already weighed the same trigger for Restart. All three then
   agreed, and all three were unsure. The best argument against it stands: without a bug in Farhelm, a hand edit or a
   one in a trillion coincidence, the file is never wrong, and the maintainer already discarded the milder half.
2. All three agreed from the start.

## Members' answers

### Q1: A, first answer

#### As the user

I delete a session I'm done with, and another session's terminal flickers, or its agent dies. I'd be furious about the
second. But I can't construct a realistic way to get there. Farhelm writes these files itself, and the address inside is
a long random name. A damaged file would almost always be unreadable, which Delete already handles. It would have to
contain the exact address of another running terminal.

#### Decision

Leave Delete as it is, with no follow-up. Reopen it if anyone ever finds a way for a file to name the wrong terminal.

#### Why

No ordinary use leads here. Farhelm picks a new name if one is in use. A leftover file matching a later terminal by
chance is about one in a trillion per pair. Copying or editing these files by hand is self-sabotage.

The maintainer already discarded the disconnection in Delete. The frozen case needs a second unlikely event on top.

The fix is small, but slightly larger than the brief says. Delete must still be able to clean up this session's own tabs
that Farhelm lost touch with, and the existing check would refuse those.

#### What the user would still run into

- With a wrong file, the other session's viewer is briefly disconnected and Delete refuses.
- If that terminal is also frozen, its agent can be ended without warning.

Nothing fundamental requires either. Calling an adapted check from Delete would remove both. A typical user won't meet
them, because no normal action produces a wrong file.

#### Doubts

The maintainer made the same fault in Restart an Immediate TODO, and its trigger is just as unlikely. Closing a tab, and
Delete for chats, already check first, so Delete of terminals is the odd one out. The worst result is lost work, and the
earlier ruling didn't mention it. Choosing B for consistency would be sensible.

Option: A Confidence: unsure Limits: small

### Q1: A, final answer

#### As the user

I delete a session I'm done with while another agent works. I expect the other one to be untouched. I still can't
describe anything ordinary I'd do that breaks this. If it did happen, and my Delete ended another agent's work without a
word, I'd stop trusting Delete.

#### Decision

Plan a small follow-up. Delete checks first whether another session is using the terminal, and if so refuses without
touching it, names that session and says how to free it. Delete can still end the session's own tabs.

#### Why

The harm is losing another session's work, silently, after a confirmation that only mentioned this session. The fix
stores nothing new and needs no new question. It reuses the lookup Restart makes, leaving out the session's own tabs,
with a second look just before connecting.

D saves almost nothing, because it needs the same lookup. C only postpones a small job.

Keep it that small. If it starts to need new records or recovery steps, drop it.

#### What the user would still run into

- With a wrong file, Delete refuses until the other session is restarted or deleted. An automatic repair could avoid
  that, but isn't worth building.
- If the file names a frozen terminal that Farhelm has lost track of, Delete can still end it. Refusing there would also
  leave ordinary frozen leftovers undeletable.

Both need a wrong file, which no normal action produces, so a typical user won't meet them.

#### Doubts

The trigger may never happen outside a Farhelm bug. The maintainer discarded the milder half of this in November, and
could reasonably do so again.

#### What changed

I moved from A to B. I had treated the unlikely trigger as decisive. But the maintainer weighed the same trigger for
Restart and still wanted it fixed, and ending another session's agent is at least as bad as what Restart could do. The
realistic source is a future bug in Farhelm, and the Replace effort is still changing the code around these files. A
cheap check before an irreversible step is worth having there.

Option: B Confidence: unsure Limits: small

### Q1: B, first answer

#### As the user

I’m deleting a session I’ve finished with while another agent is working. I expect the other agent to be completely
unaffected. If Delete fails, I can deal with that. I’d be very surprised to discover that it interrupted the other agent
or lost work there.

I couldn’t establish an ordinary sequence of actions that would give Farhelm the wrong record in the first place.

#### Decision

Plan the follow-up now. Delete should refuse before disturbing a terminal Farhelm knows another session owns, including
when I’ve confirmed that everything in the session being deleted can stop.

#### Why

The November decision covered a disconnection that normally repairs itself. The worse outcome changes my judgment. An
ordinary confirmation covering a running agent and its open tabs can authorize unconditional deletion. If the other
terminal stops answering, verifying the process at the recorded address doesn’t establish which session owns it.

The recent Restart work also makes prevention cheaper. Reuse its ownership check before contacting terminals, including
a second check after waiting for startup to finish. Delete must still be able to close its own tabs. Cover today’s
Replace through the same change.

#### What the user would still run into

A wrong record can leave Delete blocked until the other terminal ends. A terminal Farhelm has lost track of and that
won’t answer still presents a risk. Eliminating that risk would require independent ownership evidence or refusing more
legitimate cleanup requests. Both problems require the exceptionally unlikely wrong record.

#### Doubts

The known accidental route requires a stale record and reuse of a random 40-bit name. I’d leave it alone if prevention
required a new recovery system.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I delete a session I’ve finished with while another agent is working. If Delete fails, I can deal with that. If the
other agent disappears and loses its work, I have no reason to connect that failure to the session I just deleted.

I still can’t identify an ordinary sequence of actions that would cause the mix-up.

#### Decision

Plan a small follow-up. Delete should refuse before disturbing a terminal Farhelm knows another session owns, even when
I’ve agreed to stop everything in the session I’m deleting.

#### Why

The November ruling considered a recoverable disconnection. The possibility of losing another session’s work changes the
judgment, especially because an ordinary confirmation can authorize the destructive step.

The Restart fix established a reusable way to prevent this. Delete needs a different exclusion because it can
legitimately end its own tabs. That deserves regression coverage, particularly for tabs that stopped answering. It
requires no new persistent state or recovery mechanism.

#### What the user would still run into

A wrong record can block Delete until the other terminal ends. If Farhelm has lost track of that terminal and it also
won’t answer, the risk of ending it remains. Removing that risk would require independent ownership evidence or refusing
more legitimate cleanup requests. Neither seems worthwhile given the combination of faults required.

#### Doubts

The chance of accidental name reuse is exceptionally low, and there’s no known bug producing wrong records.

#### What changed

A convinced me that the distinction between Delete’s own tabs and other sessions’ terminals makes this more than a
mechanical reuse of Restart’s check. I still favor fixing it because the newer precedent covers the same unlikely
trigger and the potential harm here is greater. I’m less certain about prioritizing it.

Option: B Confidence: unsure Limits: small

### Q1: C, first answer

#### As the user

I have several sessions running and delete session A. I expect session B to be completely untouched. If Farhelm's saved
record for A wrongly points to B's terminal, deleting A briefly disconnects whoever is watching B (possibly dropping
keys typed right then) before refusing. Worse, if B's terminal happens to be frozen at the same time, an ordinary Delete
of A stops B's terminal process, killing B's agent and losing its unsaved work with no warning about B. That should
never happen.

#### Decision

Fix Delete in a small planned follow-up so it checks first whether another session is using the terminal and refuses
without connecting to or stopping it, naming what is in the way just as Restart now does.

#### Why

One session's Delete silently killing another session's frozen terminal crosses session isolation and destroys user
work, and today's Replace still goes through Delete until milestone 6 lands. While the trigger is vanishingly
rare—socket names carry 40 random bits (`HostName::random`), and no bug causing wrong records is known—the fix adds no
new state and completes one consistent pattern across the supervisor.

Terminal Delete (`target.is_none()` in `service/session_hosts.rs`) is now the only path that skips the held-socket
check: Restart, in-place Replace (directly beside it in `check_selected_hosts`), chat Restart, direct-agent Delete
(`held_agent_sockets`), and tab Close (`tab_socket_in_use`) all check before connecting. Option D saves nothing because
knowing another session holds a frozen terminal uses the exact same lookup. The 2026-11-24 discard did not consider the
frozen-kill path and predated `check_unheld_terminal`.

#### What the user would still run into

If A's wrong record points to another session's terminal that Farhelm is not currently holding, Delete must still
connect to learn whose it is—and if that unheld terminal is also frozen, Farhelm still cannot tell it belongs to another
session. That is necessary: neither Farhelm's held table nor an unresponsive process can report its owner.

#### Doubts

Because no real-world way to produce a wrong record without a bug or tampering has been shown, a sensible person could
prefer recording a TODO (C) or leaving Delete alone (A), consistent with the 2026-11-24 ruling.

Option: B Confidence: unsure Limits: necessary

### Q1: C, final answer

#### As the user

I have several sessions running and delete session A, expecting session B to stay completely untouched. If Farhelm's
saved record for A wrongly points to B's terminal, deleting A disconnects whoever is viewing B (possibly dropping keys
typed right then) before refusing. Worse, if B's terminal happens to be frozen, an ordinary confirmed Delete of a
running session A ends B's terminal process, killing B's agent and losing its unsaved work with no warning about B. I
can't think of an ordinary way for Farhelm's record to end up wrong, but deleting one session should still never kill
another's.

#### Decision

Fix Delete in a small planned follow-up so it checks first whether another session is using the terminal and refuses
without connecting to or stopping it, naming what is in the way just as Restart now does.

#### Why

The 2026-11-24 discard covered only a self-healing disconnection before `check_unheld_terminal` existed. Ending another
session's frozen terminal is silent cross-session data loss, and today's Replace still goes through Delete until
milestone 6 lands.

Terminal Delete (`target.is_none()` in `service/session_hosts.rs`) is now the lone holdout: tab Close, direct-agent
Delete, chat Restart, in-place Replace, and terminal Restart all check before connecting. Member A rightly notes
`other_terminals` includes the deleted session's own tabs (including startup placeholders), so Delete can't call it
unchanged—but skipping the deleted session's own tabs in `held_terminals_except` is a tiny, stateless adjustment that
finishes one consistent pattern across the supervisor.

#### What the user would still run into

If A's wrong record points to another session's terminal that Farhelm is not currently holding, Delete must still
connect to learn whose it is—and if that unheld terminal is also frozen, Farhelm still cannot tell it belongs to another
session. That is necessary: neither Farhelm's held table nor an unresponsive process can report its owner.

#### Doubts

Because no real-world way to produce a wrong record without a bug, a 1-in-2^40 name collision, or manual tampering has
been shown, leaving Delete alone (A) or parking it as a TODO (C) remains defensible.

#### What changed

Held Option B, `unsure`, and `necessary`, while incorporating Member A's catch that `other_terminals` must be adapted to
exclude the deleted session's own tabs. A's strongest argument—that no ordinary use produces a wrong record—didn't
outweigh the combination of cross-session data loss in the frozen case, today's Replace sharing this path, the
maintainer's 2027-01-01 decision to fix the identical trigger in Restart, and how small and stateless the fix is now
that Restart's helper exists.

Option: B Confidence: unsure Limits: necessary

### Q3: A, first answer

#### As the user

I click Restart and get an error saying that nothing was stopped or restarted, what is in the way, and what to do, such
as closing Terminal 1. That's what I'd want. I'd be annoyed if the only way out were rebooting the host, but I can't
think of anything ordinary I'd do that leads there.

#### Decision

Nothing else. The safer Restart is finished as it landed.

#### Why

Restart now checks before touching anything, and checks again just before connecting. The messages name the obstacle and
give a step that fits each case. The report says all supervisor tests and the relevant end-to-end tests passed on the
version that landed.

The harshest case, where only ending that terminal or a reboot helps, is the refusal the maintainer chose the same day.
The alternative is starting a second agent while the first may still be running in the same folder. The reboot advice
also looks right: Farhelm treats the terminals of sessions it lists as in use, so this case is about a terminal it has
no session for. There is usually nothing in the app to close.

Delete's version of the problem is Q1. The matching protection for the new Replace takes effect with milestone 6, as
planned.

#### What the user would still run into

- Restart, Replace and Delete can all stay blocked until a stray terminal ends or the host is rebooted. Farhelm can't
  know whether the recorded agent still runs, but it could offer a deliberate override, so this isn't strictly
  necessary. An override would need a new question and a way to skip the record. It takes a wrong file, so a typical
  user won't see it.

#### Doubts

I read the code and the report but ran nothing.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I restart an agent and Farhelm tells me another terminal is in the way. I want to know which one, whether my work is
safe and what I can do next. I’d be reluctant to interrupt a different session just to get this one working again.

#### Decision

Nothing further for Restart. Keep the refusal and recovery advice, and handle Delete separately as in Q1.

#### Why

Restart checks for terminals already in use before acting on the records and checks again before connecting. It also
verifies that an answering terminal belongs to the expected agent launch. That preserves my working terminals and avoids
accidentally running two agents on the same conversation.

The difficult case is a terminal Farhelm can identify as belonging elsewhere but has no connection to. That discovery
still leaves the whereabouts of the agent I asked to restart unresolved. The maintainer explicitly chose refusal here. I
found no new evidence that justifies revisiting it.

#### What the user would still run into

Closing and reopening Farhelm won’t necessarily help. Stopping the other agent can leave its terminal alive with its
final screen. I may have to finish work there and restart or delete that session. In the worst case, recovery may
require rebooting the host, interrupting everything on it.

A more selective recovery would require another reliable way to account for the missing launch. The consequences are
substantial, but reaching this point already requires a wrong record, and the reboot case additionally requires a
terminal Farhelm doesn’t hold.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

When I click Restart and a saved record points to an open tab or another session's terminal, Farhelm leaves that
terminal alone, stops nothing, names what is in the way, and tells me how to clear it. In the rare case where a wrong
record names an unattached terminal of another session, Restart refuses and leaves that terminal running rather than
risking two agents at once, even though freeing it may take that terminal ending or a host reboot.

#### Decision

Do nothing else for safer Restart beyond whatever is decided for Delete in Q1.

#### Why

The landed change (`3632b164f`) meets all acceptance criteria across Restart, in-place Replace, and chat Restart, checks
held terminals both before fencing any starter and again under `host_scan` right before contact, passed full supervisor
and end-to-end suites, and already went through Opus, spec, and wording reviews. Refusing an unheld foreign terminal was
explicitly confirmed by the maintainer on 2027-01-02 with the reboot tradeoff understood. Delete is the only meaningful
leftover and is addressed separately in Q1.

#### What the user would still run into

- An unheld terminal of another session referenced by a wrong record keeps Restart, Replace, and Delete blocked until it
  exits or the host reboots. This is avoidable only by ignoring the foreign tag or adding a force-override, which the
  maintainer rejected on 2027-01-02; reaching it needs two rare faults at once.
- If another session is mid-Restart when checked, the refusal falls back to a generic "still in use" message; if
  recovery adopts a terminal mid-Restart, an earlier leftover starter may already have been stopped before the late
  refusal; and a chat Restart checks held terminals per record (`direct_agents.rs`) rather than up front. Each is
  avoidable and far too narrow to justify extra work.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The council has failed to step back and look at the big picture. The risk here appears limited to cases where:

- there's an actual bug in Farhelm that causes us to write the wrong metadata into the file
- some external party or process literally goes and changes our own internal data on disk
- we're going to argue that 8 bytes of random ID is too few and we're worried about collision risk.

All of this is utter nonsense, and we should have spec information somewhere that already says we don't protect against
it. No member of the council should be proposing a fix here. The fact that this even came up in the plan report is a
mistake on the part of whatever agent wrote it.
