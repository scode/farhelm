# Should the places where Farhelm's written rules are wrong or contradict each other be corrected?

- Outcome: confident
- Reserved: no
- Asked by: triage of 61 findings about Farhelm's written rules, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Nobody using the app sees these. The written rules are what agents follow when they change Farhelm. Some describe
behavior that is gone, some contradict each other, and some lists of which rules belong to which code are incomplete.
For example:

- Farhelm shows announcements when it starts. One rule says that an announcement waits for another dialog to close,
  another that it waits for the next start. The app does the second.
- When a host has too many sessions to list, the app says that the list is incomplete. The rule quotes wording that the
  app no longer uses.
- Someone changing the credentials code isn't pointed to the rules on credentials.

No effect on users. An agent that follows a wrong rule could break something that works.

The choices were to correct 59 and leave two that hardly matter (A), to correct the 45 rules that are wrong or
contradict each other but not the lists (B), or to leave them (C).

## As the user

I never read these rules. I'd only notice if an agent followed a wrong one and an update removed something that worked,
such as a way to recover an old session.

## Decision

This has no visible effect on users. Correct all 61. The two that A leaves out cost about eight lines together, so
leaving them out saves nothing. One is a missing entry in a list. The other is a rule about old sessions that covers
fewer of them than a related rule does. The maintainer had kept it that way on purpose, so its meaning stays, and it
only gets a pointer to the other rule.

If a rule and the app disagree and it's the app that looks wrong, that is a question about the product and comes back to
the maintainer.

There is nothing left that a user would run into.

## Why

Agents take these rules as binding when they change Farhelm. If the lists are incomplete (B leaves them alone), someone
who changes the code for credentials isn't shown the rules on credentials. All 61 are about 1,100 lines, almost all of
them text.

## Where the members differed

One first left out the two small ones and said that including them would be fine too. After the debate all three include
them, and all three keep the narrower rule. The script reports no majority because all wrote “other”. The option the
maintainer saw was changed to all 61 after the council had answered. Nobody argued against correcting them.

## Members' answers

### A, first answer

#### As the user

I never read these rules. I would only notice if an agent followed a wrong one and changed something that worked, such
as when an announcement appears or what a recovery card offers. I'd want the rules to match the app I use.

#### Decision

Correct the rules, except the two that don't matter. Where a rule and the app disagree and the app behaves sensibly, the
rule changes and the app stays as it is.

#### Why

Agents must read these rules before changing Farhelm and are told to treat them as authoritative. A wrong rule therefore
causes wrong work, or wasted time over a conflict that isn't real. The maintainer has chosen to correct such text every
time it came up.

The lists matter too, which is why I reject B. They decide which rules an agent is shown. If the credentials code
doesn't point to the credentials rules, correct rules don't help. Most of these list fixes are a few lines.

The two left out are harmless. One is a missing reference in a comment. The other is a short rule about old sessions
that is narrower than the full rule, but the full rule is explicit and tested.

About a third of the total is removing an unused test script along with the rule that describes it. That is simple
deletion.

#### What the user would still run into

None.

#### Doubts

"The app is right" should be checked for each item, not assumed. If a correction would remove a promise users benefit
from, it should come back as a question. The two dropped items total about eight lines, so including them would also be
fine.

Option: A Confidence: confident Limits: none

### A, final answer

#### As the user

I never read these rules. I would only notice if an agent followed a wrong one and changed something that worked, such
as what I'm offered when an old session was interrupted.

#### Decision

Correct all 61. For `trailing-r-c6p0z-still-scopes-non-restartable`, keep the narrower sentence and add a pointer to the
wider rule that covers every old session.

#### Why

Agents treat these rules as authoritative, and the last two cost about eight lines together. Leaving them out saves
nothing worth having.

The narrower sentence about old sessions is true, and the maintainer chose to keep it. Its flaw is that someone reading
it alone could think an old session that can restart gets plain Replace. A pointer fixes that without reversing the
decision.

