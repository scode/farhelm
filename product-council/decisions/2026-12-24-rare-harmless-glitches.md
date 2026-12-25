# Can these rare glitches with small consequences stay as they are?

- Outcome: tentative
- Reserved: no
- Asked by: triage of 90 findings about rare glitches, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

These 90 are real, but small: a label that is wrong for a moment, a line cut short in a tiny window, a vaguer error than
possible. Nearly all need unlucky timing or an unusual setup, and no work is lost. For example:

- A session's title is hidden when the sidebar is at its narrowest and the session's sandbox is going to sleep.
- The same leftover container is listed twice when you added the same machine twice under different addresses.
- Pressing Home or End works in some menus but not in others.
- A web address that a program itself broke over two lines opens only its first part.
- After a restart, the last old line and the first new line can be copied as one.

Two could come up now and then: the broken web address, and short messages in the launcher that a screen reader might
read twice. The others are rare or very rare.

The choices were to fix all 90 (A), to fix the 39 that need up to about 30 lines of code (B), or to drop them all, which
means leaving the app as it is (C).

## As the user

I'd almost never meet one of these. When I did, I'd try again, switch to another session and back, or not notice.

## Decision

The recommendation is to leave all 90 as they are.

What you would still run into, all of it avoidable, and most of it rarely seen:

- A web address that a program broke over two lines opens only its first part. You can copy it.
- Home and End don't work in some menus. The arrow keys do.
- A selection made while old terminal lines are loading, or just as output scrolls, can copy other text than you see.
  You can copy again.
- An unusual combination of templates can start an agent in your home folder and not in the one you meant.
- If a session failed to start, and you rename it and start it again, it can disappear from the list. It had no
  conversation yet, so only its name is lost.
- Labels that are wrong for a moment, lines cut short in tiny windows, and vaguer errors than possible.

Fixing the small ones (B) was turned down because size says nothing about how much a glitch matters: 30 of those 39 are
very rare, and each fix still needs tests and review.

## Why

None of these loses work or weakens security, and most need two unlucky things at once. Fixing all of them takes about
3,710 lines, and fixing the small ones about 930, all of which has to be kept right afterwards.

## Where the members differed

The first answers fixed three, about 50 and none. Facts from the chair showed that the three need something nobody has
seen, and that member came around. Two would now drop all 90. The third, unsure, would fix four: both selection
problems, the wrong folder and the lost session. The best argument against dropping everything is that copying other
text than the user selected gives no sign that it happened.

## Members' answers

### A, first answer

#### As the user

I'd never notice most of these. Three are different:

- An agent asks for permission, I answer, and the question stays there with dead buttons. Switching sessions and back
  frees it, but nothing tells me so.
- A program breaks a long web address over two lines, and clicking it opens the wrong page.
- On a Mac, unpacking an archive inside a checkout may make Farhelm refuse to restart that session for good.

#### Decision

Fix those three and drop the other 87. For the Mac one, first run the one-minute check on a Mac, and fix it only if it's
real.

#### Why

Being stuck isn't a harmless glitch. The maintainer recently wrote about how infuriating it is to be left in a "weird
wedged state that you don't know how to get out of". The dead permission question was queued as high severity for that
reason.

The broken address belongs with the link fixes in Q1. Farhelm already joins file paths broken this way, so users can't
guess why addresses fail.

Together they cost about 180 lines: `refused-permission-answer-locks-ask-bar`, `program-broken-address-opens-first-row`
and `mac-older-mtime-disowns-checkout`.

B picks by size, not by what matters. It spends about 930 lines on things almost nobody sees and leaves out all three of
these.

#### What the user would still run into

- Home and End don't work in some menus. Avoidable, for about 50 lines. The arrow keys work.
- Screen readers may read some status lines twice. Avoidable, for about 80 lines. Nobody has listened yet, and a wrong
  fix could silence them.
- Always allow can fail silently if the host disconnects at that moment. Avoidable, for about 70 lines. Very rare, and
  you'd be asked again.
- Other brief glitches of the same kind. All are avoidable, and few users would meet one.

#### Doubts

None of the three was seen in the running app. The maintainer may prefer to drop everything.

Option: other Confidence: unsure Limits: small

### A, final answer

#### As the user

I'd almost never meet one of these. When I did, I'd try again, switch away and back, or not notice.

