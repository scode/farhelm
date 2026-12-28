# Should we schedule another round of usability work after Browse?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of user-experience-tweaks
- Commit: 30bc61b4a7130588d67eb033b3cb65dd6d8f023f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Now that keyboard navigation, folder browsing and tunnel labels have landed, should we take on more, change direction,
pause or finish?

## As the user

I type `~/work/web` in Folder because I remember the beginning of a new project's name. Farhelm doesn't complete it. I
can back up to `~/work` and click Browse, but a large listing might omit the project.

## Decision

**Tentative.** Keep the effort open and finish the existing checks on scrolling to host problems and showing the
permission choices when replacing a session, along with the keyboard help. Schedule nothing new. Check the effort index
and retire resolved browsing, keyboard and tunnel findings during review. Decide separately whether to warn about
skipped names and ignore clicks on replaced folder choices. Making suggestions as you type would save steps, but Browse
usually works and the maintainer deferred completion. The extra steps still interrupt ordinary keyboard use. Large
listings are already tracked separately. Neither issue has a new deadline.

## Why

Browsing gives most people a way forward. Completion would need to find matching folders on the host and show them
alongside recent folders. The maintainer deferred it and nothing new establishes greater urgency.

## Where the members differed

All three agreed on timing from the start. C initially judged the gap small, then agreed with A and B that waiting still
costs keyboard users extra steps. That's the strongest case for acting sooner.

## Members' answers

### A, first answer

#### As the user

I can now reach my sessions by keyboard, browse to a project and see which way a tunnel runs. Smaller annoyances remain,
but none stops my work. The one I'd still notice most is typing half a path in Folder and getting no help finishing it.

#### Decision

Finish the session navigation follow-up, add the two small fixes from Q1 and Q2, and plan no new batch. Keep the effort
open for the maintainer to return to.

#### Why

The maintainer settled this today: "Keep this effort open. The maintainer will return to it." The same review added no
new batch. Nothing in the folder work changes that.

The three chosen tasks have landed, and the brief says to reassess before picking more. The remaining reports are
unverified, so naming the next ones now would mean guessing. Several other plans are also in progress.

Pausing or finishing would contradict the maintainer's instruction, and there is no reason to ask for that.

When the maintainer returns, I'd raise completion while typing first. It would also help with very large folders, and
the written promise of a completer is still unmet.

#### What the user would still run into

- Folder doesn't complete a half-typed new path. Nothing fundamental requires this, and keyboard users would plausibly
  be bothered. Removing it means asking the host for matching folders during typing. The maintainer has deliberately
  deferred it.
- Other reported annoyances stay unscheduled. Some are avoidable, but they need checking first.

#### Doubts

With no date or trigger for returning, the effort could sit untouched. That is the maintainer's call.

Option: A Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I'm starting work in a project I haven't opened in Farhelm before. I know it's under work and starts with "web". I type
that much in Folder and nothing helps me finish it, so I go back to the parent folder and browse. That gets me there in
a few extra steps. It's a regular annoyance for someone who works from the keyboard, but it doesn't stop me.

#### Decision

Finish the session navigation follow-up, plan no new batch, and keep the effort open for the maintainer's return.
Missing completion doesn't change that timing. It should be the first thing to consider when they come back.

#### Why

The gap was known when the maintainer wrote "Leave completion while typing for later", and nothing since then shows it's
more common or more harmful than it was. Browsing level by level has landed, so there is now a workable way around it in
ordinary folders. That makes waiting easier to accept than before.

Completion also needs its own design. It has to ask the host while I type, and fit the matches in with recent folders
without changing what Enter does. That isn't something to add to the running follow-up.

So this choice asks the maintainer for nothing new now. Removing resolved reports from the index is part of the ordinary
review.

#### What the user would still run into

- Folder doesn't complete a half-typed path. This is avoidable and would plausibly bother keyboard users. Removing it
  takes the design above.
- In very large folders, Browse can leave out the project too, so I need its full name. This is avoidable, already
  tracked, and much less common. The same work could address both.
- Other reported annoyances stay unscheduled until they are checked.

#### Doubts

None about waiting. If the maintainer doesn't return to the effort for a long time, completion waits with it. That is
their call.

#### What changed

My choice is the same, and all three of us now agree on it and on the limit. The chair's question made me separate two
things. "Avoidable" describes what a user still runs into. It isn't a reason to schedule the work now or to reopen a
decision the maintainer has just made. I also now give more weight to the new folder browser as a reason that waiting is
tolerable.

Option: A Confidence: confident Limits: avoidable

### B, first answer

#### As the user

After marking one session with the keyboard, I want to know how to reach the next one. When I jump to a host problem or
get a permission question during Replace, I want the relevant information visible immediately. Those are useful
finishing touches to the keyboard work.

#### Decision

Keep User experience tweaks open and finish the existing session-navigation follow-up. Leave the next batch for the
maintainer's return, including the decision about completion while typing.

#### Why

All three previously selected areas have landed. The running follow-up has a clear stopping point. It explains how to
reach the next session and checks two potentially hidden results, fixing only demonstrated failures.

The effort index still contains reports describing the old Browse behavior, including placement, immediate selection and
hidden-folder ordering. Reconcile those during the ordinary effort review so they don't get picked again. The remaining
reports are explicitly unverified.

The maintainer's latest direction leaves the effort open without requesting another batch. The two correctness questions
above can proceed independently.

#### What the user would still run into

