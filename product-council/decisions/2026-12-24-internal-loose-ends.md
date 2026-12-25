# Should these internal loose ends be tidied, although nothing goes wrong today?

- Outcome: confident
- Reserved: no
- Asked by: triage of 12 findings about internal loose ends, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Nobody using the app would notice any of these. Each is something in the code that could cause trouble if something else
changed later, or if saved data were forged. For example:

- One message that asks a host to build a sandbox is put together separately from all the others. If somebody changes
  the format later, they could overlook it.
- A template named “heading” has the same internal name as the title above the list of templates in the launcher. No
  visible problem is known.
- While a sandbox is being built, the launcher shows an animation. It keeps running unseen after you close the launcher.
- Farhelm would accept its own saved session state even if somebody had tampered with it and put a huge message in,
  which would use a lot of memory.

Today nothing goes wrong that a user would see.

The choices were to fix all twelve (A), to fix five small ones (B), or to leave them (C).

## As the user

I could plausibly name a template “heading”, and I'd expect it to behave like any other. If I start a build and switch
away, I don't want a hidden window to keep using my battery. I can't think of a situation where I'd notice any of the
others.

## Decision

Fix six: the five small ones in B, which include the first and the third example, and the template named “heading”. For
the user, almost nothing changes. The unseen animation stops.

The other six stay. In two of them something small can happen: a tiny file is left behind after a rare failed cleanup,
or some memory is used for a moment. Both could be avoided, and both are small, because nobody would notice.

Checks against saved sessions that somebody tampered with were turned down. Only a person with full access to your
account could do that, and they could already do anything there.

## Why

The six need up to about 25 lines each and about 80 in all, and each removes a small trap for the next change. The
largest of the others would move about twenty phrases that are correct today, for about 200 lines.

## Where the members differed

One first wanted all twelve, one the five, and one the five and the template. After the debate all three chose the same
six. The script reports no majority because all wrote “other”. The option the maintainer saw was extended with the
template after the council had answered. Nobody showed that the name “heading” causes a visible problem, which is the
best argument against including it.

## Members' answers

### A, first answer

#### As the user

I can't come up with a realistic situation where I'd notice most of these. The nearest is a menu item that says "sandbox
or container" when Farhelm knows which one I have. I'd understand it and move on. Nobody is going to forge Farhelm's own
saved session state on my machine.

#### Decision

Fix the five small ones and drop the rest.

#### Why

The five are cheap, and each removes a trap or a small waste:

- **Hidden animation:** it does pointless work, and Farhelm should stay light. The maintainer fixed a similar one
  before.
- **Import check:** it reads files that may come from someone else, and it promises more than it does.
- **Saved refusal:** I confirmed that Farhelm can write one kind but not read it back. Nothing saves that kind today,
  but a later change could easily trip over it.
- **Build request:** the shared format already exists, so using it is about five lines.
- **Screen text:** this is a small correction to the text used to work out an agent's status.

The other seven cost more than they return. Two guard against forged or damaged saved state, which the maintainer called
low value. Forging it takes access to your own account, so it crosses no security boundary. The others need rare timing,
leave a tiny file, or only move wording around.

#### What the user would still run into

- A menu or hint may name both sandboxes and containers when only one applies.
- A tiny leftover file may remain after a rare failed cleanup.

Nothing fundamental requires either, but a typical user wouldn't be bothered.

#### Doubts

One dropped item concerns an agent message over 4 MB. Farhelm already discards such a message and says so, but could
mistake its tail for a new one. I found no realistic case, but if one appears, it deserves its own fix.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I could plausibly name a template "heading", and I'd expect it to behave like any other. I can't come up with a
realistic situation where I'd notice the other six.

#### Decision

Take B and add `trailing-launcher-template-heading-id-collision`. Leave the other six out.

#### Why

The template fix is about six lines, and an ordinary user can trigger the problem just by choosing a name. Search
results already keep template names separate from Farhelm's own labels, so this applies the same standard to the list
beside them.

The other six don't earn their cost:

- **Sandbox and container wording:** it is correct today, and moving about twenty phrases changes nothing for users.
- **Oversized agent message:** its tail can't pass for a message of its own, so what remains is a limited, temporary
  buffer.
