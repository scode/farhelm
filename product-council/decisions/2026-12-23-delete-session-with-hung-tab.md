# Should you be able to delete a finished session when one of its shell tabs has hung?

- Outcome: confident
- Reserved: no
- Asked by: a trial of the council on items from the review feedback queue
- Commit: 32f827515721b35331ff86b77d134e89d9588974
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

A session's agent has finished, but one of the extra shell tabs you opened in it has stopped responding. You try to
close the tab, and Farhelm refuses and tells you to delete the session instead. You delete the session. Farhelm asks
whether to close the open tab and end anything running in it, and you say yes. Then it refuses anyway, because it can't
tell whether the tab is still running something.

Restarting the session and then deleting it does work, but nothing tells you that. A session that can't be restarted
stays stuck.

The choices were to let the deletion through, to keep refusing but explain the restart workaround, or to leave it alone.

## As the user

I'm cleaning up finished sessions and I just want this one gone. I was asked whether to end whatever is in the tab, and
I said yes. Being refused after that makes no sense to me. It would never occur to me to restart an agent I no longer
need just so I can delete it.

## Decision

Once you confirm deleting a session and its open tabs, Farhelm ends the hung tab and deletes the session. It doesn't ask
a second question.

It still refuses in three cases: a tab was open but the question you answered didn't mention it, the agent has started
running again since you were asked, or Farhelm has lost track of which running program belongs to the tab and could end
the wrong one. That last case should be rare, but you would still be stuck in it. Closing only the hung tab also stays
refused, since that wasn't part of this question.

## Why

You already gave the permission that the refusal is there to protect. Not knowing whether something is still running in
the tab doesn't matter once you have agreed to end it. Only explaining the restart workaround was rejected, because it
is an odd thing to ask of someone and doesn't help when the session can't be restarted.

The cost looks small to moderate. Farhelm can already end a hung tab in some other cases, such as while the agent is
still running, so this extends something that exists. A special question saying that the tab isn't responding would cost
more, because the session list doesn't know that about a tab today.

One narrow case stays stuck: after Farhelm's background service on the host restarts, it may no longer be able to tell
which process belongs to the hung tab, and then it must not guess.

## Where the members differed

They agreed from the start, and all were confident, so there was no debate. The script reported no majority, because A
picked the listed option of letting the deletion through and B and C picked "other". The chair read them as the same
decision. The listed option included a new question about the hung tab, B and C rejected that question, and A also said
that no second question is needed. A and B would mention in the existing question that the tab isn't responding if that
is easy to add.

A also thought that closing the tab by itself should work. That wasn't part of the question and stays open.

## Members' answers

### A, first answer

#### As the user

My agent is finished and one shell tab is frozen. I try to close it, and Farhelm tells me to delete the session. I
delete it, and Farhelm asks whether to close the open tab and anything running inside. I say yes, and it refuses because
it can't tell whether something is running. I just said I don't mind. I would feel stuck and annoyed. I want it gone.

#### Decision

Once the user confirms a Delete whose question covers the open tabs, Farhelm should end the hung tab and delete the
session. The question should say the tab isn't responding if that is easy to add.

#### Why

The user has already given the consent this refusal protects. The existing question says deleting closes the tab and
anything running inside, and it appears even when confirmations are turned off. The product's rules also say a warning
covering all tabs covers them. So this needs no second question, only for the first answer to count.

The cost looks moderate. Farhelm can already end a hung tab when the agent is still running, and it does so for some
failed agents. B would teach people an odd workaround that fails for sessions that can't restart.

Two refusals should stay: when the user was shown no tabs, and when the unresponsive process might be the agent rather
than a tab.

#### Doubts

Nobody has reported this, so it isn't urgent. After a Farhelm restart, a hung process may not be identifiable as a tab,
and Delete might still refuse. Closing the tab should arguably work too, since its question gives the same consent and
the user may want to keep the session. That deserves its own decision.

