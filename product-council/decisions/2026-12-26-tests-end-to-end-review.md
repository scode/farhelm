# Follow-ups after strengthening automated tests across Farhelm

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-end-to-end
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work strengthened twelve automated tests so they actually fail if real bugs return — covering aborted uploads,
agent requests across sessions, cancelled connections, keeping typing in a shell tab separate from the agent, deleting a
session while tabs open or close, windows that lost control of a session trying to type or resize it, Stop and Delete
cleaning up child programs that ignore terminal closure, recognizing when a login shell fails to start, and keeping
Farhelm's cleanup labels out of new shell tabs and unrelated programs. It also cleaned up leftover internal test logs
and removed an unused scripted-agent test helper (left over from an older retired browser interface) along with its
retired written rule. Nothing changed in how Farhelm itself behaves today. Two follow-up questions came out of reviewing
these changes:

1. **Internal rule-lookup metadata omitting the 10,000-line scrollback rule for terminal streaming:** This has no
   visible effect on Farhelm users; it affects only the internal lookup tool that tells reviewers which written product
   rules apply when changing a file. Someone editing the code in Farhelm's host background service (the supervisor) that
   packs and streams a terminal's screen and history to viewers is automatically shown the rule that reconnecting
   replays the terminal, yet is not shown the written rule requiring at least 10,000 lines of scrollback history
   (including in replay), even though another part of Farhelm's terminal code already surfaces that rule. Should Farhelm
   leave the internal rule-lookup metadata as it is, or fix it in a tiny metadata update so edits to the supervisor's
   terminal-streaming code automatically show the 10,000-line scrollback rule?
2. **Anything else needed after these test changes:** Beyond that tiny metadata update, does anything else in these
   changes need a fix, follow-up, or decision — for example, replacing the removed unused scripted-agent helper with a
   new end-to-end test for the whole chain of agent requests, or adding extra test controls to close a narrow timing
   window in the test that checks a window which lost control cannot resize a session?

## As the user

1. I never see Farhelm's internal rule-lookup metadata, and nothing changes for me today. Indirectly, I rely on
   reconnecting to a terminal not losing older output I need to diagnose a failed build, so I do not want a future
   change to terminal streaming to accidentally trim replay history below 10,000 lines because whoever changed or
   reviewed that code was never shown the rule.
2. Nothing in these test changes alters how Farhelm behaves today. What I care about is that automated checks actually
   catch real regressions — such as Stop leaving child programs running, typing in a shell tab reaching the agent, or a
   window that lost control still sending input or resizes — and nothing left over here leaves a gap I need to worry
   about.

## Decision

1. **Internal rule-lookup metadata omitting the 10,000-line scrollback rule for terminal streaming — confident:** Fix
   the internal rule-lookup metadata in a tiny update so editing the supervisor's terminal-streaming code automatically
   surfaces the 10,000-line scrollback rule. Leaving the metadata as it is was turned down because the 10,000-line rule
   explicitly covers what a reconnecting window receives and relies on review rather than an automated test, so someone
   changing only the terminal-streaming code could shorten replay history without being shown the rule — and adding the
   missing link changes no product behavior and carries zero runtime risk.
   - _Limits:_ None.
2. **Anything else needed — confident:** Nothing else needs to happen beyond item 1. Building a new end-to-end test for
   the whole chain of agent requests was turned down because the removed scripted-agent helper had been unused since the
   old browser interface was retired and each step already has its own tests; adding extra test-only controls to Farhelm
   to eliminate a narrow timing window in the resize test was turned down because the test cannot fail falsely and
   adding product hooks just for tests is not worth the complexity.
   - _Limits:_ None for Farhelm users. In the automated tests themselves, a narrow timing coincidence in the test
     checking that a window which lost control cannot resize a session could miss a regression without failing falsely
     (avoidable only by adding extra test-only controls to Farhelm; small, because both takeover directions are tested,
     real terminal input is sent between the resize attempts so they stay separate, and the count of applied resizes is
     checked).

## Why