- **Late acknowledgement:** it has no visible effect and would mean changing a process that outlives releases.
- **Leftover profile record:** it is a tiny file after a rare failure.
- **The two forged-state checks:** the maintainer accepted an assessment calling these low value.

#### What the user would still run into

A tiny leftover file may remain after a rare failed cleanup. Nothing fundamental requires it, but a typical user
wouldn't notice it.

#### Doubts

If a third kind of environment is added, the scattered wording will need updating then.

#### What changed

I added the template item, because it is cheap and starts from something a user can really do. I also withdraw my
earlier doubt that the tail of an oversized message could be mistaken for a new one. C's argument for fixing all 12
leans partly on that and on menu wording that has since been fixed.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I start building a sandbox recipe, launch something else and switch away. I expect the build to continue, but an
invisible progress indicator shouldn’t keep waking the app. If I return after a failed launch, I want my choices intact.

I can also imagine saving a template called `heading`. I wouldn’t expect that name to be special.

#### Decision

Take B and also separate the template named `heading` from the heading above it. Leave the other six findings alone.

#### Why

The hidden animation is a real cost today. The launcher can remain alive behind a failed-launch notice indefinitely.
Settings already demonstrates how to stop the animation while retaining the view.

The other four repairs in B close simple inconsistencies in existing checks or representations. Imported configurations
deserve particular care because they can come from another machine. The template collision is equally straightforward to
prevent, without restricting anyone’s choice of name.

I’d leave the extra checks on forged internal session state alone. I found no ordinary route to producing those
oversized values. The oversized agent-message finding is more interesting, but accepting a fragment as a separate
message requires unusual output. Distinguishing it from a complete message after lost output also complicates recovery
across restarts.

#### What the user would still run into

A failed cleanup coinciding with session removal can leave a tiny internal record behind. Removing it would require
distinguishing cases where later cleanup is still possible. Discarded typing after a program exits can also be
acknowledged late under unusual timing. Neither has an established visible effect. Oversized output can still consume
bounded temporary storage while being discarded.

#### Doubts

I’d reconsider the oversized-message case if ordinary agent output could make Farhelm act on a discarded fragment or
lose conversation history.

Option: other Confidence: confident Limits: small

### B, final answer

#### As the user

I might start a sandbox build, launch another session and leave Farhelm in the background. I’d expect the build to
continue without an invisible animation consuming resources. I also expect any permitted template name, including
`heading`, to work normally.

#### Decision

Take B plus `trailing-launcher-template-heading-id-collision`. Leave the other six findings alone.

#### Why

The hidden launcher can keep its animation timer running indefinitely. The other four repairs in B correct
straightforward inconsistencies using existing mechanisms.

The template and its heading share an identity today. Giving them distinct identities is exceptionally cheap and removes
a known source of ambiguity without restricting names. No released-build failure or accessibility problem has been
established.

The remaining provider wording is accurate. Centralizing twenty phrases would cost substantially more than estimated.
The terminal host has particularly high compatibility obligations, and its delayed acknowledgement has no demonstrated
visible consequence. The two additional saved-state checks address crafted data with no established ordinary route to
producing it.

#### What the user would still run into

A failed cleanup coinciding with session removal can leave a tiny internal record. Removing it would require recognizing
when no later cleanup is possible. Oversized agent output can temporarily occupy unnecessary but bounded memory.
Avoiding that would require distinguishing discarded lines from recovery after missing output, including across
restarts. Typical users are unlikely to notice either.

#### Doubts

None.

#### What changed

I retain the template correction because its cost is negligible, even without evidence of a visible failure. The
clarification about oversized messages strengthens my decision to leave that code alone. A truncated object from
ordinary protocol output cannot supply the complete new message the finding worried about. The reported session-menu
wording has also already been corrected.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

The brief says nothing goes wrong today, but several of these already affect me: a hidden launcher can keep animating in
the background and draining CPU and battery; naming a launch template "heading" breaks its row in the launcher; an agent
emitting a huge output line can bloat saved state or have the tail of that discarded line misread as a real message; and
a session's menu says "suspend its sandbox or container" even when Farhelm knows which one it is, without saying the
whole environment is suspended.

