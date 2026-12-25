# Should every message that says something untrue, or gives advice that can't work, be corrected?

- Outcome: confident
- Reserved: no
- Asked by: triage of 98 findings about wrong messages and advice, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

The app's messages, labels and hints describe something that isn't so, call the same thing by two names, or tell you to
do something that doesn't help. For example:

- You open a session on a host that can't be reached. The card says “The session is still running there”, although the
  session had ended.
- The host's answer to a launch got lost. Farhelm says “Not launched”, but the session is running.
- You change a container recipe and save. Farhelm still calls it ready, and new containers use the old image without
  your packages.
- A sandbox setup failed for good, and the error says to run setup again.
- Your own computer is called by two different names in different places.
- Farhelm's page on GitHub and its documentation still advertise Cursor, which Farhelm no longer supports.

Sixteen are visible every time you are in that place, and thirty now and then. The rest are rare, mostly because
something else has to go wrong first.

The choices were to fix all 98 (A), to fix the 66 that need up to about 40 lines of code (B), to fix the 46 that
ordinary use runs into (C), or to leave them (D).

## As the user

I believe what Farhelm tells me. If it says “Not launched”, I launch again, and now two agents work in the same folder.
When something breaks, I read the message closely and do what it says. Two names for my own computer cost me little, but
they teach me not to trust the words.

## Decision

Fix all 98, each with the smallest correction that makes it true. Where Farhelm can't know what happened, it says that
and doesn't guess.

What you would still run into:

- After a lost connection, Farhelm can sometimes only say that something may have started. This is necessary.
- A changed container recipe still waits for you to press Rebuild. This is avoidable but small, because Farhelm now says
  that the image is out of date, and somebody may want to keep using the old one.
- After you uninstall Farhelm from a host, a small file that connected Grok or Antigravity to Farhelm may have to be
  deleted by hand. This is avoidable but small.

Fixing only the ones that need little code (B) was turned down because it leaves out the worst, such as “Not launched”
for a session that is running.

## Why

Wrong advice turns an ordinary failure into a trap. The maintainer had answered the same question twice before with “fix
them all”. Most fixes change only words; about a third need Farhelm to find out or pass on what really happened. A
shared cause runs through many of them: the message is worded where it is shown, not where the failure is known. It is
about 3,830 lines.

## Where the members differed

All three chose this in their first answers, so there was no debate. The best argument against it is the size, for some
messages that few people see.

## Members' answers

### A, first answer

#### As the user

I believe what Farhelm tells me. If it says "Not launched", I press Launch again, and now two agents work on the same
prompt in the same folder. If a recipe says "ready", I go looking for my missing package in the wrong place. Smaller
slips, such as "1 CPUs" or two names for my computer, cost me nothing much, but they teach me not to trust the words.

#### Decision

Fix them all, each with the smallest correction that makes it true. Where Farhelm can't know what happened, it says so
and doesn't guess.

#### Why

The worst cases are the ones the cheaper options leave out. B leaves "Not launched", the recipe that looks ready and the
ended session that "is still running". C leaves a Replace that says "Not launched" while the new session runs, which is
rare but also invites a duplicate agent.

Most fixes are long lists of simple wording changes, not new behavior. The maintainer has answered this kind of question
the same way at least three times. A shared cause should be fixed once: the part that knows what happened should supply
the reason.

#### What the user would still run into

- **Edited container recipe:** Farhelm says the image is out of date, but I still have to press Rebuild. That is
  avoidable by rebuilding at the next launch, which would change the rule for when recipe edits take effect. It is small
  once the warning is visible, and cloud snapshots already work this way.
- **Lost answers:** sometimes Farhelm can only say "this may have started". That is necessary, because the host's answer
  never arrived.

#### Doubts

About half are seen only after something else went wrong. If one of those turns out to need new machinery, plainer
wording is enough. A few rest on outside behavior that nobody observed.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I launch an agent and get “Not launched.” I try again. Now two agents are working in the same folder. Next time I get
that message, I'll have to go looking for the session before I trust it.

I'd also be puzzled if I rebuilt my working environment around a new package, saw “Ready,” and started a container
without it.

#### Decision

Fix all 98. Say what Farhelm knows, distinguish an uncertain outcome from a refusal, and offer advice that works in the
situation shown.

#### Why

An error message is often the only information I have for deciding what to do next. Being wrong precisely when something
else went wrong is particularly costly.

The launch example checks out. The host can carry on after losing the connection, and Farhelm already distinguishes that
outcome for requests from agents. The desktop loses the distinction. The container image also records the inputs it was
built from. Farhelm can tell me my edits haven't taken effect without changing when it rebuilds.

I'd carry those facts through to wherever they're shown. Elsewhere, a few words suffice. The 40-line cutoff would leave
some of the most consequential mistakes.

#### What the user would still run into

A disconnected host can't always tell Farhelm whether a session started or is still running. That's necessary. Show the
last known state where available and explain what remains uncertain.

Recipe edits still wait for a build. That's an intentional way to keep using an existing image, and the corrected
wording should make the choice clear.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I rely on Farhelm to tell me what is running, what failed, and what to do next. If an unreachable session card says
"still running" right under "Exited," or a lost launch reply says "Not launched" when the agent actually started, I end
up starting a duplicate agent on the same folder. If I edit a container recipe and Farhelm still marks it Ready while
launching old images without my new packages, I waste time debugging the wrong problem. And when something breaks—a slow
sandbox deletion, a failed setup, an uninstall on Linux—that is the exact moment I read the message closely and follow
its advice. Telling me to retry something permanent, close a dialog that actually denies my request, or run an installer
that refuses Linux turns a routine failure into a trap.

#### Decision

Fix all 98 messages, labels, and hints so every one tells the truth and gives advice that can actually work, including
updating Farhelm to check or carry the real state where it currently guesses wrong.

#### Why

Users judge reliability most harshly when something goes wrong, which makes Option C backwards: it leaves the error-path
lies intact. Option B's 40-line cutoff drops the highest-impact untruths—edited container recipes still saying Ready,
lost launch replies claiming Not launched, slow deletions reported as refused while the machine is being destroyed,
local sessions unsearchable under "local," and long recipe labels hiding billed sandbox sizes. The shared root cause is
wording errors in the UI instead of carrying the actual fact from where the failure happened. Fixing all 98 is roughly
3,800 lines spread across small, independent changes (~40 lines on average) with low inherent complexity, matching the
maintainer's earlier "fix them all" rulings.

#### What the user would still run into

- When a connection drops after a launch or feedback request is sent, Farhelm can only say the outcome is uncertain
  until connectivity returns (necessary: no one can know whether the host received it).
- When a host is unreachable, Farhelm can only show the session's last-known state (necessary: the host cannot be
  queried).
- On uninstall, Goose embeds Farhelm's reporter inside its own conversation history, so uninstall can only warn about it
  (necessary). If uninstall only warns about leftover Grok and Antigravity hook files instead of deleting unmodified
  ones Farhelm created, users who opted into those hooks and later uninstall still face a small manual cleanup step
  (avoidable, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to fix all 98.