1. `CONTRACT/session-view.md` (`R-KXZG3`) requires both keeping at least 10,000 lines of scrollback and covering those
   10,000 lines on replay, and is verified by review rather than a named automated test. Checking
   `crates/farhelm-supervisor/src/grid/CONTRACT.md` confirms it owns `grid_output.rs` and `service/grid_stream.rs`
   (which pack and stream replay history) and lists sibling reconnect-replay rule `R-RSRBF` in `implements_rules` while
   omitting `R-KXZG3`, which is currently surfaced only through `hosts/terminal/CONTRACT.md`. Adding `R-KXZG3` beside
   `R-RSRBF` in `grid/CONTRACT.md` is a one-line metadata edit with zero runtime risk, matching the maintainer's earlier
   rulings (`2026-12-24-wrong-written-rules.md` and `TRIAGE_OUTCOMES_ARCHIVE.md`, `m10/f3`); it needs no plan of its own
   and can land in a tiny spec/doc cleanup PR.
2. Reviewing the plan, its report, and all seven commits (`#6461`–`#6467`) against current `main` confirms no product
   code changed, every repaired test was verified to fail against its target bug, and every remaining note in the report
   is settled or harmless: the `R-KEMQY` citation overlap with `tests-supervisor-stops` is already resolved on `main`
   (commit `e71e05b2d` / `#6679` kept both the forwarder test and the layout test in
   `crates/farhelm-supervisor/src/launch/CONTRACT.md`); `tests-restart-and-launch` landed earlier and the retired
   `R-1W173` rule and removed `agent-relay` script have no remaining live references; the individual stages of agent
   requests remain covered without a new full-chain harness; the resize test's narrow merge window is documented and
   cannot cause false failures; and the two unrelated passing unit tests that retain trace slots (one intentional panic
   test and one helm database test) are outside this plan's scope and do not hide failures.

## Where the members differed

- **Q6:** All three members agreed unanimously and confidently on Option B in round 1; no debate was needed.
- **Q7:** All three members agreed unanimously and confidently on Option A in round 1; no debate was needed.

## Members' answers

### Q6: A, first answer

#### As the user

I would never see this directly, and I can't come up with a situation where today's Farhelm behaves differently. The
indirect risk is that someone later changes how terminal history is sent, doesn't see the promise about 10,000 lines,
and my history gets shorter after a reconnect.

#### Decision

Fix it. Anyone changing the code that sends a terminal's history should automatically be shown the promise about how
much history is kept.

#### Why

I ran the lookup for both files. It shows the rule that reconnecting replays the terminal, but not the rule about 10,000
lines. That second rule explicitly covers what a reconnecting window receives, so this code can break it.

The rule is also checked only by review, with no automated test named for it. A reviewer who isn't shown it is therefore
the likeliest way for a mistake to get through.

The fix adds one rule number to one list, with no change to the product. The maintainer has accepted fixing gaps like
this before. It doesn't need a plan of its own and can go in with any small documentation cleanup.

#### What the user would still run into

None.

#### Doubts

None. The brief is right that the rule already appears for the terminal host code, but that doesn't help someone who
changes only the sending code.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I wouldn't notice anything different today. I'd care if a future update meant that reconnecting to a terminal lost the
older output I needed to diagnose a failed build, even though the machine still had that history.

#### Decision

Make the 10,000-line minimum automatically visible to anyone changing how Farhelm sends terminal history to a viewer.

#### Why

Keeping history and delivering it are both necessary for the user to get it back. Someone optimizing how much history is
sent could inadvertently shorten replay without changing how much the host retains.

I checked the rule lookup for both streaming files. It includes the reconnect rule and the titles of related terminal
rules, but omits the specific minimum. The related rules do refer to that minimum in their details, so there's some
protection already.

Adding `R-KXZG3` beside `R-RSRBF` in the grid module's `implements_rules` would close the gap without directing readers
to the entire session-view specification. It changes no runtime behavior and creates no additional product complexity.

This also follows the maintainer's reviewed decision to correct incomplete lists of applicable rules, including
inexpensive omissions.

#### What the user would still run into

None. This decision concerns how future changes are reviewed. It doesn't change the history available in existing
sessions.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I never see Farhelm's internal rule-lookup metadata. I would only care if a future change to how Farhelm streams
terminal screens and history accidentally cut scrollback below 10,000 lines because whoever made the change wasn't shown
that rule.

#### Decision

Fix the internal rule-lookup metadata in a tiny update so editing the supervisor's terminal-streaming code automatically
surfaces the 10,000-line scrollback rule.

#### Why

`CONTRACT/session-view.md` (`R-KXZG3`) requires both that a terminal retains at least 10,000 lines of scrollback and
that **replay covers** those 10,000 lines. Checking `crates/farhelm-supervisor/src/grid/CONTRACT.md` confirms it owns
`grid_output.rs` and `service/grid_stream.rs` (which pack and stream replay history) and already declares the sibling
reconnect-replay rule `R-RSRBF` in `implements_rules`, while omitting `R-KXZG3`. Meanwhile `hosts/terminal/CONTRACT.md`
implements `session-view` as a whole, so `R-KXZG3` is surfaced there but not when editing `grid_output.rs` or
`grid_stream.rs`.

