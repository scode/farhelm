# Should a question or approval always show everything you are agreeing to?

- Outcome: confident
- Reserved: no
- Asked by: triage of 13 findings about questions and approval cards, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Before something risky happens, Farhelm asks you, or shows an approval card for what an agent wants to do. In these
thirteen cases the question leaves something out, describes something that has changed since, or hides characters that
make a text read differently from what it is. For example:

- An agent asks to delete a session. The card doesn't say that the session's project folder goes to the trash too. The
  app's own Delete question does say so.
- You mark several sessions in one sandbox and choose to delete it with everything inside. The question names only one
  of them.
- An agent describes a command, finishes its answer, and then asks permission. The card can show only a short summary of
  the command, with Allow available.
- You restart a session with new settings, and it takes a while. Meanwhile you press Replace, which starts a new session
  in place of the old one. The question about launching without approvals describes the old settings, but your yes
  starts the new ones.
- An agent edits a template (saved settings for starting sessions) and changes the command it uses to resume a session.
  Your earlier answer that the template does not skip safety checks is kept for the new command.

Two of these come up in ordinary use now and then (the Delete card and the marked sessions). The others are rare or need
unlucky timing, and some need an agent to ask for permission in an odd way, as in the third example. No current agent
was shown to do that.

The choices were to fix all thirteen (A), to fix only the six that aren't very rare (B), or to leave them (C).

## As the user

I press Allow because I read the card. If an agent asks to delete a session it has finished with, and my project folder
with uncommitted work goes to the trash too, I want to know that before I answer. If I mark three sessions and the
question names one, I wonder what happens to the others.

## Decision

Fix all thirteen. Every question and approval card shows the whole action and what follows from it, or says what it
can't show. If an agent's request no longer says what the command is, as in the third example, the card shows the
command from what the agent sent earlier. If Farhelm doesn't have it any more, it withdraws the request and says so.

Hidden characters are made visible, also when you paste them into the template editor. That editor locks a text that
contains some, until you clear it. An ordinary emoji can contain one too, and that must not lock the text.

What you would still run into:

- After a withdrawn request, the agent has to ask again. This is necessary, because the missing details are gone.
- When the machine is unreachable or runs an older Farhelm, a question may say that it can't tell something, such as
  whether a folder goes to the trash. This is necessary too.
- An agent can still describe its own command wrongly. You see the command itself and can judge. This is necessary.

Leaving out the very rare ones was turned down because those are the cases a user can't notice.

## Why

The approval is where the user decides whether to take a risk, so a misleading one defeats its purpose even if it is
rare. The maintainer had already called agreeing to something you weren't shown a false agreement. Most fixes are a
sentence, a row or a stricter check that already exists next door, about 730 lines in all.

## Where the members differed

All three chose this in their first answers, so there was no debate. The best argument against it is that no current
agent was shown to send the odd permission requests that some of the fixes guard against.

## Members' answers

### A, first answer

#### As the user

An agent asks to delete a session it has finished with. I press Allow, and later my project folder, with uncommitted
work, isn't where I left it. It's in the trash, but nobody told me. Or I mark four sessions in a sandbox and the
question names one, so I don't notice that another is still working. I'd stop trusting the cards.

I'd probably never meet most of the others, and I couldn't tell if I had.

#### Decision

Fix all 13. Every question shows the whole action and what follows from it. If Farhelm no longer knows what the agent
described, it withdraws the request and says so.

Two details:

- If Farhelm still has the earlier description, it shows it instead of withdrawing the request.
- Revealing hidden characters must not lock a prompt because it contains an ordinary emoji.

#### Why

The maintainer has already said that agreeing to something you weren't shown is "a false agreement". The rare cases are
the ones a user can't detect, so rarity is a weak excuse here. Most fixes are a sentence, a row or a stricter check.

The emoji point matters because some emoji contain an invisible joining character. The template editor already locks a
field that has one, and this fix would make it lock immediately on paste.

#### What the user would still run into

- **A withdrawn request:** the agent has to ask again. This is necessary, because the missing details can't be
  recovered.
- **An agent's Restart card:** it says a new conversation may start, not whether it will. The saved conversation can
  disappear after I answer, so this is necessary.

#### Doubts

No current agent was shown to send the odd permission requests. If one does so routinely, withdrawals could become
annoying.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

An agent asks to delete a finished session. I check the name and allow it. I still have uncommitted work in that folder,
and I would have answered differently if I knew it was going to the trash.

When I mark three sessions and see only one in the confirmation, I wonder whether the other two are staying or whether I
marked them incorrectly.

#### Decision

Fix all thirteen. Show the action, its consequences and the available answers accurately. Withdraw an approval with an
explanation when Farhelm has lost the information needed to describe it.

#### Why

The approval is where I decide whether to take the risk. A misleading question defeats that purpose even if the
circumstances that produce it are unusual.

The existing bulk Delete code already knows about every marked session. It suppresses the extra rows when drawing the
question. Likewise, the permission system already distinguishes actions it can describe from ones it has lost track of.
Extend those protections consistently.

Show potentially running agents as such even when confirmations are turned off. Escape hidden characters in
machine-readable listings using JSON escapes that preserve the original values.

#### What the user would still run into

An agent might have to ask again after Farhelm loses track of its request. Farhelm cannot reconstruct information it no
longer has.

A whole-sandbox deletion still takes unmarked sessions with it. The question must make that consequence clear, including
when Farhelm cannot enumerate everything inside.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

When Farhelm asks me to approve a command, delete a session, or change a template, I read what is on screen and trust
that it matches what will happen. If an agent asks to delete a session and the card leaves out that my project folder
goes to the trash, or if I select three sessions in a sandbox and the confirmation names only one, I am agreeing under
false pretenses. The same goes for hidden characters disguising a folder or command, a template edit keeping an old
"safe" answer for a new resume command, or an approval card offering Allow after losing the command details. I want
every question to show the full action and consequence, or cancel and tell me when it can't.

#### Decision

Fix all 13. Every approval card, confirmation, and launch or template field shows the full action, its real
consequences, and any hidden characters—or clearly says what it cannot show, and withdraws permission requests when
earlier details were lost.

#### Why

Approvals only work if what you see is what you agree to, matching the maintainer's 2026-12-24 ruling against false
agreement. The seven very-rare cases that Option B drops are mostly trust-boundary holes (blanked or truncated
permission choices, late permission requests missing the command, unescaped hidden characters in JSON and folder fields,
and a YOLO Replace button skipping the changed-settings check that the guarded button right beside it already runs). All
13 fixes together are ~730 lines (~390 lines beyond B), extending existing guards and escaping helpers with low
complexity.

#### What the user would still run into

- During a mixed-version upgrade against an older host, Farhelm may not know whether an agent's Delete will trash a
  checkout, so the card says it cannot tell (necessary: older software does not send that fact).
- If an agent sends an unusual permission request after Farhelm lost its details, withdrawing it cancels a possibly
  legitimate request and you ask the agent to try again (necessary: Farhelm cannot invent missing details).
- On an unreachable sandbox, statuses shown for marked sessions are last-known rather than live (necessary: the host
  cannot be reached).
- An agent can still declare a custom resume command "not YOLO" inaccurately; Farhelm shows the command itself so you
  can judge (necessary: arbitrary shell commands cannot be proven safe).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to fix all thirteen.
