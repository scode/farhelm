# Should Restart always bring back the right conversation with the right settings, or say why it can't?

- Outcome: confident
- Reserved: no
- Asked by: triage of 14 findings about Restart, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Restart is supposed to continue where the agent left off. In these fourteen cases it starts an empty conversation
without saying so, goes back to an older conversation, refuses for a reason that isn't the real one, or quietly runs at
a different effort level. For example:

- You run Claude through a wrapper that gives it another home folder. Restart can't find the conversation, silently
  starts a new one and forgets the old one, which is still on disk.
- Your shell takes more than five seconds to start on a host. Every Restart of Grok there is refused as if Grok weren't
  installed properly.
- Farhelm fails once to read a file while an agent switches conversations. It drops that report for good, so a later
  Restart offers the previous conversation.
- For the agents Pi and OMP, Farhelm installs a small add-on on the host that tells it which conversation is open. If
  the host loses power at that moment, the add-on can be damaged. Farhelm never repairs it, and Restart is never offered
  there again.

Half are rare and need a particular setup, which then tends to fail every time. The other half are very rare.

The choices were to fix all fourteen (A), to fix them for Claude Code and Codex only (B), to only say so when Restart
starts an empty conversation (C), or to leave them (D).

## As the user

I press Restart after a long afternoon with Claude and get an empty conversation with no explanation. I'd assume my work
was gone. If Restart of Grok is refused because my shell starts slowly, I'd waste an hour reinstalling Grok.

## Decision

Fix all fourteen, for Grok, Pi and OMP too. Restart continues the last conversation that the agent told Farhelm about.
If Farhelm can't look where Claude keeps its conversations, as behind a wrapper, it asks Claude to continue anyway and
doesn't assume that the conversation is gone. Only where Farhelm can look and sees that the conversation is gone does it
start a new one, and then it says so and names the old one. One failed read is tried again, and the effort level you
chose is kept.

What you would still run into:

- Behind a wrapper, if the conversation really is gone, the Restart ends with Claude's own message that it can't find
  it. This is necessary, because Farhelm can't look inside.
- A conversation that was deleted from the disk can't come back. This is necessary.
- If you press Restart in the moment after the agent switched conversations and before it told Farhelm, you get the
  previous one. This is necessary and was accepted earlier.

Only telling the user (C) was turned down: for someone who always uses a wrapper, being told on every Restart that the
conversation was dropped would be honest but useless.

## Why

Continuing the conversation is the whole promise of Restart. An existing rule starts fresh because the conversation “is
gone either way”, which isn't true in these cases. The earlier decision that gaps in other agents are expected was about
missing features. Here a feature that works stops working, sometimes for good, and blames the wrong thing. Those four
fixes are about 230 of the 930 lines.

## Where the members differed

All three chose this in their first answers, so there was no debate. One member also wants a way to open the old
conversation from the message about a fresh start. The best argument against including Grok, Pi and OMP is that the
maintainer puts Claude Code and Codex first.

## Members' answers

### A, first answer

#### As the user

I press Restart after a long afternoon with Claude and get an empty conversation with no explanation. I'd assume my work
was gone. If I run Claude through a wrapper, this happens every time. If Grok's Restart is refused because my shell is
slow to start, I'd waste an hour reinstalling Grok.

#### Decision

Fix all 14. When Farhelm can't see where Claude keeps its conversations, as with a wrapper, Restart should try to resume
the conversation instead of assuming it's gone. It starts fresh only when there's good evidence that nothing was saved,
then says so and names the conversation it dropped.

#### Why

Continuing the conversation is the whole promise of Restart. For the wrapper user, a message on every Restart explaining
that the conversation was dropped would be honest but useless. The resume command runs inside the same wrapper, where
the file exists, so trying it is the real fix.

The existing rule starts fresh because "the conversation is gone either way". That isn't true here.

I'd include Grok, Pi and OMP. The ruling about gaps in other agents concerned imperfect tracking. These cases remove
Restart, sometimes for good, and blame the wrong thing. Two of the Grok cases share a fix, and the damaged Pi and OMP
file mainly needs to be saved safely. The effort fixes are the least valuable, but they are small and otherwise
invisible.

#### What the user would still run into

