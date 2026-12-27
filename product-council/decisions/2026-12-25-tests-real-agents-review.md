# Follow-ups after repairing live compatibility checks for installed agents

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of tests-real-agents
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm includes opt-in live compatibility checks that the maintainer starts by hand (spending paid agent turns) to
verify Farhelm still works with real installed agents. Several repairs to those checks just landed, including guards
against typing into agent confirmation prompts, giving Codex isolated folders so checks cannot touch personal settings,
opening model menus with a single Enter, waiting for turns to finish before stopping an agent, and tightening what
permission checks claim to prove. Three follow-up questions came out of reviewing these changes:

1. **Reminder to cover non-default live checks on the next requested run:** During planning, the maintainer decided not
   to spend paid turns running the live checks for this work and to verify them on a future requested run instead. The
   changed checks pass offline tests using sample text, but none have run against real agents yet — including preventing
   a check from typing into Claude's bypass-permissions prompt if Claude draws its opening banner first, Codex's
   isolated-folder and git-project trust launches, opening model menus with a single Enter, and waiting up to three
   minutes for an agent's turn to finish. A default live run executes only the basic set of checks and omits the
   non-default check groups where most of these changes live. Actually running live checks is strictly the maintainer's
   call; should Farhelm leave verification as decided with no extra reminder, or record a short reminder naming the
   specific non-default check groups to include when the maintainer next asks for a live run?
2. **Goose named-conversation check deleting a session right after its reply:** The live checks now wait for an agent's
   turn to finish before stopping a session, so agents are not cut off mid-turn. One Goose check tests reopening a named
   conversation across sessions: it gets a reply, waits for Goose to report that conversation back to Farhelm, deletes
   that session before later reopening the conversation in a new session, and later deletes a final session during
   cleanup. Neither deletion waits for the turn to finish first. Adding that wait (plus safety margin) would stretch the
   check's worst-case time limit from 30 minutes to about 33 minutes (if added only before the first deletion whose
   conversation is later reopened) or about 37 minutes (for both deletions). This affects only maintainer checks and has
   no user-facing effect unless the check starts failing falsely. Should Farhelm leave it alone unless it actually
   starts failing falsely, or add a wait now?
3. **Anything else needed after these changes:** Beyond those two questions, does anything else in these live-check
   repairs need a fix, follow-up, or decision?

## As the user

1. As an ordinary Farhelm user, I never see or run these checks; nothing in the app I use changed here. As the
   maintainer, when I next ask for a routine live check after updating my agents and it passes, I would reasonably
   assume it exercised the fixes protecting my real Claude and Codex settings. If a default run quietly skips the
   non-default check groups holding those fixes, a passing run could give me false confidence that they were verified.
2. As a Farhelm user, I never see this check and nothing about how Goose works for me changes. As the maintainer running
   live checks, I would only notice if the Goose named-conversation check began failing falsely because deleting the
   session interrupted Goose before it finished saving its conversation. No such failure has been seen.
3. Nothing in the Farhelm app changed in this work; I only rely on the maintainer's checks catching real breakage when
   installed agents update, without touching personal agent settings or reporting false passes.

## Decision

