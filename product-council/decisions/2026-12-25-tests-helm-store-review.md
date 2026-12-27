# Follow-ups after repairing storage, preference, and environment tests

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-helm-store
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent repairs strengthened automated tests for saved hosts, remembered preferences, configuration imports, containers,
and sandboxes, and clarified the written product rule stating that a Custom permission launch clears the remembered
permission mode. Two follow-up questions came out of reviewing these changes:

1. **15-minute wait after an unanswered container creation request:** When a container creation request gets no answer
   (for instance because the connection dropped mid-launch) and the container engine reports no container under that
   name, Farhelm refuses for 15 minutes both to send a second creation request and to forget the leftover entry when you
   try to delete it — so two creates cannot run at once and a late-arriving container is not left running untracked.
   Today, the failed-launch message directs you to Hosts to retry Delete, and clicking Delete during that window refuses
   without explaining that retrying works once 15 minutes have passed. Meanwhile, Farhelm's written rules for Tensorlake
   cloud sandboxes document this 15-minute wait (and their Delete refusal already tells you to wait and try again),
   while the container rules cover container creation without mentioning the 15-minute wait. Should Farhelm leave this
   undocumented, only add a sentence to the container rules, or both document the 15-minute wait in the container rules
   and update the Delete refusal message in plain language so users know when to retry?
2. **Anything else needed after these changes:** Beyond the container 15-minute wait above, does anything else in these
   changes need a fix, follow-up, or decision — in particular, the "Start a session" help page currently mentions only
   an agent's default (and omits Custom permission flags) when explaining which launches clear the remembered permission
   mode, while the linked Agents page already lists Custom flags?

## As the user

1. I start a container session and the connection drops while the container is being created. The launch fails, and
   Farhelm leaves an entry in Hosts and tells me to open Hosts and retry Delete. I click Delete right away, and Farhelm
   refuses because an unanswered create may still be running and says "the row was retained" — without explaining what a
   row is, whether waiting will help, or whether I should try again in seconds, minutes, or tomorrow. I could think the
   entry is stuck forever or keep clicking Delete right away and hitting the same refusal.
2. Nothing in the Farhelm app changed in this work. On the documentation site, if I read only the "Start a session" page
   without clicking its link to the Agents permission modes section, I might expect my earlier permission choice to stay
   remembered after a Custom launch. Even then, the next time I open the launcher I can see the selected permission mode
   and change it before launching, and the next regular documentation update will align that sentence.

## Decision

1. **15-minute wait after an unanswered container creation request — confident:** Add one sentence to the written
   container rules documenting the 15-minute wait (measured from the original creation request) before an unanswered
   create is treated as absent — covering both repeating a creation request and deleting the leftover entry when no
   container is found, while leaving room to recover a container that appears during the window and making no promise of
   automatic retry. In the same small change, reword the container Delete refusal message in plain language so it
   explains that the container may still be starting, that its entry stays in the list for now, and to try deleting
   again once 15 minutes have passed since the launch (matching Tensorlake cloud sandboxes). Leaving the rule silent or
   updating only the written rule without improving the refusal message were both turned down: the first leaves the
   written rules incomplete, and the second fixes internal documentation while leaving users hitting a confusing
   dead-end that Farhelm itself sent them to.
   - _Limits:_ After a lost container-create reply, deleting the leftover entry can still be refused for up to 15
     minutes even when no container was actually created (necessary: when the reply was lost and a lookup finds nothing,
     Farhelm cannot tell from an empty lookup whether the original create is still running; the exact 15-minute length
     is a policy choice).
2. **Anything else needed — confident:** Nothing else needs to happen — no follow-up plan, code change, or extra
   documentation note is needed. The next regular documentation update (which checks every change to Farhelm's written
   product rules) will automatically inspect the updated permission-memory rule and update the "Start a session" guide
   (explaining that a successful Custom launch clears the remembered permission mode while recent launch setups and
   saved templates keep their own flags). Recording a separate documentation note or editing the guide immediately was
   turned down because the regular documentation update already tracks every product-rule change even when it arrived
   alongside test repairs, and the linked permission-modes section already states the Custom exception.
   - _Limits:_ Until the next regular documentation update runs, someone reading only the "Start a session" guide
     without following its link to the Agents permission modes section will not see that a Custom launch clears the
     remembered permission mode (avoidable by editing that guide page now; small, because the linked section already
     documents it and the launcher displays the active permission mode before every launch).