Adding `"R-KXZG3"` to `implements_rules` in `grid/CONTRACT.md` is a one-line metadata edit with zero runtime risk,
directly matching the maintainer's December 24 ruling (`2026-12-24-wrong-written-rules.md`) and `m10/f3` to keep
rule-lookup manifests complete and consistent.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

Nothing in this work changes what I see. It makes tests notice real mistakes, such as Stop leaving programs running or
typing from a window that no longer controls the session. I can't come up with a situation where something left over
here affects me.

#### Decision

Nothing more is needed beyond Q6.

#### Why

I checked the leftovers the report names:

- **The warning that a later plan might drop a newly added test from a rule's list is settled.** That plan,
  `tests-supervisor-stops`, has since landed, and the rule still names the added test.
- **Another plan that listed a removed rule** has landed too, according to the landing notes.
- **No test runs the whole chain of agent requests.** The script for it had been unused since the browser interface was
  removed, and the report says the steps have tests of their own.
- **The window size test can miss a mistake in rare timing.** It can't fail wrongly, and closing the gap would mean
  adding a hook to the product just for the test.

#### What the user would still run into

None.

#### Doubts

The report mentions a passing database test whose recording was marked incomplete, and nobody looked into why. It
affects only the evidence kept from test runs, so I wouldn't act on it unless it starts hiding real failures. I relied
on the report for the test results and ran nothing myself.

Option: A Confidence: confident Limits: none

### Q7: B, first answer

#### As the user

I wouldn't notice these changes directly. I'd care if stopping an agent left its children running, if a window that lost
control could still answer a permission request, or if typing into a shell tab also reached the agent.

Those are behaviors I'd want Farhelm's automated checks to protect.

#### Decision

Keep the landed test repairs. Beyond the scrollback rule in Q6, I found no additional follow-up worth commissioning.

#### Why

The repaired tests address the situations that previously made them pass for the wrong reason. In particular, the
takeover tests send late input directly to the supervisor, and the process-cleanup tests establish that a terminal
hangup alone cannot explain the children's disappearance.

The reported concern about a later plan dropping the tab-shell test citation is resolved. `tests-supervisor-stops` has
since landed, and the current rule still names the forwarder test. The other plan mentioning the removed fixture rule
landed earlier.

I would accept the remaining uncertainty in the resize test. It exercises both takeover arrangements, separates the two
resize requests with actual input, and checks the number of applied resizes. Eliminating every possibility of merging
those requests would require additional test machinery.

Removing the unused scripted agent also makes the documented coverage more accurate. The individual stages remain
tested. I see no evidence warranting a new full-chain harness here.

#### What the user would still run into

None from these changes. The tests provide incomplete protection against future regressions, as automated checks
generally do. The resize timing limitation is documented.

#### Doubts

The report doesn't establish why one unrelated database test retained incomplete tracing evidence. That observation
alone doesn't establish a recurring problem with the repaired helpers.

Option: A Confidence: confident Limits: none

### Q7: C, first answer

#### As the user

Nothing in `tests-end-to-end` changes how Farhelm behaves; it strengthens automated tests so real bugs in uploads, tabs,
process cleanup, and session takeovers can no longer slip past unnoticed.

#### Decision

Nothing else needs to happen after `tests-end-to-end` landed, beyond Q6.

#### Why

Checking the plan, report, and all seven commits (`#6461`–`#6467`) against current `main` shows every other leftover
mentioned in the report is already settled or harmless:

- The `R-KEMQY` citation overlap with `tests-supervisor-stops` is already resolved on `main`: commit `e71e05b2d` (#6679)
  landed and kept both `tests-end-to-end`'s forwarder test and `tests-supervisor-stops`'s layout test in
  `crates/farhelm-supervisor/src/launch/CONTRACT.md`.
- The retired `R-1W173` rule and removed `agent-relay` script have no remaining live references in `crates/` or
  `CONTRACT/`, and `tests-restart-and-launch` already landed before this plan.
- The two unrelated passing unit tests that still leave trace slots (one intentional panic test and one helm database
  test) are outside this plan's scope and have no effect on users.
- Every repaired test was verified to fail against its target bug, and no product code changed.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none