1. **Reminder to cover non-default live checks — tentative (recommendation):** Record a short reminder naming the
   specific non-default check groups to include when the maintainer next requests a live run — specifically Claude's
   bypass-permissions check, Codex's status-display and model-menu checks, Codex's git-project workspace-trust check,
   and the other changed non-default checks (permission modes, switching conversations, reopening named conversations,
   initial prompts, and chat-view agent checks) — while leaving timing and authorization entirely with the maintainer.
   The run's result should also note whether Claude's bypass-permissions question actually appeared, because a passing
   run on an account that already accepted it cannot prove how the check handles that prompt. Leaving no reminder was
   turned down because a default live run covers only the basic set and would quietly skip most of the unproven changes.
   - _Limits:_ Until the maintainer requests a live run, these updated checks stay unproven against real installed
     agents, and on a machine where Claude's bypass-permissions prompt was already accepted, a live run still cannot
     prove how Claude draws that prompt (both necessary: running paid live checks requires the maintainer's request, and
     whether Claude shows its one-time prompt is outside Farhelm's control). A single live run also cannot prove every
     possible ordering of screen updates (necessary). A routine default run could still skip the named check groups if
     the reminder is overlooked (avoidable by running every check group by default, turned down here because deciding
     which paid checks to run belongs to the maintainer; small).
2. **Goose named-conversation check deleting a session right after its reply — confident:** Leave the check alone unless
   it actually starts failing falsely in a live run. Adding a wait now (even only before the first deletion whose
   conversation is reopened later) was turned down because no failure has ever been observed, a repair cannot be proven
   without spending a paid run, and any future failure would show up visibly rather than silently passing or harming
   settings.
   - _Limits:_ The maintainer could hit an occasional false failure in this Goose check if deleting the session cuts
     Goose off at the very end of a turn before it finishes saving conversation state (avoidable by adding one wait
     before the first deletion and raising the check's time limit by about three minutes; small, because it has never
     been observed, affects only maintainer checks, and fails visibly).
3. **Anything else needed — confident:** Nothing else needs to happen beyond item 1.
   - _Limits:_ Goose's permission check verifies the setting Farhelm handed to Goose when starting it rather than
     proving Goose still obeys that setting when asked to approve an action, and reports that narrower scope honestly
     (avoidable only by making Goose attempt an action needing approval, with the extra unreliability that adds; small,
     because it affects only maintainer checks and the check is honest about what it proves).

## Why

1. End users are unaffected because no shipped Farhelm code changed. For the maintainer, checking
   `scripts/run-harness-drift.py` (line 372) and `docs/harness-drift-tests.md` shows that a default drift run executes
   only the `base` category. That covers Codex's private-folder probe, but skips `subagent_rejection` (Claude launched
   with bypass permissions, where `Terminal::type_text` could type into Claude's acceptance prompt if the banner renders
   first), `screen_status` (Codex's second private-folder launch and single-Enter model menus), `workspace_trust`
   (Codex's new git-project trust check), and the other touched non-default categories (`acp_base`, `permission_modes`,
   `conversation_rotation`, `named_conversation`, `initial_prompt`). Recording a short reminder costs almost nothing,
   respects the maintainer's "I ask for a run later" decision (without recommending an extra paid run or a manual test
   pass), and prevents a passing default run from being misread as having verified the setting-protection fixes.
2. Nobody has seen the Goose named-conversation check fail. In
   `crates/farhelm/tests/e2e/real_agent_capture/drift/named_conversation.rs` (`recall_and_capture` and
   `check_existing_reporter`), the first conversation already gets a full settle wait after establishing the information
   Goose must recall, and before deleting the intermediate session the check already waits for both Goose's reply and
   its accepted conversation hook report. Even if cutting off the trailing end of that intermediate turn ever interfered
   with reopening the conversation later, it would fail loudly rather than produce a false pass, wedge a run, or touch
   personal settings. That falls below the maintainer's threshold for tooling repairs
   (`2026-12-24-faults-in-maintainer-tools.md`), and any change cannot be proven without a paid run. If a flake ever
   appears, adding one settle wait before only the first Delete (matching `drift/initial_prompt.rs`, adding roughly 3
   minutes to the worst-case timeout budget rather than 7) is the right repair.