#### Decision

Fix all 12. Stop the hidden launcher's animation, prevent a template named "heading" from colliding in the launcher,
discard oversized agent output cleanly instead of re-buffering or parsing its tail, fix and centralize the
sandbox/container wording, clean up stranded profile records and late terminal discard acknowledgements, and tighten the
remaining import, wire-type, saved-refusal, tab, and restore checks.

#### Why

Option B drops real user-reachable bugs and cheap hygiene fixes: the 6-line `"heading"` element-ID collision
(`start.rs:763`), the `Lines::feed` bug overloading `skipping` (`runtime.rs:445-492`), the `menu.rs` wording regression
and provider hardcoding across ~10 GUI files (Principle 12; note this is closer to ~60–100 lines than the brief's ~10),
`terminal-host`'s missing immediate discard (important because running hosts outlive releases), and permanently stranded
`.codex-profile` records. Total work for all 12 is small (~300–350 lines) and low inherent complexity. The two
forged-checkpoint bounds checks (`trailing-checkpoint-launch-plan-unbounded`,
`trailing-acp-restore-skips-filtered-option-bounds`, ~60 lines combined) have low standalone value under Principle 10,
but `AcpDriver::restore` already validates restored blobs and normal launches already cap initial prompts at 64 KiB, so
closing those two small gaps in existing validation is cleaner than leaving it half-enforced.

#### What the user would still run into

None.

#### Doubts

The two saved-checkpoint bounds checks (~60 lines) only matter for corrupt or same-account-crafted state and could be
dropped if the maintainer prefers not to extend same-account defensive validation. Also,
`trailing-hardcoded-provider-wording-outside-env-ui` spans ~10 GUI files—simple, but larger than the brief's ~10-line
estimate.

Option: A Confidence: confident Limits: none

### C, final answer

#### As the user

If I start building a sandbox recipe and switch away, a hidden launcher shouldn't keep animating in the background and
wasting CPU and battery. And if I happen to name a launch template "heading", I wouldn't expect that ordinary word to
clash with the launcher's own section title. Beyond those, I wouldn't notice any of the remaining internal loose ends.

#### Decision

Take Option B's five small fixes and add `trailing-launcher-template-heading-id-collision` (separating a template named
"heading" from the section heading above it), fixing 6 of 12 and dropping the other 6.

#### Why

Option B's five fixes are small and remove real waste or subtle traps (background animation waking the app, untrusted
import schema whitespace check, unreadable saved refusal kind, hand-written build JSON, tab-over-styled-blanks screen
text). `trailing-launcher-template-heading-id-collision` is ~6 lines in `start.rs:763`, matching `search_option_id`
right beside it, and avoids two sibling interactive elements sharing one `GlobalElementId`. The other six don't pay for
themselves: checking current `menu.rs` confirmed the session-menu wording regression is already fixed, leaving ~200
lines of moving accurate wording; a proper suffix of a valid JSON object cannot itself be a valid JSON object
(`runtime.rs:421-428`), leaving only a bounded temporary buffer while changing `Lines` complicates restart state;
`terminal-host` has a strict change policy because running copies outlive releases; the stranded `.codex-profile` record
requires a rare race plus an unlink error; and the two forged-checkpoint checks guard only same-account state (Principle
10).

#### What the user would still run into

A rare cleanup race plus unlink failure can leave a tiny internal file behind; discarded typing after a program exits
can be acknowledged late in a narrow race; and an oversized agent line uses a bounded temporary buffer while being
discarded. Nothing fundamental requires these, but none has a noticeable effect on a typical user.

#### Doubts

None.

#### What changed

Changed from Option A to Member B's exact position (Option B plus `trailing-launcher-template-heading-id-collision`).
Re-checking the repository confirmed the chair's and Member B's facts: `menu.rs` already uses
`environment.ui.stop_and_suspend_help`, an oversized JSON object's tail cannot parse as a whole JSON object,
`terminal-host` shouldn't be churned without user harm, and the two forged-checkpoint checks aren't worth adding under
Principle 10.

Option: other Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to fix the six.