Option: A Confidence: confident

### B, first answer

#### As the user

I'm cleaning up finished sessions. One has a shell tab I used to run some checks. It won't close, and Farhelm tells me
to delete the session instead. I agree to delete it, including anything still running in its tabs. Farhelm refuses
again.

I'd want that confirmation to work. Restarting an agent I no longer need just to make its session deletable would never
occur to me. I might also have a good reason to avoid starting it again.

#### Decision

Honor the existing Delete confirmation that explicitly covers all open tabs, including an unresponsive one. If Farhelm
already knows a tab isn't responding, mention that in the same question. Don't require a second confirmation.

#### Why

I've already agreed to end anything running in the tabs. Whether the shell is still running is precisely the uncertainty
that permission covers.

Farhelm already asks about open tabs even when I've turned off session confirmations. It also distinguishes permission
to end the tabs from permission to stop the agent. That's the distinction worth preserving. If the agent has restarted
since I saw the question, Delete should still refuse.

There's an important safety limit. Farhelm must be able to identify the process belonging to the tab before ending it.
An unreadable record that could belong to the main program or another session is a different problem. Existing deletion
machinery can already end an identified, unresponsive tab.

#### Doubts

The session list currently carries no indication that a particular tab is unresponsive. I wouldn't add that machinery
solely to customize this rare confirmation.

Option: other Confidence: confident

### C, first answer

#### As the user

A session's agent has finished, and one of its extra shell tabs has stopped responding. I try closing the tab; Farhelm
refuses and tells me deleting the session ends it. I click Delete on the session. Because that shell tab is still listed
as open, Farhelm asks me to confirm that deleting will close the open tab and anything running inside it. I confirm—and
Farhelm refuses anyway, saying it cannot tell whether the tab is running. That puts me in a dead end where Farhelm
contradicted its own advice, with no way to remove the session unless I stumble onto restarting a dead agent just to
delete it—and if the session cannot restart, it stays stuck indefinitely. Since I already confirmed closing the tab and
anything inside it, Delete should just delete the session.

#### Decision

Honor the existing Delete confirmation—which already asks before deleting any session with a listed tab and warns that
deleting closes the tab and everything running inside it—and end the unresponsive tab without asking a second question.

#### Why

Option A's extra question ("the tab isn't responding and will be ended") is unnecessary because a hung tab stays listed,
so Delete already forces confirmation even when confirmations are skipped, explicitly covering the tab and whatever runs
in it. Asking again violates principle 6 ("Don't ask again when the intent is already clear") and would require either a
new force-delete retry flow or adding tab-health state to `TabInfo` across supervisor, helm, and GUI. Option B makes
users restart a dead session to delete it and still leaves unrestartable sessions stuck.

In the supervisor, `DeleteGuard::AgentEnded` already carries `require_no_tabs = false`, yet `still_alive_for_delete`
(`core.rs`) and `sweep_roots` (`session_hosts.rs`) refuse unreadable tab runtimes anyway. Both `FailedRun` (when tabs
are covered) and `NoTabs` (for an unreadable main terminal with a known adopted process) already allow ending an
unresponsive host whose consent was given. Allowing `AgentEnded` to end a known tab runtime with an adopted process
while still refusing unreadable agent or unattributed hosts—and still refusing any no-tabs Delete—is a small
supervisor-only fix that makes the tab-close message true (principles 1, 4, 7, 12).

#### Doubts

If the hung tab was never adopted after a supervisor restart so the supervisor has no verified process identity for it,
teardown must still refuse rather than signal an unknown process; that narrower case stays manual.

Option: other Confidence: confident

## Maintainer review

> I agree because the user has been informed about the problem and has expressly communicated their intent to override
> the situation. As a user, it is incredibly infuriating when your tool refuses to just do the thing you want, even
> after you have been informed of whatever the risk is. You just want to get unstuck and not be left in some kind of
> weird wedged state that you don't know how to get out of.