3. Across all eight commits (`6ad9debdb` through `a29505ca7`), no shipped app behavior changed and every planned repair
   landed cleanly: vendor prompts halt typing in both `Terminal::check` and `Terminal::type_text`, Codex's private
   folder is enforced in the launch wrapper as well as the environment, post-turn refusals fail across all six affected
   checks, Stop waits for turns to settle, permission checks distinguish observed screen evidence from passed arguments
   (and inspect Goose's process environment), Antigravity checks the live `mode` option under a single deadline, Grok
   runs Farhelm's own restart version decision through a test-only seam, and the unused OMP helper and its misleading
   spec citation were removed.

## Where the members differed

- **Q1:** In round 1, A and C chose Option A (no reminder), assuming the next routine live run would exercise all
  changed checks, while B chose Option B (record a reminder) after noticing the default run executes only `base`. In
  round 2, C verified `scripts/run-harness-drift.py` and switched to Option B, making it 2–1 for B (tentative). A
  accepted B's correction about the default run and withdrew its round-1 argument that a stray Enter would pick "No,
  exit" (since text is typed before Enter), but stayed with Option A. The best argument against a reminder is A's point
  that an unproven check cannot misbehave until the category containing it actually runs (for example in a full
  run-all-tests pass), so a reminder only moves that moment forward without making the check safer.
- **Q2:** In round 1, A and C chose Option A (leave alone), while B chose `other` (unsure), proposing a settle wait
  before only the first Delete (whose conversation is later reopened by Restart) while leaving final cleanup alone. In
  round 2, A and C agreed B's narrower wait is the right fix if a flake ever appears, and B moved to Option A after
  reconsidering that the original information Goose must recall is already protected by the first full wait and no
  failure has been observed — making Option A unanimous and confident.
- **Q3:** All three members agreed unanimously and confidently on Option A (nothing else needed) from round 1.

## Members' answers

### Q1: A, first answer

#### As the user

I use Farhelm, so I never see these checks. The maintainer starts them on request to learn whether Farhelm still works
with the installed agents. The realistic trouble is a check reporting a failure that is the check's own fault. That
costs some investigation, and nothing in the app breaks.

#### Decision

Leave it. The next live run the maintainer asks for will exercise the changed checks, and anything wrong gets fixed
then.

#### Why

The maintainer already decided this: no live run in this plan, "I ask for a run later". A reminder would repeat that
decision. Every changed part runs in the ordinary live checks, so no special run is needed.

Three of the four unproven parts can only fail loudly. The fourth, typing into Claude's question about running without
permission checks, looks low in harm. The menu text in the tests starts on "No, exit", so a stray Enter would most
likely close Claude, not accept. The check also looks for the question again right before typing, which narrows the gap.

The council's principles also advise against recommending manual test passes.

#### What the user would still run into

- The next live run may report a false failure. This is necessary: only a real agent can prove these parts, and running
  one needs the maintainer's request.
- That run may still not show Claude's question, because Claude normally asks only people who haven't accepted it. This
  is also outside Farhelm's control.

#### Doubts

I read the menu's starting choice from the test's sample text, not from a real Claude screen.

Option: A Confidence: confident Limits: necessary

### Q1: A, final answer

#### As the user

As a Farhelm user I never see these checks. As the maintainer, I ask for a live run after upgrading my agents. If I run
only the default set and it passes, I shouldn't conclude that the changed Claude and Codex checks were tried. If I later
run the set that contains them, I find out then whether they work.

#### Decision

Leave it as decided. The first live run that includes each changed check will test it, and any fault gets fixed then.

#### Why

A changed check matters only when it runs. Until then it can't type into anything or report a wrong result, and when it
runs, the maintainer gets the answer. A reminder would bring that moment forward without making it safer.

There is also a natural occasion: the "run all tests" flow runs every set of live checks, not only the default one.

The most serious case is also rare. Claude's question should appear only where running without permission checks was
never accepted, and it must also appear just after Claude's banner.

#### What the user would still run into

- A default run doesn't try all the changed checks. This is avoidable by asking for every set, or by a reminder. It
  affects only the maintainer and misleads only if a default pass is read as covering everything.
- Claude's question could still be typed into if it appears just after the banner. Not treating the banner as a sign of
  readiness might close that gap, but it also needs a live run to prove.

#### Doubts

If the question did appear, the typed text might select an answer, depending on how Claude's menu treats digits. I
couldn't check that.

#### What changed

Member B is right about the default run, and my earlier claim that every changed part runs in the ordinary live checks
was wrong. I also withdraw my argument that a stray Enter would most likely pick "No, exit". The check types its text
first and looks again before pressing Enter, so the text itself is the risk. Neither correction makes a reminder useful
enough to change my choice.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

As the maintainer, I ask for the next compatibility run after upgrading my agents. It passes, so I assume the changes
protecting my own settings worked. I would care quite a bit if the checks that could answer a permission question on my
behalf hadn't actually run.

#### Decision

Record a reminder to include the affected Claude and Codex checks in the next explicitly requested live run. Leave the
timing and authorization with the maintainer.

#### Why

The default run covers only `base`. Claude starts Guarded there. The check that types into a Claude launched with bypass
permissions is in `subagent_rejection`. Codex's private-folder probe runs in `base`, but its other private launch and
the model menus are in `screen_status`, and the trusted project is in `workspace_trust`.

That makes the reminder useful even though the maintainer already intends to request a run. It records which checks
would otherwise be easy to miss.

The new check looks again immediately before typing, which reduces the risk. It still accepts Claude's banner as
evidence of readiness. The maintainer has specifically prioritized faults that could touch personal settings.

#### What the user would still run into

A machine where Claude's question has already been answered might never show it. A passing run there cannot establish
how the check handles that question. The result should say whether the question was actually observed. Reproducing every
possible screen timing is beyond what a live run can establish.

#### Doubts

I couldn't establish whether Claude actually draws the banner first or accepts typed input at that question. That's a
reason to preserve the verification task.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

As the maintainer, I ask for the next live compatibility run. It passes. I would reasonably assume that this included
the checks I deferred, especially the one that might answer a permission question on my behalf.

#### Decision

Record a short reminder naming the checks to include in the next maintainer-requested live run. Keep the existing
decision about when to run them.

#### Why

The runner defaults to `base`. That covers Codex's private-folder probe. Claude's bypass launch that types a prompt is
in `subagent_rejection`, the other private Codex launch and model menus are in `screen_status`, and the trusted project
is in `workspace_trust`.

A successful default run would therefore leave most of the questions unanswered. The reminder should name those
categories and ask that the result distinguish seeing Claude's question from completing a launch without encountering
it.

These are existing automated checks. Recording their intended coverage requires neither a manual verification pass nor
an additional paid run.

#### What the user would still run into

Claude might never show the question on an account that already accepted it. A successful run without the question
cannot establish how the check handles it. A live run also cannot establish every possible ordering of screen updates.

#### Doubts

The maintainer might habitually request every category. I found no evidence that this is automatic.

#### What changed

I still favor B. The strongest argument against a reminder is that the maintainer already intends to run the checks. But
the decision records the intention without specifying the selection needed to fulfill it. The sample menu's initial
choice also gives too little evidence to dismiss the risk of typing into it.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I never run Farhelm's live agent-compatibility checks myself. I only care that Farhelm keeps working when Claude Code or
Codex releases an update. Nothing in the app I use changed here, so I wouldn't notice anything today. As the maintainer,
I already decided not to spend paid agent turns running these checks during this work and to verify them on the next
live run I request.

#### Decision

Leave verification as already decided: do nothing now, and let the next maintainer-requested live compatibility run test
the updated Claude and Codex checks and surface any mismatch to fix then.

#### Why

The maintainer explicitly ruled during planning not to run live checks for this work and to verify them on the next
requested live run. Recording a separate TODO for a targeted manual run contradicts that decision and Principle 15
(avoid recommending manual verification passes when nothing risky shipped in the app). Because nothing in Farhelm itself
changed, waiting adds zero risk to users. A targeted run might not even trigger Claude's bypass-permissions prompt if
the maintainer's real Claude settings already accepted it, whereas the next routine live run will exercise all of the
updated checks naturally and fail loudly if Codex's folder wrapper, trust setup, single-Enter menu press, or
three-minute settle wait disagrees with the installed CLI.

#### What the user would still run into

End users see nothing. Until the next live run, the maintainer could hit a false failure on the updated Codex launches
or menus, or miss a late-drawn Claude bypass prompt if Claude draws its banner first. Avoiding that requires spending
vendor turns on an earlier live run, which is avoidable and small because no shipped behavior changed and routine runs
will expose any discrepancy.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I never run Farhelm's live compatibility checks myself. As the maintainer, when I next ask for a routine live check
after updating my agents, I would expect it to verify the changes that protect my real Claude and Codex settings. If a
default run skips those specific checks without telling me, a green run would give me false confidence that they were
proved.

#### Decision

Record a short reminder naming the specific non-default Claude and Codex checks to include in the next live
compatibility run the maintainer requests, leaving timing and authorization entirely with the maintainer.

#### Why

Checking `scripts/run-harness-drift.py` (line 372) and `docs/harness-drift-tests.md` confirms Member B's crucial fact: a
default drift run executes only the `base` category. That skips `subagent_rejection` (where Claude runs with bypass
permissions and could draw its acceptance prompt), `screen_status` (Codex's second private-folder launch and
Codex/Claude's single-Enter model menus), `workspace_trust` (Codex's new git-project trust check), and the other touched
non-default categories (`acp_base`, `permission_modes`, `conversation_rotation`, `named_conversation`,
`initial_prompt`). Recording which non-default categories carry unproven changes does not contradict the maintainer's "I
ask for a run later" decision or Principle 15; it simply ensures that when the maintainer does request that run, the
exact checks guarding real vendor settings are not silently omitted.

#### What the user would still run into

End users see nothing. Until the maintainer requests a live run, those checks stay unproven; and on a machine where
Claude's bypass-permissions prompt was already accepted, a live run still cannot prove how Claude draws that prompt.
Both are outside Farhelm's control and therefore necessary.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (and `Limits` from `small` to `necessary`). My first answer assumed the next routine
live run would exercise all changed checks automatically. Verifying `scripts/run-harness-drift.py` showed Member B is
right that the default run is `base`-only, which would leave the most sensitive changed checks untested unless named in
a reminder.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I would never notice this. The maintainer might, if the Goose check failed once because Goose was still finishing its
turn when its session was deleted. They would see a failure, look into it and probably run it again.

#### Decision

Leave the check alone unless it starts failing now and then.

#### Why

Nobody has seen this fail. If it did, it would be a false alarm, not a false pass, and it wouldn't touch anyone's
settings or get stuck. The maintainer's ruling on tool faults puts effort into those serious kinds and drops speculative
ones.

The check already waits for Goose's reply and for Goose to report the conversation to Farhelm before it deletes the
session. What remains is a short moment at the end of the turn. The first conversation in the check, which everything
else builds on, already gets the full wait.

The fix is small: one more wait in a shared step and a longer time limit. A normal wait would end quickly, so the 37
minutes is only a worst case. It is still a change to a check that can't be proven without a paid run, for a problem
nobody has observed.

#### What the user would still run into

- The maintainer could see an occasional false failure of this one check. Nothing fundamental requires it. Removing it
  takes the wait and the longer limit. A typical user would never meet it, and the maintainer would do so rarely, if at
  all.

#### Doubts

If the next live run is edited for other reasons, adding this wait at the same time would be reasonable.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I would never see this. The maintainer might see the Goose check fail once and spend time, perhaps another paid run,
finding out that the check itself had cut Goose off.

#### Decision

Leave the check alone unless it starts failing now and then.

#### Why

Nobody has seen this failure. If it happened, it would be a visible false alarm. It wouldn't be a false pass, touch
anyone's settings or get stuck, and those are the faults the maintainer chose to spend effort on.

The check already waits for Goose's reply and for its report of the conversation. Only the last moment of the turn is
unprotected.

Member B's version is the right repair if one is ever needed: wait before the first deletion only, because the check
reopens that conversation later. It would need about three more minutes in the time limit, not seven.

#### What the user would still run into

- The maintainer could see an occasional false failure. It is avoidable with that one wait. A typical user would never
  meet it, and there is no sign yet that the maintainer would.

#### Doubts

The narrower repair is cheap, and another check already waits in the same situation. Adding it while someone is editing
this check for another reason would be sensible.

#### What changed

Member B showed that the two deletions differ, and that only the first can affect a later step. I had treated them
alike, and I had leaned on the full wait after the very first conversation. That wait doesn't cover the later turn added
to the same conversation. This changes which fix I would choose, not whether to make one now. The strongest point
against me is the cost of investigating a paid run, but that cost is still hypothetical.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

As the maintainer, I see a failure saying Goose couldn't reopen a conversation. I want to know whether someone using
Restart would have the same problem. If the check interrupted Goose while it was finishing the conversation, I could
spend another paid run investigating a problem the check caused.

#### Decision

Wait for Goose to finish the first named recall before deleting the session whose conversation the check will reopen.
Leave the final deletion alone.

#### Why

The two deletions serve different purposes. After the first recall, the check creates a second conversation and restarts
it into the first one. It still depends on what Goose saved in the first conversation. After the final recall, the check
is finished with that conversation.

The initial-prompt check already follows this distinction. It waits before ending a session whose conversation it will
reopen, including when it ends that session through Delete.

One additional wait uses the existing mechanism and costs no vendor turn. Its worst-case allowance is three minutes plus
some margin, and the wait ends as soon as Goose settles. There is little reason to pay for a second wait at final
cleanup.

#### What the user would still run into

Farhelm can observe that Goose looks idle, but that cannot prove every write has finished. The final cleanup can still
interrupt the end of a turn. Nothing subsequently reads that conversation, so the maintainer should have little reason
to care. Waiting there too would remove that difference.

#### Doubts

There is no reported Goose failure from this sequence. Leaving it until one appears is also reasonable under the
maintainer's threshold for tooling repairs.

Option: other Confidence: unsure Limits: small

### Q2: B, final answer

#### As the user

As the maintainer, I would care if a Goose compatibility check repeatedly reported that reopening conversations was
broken when the check itself caused the problem. I have no indication that this happens today.

#### Decision

Leave the check alone unless a live run provides evidence that deleting the session too early interferes with reopening
its conversation.

#### Why

The first conversation already gets a full wait after the turn that establishes the information Goose must remember. The
first named recall then proves Goose remembers it and reports the correct conversation.

The later Restart asks Goose to recall that original information again, using a different reply so the earlier answer
cannot satisfy the check. It does not depend on Goose having saved the intermediate reply. Interrupting that
intermediate turn would therefore have to interfere with reopening the conversation itself to produce the suspected
failure.

That remains possible, but there is no observed failure. The maintainer's threshold for tooling repairs favors leaving
speculative false alarms alone.

#### What the user would still run into

The maintainer could encounter a misleading failure if interrupting that intermediate turn leaves Goose unable to reopen
the conversation properly. One additional wait before that deletion and a modest increase in the timeout allowance could
reduce the risk. Ordinary users never encounter the check.

#### Doubts

None that justify scheduling work now.

#### What changed

I moved from `other` to A. The narrower wait remains a reasonable repair if needed. On reconsideration, the original
information being tested is already protected by the first wait. The intermediate reply's persistence contributes less
to the result than I initially gave it credit for.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I never see this check. As a Farhelm user, nothing in how Goose works for me is affected. As the maintainer running live
compatibility checks, I would only notice if the Goose named-conversation check started failing unexpectedly for no
fault of Farhelm.

#### Decision

Leave the Goose named-conversation check as it is unless it actually starts flaking.

#### Why

In `drift/named_conversation.rs`, `check_existing_reporter` deletes a Goose session right after `recall_and_capture`
receives a reply and capture, before later reopening that conversation in a third session. If Goose had not finished
writing its conversation state when Delete stopped it, that third session could fail to recall the conversation.
However, this can only cause a visible failure—never a false pass, never a stuck run, and never a touch to real user
settings. Under the maintainer's established bar for tooling fixes (`2026-12-24-faults-in-maintainer-tools.md`: fix what
gives wrong results, touches real settings, or gets stuck, and drop minor or speculative rough edges), a theoretical
flake with no observed failure does not justify adding settle waits and stretching Goose's timeout budget from 30 to
roughly 37 minutes (or 33 minutes if gated to the one reopened session).