Someone who knows the beginning of an unfamiliar project name still can't complete it from Folder. They can browse from
the parent in ordinary directories, but may be stuck when a large listing omits the project. This is avoidable and
plausibly bothersome. Addressing it would require matching names on the target host before cutting the results and
fitting those matches alongside recent folders. The maintainer explicitly deferred that work.

#### Doubts

None about the current planning boundary.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I know my new project's name starts with `web`, so I type `~/work/web` in Folder. Farhelm offers no matching folders
from that machine. I can usually back up to `~/work` and browse from there, but I'd prefer to finish the path from the
keyboard.

#### Decision

Finish the existing session-navigation follow-up and keep User experience tweaks open for the maintainer's return.
Request no new batch or scheduling commitment for completion.

#### Why

The maintainer expressly deferred completion when selecting this batch. We knew about the inconvenience then, and
nothing new establishes that it deserves earlier scheduling.

Keep the completion report open. The existing large-directory feedback entry addresses incomplete listings, a related
problem that deserves its own assessment. Neither needs another tracking entry.

Reconcile the resolved Browse, keyboard and tunnel reports with the effort index during ordinary review. That requires
no additional engineering plan. Handle Q1 and Q2 independently.

#### What the user would still run into

Partial paths still lack completion against the selected host. Keyboard users can plausibly encounter this whenever they
start work in an unfamiliar folder. Removing the inconvenience requires matching names on the host and integrating those
results with recent folders.

Browse can also omit the desired folder in a large directory. Completion might help, depending on how matching operates
within the directory-reading limits.

#### Doubts

None about waiting.

#### What changed

The distinction is between recognizing a material limitation and deciding when to address it. The other members now
agree on both. The appropriate action is to preserve the outstanding finding for reassessment, without reopening the
maintainer's scheduling decision.

Option: A Confidence: confident Limits: avoidable

### C, first answer

#### As the user

All three usability improvements selected for this pass—keyboard access to the session list, level-by-level folder
browsing, and clearer tunnel labels and errors—have landed, and the follow-up checking session-jump scrolling and
shortcut help is already running. There is no broken leftover in this batch waiting on a brand-new set of usability
tasks right now.

#### Decision

Continue with the existing session-navigation follow-up only, keep User experience tweaks open, and wait for the
maintainer before picking another batch.

#### Why

On 2026-12-28 (`#7167`), the maintainer explicitly recorded in `efforts/user-experience-tweaks.md`: "Keep this effort
open. The maintainer will return to it. This review adds no new batch beyond the specific follow-ups above." Proposing a
new batch now (B) would run counter to that same-day decision, draw from an unverified backlog whose index still needs
already-finished items pruned, and add to nine plans already queued in `TODO.md`. Pausing or finishing the effort (C) is
reserved for the maintainer and contradicts keeping it open. Letting `session-jump-visibility` finish—alongside Q2's
narrow dropdown fix if accepted—keeps execution focused until the maintainer returns to prune the index and choose the
next wave.

#### What the user would still run into

Remaining items in the effort's backlog—such as typed path completion (explicitly deferred), terminal scrollback and
copying rough edges, and other unverified wording or form annoyances—stay unscheduled until the maintainer returns to
pick the next batch. Nothing fundamental prevents scheduling them now; doing so would require verifying candidate
reports and planning another wave of PRs. Because the maintainer explicitly chose to hold off on adding a new batch here
today, leaving them for that reassessment is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

Keyboard session navigation, level-by-level folder browsing, and clearer tunnel labels have landed, and the follow-up
checking session-jump scrolling and shortcut help is already running. Even in ordinary directories, though, typing the
start of a new folder name in Folder still gives no completion—I have to erase the partial name and step through Browse
instead, and in a very large folder Browse may omit it too.

#### Decision

Continue with the in-flight session-navigation follow-up only, keep User experience tweaks open for the maintainer's
return, and request no new plan or scheduling change now. Treat Q1 and Q2 as independent fixes, and retire resolved
reports in the effort index as ordinary review bookkeeping.

#### Why

Agreeing that missing typed-path completion is avoidable and noticeable does not change when to schedule it or what this
effort review should request. On 2026-12-28 (`#7167`), the maintainer explicitly deferred completion while typing and
recorded: "Keep this effort open. The maintainer will return to it. This review adds no new batch beyond the specific
follow-ups above." Landing `#7164` added no new frequency evidence, `session-jump-visibility` is still in flight, and
`review_feedback_queue/browse-narrow-advice-does-not-work.md` tracks incomplete large-directory listings separately.

Reconciling `efforts/user-experience-tweaks/INDEX.md`—removing or narrowing resolved Browse, keyboard, and tunnel
reports while keeping `folder-field-never-completes-paths.md` open—is ordinary review bookkeeping and needs no separate
plan.

#### What the user would still run into

- Typing a partial new path in Folder still doesn't complete against the host, interrupting keyboard flow even in
  ordinary folders (and leaving users stuck in large directories where incomplete listings cut off). Nothing fundamental
  requires this; removing it means querying matching host folders during typing and integrating them with recent
  folders. Typical keyboard users would plausibly hit and mind this, even though timing stays with the maintainer.
- Other unverified rough edges in the effort index stay unscheduled until reassessment.

#### Doubts

None about keeping the schedule unchanged; when to revisit completion is the maintainer's call.

#### What changed

Nothing changed: all three members now agree on Option A, `confident`, and `Limits: avoidable`, on keeping Q1 and Q2
independent, and on handling index cleanup in ordinary review. Clarified directly that recognizing completion as a
material avoidable limit does not change the schedule or ask for any new plan while `session-jump-visibility` is in
flight and the maintainer's same-day deferral stands.

Option: A Confidence: confident Limits: avoidable