#### Decision

Drop all 90.

#### Why

The new facts undo my case for the three I wanted to fix:

- **Dead permission buttons:** this needs an agent that has stopped reading while thousands of messages wait for it.
  Switching sessions frees the question.
- **Broken web address:** no supported agent was found that prints one this way without marking it as a link. Showing no
  link instead would remove some correct ones.
- **Mac checkout refusal:** it affects only a session whose first setup was interrupted, and depends on Mac behavior
  nobody has confirmed.

Option B picks by size. It spends about 930 lines on 39 fixes, 30 of them for very rare problems. The maintainer's rule
about cheap fixes was for small polish, and recoverable races were simply discarded.

#### What the user would still run into

- Home and End don't work in some menus. Avoidable, for about 50 lines. The arrow keys work.
- A selection made while old lines reload, or just as output scrolls, can copy the wrong text. Avoidable, for about 190
  lines. The highlight visibly slides in the first case. You can copy again.
- A session that never started can disappear after you rename it. Avoidable, for about 80 lines. Only its name and entry
  are lost.
- Other brief glitches, all avoidable and rarely seen.

#### Doubts

Copying the wrong lines is the one I'd reopen first. In the scrolling case nothing shows that the copy is wrong.

#### What changed

I moved from fixing three to dropping all. The facts from the chair changed my mind, along with C's point that each
small fix still needs tests and review. B is right that acting on what's on screen matters more than size, but the cases
B names are too rare or too easy to recover from.

Option: C Confidence: confident Limits: small

### B, first answer

#### As the user

I can live with a clipped title or an extra arrow-key press. I’d be much less forgiving if I copied a command and got
different lines, answered a permission question and couldn’t answer again, or launched an agent expecting a project
folder and found it working in my home directory.

#### Decision

Take B’s inexpensive fixes. Also fix both incorrect-selection cases, silent approval and launch failures, stuck
permission answers, the frozen pane after failed tab closure, the wrong working folder from stacked templates, loss of a
renamed interrupted session, misleading lost-input warnings, and the line incorrectly joined across Restart.

#### Why

The 30-line guideline is useful for presentation polish. It gives poor answers when applied to whether an action does
what the user saw.

Both selection findings involve the relationship between the displayed screen and arriving scrollback. Address them
together with the cleared-scrollback finding in Q1. A slow connection can make the selection problem last longer than a
single frame.

A permission refusal should leave a usable question. A launch mustn’t inherit the home folder from a discarded sandbox
choice. Retrying an interrupted creation shouldn’t erase a name the user gave the session.

#### What the user would still run into

The remaining cases include cramped layouts, inconsistent menu keys, stale notices and settings, recoverable launch,
transfer and cleanup failures, background retries, and unusual reconnect or terminal-display glitches. Removing them
would require separate changes to those workflows. Most need overlapping failures, unusually large transfers or very
constrained windows.

A program’s deliberate line break can still split a printed address. Guessing whether adjacent text belongs together can
also open the wrong page. Repeated screen-reader announcements remain unconfirmed and merit listening before changing
them.

#### Doubts

Some findings labelled harmless deserve individual verification, particularly the possible permanent loss of Restart
after changing a checkout’s timestamps on Mac.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

I’m unlikely to care about most of these. I can tolerate an occasional awkward label or an extra keypress. I would care
if I selected a command from a terminal and copied different text, or if an agent started working in my home directory
because a combination of templates lost the intended folder.

#### Decision

Fix the two selection problems, the incorrect working folder, and the loss of a renamed session on retry. Drop the
other 86.

#### Why

Keep these four findings:

- `selection-slides-during-scrollback-resend`
- `selection-off-by-rows-during-scroll`
- `stacked-host-template-keeps-environment-home`
- `renamed-interrupted-create-refuses-its-retry`

The selection problems share a cause with the clearing issue in Q1. A visible selection should continue naming the
displayed text while history arrives. A slow connection can stretch the period of incorrect numbering.

The template problem sends an agent to the wrong directory. An approval card sometimes makes that visible, but users can
authorize agents to create sessions without asking.

A renamed session contains something the user made, even if its agent never started. Retrying creation should preserve
the name or leave the entry intact for the user to resolve.

#### What the user would still run into