For the other rules, each correction should follow the intended behavior. If a rule and the app disagree and the app
looks wrong, that is a product question, not a wording fix.

#### What the user would still run into

None.

#### Doubts

None about the scope. A few items may turn out to hide a real product question, and those should come back separately.

#### What changed

I now include the two items I had left out. They are cheap, and one fixes a warning the rule checker reports today. I
don't agree with C that the old-session sentence contradicts the other rule. It is narrower, so it needs a pointer, not
a rewrite.

Option: other Confidence: confident Limits: none

### B, first answer

#### As the user

I wouldn’t see the written rules. After an upgrade interrupts an older session, though, I’d care if a later release took
away an option I’d previously had to recover it. I’d also expect cancelling a deletion question to return me to the
control I was using.

#### Decision

Correct all 61 findings, including the two A drops. Preserve established behavior wherever it reflects the intended
product, and correct the installer’s misleading refusal message.

#### Why

Farhelm relies on these rules to guide future changes. A correct rule that someone editing the relevant code never sees
offers little protection. I checked the supervisor’s launch preparation, which handles credential delivery but doesn’t
bring the credential rules into its reading list.

Both exclusions are inexpensive to resolve. The focus code explicitly supplies the information needed to restore focus
after cancelling a Checkout Trash confirmation. Link the rule there. The older-session rule describes only a subset of
the sessions covered by its companion, and an existing test already establishes the broader behavior. Say that plainly.

The installer can restore an interrupted installation before refusing a newer update. It should say the requested update
wasn’t applied. Saying nothing changed is inaccurate.

The important safeguard is to resolve disagreements against the intended behavior and available evidence. Automatically
rewriting every promise to match the implementation could legitimize a defect.

#### What the user would still run into

None. These corrections should preserve existing recovery options and make the installer’s account of its actions
accurate.

#### Doubts

None about the maintenance standard. Individual disagreements that reveal an unresolved product choice need that choice
settled before the wording changes.

Option: other Confidence: confident Limits: none

### B, final answer

#### As the user

I wouldn’t read these rules. I would notice if a future update removed a recovery option from an older session, or if
cancelling a deletion question left keyboard focus somewhere unexpected.

#### Decision

Address all 61 findings. Preserve the existing narrower guarantee for older sessions and point readers to the wider
recovery rule.

#### Why

The lists determine which promises an agent sees when changing Farhelm. Missing credential or confirmation rules can
undermine otherwise accurate documentation.

Both exceptions to A are worth addressing. For `trailing-focus-rs-cites-r-sd38r-without-pin`, link the focus
implementation to the Checkout Trash rule it helps fulfill. The focus information captured when a mouse press begins
directly affects where cancelling returns the user.

For `trailing-r-c6p0z-still-scopes-non-restartable`, retain R-C6P0Z’s guarantee for sessions that cannot restart and add
a reference to R-2DFP2 for the complete behavior. Resumable legacy sessions also offer Replace with, alongside Restart.
The existing test confirms that distinction.

The reference removes ambiguity without duplicating the complete recovery policy or undoing a deliberate decision.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

I checked the December 12 decision. The maintainer explicitly retained the narrower guarantee while correcting the
broader rule. I previously treated that difference as something to eliminate. The narrower sentence is true and
intentional, so a cross-reference is the appropriate correction.

Option: other Confidence: confident Limits: none

### C, first answer

#### As the user

I never read Farhelm's internal rulebook. What I care about is that future changes don't accidentally remove working
behavior—like the Linux window title bar—or break confirmations, credentials, or settings because someone followed a
stale or contradicting rule. When a remote host runs a newer build on the same protocol, I also prefer a plain message
over redundant protocol numbers.

#### Decision

