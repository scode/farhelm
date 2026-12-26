# What is left to do after finishing the configuration-import guards?

- Outcome: confident
- Reserved: yes, Q1 changes wording the maintainer chose at planning
- Asked by: landed-plan review of config-import-remaining-guards
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-26)

## The question

Configuration imports can now safely refuse three more actions that began before an import committed: confirming an open
Add host prompt for a new sandbox, deleting a recipe, and starting a custom agent in a new sandbox or container. Two
questions came out of reviewing what landed:

1. **Lowercase start on the refusal message.** The refusal text chosen at planning begins with a lowercase letter ("this
   overlapped with a configuration import; try again once the import has finished"), producing "Not launched. this
   overlapped…" and starting standalone dialogs in lowercase. Keep the lowercase wording as chosen at planning, or
   capitalize it into two sentences ("This overlapped with a configuration import. Try again once the import has
   finished.")?
2. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. I launch a session, delete a recipe, or confirm Add host right as a configuration import runs. Farhelm refuses
   cleanly, but "Not launched. this overlapped…" starts with a lowercase letter right after a period and looks like a
   typo.
2. When an import overtakes something I was doing, nothing stray is left behind and retrying works against the imported
   configuration.

## Decision

1. **Capitalization of the refusal message (confident): capitalize it into two sentences in a quick direct fix** ("This
   overlapped with a configuration import. Try again once the import has finished."), subject to maintainer confirmation
   since the maintainer chose the original wording. The meaning is unchanged and it reads cleanly both standalone and
   after "Not launched." or "Add host:". Some unrelated refusals elsewhere in Farhelm still start in lowercase
   (avoidable with a broader wording pass, small), and the message still does not distinguish an import that already
   finished from one still running (avoidable, small since trying again works either way).
2. **Anything else (confident): nothing else needs to happen for this plan.** The three unrelated host install and
   uninstall tests that silently skipped themselves are already handled under the Antigravity question-forms review.
   Confirming an open Add host sandbox prompt while an import that later fails is still running invalidates that prompt
   and asks you to press Continue again (avoidable by waiting for the import to end, small since the app normally blocks
   that overlap and pressing Continue again is cheap).

## Why

- On Q1, all affected refusals share a single constant (`CONFIG_IMPORT_OVERLAP`) whose tests compare against that
  constant, so capitalizing it and updating the unreleased changelog draft is a trivial change that preserves the exact
  meaning chosen at planning.
- On Q2, all three race guards are covered and verified; the remaining allowed cases (an already-approved agent card
  running the displayed command, ordinary SSH hosts using no recipe, and refusing imports while a sandbox host exists)
  are sound.

## Where the members differed

- **Q1:** All three members agreed from the start to capitalize the refusal into two sentences.
- **Q2:** In round 1, Members A and B chose Option B solely because the landing notes mentioned three unrelated
  silently-skipping host install/uninstall tests with no tracked entry. Once round 2 confirmed those tests already have
  a dedicated question in this review batch, A and B joined C on Option A.

## Members' answers

### Q1: A, first answer

#### As the user

I import my configuration and, at nearly the same moment, launch a session, delete a recipe, or answer an Add sandbox
question I left open. Farhelm refuses. I see "Not launched. this overlapped with a configuration import; try again once
the import has finished". I understand it and know what to do. The lowercase start looks like a small mistake, and I'd
rarely see it.

#### Decision

Show "This overlapped with a configuration import. Try again once the import has finished." Make it a quick direct fix.

#### Why

It says the same thing, still true whether the import is running or long over, and it reads properly in the usual
places. The maintainer's planning decision replaced words that told people to wait for an import that was already over.
I found no sign that the lowercase start was chosen on purpose. The old sentence also began in lowercase, so it was
probably carried over.

The words live in one shared place, so this is a one-line change plus the text quoted in the changelog. It isn't worth a
plan of its own.

#### What the user would still run into

- In the Hosts panel it reads "Add host: This overlapped…". That capital after a colon is fine.
- Some of Farhelm's similar refusals still start in lowercase. Nothing fundamental requires that. Fixing it would take a
  pass over all refusal messages. A typical user wouldn't be bothered.

#### Doubts

The maintainer chose the exact words, so they should confirm the change.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I tried to launch a session and got “Not launched. this overlapped with a configuration import”. I understand the
problem, but the lowercase letter makes the message look unfinished. I care more about whether I can try again
immediately, especially if the import finished several minutes ago.

#### Decision

Use “This overlapped with a configuration import. Try again once the import has finished.” Make it a small direct fix.

#### Why

The two sentences separate what happened from what I should do next. They preserve the maintainer’s choice of words and
its important distinction between an import still running and one that finished earlier.

The capital also works after the Hosts panel’s “Add host:” label. There is no need for different versions depending on
where the message appears.

All the affected refusals share one message, so the change is straightforward. I wouldn't introduce a general rule that
automatically capitalizes errors from elsewhere. Farhelm can safely choose the capitalization of its own words.

#### What the user would still run into

The message doesn't tell me whether the import has already finished. Farhelm could distinguish those cases, but the
information could already be stale when I read it. The advice works either way, and trying again is straightforward.
This is a small limitation given how unusual the overlap itself is.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I start a session, delete a recipe, build a snapshot, or confirm Add host right as a configuration import runs or
finishes. Farhelm refuses the action so it doesn't act on replaced settings. On a refused launch I see "Not launched.
this overlapped with a configuration import; try again once the import has finished", with a lowercase "t" right after a
period. On Delete, snapshot build, or an open Add host dialog, it stands alone starting with a lowercase letter, while
neighboring refusals right beside it are capitalized sentences. It won't block my work, but it looks like a typo. I'd
prefer clean, capitalized sentences.

#### Decision

Capitalize the refusal into two sentences ("This overlapped with a configuration import. Try again once the import has
finished.") in a quick direct fix.

#### Why

The meaning is unchanged, and the wording reads cleanly everywhere it appears: after "Not launched.", standalone in
Delete, snapshot build, and Add host dialogs, and after "Add host: " in the Hosts panel (which already prefixes
capitalized two-sentence refusals such as "Add host: This recipe was deleted while confirmation was open. Choose another
recipe."). Although hitting this overlap is rare, the fix is as simple as a change gets: editing one constant
(`CONFIG_IMPORT_OVERLAP`) and the unreleased changelog fragment, with no test churn because every test already compares
against the constant.

#### What the user would still run into

None.

#### Doubts

Because the overlap is rare and the maintainer chose the exact lowercase wording at planning, leaving it alone would be
reasonable if even a one-line fix isn't worth the churn.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

After an import overtakes something I was doing, I'm refused, nothing is left behind, and trying again works. I want
nothing more there.

The report also mentions something I'd never see: the automated tests that really install and uninstall Farhelm on a
machine currently do nothing, yet count as passed. I'd care the day an update broke adding a host.

#### Decision

The import work itself is finished. Separately, make those three install and uninstall tests run again, as a quick
direct fix now.

#### Why

The three cases this work still allows are sensible. An approved agent request runs what the card showed, SSH hosts use
no recipe, and Farhelm refuses every import while a sandbox host exists.

The tests are a real gap. They look for the Farhelm program beside the test program, and the report says the newer Rust
version moved the test programs. When they don't find it, they print a "skipped" line and pass. I confirmed that
behavior in the code.

Several landing reports mention this, one saying it "needs a small fix of its own". I found no entry for it in the to-do
list, the review queue or the flake list, so it could easily be forgotten. The fix is to find the program in its new
location. Ideally a missing program would also fail the test instead of passing.

#### What the user would still run into

- An open Add sandbox question answered during an import that then fails is refused too, and I press Continue again.
  Avoiding that would mean waiting for the import to end. It's rare and costs one press.

#### Doubts

The test problem wasn't caused by this work, and someone may already be fixing it. The separate CentOS install test
names its program directly, so it isn't affected.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

An import overtakes something I was doing. I'm refused, nothing is left behind, and trying again works on the imported
configuration. That's what I'd want, and nothing else about it bothers me.

#### Decision

Nothing in the import work needs a follow-up beyond Q1.

#### Why

The three gaps are closed, and what is still allowed makes sense. An approved agent request runs the command I saw, SSH
hosts use no recipe, and Farhelm refuses every import while a sandbox host exists.

The install and uninstall tests that silently skip still need fixing, but they have their own question in this batch.
Answering that here too would only create a duplicate.

#### What the user would still run into

- If I answer an open Add sandbox question during an import that then fails, I'm refused and must press Continue again.
  Farhelm can't know yet how the import will end. It could wait for the outcome, so this isn't strictly necessary, but
  the app normally prevents the overlap and another Continue is cheap.

#### Doubts

None, as long as the tests are dealt with under the other question.

#### What changed

I chose B only because I found no record of the test problem and feared it would be forgotten. The chair's fact removes
that reason. Member C was right that it doesn't belong to this work.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I left an Add sandbox question open and came back after importing a different configuration. The recipe still has the
same name. I would be upset if answering the old question bought a sandbox using the old recipe or changed the new
recipe’s saved snapshot.

If Farhelm asks me to press Continue again and keeps what I entered, that's reasonable.

#### Decision

Keep the import behavior as landed. Separately, fix the three host installation and removal tests that can silently skip
their work, once across the project.

#### Why

The import checks cover the three reported gaps. They also cover automatic acceptance of the sandbox question. Add host
normally reopens with the name and recipe preserved.

The agent approval exception makes sense. The card shows the command I approve, and Farhelm checks the current recipe
against the displayed placement, size and permitted preparation before proceeding. An ordinary recipe edit still
respects the earlier decision about open sandbox questions.

The unrelated test gap deserves a small follow-up. The tests assume a particular build directory and return successfully
when they cannot find the executable. A later plan demonstrated that all three exercise their intended behavior when
given the executable explicitly. Make that reliable in the normal validation workflow. One fix covers both reports.

#### What the user would still run into

Answering during an import consumes the question even if the import subsequently fails. Preserving it would require
waiting for the outcome or making the question reusable. The app normally prevents this overlap, and another Continue is
cheap. I would leave it.

An earlier check can report a missing recipe or credential instead. That's useful information for retrying.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I return to an Add sandbox question after importing a configuration. The new configuration has a recipe with the same
name. I want Farhelm to give me another opportunity to check what I'm buying. Similarly, deleting the old recipe
shouldn't delete its replacement.

#### Decision

Nothing else needs to happen for this plan beyond Q1.

#### Why

The three refusals protect against acting on replaced configuration. The exceptions make sense too. An agent's approval
card still authorizes the command I saw, and Farhelm checks the current recipe against the approved placement, size and
permitted preparation.

An earlier refusal explaining that a recipe disappeared or a credential is missing gives me useful information for my
next attempt.

#### What the user would still run into

Answering an Add sandbox question during an import that subsequently fails costs another Continue. Farhelm cannot know
the outcome yet, but it could wait or preserve the question for another attempt. Neither seems worthwhile given that the
app normally prevents this overlap and preserves the form when reopening it.

#### Doubts

None.

#### What changed

The chair confirmed that the three silently skipping installation tests have their own council question. That was my
sole reason for choosing B. They deserve attention there, and this plan needs no additional work.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I import a configuration while a recipe delete, a custom-agent launch in a new sandbox or container, or an Add sandbox
question is underway. Farhelm refuses the stale work without creating a host or sandbox or deleting the imported recipe,
and trying again works against the imported configuration. If an import itself fails, my open Add sandbox question still
works once that import ends, though answering while it is still running is refused and asks me to press Continue again.
If an agent's approval card was already open when an import finished, clicking Allow still runs the command shown on the
card. All of that matches what I'd expect.

#### Decision

Do nothing else for this plan beyond Q1.

#### Why

All three gaps are closed with the existing import counter, verified by targeted tests (each confirmed to fail with its
guard disabled) and landing review. The landing note's clarification—that answering an Add sandbox question while a
soon-to-be-refused import is still running is refused—is sound: Farhelm cannot know mid-import whether it will commit.
Leaving an open agent approval card bound to its displayed command protects what the user approved. Earlier checks
answering with a specific reason (such as a missing recipe or API key) are clearer than blaming the import. The three
install/uninstall tests that did nothing are an unrelated pre-existing toolchain issue already reported in an earlier
landing.

#### What the user would still run into

Answering an open Add sandbox question while an import that ends up refused is still running is refused, requiring
another Continue. This is fundamental: while the import is running, Farhelm cannot know yet whether it will succeed or
fail.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q2: C, final answer

#### As the user

I import a configuration while a recipe delete, a custom-agent launch in a new sandbox or container, or an Add sandbox
question is underway. Farhelm refuses the stale work without creating a host or sandbox or deleting the imported recipe,
and trying again works against the imported configuration. If an import itself fails, my open Add sandbox question still
works once that import ends, though answering while it is still running is refused and asks me to press Continue again.
If an agent's approval card was already open when an import finished, clicking Allow still runs the command shown on the
card. All of that matches what I'd expect.

#### Decision

Do nothing else for this plan beyond Q1.

#### Why

All three gaps are closed with the existing import counter and verified by targeted tests and landing review. Answering
an open Add sandbox question while an import is still running is refused even if that import later fails, because
Farhelm refuses busy work instead of waiting. Keeping an open agent approval card bound to its displayed command
protects user consent, and earlier checks giving a specific reason (such as a missing recipe or API key) are clearer
than blaming the import. The three silently-skipping install/uninstall tests are unrelated to this plan and are already
tracked as their own question in this review batch.

#### What the user would still run into

Answering an open Add sandbox question while an import that ends up refused is still running consumes the question and
requires pressing Continue again. Nothing fundamental requires this—Farhelm could wait for the import to end or leave
the question reusable—but the app normally prevents this overlap and pressing Continue again is cheap.

#### Doubts

None.

#### What changed

Kept Option A; the chair's context confirms the three unrelated install/uninstall tests are already handled separately.
Changed Limits from `necessary` to `small` after Members A and B pointed out that refusing an answer during a
soon-to-be-refused import is an avoidable design choice rather than a fundamental limit, just too rare and cheap to
justify waiting or reusable offers.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed on 2026-12-26 with no reason given.