## Why

1. Although no UI button currently triggers an early second container create, all three members found that the same
   15-minute `CREATE_SETTLE_SECS` window (`crates/farhelm-helm/src/environment/build.rs`, lines 28–34) is directly
   user-visible during `Podman::destroy` (`crates/farhelm-helm/src/environment/podman.rs`, line 1857), right after the
   failed-launch path tells the user to open Hosts and retry Delete. Unlike Tensorlake's Delete refusal
   (`crates/farhelm-helm/src/tensorlake/hosts.rs`, line 985), which tells the user the sandbox may still be starting and
   to wait a few minutes before retrying Delete, Podman's says only
   `"an unanswered container create may still be running; the row was retained"`. `CONTRACT/environments-containers.md`
   (`R-S1AE1`) already cites `lost_session_create_records_login_and_refuses_an_automatic_second_run` without stating the
   15-minute wait, while Tensorlake's rules (`R-RHMWC` and `R-689P5`) document the exact same shared window for both
   setup and Delete. Adding one sentence to the container rules and rewording that single refusal string requires no new
   timers, state, or behavior changes, keeps rules and tests in sync (`2026-12-24-wrong-written-rules.md`), and removes
   an avoidable user dead-end cheaply. The message should state the 15-minute wait from the original creation request
   rather than implying another 15 minutes after each refusal.
