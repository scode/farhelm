# Should an action that fails, is refused or is dropped always say so where you are looking?

- Outcome: confident
- Reserved: no
- Asked by: triage of 55 findings about failures that go unmentioned, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

You do something, it doesn't happen, and nothing tells you. Or the reason exists but is in a log, below the visible part
of a dialog, or on a screen that isn't open. For example:

- You click a file an agent printed, see “Downloading…” and open another session. The download is cancelled and nothing
  says so, then or later.
- A session is starting, which can take minutes. Meanwhile Farhelm doesn't let you update or remove any host, but it
  doesn't say so. You right-click a host and choose Update or Remove. The menu closes and nothing happens.
- You mark sessions and move them to a group while the list is filtered. One that stops matching the filter stays
  behind, and nothing says so.
- Delete takes longer than 20 seconds. Farhelm says that the list will show the result. If the Delete then fails, you
  are never told.
- An agent writes a command on a line of its own, between two sets of three backticks. The chat view leaves that line
  out without a word, and so does copying the reply.

Eleven come up in ordinary use now and then. The rest are rare or very rare.

The choices were to report all 55 (A), to leave out three about signing in to a host, updating it or removing it while a
session starts, as decided in November (B), to fix the eleven that ordinary use runs into (C), or to leave them (D).

## As the user

I click a file, see “Downloading…”, and switch to another session, because switching is what Farhelm is for. Later the
file isn't there. Did I miss the click? Or I choose Update on a host, the menu closes, and I assume it's updating. A
clear no is fine. Silence makes me believe something false.

## Decision

Fix all 55. Where the action can simply go ahead, it does: a download finishes in the background when you switch
sessions, and all marked sessions move to the group. A line that was left out of a reply is shown and copied. Everything
else that is refused or dropped is reported where you acted, or in the notifications if you have moved on.

This reverses the November decision that Sign in, the button for a host that wants a password or key, may do nothing
while a session starts. It will at least say why it can't be used.

What you would still run into:

- Update, Remove and probably Sign in still can't be used on any host while a session starts, but now they are greyed
  out and say why. This is avoidable by blocking only the host involved, and small, because few people maintain hosts in
  those minutes.
- Quitting Farhelm ends a download. This is small, because you chose to quit.
- After a lost connection the outcome may stay unknown for a while. This is necessary.

## Why

Not failing silently is one of Farhelm's principles, and in most cases the reason already exists and is thrown away. The
November decision was made when launches took a moment; a launch into a new sandbox takes minutes. It is about 3,070
lines.

## Where the members differed

All three wanted all 55 at first. One wrote “other”, which the script counts as a different answer, but it is the same
decision with an addition: downloads, and the save window of a settings export, should survive leaving their page. The
part about downloads was added to the option after the council had answered. They differ on Sign in during a launch: one
would let it work, the others would show why it can't. The best argument against it is that some of these are very rare.

## Members' answers

### A, first answer

#### As the user

I click a file, see "Downloading…", and switch to another session, because switching is what Farhelm is for. Later the
file isn't there. Or I choose Update on a host, the menu closes, and I assume it's updating. I would care about both. A
clear "no" is fine, but silence makes me believe something false.

#### Decision

Fix them all. Where the action can simply go ahead, do that instead of reporting that it was dropped: a download
finishes after I switch sessions, marked sessions all move to the group, and Sign in works during a launch.

#### Why

"Don't fail silently" is a core principle, and the maintainer has already ruled that late notices reach the bell. For
most of these the reason already exists and only has to be shown.

A message about a cancelled download would treat the symptom. The download stops only because it belongs to the terminal
view, and nothing fundamental requires that. Sign in is blocked because a retry can drop a working connection, but a
host waiting for sign-in has none.

The November ruling on Sign in was one entry in a list approved as a whole. Launches that take minutes make it worth
reversing.

#### What the user would still run into

- **Host commands during a launch:** Update and Remove still wait until the launch ends, now greyed out with the reason.
  That is avoidable by blocking only the host involved. It is small, because few people do host maintenance in those
  minutes.
- **Closing Farhelm** still ends a download. That is small, because the user chose to quit and can download again.