#### What the user would still run into

End users see nothing. The maintainer could theoretically hit an occasional false failure in the Goose
named-conversation live check if Delete ever interrupts Goose mid-turn. Adding a settle wait before Delete in that case
would avoid it, so it is avoidable and small: it has never been observed and fails visibly if it ever happens.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I never see this check, and nothing in how Goose works for me is affected. As the maintainer, I would only notice if the
Goose named-conversation check started failing unexpectedly for no fault of Farhelm.

#### Decision

Leave the Goose named-conversation check alone unless it actually starts flaking.

#### Why

Member B is right on two details I checked in source: `drift/initial_prompt.rs` (lines 102–104) already waits before
deleting an untracked session whose conversation will be reopened, and `drift/named_conversation.rs`
(`check_existing_reporter`) only reopens the conversation after the first `recall_and_capture`, so a narrow fix would
add one settle wait (~3 minutes worst-case budget) rather than two (~7 minutes). Even so, no failure has ever been
observed here, `recall_and_capture` already waits for both Goose's reply and its accepted hook report before Delete
runs, and any failure would fail loudly rather than produce a false pass, wedge a run, or touch real settings. Under the
maintainer's seriousness filter for tooling (`2026-12-24-faults-in-maintainer-tools.md`), a speculative follow-up PR for
an unobserved flake—one that cannot even be verified without a paid run—is not worth doing now. If Goose ever flakes
there, Member B's single wait before the first Delete is the right fix.