Occasional misleading labels, incomplete menu navigation, stale notices, failed actions requiring a retry, and glitches
around reconnects remain. A blocked permission question may require switching sessions. Programs that insert their own
line breaks can produce incomplete links. These are avoidable through separate fixes, although reconstructing arbitrary
line breaks reliably is inherently ambiguous.

#### Doubts

The selection fixes may require changes to how terminal history is transmitted. Their combined complexity matters more
than their estimated size.

#### What changed

C persuaded me to abandon the blanket 30-line cutoff. The chair’s evidence also greatly narrows the stuck-permission and
Mac checkout cases. I still disagree that every remaining case is harmless, particularly where Farhelm copies different
text or loses a user’s rename.

Option: other Confidence: unsure Limits: small

### C, first answer

#### As the user

I'm unlikely to ever notice any of these. Almost all require two unlucky events at the same time—like a host dropping at
the exact instant I click Always allow, a recipe being deleted while a build starts and my API key is cleared, or
shrinking a window smaller than its minimum size—and when one happens, nothing is lost and a retry or click recovers it.
Even the two marked occasional don't have clean wins: a URL broken manually across lines already shows its short
underline, and changing screen-reader status labels without testing VoiceOver or Orca risks silencing announcements
altogether.

#### Decision

Drop all 90 findings without changing Farhelm.

#### Why

Investing ~3,710 lines (Option A) in rare, recoverable glitches violates the principle against spending complexity on
rare problems with small consequences. Option B's mechanical 30-line cutoff still adds ~930 lines across 39 separate
code touches, tests, and reviews—30 of which are `very-rare`, including narrow races (which November 24 discarded) and
two rare terminal modes (`cursor-report-ignores-origin-mode`, `newline-mode-reported-but-ignored`, which November 21
ruled out). Even short guards in UI and async state machines carry ongoing maintenance and regression risk, and several
of these findings were never shown to occur in the shipped app.

#### What the user would still run into

All 90 rare glitches remain—for example, a prerelease Grok 2.x version being refused, a hanging start-at-boot command
failing an update, or a deleted filtered session retrying in the background until the filter clears. None is required by
anything fundamental, so all are avoidable in code, but a typical user is unlikely to hit them and none loses user work.

#### Doubts

A few of the 39 smallest items—such as accepting Grok 2 prerelease version strings (~12 lines) or not failing host
updates when optional lingering times out (~25 lines)—are genuinely trivial and low-risk, so a sensible person applying
the November 24 polish rule could choose Option B.

Option: C Confidence: confident Limits: small

### C, final answer

#### As the user

Almost every one of these requires two unlucky things at once—like an agent backing up megabytes of unread input, two
windows watching one tab, or shrinking a window past its minimum size—and none loses work or breaks security. Switching
sessions or clicking again recovers cleanly.

#### Decision

Drop all 90 findings without changing Farhelm.

#### Why

Every fact from the chair reinforces dropping all 90 under the rule against investing complexity in rare, recoverable
glitches. A's three exceptions don't clear the bar: `refused-permission-answer-locks-ask-bar` needs an unobserved 2 MiB
unread-input backlog and frees on a session switch; `program-broken-address-opens-first-row` isn't emitted by known
agents and refusing at the right margin breaks valid complete links; and `mac-older-mtime-disowns-checkout` affects only
interrupted first setups, not ordinary Restarts, while keeping files intact. B's ~50 fixes (~1,500+ lines) mix in
selection bugs already dropped as beyond polish budget, stacked-template approvals that already show the folder, and
Option B's 39 under-30-line tweaks—30 of which are `very-rare`, including narrow races and two rare terminal modes
already ruled out in November.

#### What the user would still run into

All 90 rare glitches remain—such as a Grok 2 prerelease string being refused, a hanging start-at-boot command failing an
update, or a selection visibly sliding during a scrollback resend. All are avoidable in code, but a typical user is
unlikely to encounter them and none loses user work.

#### Doubts

A tiny handful of the simplest 12–25 line items (like accepting Grok 2 prerelease versions or timing out optional
lingering) are genuinely low-risk, so a maintainer leaning toward Option B's small-polish rule could still pick them.

#### What changed

Held Option C. The chair's facts weakened both A's three picks (extreme triggers, regression risk on right-edge links,
no ordinary-Restart impact) and B's expanded list (already-dropped selection races and visible approval folders).

Option: C Confidence: confident Limits: small