#### Doubts

This reverses a recorded outcome. Letting downloads continue also changes a written rule and may cost more than the
estimate. If it does, a notice is the minimum. I confirmed the reason for blocking Sign in from the code, not by running
it.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I start a download and switch sessions to answer an agent. Later I can't find the file. Did I miss the click? Did it
save somewhere else? Do I have to sit watching the download next time?

While a sandbox starts, I also want to deal with another host. If Sign in looks available and does nothing, I'll
probably press it several times.

#### Decision

Fix all 55. Complete accepted work where possible, and explain refusals, interruptions and partial results where I acted
or in the bell if I've moved on. Keep reply text intact when displaying and copying it.

#### Why

I shouldn't have to watch a session to find out whether an action worked. I'd let an ordinary download continue across a
session switch and report where it finished.

Filtering should neither cancel work already accepted nor silently change what a confirmation covers. A late Delete
failure belongs in the bell, including any files left behind.

November's assessment already acknowledged that Sign in could be blocked for a while. I'd reverse that discard anyway.
The reason is already available, and reporting it in the sidebar alongside the other host refusals is straightforward.
No need to allow concurrent operations.

#### What the user would still run into

An interrupted connection can leave the actual outcome unknown. That's necessary. Say so and update the notice if a
result arrives later.

A refusal I can already see needn't produce a second notification. Repeated failures should remain individually
inspectable without covering the terminal.

#### Doubts

None about changing the November outcome. A confirmed action disappearing is also a different matter from accepting a
drag behind a dialog.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I click a file an agent produced, see "Downloading…," and switch to another session to keep working while a large file
transfers over a slow link. Later I check Downloads and nothing is there—switching sessions silently killed my download.
While a new sandbox takes two minutes to start, I right-click another host in the sidebar or click Sign in, and nothing
happens at all; I cannot tell whether the app froze or my click missed. I move marked sessions to a group, confirm a
slow delete, or pick a file in the Mac Export save dialog after closing Settings, and it silently drops the work. Silent
failure is worse than an error: it leaves me believing something happened when it didn't.

#### Decision

Fix all 55 findings so no failed, refused, or dropped action stays silent—including Sign in and host menu commands
during a launch—and let started file downloads outlive switching sessions or tabs, and Mac export Save panels outlive
Settings closing, finishing in the background and reporting their outcome in notifications instead of being cancelled.

#### Why

A user should never have to sit staring at one terminal for minutes just to keep a file download alive. Checking the
code shows saving and opening already happen entirely in the helm; switching sessions cancels a download only because
the GUI stores the task handle on the mounted terminal view. Moving download ownership above the terminal (and keeping
an open export Save panel alive outside the Settings page) fixes the root cause rather than merely announcing an
avoidable cancellation. Reversing the November 21 discard for Sign in and the host rail is warranted now that sandbox
launches take minutes and other sidebar buttons already explain themselves during a launch. Option C would leave 44 real
silent drops, including dead quick-launch shortcuts after dismissing a notice, silent late delete/stop failures, and
unconfirmed tab closes that leave background programs running.

#### What the user would still run into

- Quitting Farhelm still interrupts an in-progress download or upload (necessary: the embedded transfer process stops
  with the app).
- If an agent exits or disconnects before an upload finishes, Farhelm cannot type the path into a dead terminal and
  instead shows where the file landed (necessary).
- Outcomes of background actions after you moved on appear in notifications rather than stealing focus from active work
  (necessary).

#### Doubts

The maintainer previously discarded the Sign in finding in a quick November 21 batch; if they still prefer ignoring Sign
in during launches, those three rail items could be excluded, though leaving Sign in silent beside sidebar buttons that
do explain themselves is inconsistent.

Option: other Confidence: confident Limits: necessary

## Maintainer review

> Yeah, this is pretty much a basic principle of not silently failing in ways that leave the user completely clueless
> about what happened or possibly even not realizing that something went wrong. The only reason not to fix any such
> things would be a rarity/consequence versus extreme complexity tradeoff.

In triage the maintainer chose to fix all 55. The option didn't say that the save window of an export must survive
closing Settings, or that a launch should block only the host involved.