2. Across all seven commits (`94a94c3ed` through `5265506a8`), no shipped behavior changed and all twelve planned test
   repairs (plus the matching snapshot-build recipe-deletion wait test) landed cleanly. The only leftover was the
   omission of Custom launches on `website/src/content/docs/docs/using/start-a-session.mdx` (whose same paragraph
   already links to `website/src/content/docs/docs/agents/index.mdx`, which lists "an agent's default, Custom flags, or
   a YOLO-only agent"). Checking `website/.agents/refreshing.md` and `website/src/data/docs-refresh.json`
   (`refreshed_at: 2026-12-23`) and running the refresh lookup tool confirmed that a regular docs refresh scans every
   diff touching `CONTRACT/` since `refreshed_through` regardless of whether a commit is prefixed `test:`, and commit
   `94a94c3ed` (2026-12-25) updated `R-RMC2Y` in `CONTRACT/launch-agent-options.md`, which maps directly to
   `start-a-session.mdx`. Because `website/docs-notes.d/README.md` reserves manual notes for details a writer could miss
   from `CONTRACT/` alone, no extra note is needed.

## Where the members differed

- **Q7:** In round 1, A and C chose Option B (document the 15-minute wait in the container rules only, covering both
  create and Delete), while B chose `other`, proposing also adding the 15-minute wait to the user-facing Delete refusal
  message. In round 2, A and C both checked the failed-launch Delete path and Tensorlake's friendlier refusal wording
  and moved to `other`, converging unanimously and confidently on B's proposal. Note on the script's comparison:
  `product-council.ts` reported `no majority` on Q7 because all three members picked `other` (the script compares option
  letters only and cannot know whether separate `other` answers agree); in substance all three converged on the exact
  same decision, so Q7 is **confident**.
- **Q8:** In round 1, A and C chose Option A (nothing else needed; leave the guide sentence to the next regular docs
  refresh), while B chose Option B (record the `start-a-session.mdx` update for the next refresh, noting that saved
  setups and templates keep their own flags). In round 2, after verifying that the refresh workflow reads `CONTRACT/`
  diffs regardless of a `test:` commit prefix and maps `R-RMC2Y` directly to `start-a-session.mdx`, B moved to Option A,
  making it unanimous and confident.

## Members' answers

### Q7: A, first answer

#### As the user

I start a container session and the connection drops just as the container is being created. The launch fails and an
entry stays behind. I press Delete, and Farhelm refuses because the container may still be on its way. I would want to
know that this clears up by itself, and roughly when.

#### Decision

Add one sentence to the container rules: when a create request got no answer and no container is found, Farhelm neither
sends another nor treats the container as gone until 15 minutes have passed.

#### Why

The brief calls this purely internal, and that is only half right. The same 15-minute wait also governs deleting such an
entry. In the code, Delete refuses with "an unanswered container create may still be running" until the time is up. So
the wait can reach a user, and the sentence should cover Delete as well as a repeated create.

The behavior is right. Forgetting the entry early could leave a container running that Farhelm no longer tracks. The
rules for Tensorlake sandboxes already state the same wait for both setup and Delete. Writing it down costs one
sentence, changes nothing in the app, and explains the test the rules already cite.

#### What the user would still run into

- Delete can be refused for up to 15 minutes after a lost create. The wait is necessary: Farhelm can't know whether an
  unanswered request is still being carried out.
- The refusal doesn't say how long to wait. That is avoidable by adding "try again in 15 minutes" to the message. It
  needs a connection lost at one particular moment, and trying again later works, so few people would meet it.

#### Doubts

I traced the Delete refusal by reading and didn't reproduce it from the app.

Option: B Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

My container launch fails because the connection dropped, and Farhelm tells me to open Hosts and retry **Delete
container**. I do that at once and get "an unanswered container create may still be running; the row was retained". I
don't know what a row is, whether waiting helps, or how long to wait. I would probably press Delete several more times.

#### Decision

Add the sentence to the container rules, covering both a repeated create and Delete. Also reword the Delete refusal in
plain language: the container may still be starting, so its entry stays in the list, and Delete can be tried again once
15 minutes have passed since the launch.

#### Why

Farhelm sends the user to a button that then refuses, without saying when it will work. The wait itself is right,
because forgetting the entry too early could leave a container running that Farhelm no longer tracks.

Farhelm already handles the same situation better for Tensorlake sandboxes. There it says the sandbox may still be
starting, that the host stays in the list, and to wait a few minutes before using **Delete sandbox** again. Containers
should follow that pattern.

The cost is one sentence in the rules and one reworded message, with the usual wording review. No behavior changes.

#### What the user would still run into

- Delete can still be refused for up to 15 minutes. This is necessary: Farhelm can't know whether a request that got no
  answer is still being carried out.

#### Doubts

I traced this by reading and didn't reproduce it. The situation is uncommon, but the fix is extremely simple.

#### What changed

Member B's point about the message changed my mind. I had listed the missing duration as a small limit and left it. I
then found that the failed launch sends people straight to Delete, and that the sandbox version already gives this
advice. Documenting the wait while leaving that message would fix the rules and not the user's problem.

Option: other Confidence: confident Limits: necessary

### Q7: B, first answer

#### As the user

A container launch fails after the connection drops. Farhelm says it couldn't finish cleaning up and directs me to
Hosts. I try Delete there and learn that creation may still be running. I'd want to know when another attempt makes
sense and whether I'm at risk of creating a second container.

#### Decision

Document the 15-minute rule for both repeating an unanswered creation request and accepting that the container is absent
during cleanup. When that wait prevents cleanup, tell the user when to try again.

#### Why

The early repeat appears unreachable through ordinary launch controls. The same wait has a user-visible consequence,
though. The container provider also applies it during deletion when it has no container ID and finds nothing under the
reserved name. The failed-launch path passes that explanation back to the user and suggests retrying Delete.

The current explanation omits the duration. A person following that advice can immediately encounter the same refusal.

The rule should measure the wait from the original request. A container found meanwhile can be checked and recovered.
Expiry permits absence to count toward a later decision. It promises neither automatic retry nor certainty that a late
request can never finish.

#### What the user would still run into

Cleanup may have to wait even when no container was actually created. A lost reply and an empty lookup cannot establish
that the original request has finished. Fifteen minutes is a policy choice. Removing the uncertainty itself would
require better evidence from the runtime about the original request.

#### Doubts

None about documenting the existing behavior. I would retain the current duration absent evidence that it causes
problems.

Option: other Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

My container launch fails, and Farhelm tells me to open Hosts and retry Delete. I do that immediately. It refuses
because the container may still be appearing. I need to know whether to try again in seconds, minutes or tomorrow.

#### Decision

Document the 15-minute wait for both repeating creation and treating a missing container as gone. Include the duration
in the Delete refusal, measured from the original creation attempt.

#### Why

This is already a user-visible recovery path. The failed-launch explanation includes the cleanup failure and directs the
user to retry Delete. The same condition that prevents a duplicate creation can prevent that advice from working.

The refusal already knows why cleanup stopped. Explaining that Farhelm waits up to 15 minutes from the creation request
requires no new operation, timer or persistent state. A static explanation of the window is sufficient. Telling someone
to wait another 15 minutes after each refusal would be misleading.

The written rule should also leave room to recover a container that appears during the window, and should make no
promise of automatic retry when the time expires.

#### What the user would still run into

An unanswered request can keep an entry around even when no container was created. Farhelm cannot distinguish that
situation from a request still being processed using an empty lookup alone. Some uncertainty is fundamental, although
the particular duration is a policy choice.

#### Doubts

None about including the duration in the explanation.

#### What changed

I still favor `other`. Member A makes a fair case that relatively few people will encounter this refusal. The deciding
factor for me is that Farhelm itself directs those people to an action that may be premature, and the missing
information is inexpensive to supply.

Option: other Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

I never read Farhelm's internal rulebook. Today there is no button to retry a container launch whose creation request
went unanswered, though if I try to delete that leftover container entry within 15 minutes while Podman still does not
report a container under that name, Farhelm holds the row back rather than forgetting it prematurely. What I care about
is that future changes don't accidentally remove that 15-minute safety wait and cause duplicate container creates or
orphaned containers.

#### Decision

Add one sentence to the container rules documenting the 15-minute wait before an unanswered container creation request
settles as absent and can be retried or forgotten.

#### Why

The maintainer's rule from `2026-12-24-wrong-written-rules.md` is clear: when the written rules and implementation are
out of sync, bring them into consistency. Here `CONTRACT/environments-containers.md` (`R-S1AE1`) already cites
`lost_session_create_records_login_and_refuses_an_automatic_second_run`, yet neither `R-S1AE1` nor
`crates/farhelm-helm/src/environment/INTERNALS.md` mentions the 15-minute window (`CREATE_SETTLE_SECS` in
`environment/build.rs`), even though `Podman::create` (line 1593) and `Podman::destroy` (line 1856) both enforce it and
Tensorlake's rules (`R-RHMWC` and `R-689P5`) explicitly state the exact same shared 15-minute window. Leaving the rule
silent while citing the test invites a future agent adding retry support—or touching container deletion—to treat the
refusal as undocumented or accidental. Adding one sentence costs almost nothing and introduces zero code complexity.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

I start a container session and my connection drops while the container is being created. Farhelm leaves the entry in
Hosts so I can clean it up. I click Delete and Farhelm refuses because the create request may still be running—without
telling me that this clears up on its own or how long to wait. I could think the entry is stuck permanently or keep
retrying Delete immediately and hitting the same refusal.

#### Decision

Add one sentence to the container rules documenting the 15-minute wait before an unanswered container create settles as
absent (for both repeating a create and deleting the entry), and update the container Delete refusal message to tell the
user about that 15-minute wait so they know when to retry.

#### Why

Checking `crates/farhelm-helm/src/environment/podman.rs` (line 1857) against
`crates/farhelm-helm/src/tensorlake/hosts.rs` (line 985) confirms Member B's point: Tensorlake's Delete refusal already
tells the user to wait a few minutes and try Delete again, whereas Podman's says only
`"an unanswered container create may still be running; the row was retained"`—no hint that retrying later works, nor how
long to wait. Because `CONTRACT/environments-containers.md` (`R-S1AE1`) already cites the repaired test for the shared
15-minute `CREATE_SETTLE_SECS` window, updating that one refusal string alongside the one-sentence spec addition
(covering both create and Delete) is tiny, breaks no existing test assertions, removes an avoidable user dead-end, and
fits Principle 5 and Principle 8.

#### What the user would still run into

Deleting an entry after a lost container-create reply can still be refused for up to 15 minutes when Podman reports no
container under that name. That wait is necessary: when the reply was lost and lookup finds nothing, Farhelm cannot know
whether the original create is still in flight.

#### Doubts

None.

#### What changed

Changed from Option B to `other` (and `Limits` from `none` to `necessary` for the unavoidable wait). Member B caught a
real user-facing gap I had missed: `podman.rs:1857` omits any retry guidance or duration, unlike Tensorlake's matching
refusal, and fixing that one string while already adding the spec sentence eliminates an avoidable rough edge cheaply.

Option: other Confidence: confident Limits: necessary

### Q8: A, first answer

#### As the user

Nothing in the app changed. The one loose end is in the docs. The page about starting a session says Farhelm remembers
my last permission choice except when it was an agent's default. If I launch once with Custom permissions, my remembered
choice is cleared too. Next time the form shows the agent's default, which I can see and change before launching. I
would hardly notice.

#### Decision

Nothing else needs to happen. The next regular docs refresh can correct that sentence.

#### Why

I read the report with its landing notes, the scope of all seven commits, and the container test change in full. The
commits change tests, rule text and reading lists, not what Farhelm does.

The docs sentence is incomplete, not harmful. The docs page about agents already lists Custom among the exceptions. This
plan also changed the written rule on remembered permissions, and it did so after the last docs refresh. The refresh
reads every rule change since then, so it should find this without a separate note. Earlier council answers left similar
docs gaps to the refresh as well.

The longer reading list for database changes needs nothing, because the review process splits it when necessary.

#### What the user would still run into

- The page on starting a session leaves out the Custom exception until the next refresh. This is avoidable with a
  one-line edit or a note for the refresh. A typical user wouldn't be bothered, since the form shows the permission mode
  before every launch.

#### Doubts

The refresh could overlook it, because the change arrived in a commit labeled as test work. A short note would remove
that risk, but I don't think it needs a decision.

Option: A Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I choose YOLO for Claude, later launch once with Custom permissions, and next time the form is back on Guarded. The page
about starting a session didn't tell me that would happen. I can see the mode in the form and change it before
launching, so I would hardly be bothered.

#### Decision

Nothing extra needs to be recorded. The next regular docs refresh should correct the page.

#### Why

All three of us want the same correction at the same time. The only open question is whether the refresh could miss it,
and I checked that. The refresh procedure reads changes to the written rules whatever the commit is labeled, using a
lookup tool. I ran that tool on this commit, and it lists the page about starting a session among those to check.

The guidance for docs notes reserves them for things a docs writer could easily miss. This isn't one, because the
changed rule says plainly that a Custom launch clears the remembered choice.

The same paragraph also links to the page that already names Custom as an exception.

#### What the user would still run into

- Until the refresh, the page leaves out the Custom exception. This is avoidable by editing it now. A typical user
  wouldn't be bothered, because the form shows the mode before every launch.

#### Doubts

The lookup lists the page as related to the changed rules. It doesn't point at the sentence, so the writer still has to
notice it.

#### What changed

My earlier doubt was that the refresh might overlook a commit labeled as test work. Running the lookup removed most of
that doubt. Member B's wording for the correction is good, including that saved setups and templates keep their own
flags, but it describes work the refresh already covers.

Option: A Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

I explicitly choose YOLO for Claude, then launch another session with Custom permission flags. When I next open a fresh
launcher, Claude is back to Guarded. The page about starting a session led me to expect that my last explicit choice
would be remembered. I want to understand which settings will carry over, especially when they determine whether an
agent asks before acting.

#### Decision

Correct the **Start a session** help page at the next documentation refresh. Explain that a successful Custom launch
clears the previous remembered permission choice across clients, while saved setups and templates can still retain their
own flags.

#### Why

The launcher guide currently names only the agent's default as an exception. The Agents overview also mentions Custom
and YOLO-only agents. Neither distinction is hard to explain, and the launcher guide already discusses Custom in the
next paragraph.

The repaired test establishes something stronger than simply declining to remember Custom. It first stores an explicit
YOLO choice and then verifies that the Custom launch clears it. The updated written rule agrees with the implementation.

I found no further repair warranted in the import checks, container account checks, or tests of the order in which
sandbox cleanup is recorded and performed.

#### What the user would still run into

None once the guidance is consistent. A recent setup can still restore Custom flags even though a fresh launcher has
forgotten the earlier permission choice. The documentation should make that distinction explicit.

#### Doubts

None. This is a pre-existing documentation discrepancy exposed by the work. The product behavior should stay as it is.

Option: B Confidence: confident Limits: none

### Q8: B, final answer

#### As the user

I read that Farhelm remembers my last explicit permission choice. After a Custom launch, I discover that my previous
choice has been cleared. I can see the new selection before launching again, but the starting-a-session guide left me
with the wrong expectation.

#### Decision

Let the next regular documentation refresh correct the incomplete explanation. No additional reminder or documentation
note is needed.

#### Why

The refresh procedure explicitly requires reading changes to the product rules, independently of commit titles. The
changed rule on remembered permissions states directly that Custom clears the previous choice. The website's mapping
also identifies both the starting-a-session guide and the Agents overview as pages affected by that rule.

The instructions reserve extra notes for details a writer could easily miss from the change and the rules alone. This
particular behavior is the substance of the rule change. The commit message explains it too.

The correction should still distinguish a fresh launcher's remembered choice from flags retained in a template or recent
setup.

#### What the user would still run into

Until the next refresh, the starting-a-session guide omits the exception. An earlier documentation edit could remove
that gap. Its consequence is small because the linked Agents overview already lists Custom among the exceptions and the
launcher displays the selected permission mode before launch.

#### Doubts

None. The refresh has the information and the page mapping it needs.

#### What changed

I moved from B to A. My earlier answer called for the correction at the next refresh. Having checked how that refresh
selects changes and pages, I see no reason to record another task to make the correction happen. The `test:` title does
not exclude the changed product rule.

Option: A Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

Nothing in Farhelm changed in this work—only automated tests of saved hosts, preferences, configuration imports,
containers, and sandboxes, plus one clarifying phrase in Farhelm's internal rules about Custom permissions clearing the
remembered permission mode. Everything I use works as before, with better protection against regressions.

#### Decision

Nothing else needs to happen after these changes, beyond Q7.

#### Why

Inspecting the plan, report, and all seven commits (`94a94c3ed` through `5265506a8`) confirms all twelve test repairs
(plus the bonus matching repair to the snapshot-build recipe-deletion wait test) landed cleanly, passed 33
deliberate-fault checks and the full helm/store suites, and kept `spec-for check` clean. The only leftover raised by
landing reviewers was that the user docs page `website/src/content/docs/docs/using/start-a-session.mdx` mentions only an
agent's default when explaining remembered permissions and omits Custom flags. However, the very same paragraph links
directly to `website/src/content/docs/docs/agents/index.mdx` ("Permission modes"), which already states all three
exceptions ("an agent's default, Custom flags, or a YOLO-only agent"), and commit `94a94c3ed` already updated `R-RMC2Y`
in `CONTRACT/launch-agent-options.md` so the next routine docs refresh will see it automatically without needing a
dedicated follow-up plan.

#### What the user would still run into

Someone reading only the "Start a session" docs page (without following its link to the Permission modes page) won't see
that Custom launches clear the remembered permission mode until the next routine docs refresh. That is avoidable in
principle by editing the docs page now, and small because the linked page already documents it and the next routine
refresh covers it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

Nothing in Farhelm changed in this work. On the documentation site, the "Start a session" page mentions only an agent's
default when explaining which launches clear the remembered permission mode, while the linked "Permission modes" page
already explains that Custom flags and YOLO-only agents clear it too. Since the launcher always shows the chosen
permission mode before I launch, I would hardly be tripped up, and the regular documentation refresh will align that
sentence.

#### Decision

Nothing else needs to happen now—no code PR, follow-up plan, or separate documentation note is needed—because the next
regular documentation refresh will pick up the updated permission-memory rule automatically.

#### Why

Checking `website/.agents/refreshing.md` (step 1) and `website/src/data/docs-refresh.json` (`refreshed_at: 2026-12-23`)
settles the concern that a `test:`-labeled commit might be skipped. A full docs refresh does not filter only by
`feat:`/`fix:` commit titles: it explicitly reads every diff touching the product parts of `CONTRACT/` since
`refreshed_through` via `scripts/spec-for --diff`, and commit `94a94c3ed` (2026-12-25) directly updated `R-RMC2Y` in
`CONTRACT/launch-agent-options.md` to add Custom launches. Likewise, `website/docs-notes.d/README.md` instructs not to
add a note when the change is already visible in `CONTRACT/`. Meanwhile,
`website/src/content/docs/docs/agents/index.mdx`—linked directly from the same paragraph in
`start-a-session.mdx`—already documents Custom flags clearing remembered permissions.

#### What the user would still run into

Someone reading only the "Start a session" page without following its link to "Permission modes" won't see that Custom
launches clear the remembered permission mode until the next regular docs refresh. That is avoidable with a standalone
docs edit now, and small because the linked page already states it and the form always shows the active mode before
launch.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`. Checking `website/.agents/refreshing.md` and
`website/src/data/docs-refresh.json` confirmed that the docs refresh automatically inspects all `CONTRACT/` diffs since
`2026-12-23`, so commit `94a94c3ed`'s `R-RMC2Y` update will not be missed despite its `test:` commit prefix, and no
separate docs note or follow-up item is needed.

Option: A Confidence: confident Limits: small