#### What the user would still run into

End users see nothing. The maintainer could theoretically hit an occasional false failure in Goose's named-conversation
check if Delete ever interrupts Goose mid-turn. Adding one settle wait before that first Delete would avoid it, so it is
avoidable and small: unobserved today and loud if it ever happens.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`. Member B's point about `initial_prompt.rs` and needing only one wait
lowers the cost of a fix if a flake appears, but does not overcome the maintainer's established threshold against fixing
speculative, unobserved, fail-loud tooling rough edges.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I can't come up with a situation where a Farhelm user is affected. The plan changed only checks the maintainer starts,
plus one written rule that no longer names a test proving nothing.

#### Decision

Nothing else needs to happen.

#### Why

I read the report with its landing notes, the scope of all eight commits, and the main waiting, readiness and
question-detection code. I did not review every changed line.

- The code matches what the report says: a recognized question from Codex or Claude ends the check before anything is
  typed.
- The new waits have a limit, and they stop early if the agent refuses or exits.
- The time limits were raised along with the waits.
- The guide to the live checks was updated in the same commits.
- The one rule that changed was approved beforehand.

The remaining loose ends are the two already covered by Q1 and Q2. Longer worst-case run times are a fair price for not
cutting agents off mid-turn, and a normal run ends each wait as soon as the agent is at rest.

#### What the user would still run into

None.

#### Doubts

The first live run may turn up something that reading can't. That is Q1's subject.

Option: A Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I rely on Farhelm to launch an agent with the permissions I chose and to restart the right conversation. As the
maintainer, I want to know exactly which of those things a successful compatibility check demonstrated.

#### Decision

I found no further work worth scheduling beyond Q1 and Q2.

#### Why

The permission checks now distinguish what the agent displayed from what Farhelm passed to it. For Goose, they also
check that the running process received the setting. The ordinary test catches newly offered permission choices that
lack coverage, with an explicit exception for defaults.

The Antigravity check looks for the menu Farhelm uses, and the actual Guarded launch must become ready before the check
can proceed. Grok's version check now uses the same decision Farhelm makes at Restart. Removing the obsolete OMP helper
leaves tests of the real launch commands, including the Guarded default.

I also checked the changes to refusal reporting and Codex's private launches. I found no additional demonstrated wrong
pass, risk to personal settings, or way for a check to get stuck that warrants another task.

#### What the user would still run into

A passing Goose check cannot establish that Goose still obeys its permission setting. It explicitly says so. Proving
that would require exercising the agent's response to an action needing approval, with the additional variability that
entails. The current check makes a useful, narrower claim.

#### Doubts

The installed-agent behavior remains unverified as described in Q1. This assessment comes from reading the changes and
the recorded results.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Nothing in the Farhelm app changed in this work, and I wouldn't see any of the internal agent-compatibility checks. I
only want those checks to catch real breakage when agents update without touching my real agent settings or falsely
excusing failures.

#### Decision

Nothing else needs to happen after these changes.

#### Why

Reviewing the plan, report, and all eight landed commits (`6ad9debdb` through `a29505ca7`) shows every agreed outcome
was settled cleanly: vendor questions stop typing in both readiness and pre-typing checks (`Terminal::check` and
`Terminal::type_text`), Codex's private folder is enforced through the launch wrapper as well as the launch environment,
refusals after a completed turn fail across all six affected checks, Stop waits for turns to settle (including "esc to
interrupt"), permission checks no longer claim confirmation without screen evidence and read Goose's process
environment, Antigravity (Farhelm) checks the live `mode` config option under a single deadline, Grok runs Farhelm's own
restart version check through a test-only seam, and OMP's unused stand-in helper and misleading citation are gone. No
shipped code changed, and the ordinary test suites, lints, and spec checks passed on landing. Beyond Q1 and Q2, nothing
needs a follow-up.

#### What the user would still run into

None, beyond the maintainer-only items already addressed in Q1 and Q2.

#### Doubts

None.

Option: A Confidence: confident Limits: none
