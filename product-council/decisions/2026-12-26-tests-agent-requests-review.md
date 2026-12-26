# Follow-ups after strengthening agent-request tests

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of tests-agent-requests
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work closed eleven automated-test gaps around how Farhelm handles requests sent by agents (such as launching
sessions, editing templates, copying sessions into containers, and managing hosts), removed two checks that could never
fail, and ensured that any future agent command must explicitly declare whether sandboxed or containerized agents may
use it. No user-visible behavior changed. Two follow-up questions came out of reviewing these changes:

1. **Internal rule summary implies agents cannot ask to edit this machine or their own host:** Today, if an agent on an
   ordinary (non-sandboxed) machine asks to remove your local computer or the machine the agent itself runs on, Farhelm
   refuses the request outright without showing an approval card (your local computer cannot be removed, and removing
   the agent's own host would cut the connection mid-request). By contrast, an agent may ask to rename or change the
   icon or color of your local computer or its own host, and Farhelm shows you a normal approval card so you can allow
   or deny it. That matches the app, Farhelm's product specification, and the detailed internal specification, but a
   one-line summary in the internal specification reads as if edits of those two hosts were also refused without a card.
   Should Farhelm leave the app as it is and tighten that one-line summary to name only removal, change the app to
   refuse edits of those two hosts without a card too (dropping an existing capability), or leave both as they are?
2. **Anything else needed after these agent-request test changes:** Beyond item 1, does anything else in these changes
   need a fix, follow-up, or decision?

## As the user

1. I ask an agent running on an ordinary machine to tidy up my host list—"call this machine Laptop and give the host you
   are running on a green icon." Farhelm shows me an approval card listing the proposed name, icon, or color change, and
   I click **Allow** or **Deny**. That is what I expect: cosmetic changes are harmless, easy to undo, and always require
   my approval, whereas refusing removal of my local machine or the agent's own host makes obvious sense. I never read
   Farhelm's internal specifications, so I would see nothing change—I would only care if a misleading summary later
   caused an update to drop a working request I rely on.
2. I never see automated tests directly, and nothing in how Farhelm behaves changed. When I approve an agent's request
   to start a session in a new container and building that container takes over thirty minutes, Farhelm stops making the
   agent wait, tells it that setup is still running so it does not launch a second container, and lets the container
   keep starting in the background. Likewise, when I approve copying a session into a new container, I expect the new
   container to receive the repository shown on the approval card. Both work today; I would only notice a problem if a
   future update broke one of those paths without an automated test catching it.

## Decision

1. **Internal rule summary implies agents cannot ask to edit this machine or their own host — confident:** Keep the app
   as it is—agents on ordinary (non-sandboxed) hosts may still ask to rename or restyle your local computer or their own
   host, with your explicit approval each time—and tighten the one-line internal summary so it states that only removal
   of those two hosts is refused without an approval card. Refusing appearance edits of those two hosts was turned down
   because renaming or recoloring a host does not touch its connection or permissions, always asks you first, and would
   surprisingly block the two hosts you interact with most. Leaving the misleading summary alone was turned down because
   a contradictory summary risks a future change mistakenly removing this working capability. Nothing changes for
   Farhelm users.
   - _Limits:_ None.
2. **Anything else needed after these agent-request test changes — tentative:** Recommendation (two of three members):
   nothing else needs to happen beyond tightening the internal summary in item 1. Adding a dedicated automated test for
   the thirty-minute launch-wait timer expiring (recommended by the third member) was turned down by the majority
   because the "still being set up" reply itself is already tested in another situation that ends the wait early (when
   you delete or replace the session that asked for the container), and a separate backup timeout in the command the
   agent ran stops the agent from waiting forever about ten minutes later even if the thirty-minute timer broke. Leaving
   out tests for two other untested cases—verifying that a copied container actually receives the approved repository
   after launch, and running a full online cloud-sandbox creation from an agent request—was unanimous because both need
   extra test simulation and their parts are already covered by nearby tests. Nothing changes for Farhelm users.
   - _Limits:_ None today. A future change could drop the thirty-minute launch-wait timer (leaving the agent to hit its
     backup timeout about ten minutes later with a less specific answer, while setup still finishes), or drop a copied
     container's repository after the approval card, without a dedicated test catching it. This gap is avoidable with
     extra test setup; the majority considers the remaining risk small because nothing is broken, the backup timeout
     prevents hangs, and the underlying behavior is already covered, whereas the third member considers testing the
     thirty-minute timer worthwhile by reusing existing test setup that can fast-forward the clock. Even with the
     thirty-minute timer working, an agent whose launch takes longer than thirty minutes has to look up the session
     later; that limit is necessary because nobody knows the final outcome of an unfinished launch at the deadline.

## Why

1. **Tightening the `R-GPVEN` summary:** In `crates/farhelm-helm/src/agent_requests.rs` (lines 3846–3967),
   `remove_host_for_agent` refuses the local host and the agent's own host before showing an approval card, whereas
   `edit_host_for_agent` allows renaming or changing the icon/color of any ordinary host with explicit user approval
   (`R-P0GA9`, `R-RFQ34`). Both the product rule (`CONTRACT/agent-cli-launch.md`, `R-H806G`) and the detail body of
   `R-GPVEN` (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`, lines 273–282) match the code; only `R-GPVEN`'s
   one-line summary at line 73 omits the word distinguishing removal from edits. Fixing those few words follows the
   2026-12-24 ruling to keep written rules accurate so later changes do not treat a wrong summary as authoritative.
2. **Nothing else beyond Q3:** All six commits (`#6483`–`#6488`) are clean, verified by deliberate breaks, and the one
   production edit—converting confined-agent refusals into an exhaustive `ParsedAgentVerb::reaches_past_an_environment`
   match—improves safety without changing behavior. All three members agreed not to chase downstream checkout-preview
   verification for `clone_environment_for_agent` (card and launch share `PlannedEnvironmentLaunch.repo`, and asserting
   downstream checkout requires extending `FakeSupervisor`) or full online Tensorlake creation from an agent request
   (charge-confirmation admission, Tensorlake creation, and container session-ID replies are already tested separately).
   On the thirty-minute `ENVIRONMENT_LAUNCH_WAIT` timer in `agent_requests.rs:5039–5060`, the timeout branch (`Err(_)`)
   shares the same match arm as Delete/Replace (`Ok(None)`), already covered by
   `a_users_delete_or_replace_ends_the_wait_for_an_environment_launch`, and the CLI relay's own longer timeout prevents
   an indefinite wait. While `agent_requests.rs` has no `start_paused` tests, Members A and B both noted that the file
   does call `tokio::time::pause()` five times after setup (including lines 22252 and 22354). Member B argued reusing
   `hold_environment_launch` with `tokio::time::pause()` makes testing the thirty-minute expiry cheap; Member A agreed
   the test would be fairly cheap but still chose Option A because the backup timeout makes an undetected break mild,
   and Member C held Option A because advancing thirty minutes on the full `Harness` (with `SQLite` `spawn_blocking`,
   `FleetBuilder`, `FakeSupervisor`, and a 20-second setup timeout) risks timing fragility for a shared match arm.

## Where the members differed

- **Q3 (confident, settled in round 1):** All three members agreed unanimously and confidently on Option A from round 1;
  no debate round was needed.
- **Q4 (tentative, 2–1 favoring Option A):** In round 1, A and C chose Option A (confident: nothing beyond Q3) while B
  chose Option B (confident: add a test for the thirty-minute wait expiring using `hold_environment_launch` and Tokio
  clock advancement). For round 2, the chair noted that `agent_requests.rs` has zero `start_paused` tests; A and B both
  corrected the nuance by pointing out the file does call `tokio::time::pause()` after setup in five tests. B held
  Option B confidently (noting it would still drop the test if advancing thirty minutes exposed unrelated harness timers
  requiring a new simulated environment). A conceded the test would be fairly cheap, but held Option A confidently
  because the command's own backup timeout limits any break to a slightly later, less specific reply. C also held Option
  A confidently, pointing to the shared match arm with Delete/Replace and potential fragility of advancing thirty
  minutes on the full `Harness`. The best argument against Option A is that Delete/Replace tests only verify the reply
  text on user interruption, not that an undisturbed launch wait actually expires on its own at thirty minutes.

## Members' answers

### Q3: A, first answer

#### As the user

I ask an agent to tidy up how my machines look: "call this one Build box and make it green". The machine may well be the
one the agent runs on. Farhelm shows me a card with the old and new name and color, and I allow or deny it. That is what
I'd expect. If it were refused just because the agent runs there, I'd be puzzled, since the same request works for my
other machines.

#### Decision

Keep the app as it is. Agents may ask to rename or restyle any machine, including this one and their own, and I decide
each time. Correct the internal one-line summary so it says that only removal of those two is refused without a card.

#### Why

A rename or new color is harmless, easy to undo, and always needs my own Allow. Removal is different: this machine can't
be removed, and removing the agent's own host would cut the connection its request is waiting on. Neither reason applies
to a rename.

I checked all the sources. The code refuses only removal for these two hosts. The product rule names only removal, and
so does the detailed text under the same internal rule. The summary is the one outlier. Agents treat these rules as
authoritative, so a later one could "fix" the app to match and take away something useful. The correction is a few
words, and the maintainer has already ruled that untrue written rules get corrected.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I ask an agent to make my hosts easier to distinguish. It suggests naming this machine “Laptop” and giving the machine
it's working on a different icon.

I'd expect to see the proposed changes and decide whether to allow them. It would be puzzling if the agent could suggest
a better name for every machine except the two most immediately relevant to us.

Removing either is a different matter. I wouldn't want an agent to disconnect itself halfway through the request.

#### Decision

Keep allowing agents on ordinary hosts to request these appearance changes, with my explicit approval. Correct the
written summary to say that the restriction on these two hosts applies to removal.

#### Why

Changing a display name, icon or color leaves the destination and permissions alone. The approval card shows the
affected fields, and Farhelm checks again before writing that the proposed change still applies. Even permission to run
ordinary commands without asking doesn't authorize host edits.

The product rule `R-H806G` explicitly concerns removal. The detailed internal rule refers to that restriction, while the
summary of `R-GPVEN` omits the word that distinguishes removal from editing. The two implementation paths confirm the
distinction.

The maintainer has already said that discrepancies between written rules and implementation should be resolved. Here the
product behavior has a clear rationale, and correcting the summary is enough.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

An agent running on an ordinary machine can ask Farhelm to remove, rename, or change the icon or color of a machine in
my host list, and Farhelm always asks me first with an approval card showing what would change. If an agent asks to
remove my local computer or the machine the agent itself is running on, refusing that outright without bothering me
makes sense: local removal is impossible and removing its own host would cut off the connection mid-request. By
contrast, if an agent asks to rename or recolor my local computer or its own host, seeing an approval card and choosing
Allow or Deny is completely reasonable and safe. I never read Farhelm's internal rules, but I would care if a wrong
summary caused a future update to drop a working capability.

#### Decision

Leave the app as it is—agents may still ask to rename or restyle your local machine or their own host with your
approval—and tighten the one-line internal rule summary so it says only removal refuses those two hosts without a card.

#### Why

Renaming or restyling a host is cosmetic metadata that never touches permissions, destination, or the live connection,
and always requires an explicit Allow card (`R-P0GA9`, `R-RFQ34`). There is no product reason to take that away (Option
B). Both the product rule (`R-H806G`) and the detail section of `R-GPVEN`
(`crates/farhelm-helm/src/agent_requests/INTERNALS.md`) already limit the cardless refusal to removal; only the one-line
summary at line 73 reads too broadly. Per the 2026-12-24 written-rules ruling, inconsistent spec text is always brought
into consistency so future edits do not follow the wrong rule (ruling out Option C).

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

An agent asks to copy a session into a new container. The card shows the repository, and I allow it. I expect the copy
to have that repository. If a later update broke that, I'd find a container without my code, notice quickly, and start
it again. It would be annoying, but nothing would be lost. For the other leftovers I can't picture a situation where I'd
notice anything.

#### Decision

Nothing beyond the correction in Q3.

#### Why

- **The copy's repository is tested on the card, not in the launch that follows.** Farhelm works correctly today.
  Testing the launch needs a stand-in that can answer a checkout preview, which it can't do yet. The maintainer's triage
  asked for this part only if it was easy, and the general ruling drops tests that need new machinery.
- **The Tensorlake test stops before the sandbox comes up.** The report says other tests cover the remaining steps:
  creating a sandbox, and giving the agent its new session's ID.
- **The thirty-minute limit on an agent's wait has no test.** The answer the agent gets is tested through another route.
  Only the timer is not, and a failure there would be rare and mild.

The one change inside the app is an improvement: a new agent command can no longer be allowed inside sandboxes because
someone forgot to decide. The two removed checks could never fail, so nothing was lost.

#### What the user would still run into

None today. A later change could drop the repository from a copy unnoticed by tests. Nothing fundamental requires that
gap, but the result would be visible and recoverable, and few users would ever meet it.

#### Doubts

The copy gap is the closest call. If the stand-in learns to answer checkout previews for another reason, this test
should be added then.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I allow an agent to start a session in a new container, and building it takes over half an hour. I'd want the agent to
hear that setup is still going on and get on with something else. If that answer came ten minutes late, I doubt I'd
notice.

#### Decision

Nothing beyond the correction in Q3.

#### Why

Two separate limits end this wait. If the app's thirty-minute limit broke, the agent's command would still give up about
ten minutes later and report an unknown outcome. The launch carries on either way, and the session still appears in the
list. So an undetected break would mean a later, less helpful answer, not a stuck agent or lost work.

The wording of the "still being set up" answer is already tested through the case where I delete or replace the asking
session. Only the timer is untested. The maintainer's ruling drops tests that guard something this minor.

#### What the user would still run into

None today. A later change could delay that answer unnoticed by tests. Nothing fundamental requires the gap. It is small
because launches over thirty minutes are unusual and the second limit catches them.

#### Doubts

The less specific answer might lead an agent to launch a second container. I'd expect that to be rare, and I would have
to allow it.

#### What changed

My choice hasn't, but one fact needs correcting. The chair says this file has no tests that start with a paused clock.
That is true, but several of its tests pause the clock partway through, including on the container setup. So Member B is
right that the test would be fairly cheap. I still choose A because of the second limit, not the cost.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I approve an agent's request to start a session in a new container. Building it takes much longer than usual. I'd want
the agent to learn that setup is still going on, so it can get on with other work without accidentally requesting a
second container.

I also want to know that the eventual session will still appear even though the agent stopped waiting.

#### Decision

Add a small automated test for the thirty-minute wait expiring while setup continues. I wouldn't commission the other
suggested follow-ups.

#### Why

A test already checks the answer when I delete or replace the asking session. That doesn't establish that an agent left
alone ever receives that answer at the promised time. The command has a separate, longer deadline, after which the agent
may get a less useful answer.

The existing `hold_environment_launch` helper gets an approved build waiting at exactly the right point. Nearby tests
already advance Tokio's clock. Check that the request waits until the deadline, reports that setup continues, and leaves
the launch free to finish once released.

For the repository copy, the approval and launch both take their repository from the same plan. Testing the actual
checkout would require extending the simulated supervisor. For Tensorlake, the new test reaches the provider after
approval, and the shared successful response is covered through containers. Neither warrants duplicating that setup.

#### What the user would still run into

The agent may have to look up the session later. Nobody knows the final result of an unfinished launch at the deadline.

#### Doubts

The separate command deadline limits the consequences of a missing helm deadline. I favor the test because the existing
helpers make it inexpensive.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I approve an agent's request to start a container. The build takes half an hour. I'd want the agent to learn that setup
is still running, so it can carry on without requesting another container or assuming the first one failed.

#### Decision

Add an automated test for the thirty-minute wait expiring while setup continues. Leave the other coverage gaps alone.

#### Why

The Delete and Replace tests establish what Farhelm says when the user interrupts the wait. Neither establishes that the
wait ends on its own.

There is already a way to test this cheaply. `hold_environment_launch` returns with an approved build held open and the
agent awaiting its answer. The same file calls `tokio::time::pause()` five times, including at lines 22252 and 22354,
after setting up a full container fleet. Those tests already check deadlines and continuing work.

Use that pattern to advance the clock while the build is held, check the agent's answer, and release the build to verify
that it continues.

The repository and Tensorlake gaps require more setup and overlap substantially with existing checks.

#### What the user would still run into

The agent may have to look up the session later. Nobody knows the final outcome of a launch that hasn't finished.

#### Doubts

Advancing thirty minutes could expose unrelated timers in the test setup. I wouldn't build a new simulated environment
to accommodate them.

#### What changed

The chair is correct that the file has no `start_paused` tests. It does use paused time extensively after setup. That
distinction strengthens my original recommendation. The other members' argument about the cost would persuade me if the
necessary machinery weren't already there.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I never see these automated tests directly, and nothing in how Farhelm handles agent commands changed. Future updates
are now guarded against mislabeling which machine an agent is on, letting sandboxed agents edit templates, hiding
template shortcuts, dropping a copied session's repository from its approval card, targeting another session's sandbox
through a template, misclassifying forged non-YOLO launches, honoring stale approvals after reconnects or disconnects,
or failing to return the new session ID after an approved container launch.

#### Decision

Nothing else needs to happen beyond Q3.

#### Why

All six commits (`#6483`–`#6488`) are clean, verified by deliberate breaks, and passed review and testing. The one tiny
production change—turning the confined-agent refusal list in `agent_requests.rs` into an exhaustive
`ParsedAgentVerb::reaches_past_an_environment` match—keeps every existing answer while preventing future commands from
slipping through silently. None of the three remaining coverage notes in the report warrants a follow-up under the
2026-12-24 ruling:

- In `clone_environment_for_agent`, the card and launch share the same `PlannedEnvironmentLaunch.repo` field; asserting
  it downstream would require adding checkout-preview scripting to the test supervisor for very little extra protection.
- The Tensorlake test already guards charge-confirmation admission, while Tensorlake's own tests cover sandbox creation
  and the new container test covers the shared session-creation-to-ID-reply path.
- The 30-minute launch wait's "still being set up" reply is already tested via session delete/replace during launch;
  only the timer duration itself is untested.

#### What the user would still run into

Nothing today. Three narrow test-coverage edges remain (downstream clone checkout preview, full online Tensorlake
creation from an agent request, and the 30-minute wait timer itself). Closing them is avoidable with additional test
fixture machinery, and small because existing tests cover the underlying paths and nothing is broken.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I never see automated tests directly, and nothing in how Farhelm handles agent commands changed. If I approve an agent's
request to start a new sandbox or container and the build takes longer than thirty minutes, Farhelm tells the agent that
setup is still running so it does not launch a second one. Nothing is broken today.

#### Decision

Nothing else needs to happen beyond Q3.

#### Why

All six commits (`#6483`–`#6488`) are clean and verified by deliberate breaks, and the one small app change—making
confined-agent verb refusals an exhaustive match—prevents future commands from slipping through silently. For the
thirty-minute launch-wait timer Member B wants tested, `agent_requests.rs:5039–5060` is a single
`tokio::time::timeout(ENVIRONMENT_LAUNCH_WAIT, ...)` whose timeout branch (`Err(_)`) shares the exact same match arm as
Delete/Replace (`Ok(None)`), which `a_users_delete_or_replace_ends_the_wait_for_an_environment_launch` already tests.
Crucially, `agent_requests.rs` has zero `start_paused` tests, and `hold_environment_launch` runs on the full `Harness`
with `SQLite` (`spawn_blocking`), `FleetBuilder`, `FakeSupervisor`, and a 20-second `tokio::time::timeout` around
setup—where paused-time auto-advancing is fragile without refactoring or a deadline hook. Even if the helm timeout were
somehow dropped, the command relay's own deadline prevents an indefinite hang. The clone checkout preview and full
online Tensorlake launch likewise need heavy or duplicate fixture machinery.

#### What the user would still run into

Nothing today. Three narrow test-coverage edges remain (downstream clone checkout preview, full online Tensorlake
creation from an agent request, and the thirty-minute wait timer itself). Closing them is avoidable with extra test
fixture machinery, and small because existing tests cover the underlying paths and nothing is broken.

#### Doubts

None.

#### What changed

Held Option A. Checking `hold_environment_launch` and the chair's fact confirmed `agent_requests.rs` has no paused-time
setup and wraps `ENVIRONMENT_LAUNCH_WAIT` directly around an already-tested shared arm, so testing the timer alone does
not justify paused-time harness work or a deadline hook.

Option: A Confidence: confident Limits: small