Correct all 61 written-rule problems: Option A's 59 plus the two tiny ones it left out (the missing rule link for focus
and trash handling, and the contradicting sentence on legacy-session recovery). Update the "Too new" hover rule to match
the app's cleaner wording rather than adding protocol jargon back, and remove the retired relay rule along with its
unused test helper.

#### Why

Agents rely on the spec tree as authoritative, so stale or contradicting rules directly invite regressions. Option B
drops 14 module-manifest fixes (~310 lines) that route security, credential, and destructive-consent rules when editing
`core.rs`, settings, and launcher code; fixing rules while leaving `scripts/spec-for` unable to surface them undermines
the fix. Option A's two omissions (~8 lines total) are not harmless scope differences:
`trailing-focus-rs-cites-r-sd38r-without-pin` (~3 lines) leaves an active `spec-for check --warnings` warning, and
`trailing-r-c6p0z-still-scopes-non-restartable` (~5 lines) directly contradicts `R-2DFP2` in the same file
(`CONTRACT/durability-and-upgrades.md`). Updating `R-15A3P` for `trailing-too-new-host-hover-drops-protocol-version`
keeps same-protocol hovers clean while preserving protocol numbers when versions actually skew. Total work (~1,100
lines, including deleting ~380 lines of dead fixture code) has very low inherent complexity.

#### What the user would still run into

None.

#### Doubts

`trailing-r-9a5tq-rewrite-and-r-bq832-miscitation` flags a latent asymmetry in direct-agent deleted-row restart cleanup
(currently unreachable because deletes hold lifecycle locks); treating it as a rule/citation fix assumes we do not want
to rewrite that code path now.

Option: other Confidence: confident Limits: none

### C, final answer

#### As the user

I never read Farhelm's internal rulebook. What I care about is that future updates don't accidentally remove working
features—like the Linux window title bar or recovery options on older sessions—or break confirmations and credentials
because someone followed a stale or contradicting rule.

#### Decision

Correct all 61 findings: Option A's 59 plus `trailing-focus-rs-cites-r-sd38r-without-pin` and
`trailing-r-c6p0z-still-scopes-non-restartable`. On `trailing-r-c6p0z-still-scopes-non-restartable`, keep the narrower
sentence intact and add a pointer to the wider rule so readers see both. Also fix the installer's misleading "nothing
was changed" refusal message when recovery already ran.

#### Why

Agents treat the spec tree as authoritative, so fixing rules while leaving broken module-manifest links (Option B) lets
editors miss credential, security, and consent rules. Including the last two findings costs ~8 lines and removes real
friction: `trailing-focus-rs-cites-r-sd38r-without-pin` (~3 lines) clears an active `spec-for check --warnings` warning
and links focus restoration to Checkout Trash, while cross-referencing `R-2DFP2` from `R-C6P0Z` (~5 lines) honors the
maintainer's 2026-12-12 decision to keep `R-C6P0Z`'s narrower guarantee without letting a reader assume resumable legacy
sessions offer plain Replace.

#### What the user would still run into

None.

#### Doubts

Each disagreement should still be checked against intended behavior rather than blindly rewritten to match code;
`trailing-r-9a5tq-rewrite-and-r-bq832-miscitation` assumes we only fix the mis-citation rather than rewriting the
unreachable direct-agent restart cleanup path.

#### What changed

Kept all 61, aligning with Member B, but revised how `trailing-r-c6p0z-still-scopes-non-restartable` should be fixed:
checking the 2026-12-12 triage archive confirmed the maintainer deliberately kept `R-C6P0Z`'s narrower guarantee, so
adding a cross-reference to `R-2DFP2` is better than broadening `R-C6P0Z`. Also adopted Member B's point on fixing the
installer's inaccurate refusal wording.

Option: other Confidence: confident Limits: none

## Maintainer review

> Yeah, if we discover that the spec is inconsistent with the implementation, we always want to bring it into
> consistency. The only question is whether we're changing the code or the spec or both.

In triage the maintainer chose to correct all 61.