- **Restart behind a wrapper before Claude saved anything:** resuming may fail with Claude's own error, and I'd use
  Replace. This is necessary, because Farhelm can't see whether a file exists there.
- **A conversation really deleted from disk:** it can't come back. This is necessary too.

#### Doubts

No wrapper was actually tried, so it isn't proven that Claude's reports reach Farhelm from inside one.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I restart Claude after changing folders and get an empty conversation. I don't know whether my work is gone, whether I
selected the wrong session, or whether trying Restart again will help.

If my shell takes six seconds to start, I also expect Grok to work every morning just as it did when I first launched
it.

#### Decision

Fix all fourteen. Resume the intended conversation with the selected settings whenever possible. When starting fresh is
necessary, say so and give me the previous conversation's identity and a way to try opening it again.

#### Why

The earlier decision to start fresh when Claude has saved nothing is useful. Its reasoning assumes the conversation is
gone. A missing file at its last reported location doesn't establish that when Claude has moved it or sees a different
home folder.

Farhelm already supports explicitly naming a conversation to resume. Make that recovery available without requiring the
user to have memorized its identity.

The distinction between first-class and partial integrations makes sense for missing features. A working Restart that
repeatedly fails because shell startup shares Grok's five-second verification deadline is a different matter. Several of
these fixes share the same underlying checks.

#### What the user would still run into

Farhelm cannot recover a conversation the agent genuinely never saved or has deleted. An agent can also reject a
requested model or effort. Explain those outcomes.

A conversation change that the agent hasn't yet reported can briefly leave Farhelm offering the previous one. Farhelm
cannot know about an unreported change.

#### Doubts

The exact behavior of Claude's folder change and home-remapping wrappers wasn't demonstrated. The need to explain a
fresh start holds regardless.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

When I press Restart, I expect Farhelm to continue my conversation with the model and effort I chose—or tell me plainly
why it couldn't and which conversation was dropped. Silently opening a blank Claude session whenever a wrapper remaps
its home folder, losing Codex Restart because my instructions file is large, silently changing effort after clearing a
chat, or leaving a background loop spinning after a reboot all undermine Restart as a reliable lifeline. If I use Grok,
Pi, or OMP, having Restart silently disappear mid-conversation, refuse on every try because my shell startup is slow or
chatty, or stay permanently broken after a power cut is equally infuriating.

#### Decision

Fix all 14. Restart resumes conversations it once saw, explicitly tells you and names the dropped conversation if it
must start fresh, retries one-off read errors, keeps your chosen effort level, clears leftover stale report files
instead of spinning, and fixes the Restart bugs in Grok, Pi, and OMP.

#### Why

The ten Claude, Codex, and shared fixes (~700 lines) stop silent conversation loss, preserve effort settings, and
eliminate a permanent 10 Hz background spin loop that also blocks bulk Replace. The four Grok, Pi, and OMP fixes add
only ~230 lines total (the two Grok version-check bugs share one fix, and the Pi/OMP helper fix is a ~55-line atomic
write/repair). Although the maintainer noted on 2026-10-01 that secondary harnesses are not first-class, two of these
four bugs actually lose valid Resume offers during routine turns or permanently wedge Restart on a host until a hidden
file is deleted by hand, and shipping broken Restart behavior for small, already-diagnosed bugs violates keeping partial
features well-made.

#### What the user would still run into

- Behind a wrapper that hides Claude's home folder, if a conversation truly was deleted inside the wrapper, Farhelm
  cannot see inside to fall back and lets Claude report the missing conversation (necessary: Farhelm cannot inspect the
  isolated home).
- Pressing Restart in the brief split-second after an agent switches conversations before reporting it can still open
  the previous conversation (necessary: Farhelm has not received the new ID yet; accepted on 2026-10-14).

#### Doubts

Given the 2026-10-01 ruling prioritizing Claude Code and Codex, the maintainer could prefer Option B to avoid any churn
on Grok, Pi, and OMP, though the ~230-line cost for all four is small.

Option: A Confidence: confident Limits: necessary

## Maintainer review

> Agree with outcome and reasoning. I will say that the only caveat is if certain rare cases here require extreme
> complexity, that would be a reason to decide otherwise.

In triage the maintainer chose to fix all fourteen. The option didn't include opening the old conversation from the
message.
