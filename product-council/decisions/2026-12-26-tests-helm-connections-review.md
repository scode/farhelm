# Follow-ups after strengthening host connection and file transfer tests

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-helm-connections
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work strengthened eleven existing automated tests covering file transfers, configuration exports and imports,
approved tunnels, host sign-in, removed or paused hosts, phone alerts, and agent-created sessions, and updated one
written rule. Nothing changed in how Farhelm behaves today. Three follow-up questions came out of reviewing these
changes:

1. **No written rule stating that file and configuration transfers follow no HTTP redirects:** When you upload or
   download a file, or export or import configuration, Farhelm's desktop app already refuses to follow HTTP redirects so
   another server cannot answer in place of your helm and report a fake success, and a new test now guards that
   behavior. Other security-sensitive requests Farhelm makes each have a written product rule forbidding redirects, but
   file and configuration transfers do not yet have one. (Adding a new security rule still requires maintainer approval
   as a normal rule change.) Should Farhelm leave the written rules as they are, or plan a follow-up to add a concise
   written rule stating that file and configuration transfers follow no redirects, linked to the new test?
2. **Written "Sign-in needed" rule omitting automatic cleanup of a leftover saved mark:** When you cancel an SSH
   sign-in, Farhelm saves a "Sign-in needed" mark so it leaves that host alone — even after Farhelm restarts — until you
   press Retry or edit the host's connection settings. If you already retried and connected, but saving the removal of
   that mark failed, a running Farhelm that knows the sign-in wait has ended clears the leftover mark automatically on
   its next connection attempt without asking for Retry again. The written rule already cites the test for this cleanup,
   yet its text never mentions it. Should Farhelm leave the written rule as it is, or update its text so it explicitly
   states this automatic cleanup while keeping clear that a newly started Farhelm still honors a saved sign-in wait?
3. **Anything else needed after these test changes:** Beyond those two written-rule updates, does anything else in these
   changes need a fix, follow-up, or decision?

## As the user

1. I drop a file onto a session — or export and import my configuration — and Farhelm tells me it succeeded. I need that
   answer to come from my own helm, never from another server reached through an unexpected redirect. That works today,
   and while I never read Farhelm's written rules, I want that boundary written down so future changes do not quietly
   drop it.
2. I cancel an SSH sign-in and expect Farhelm to leave that host alone, even if I restart Farhelm. Later I press Retry
   and connect. If the connection drops briefly after that, I expect Farhelm to reconnect on its own rather than asking
   for Retry a second time merely because saving the removal of the old mark failed. Both behaviors already work today;
   I never see the written rule, but I want it to match how Farhelm actually works.
3. None of these test changes alter how Farhelm behaves today. What I care about is that future releases cannot quietly
   break file transfers, sign-in handling, tunnel approvals, staying quiet for removed hosts, or phone alerts without a
   test failing — and nothing else in these changes leaves a gap I need to worry about.

## Decision

1. **No written rule stating that file and configuration transfers follow no HTTP redirects — confident:** Plan a
   follow-up (with maintainer approval for the rule wording) to add a concise written rule stating that file uploads,
   downloads, and configuration transfers follow no HTTP redirects — and that a redirected transfer counts as failed —
   linked to the new redirect test. Leaving the rules unchanged was turned down because developers and coding assistants
   treat written rules as binding when changing Farhelm, and every other security-sensitive request Farhelm makes
   already states its no-redirect rule. Nothing changes for the user today.
   - _Limits:_ None from adding the written rule. (An unexpected redirect already fails visibly and can leave an
     upload's outcome uncertain; that behavior is unchanged.)
2. **Written "Sign-in needed" rule omitting automatic cleanup of a leftover saved mark — confident:** Update the written
   "Sign-in needed" rule to state that a running Farhelm which knows a host's sign-in wait has ended clears a leftover
   saved mark on its next connection attempt without another Retry, while preserving the existing rule that a newly
   started Farhelm still honors a saved sign-in wait until Retry or a settings edit. Leaving the rule unchanged was
   turned down because the prose currently contradicts the tested cleanup; a broader wording saying any saved mark from
   an earlier run clears on its own was turned down because it would wrongly imply that a saved sign-in wait clears
   after a restart. Nothing changes for the user today.
   - _Limits:_ None from updating the written rule. In Farhelm itself, if Farhelm quits after a failed save before it
     clears the leftover mark, the next start still asks for Retry once because it cannot tell a leftover mark apart
     from an intentional cancellation (avoidable only by keeping a separate saved record of the user's action; small,
     because it takes both a failed save and a restart before the next connection attempt).
3. **Anything else — confident:** Nothing else needs to happen beyond the two small written-rule updates above.
   - _Limits:_ None in the app. When a developer runs the upload test and it fails, the test's stand-in server keeps the
     connection open so the test waits five minutes before reporting the failure (avoidable by stopping the stand-in
     server as soon as the check fails; small, because it happens only when the test is already failing and cannot turn
     a failure into a pass).

## Why

1. `crates/farhelm-helm-client/src/transfers.rs` (lines 428–438) already configures the shared transfer client with
   `.no_proxy().redirect(reqwest::redirect::Policy::none())` for uploads, downloads, and configuration transfers, and
   `a_redirect_is_refused_and_never_followed` in `crates/farhelm-helm-client/src/transfers/tests.rs` now guards it.
   However, `crates/farhelm-helm-client/CONTRACT.md` neither states the no-redirect guarantee nor links that test in any
   `enforced_by` list, even though Farhelm's other security-sensitive HTTP clients (`R-8YYQY`, `R-1E8H3`, `R-TJ3KT`,
   `R-XYM7C`) each carry an explicit no-redirect rule. As the plan report clarified, the demonstrated threat is a
   redirected server returning a forged success answer (not forwarding the file or credentials); stating the rule
   concisely — possibly right alongside `R-EKDXV` since that contract file is already over its size target — prevents a
   future HTTP-client refactor from quietly restoring default redirect following. The cost is a sentence or two and can
   share one tiny spec-hygiene PR with Q7 (subject to maintainer approval for the trust-boundary wording).
2. In `crates/farhelm-helm/src/client/CONTRACT.md`, `R-MX1T3` already cites
   `a_stale_persisted_freeze_is_cleared_on_the_next_pass` in its `enforced_by` line, yet its prose only says a persisted
   freeze holds until Retry or a settings edit. Checking `lift_stale_sign_in_freeze` and the test in
   `crates/farhelm-helm/src/manager.rs` showed that the brief's wording ("saved from an earlier run") was wrong: on
   startup, a helm still restores and honors a saved freeze; automatic cleanup happens only when the running connection
   manager knows the host is not frozen but finds a leftover persisted mark (for example after a failed write clearing
   it). Adding one accurate sentence to `R-MX1T3` aligns the written rule with the implementation and test per the
   2026-12-24 ruling on wrong written rules (`product-council/decisions/2026-12-24-wrong-written-rules.md`) without
   weakening the restart promise.
3. Reviewing all nine commits, the plan, and both reports confirms all twelve triaged test gaps were fixed and each
   repaired test was verified to fail when its protection was removed. None of the remaining notes warrant follow-up
   work: `R-VDBMV` now documents that reading host state and connection together rests on code review rather than a
   single-threaded test, per the maintainer's triage decision; the configuration round-trip test intentionally omits
   credentials and live hosts to avoid dialing; the upload test's five-minute timeout on a failed assertion cannot hide
   a regression (consistent with leaving minor faults in development tools alone); and the unrelated flaky test seen
   during landing (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already tracked in
   `FLAKES.md` and `TODO.md`.

## Where the members differed

- **Q6:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q7:** All three members agreed unanimously and confidently on Option B from round 1; no debate round was needed.
  Members A and B independently caught a factual error in the brief — which described clearing a mark "saved from an
  earlier run" — and verified in `manager.rs` that a newly started helm honors a saved sign-in wait, whereas automatic
  cleanup applies only while a running helm knows the wait has ended (such as after a failed write clearing the mark).
  Member C echoed the brief's broader phrasing in round 1; the decision adopts A and B's accurate wording so the rule
  does not contradict its own restart guarantee.
- **Q8:** All three members agreed unanimously and confidently on Option A from round 1.

## Members' answers

### Q6: A, first answer

#### As the user

I drop a file on a session and Farhelm says it was uploaded. I need that to be true. I'd never see a rule about it, and
today it works.

#### Decision

Add one short written rule: file uploads and downloads never follow a redirect to another server, and one that is
redirected counts as failed. Link it to the new test. Nothing changes for the user.

#### Why

- **What it protects:** without it, another server's answer could be taken for Farhelm's own, and an upload could be
  reported as done when it never happened. The report corrects the plan's fear here: from reading the network libraries,
  the file and the sign-in secret would not leak.
- **Why write it down:** agents treat the written rules as binding when they change Farhelm. The announcement check,
  phone alerts and Tensorlake requests each state this in their rules. File transfers are the odd one out.
- **Cost:** a sentence or two. It fits in the existing rule that transfers use plain HTTP (R-EKDXV), so a new rule may
  not be needed. That file is already over its size target, which is another reason to keep it short.

The case for leaving it is real, since the test and its description already guard the behavior. The sentence is cheap
enough that I'd still add it.

#### What the user would still run into

None.

#### Doubts

None about the content. It states a trust boundary, so the maintainer has to approve the wording.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I upload a file for an agent and Farhelm says it succeeded. I expect that to mean my helm accepted the upload. I would
care a great deal if another server could supply that answer instead.

I wouldn't notice a change to the written rules today.

#### Decision

Seek approval for a concise rule that the desktop follows no HTTP redirects for transfers to its helm, including
uploads, downloads and configuration transfers. Link it to the new test.

#### Why

The desktop knows which helm it is talking to. There is no legitimate reason for another destination to answer a
transfer on its behalf.

The shared transfer client already disables redirects. The new test exercises an upload redirected to a second server
that would report success. It verifies the refusal, the uncertain upload outcome and that the second server was never
contacted. Downloads and configuration transfers use the same client, although the test doesn't exercise each
separately.

The demonstrated concern is accepting a false answer. There's no need to claim that the file or credentials would
necessarily be forwarded.

A sentence in the transfer contract makes the intended trust boundary discoverable alongside the existing rule about
HTTP transfers. The cost is small and the precedent is clear.

#### What the user would still run into

None from documenting the rule. An unexpected redirect already fails visibly, and the original server's response may
leave the upload outcome unknown.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I never read Farhelm's internal rulebook, but when I upload or download files—or export and import my configuration—I
expect Farhelm to talk only to my helm and never silently follow a redirect to another server that could spoof a
successful upload or return forged files. That works today, and I want it to stay true across future changes.

#### Decision

Plan a follow-up to add a concise written rule stating that file and configuration transfers follow no HTTP redirects,
linked to the new redirect test.

#### Why

Farhelm already enforces `.redirect(reqwest::redirect::Policy::none())` in `transfers.rs`, and the new test
`a_redirect_is_refused_and_never_followed` guards it—but `crates/farhelm-helm-client/CONTRACT.md` neither states the
no-redirect guarantee nor links that test in any `enforced_by` list. Every other security-sensitive HTTP client in
Farhelm (`R-8YYQY`, `R-1E8H3`, `R-TJ3KT`, `R-XYM7C`) has an explicit no-redirect rule. Because agents treat the written
rules as authoritative when refactoring code, leaving this trust boundary unstated invites a future HTTP-client refactor
to accidentally restore default redirect following (which could also affect GET downloads and config exports, not just
uploads). Adding a few lines of rule text costs almost nothing, aligns with the 2026-12-24 written-rules ruling, and can
share a tiny spec-hygiene PR with Q7.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I signed in to a host again and it works. Later the connection drops briefly. I'd expect it to reconnect without asking
me to press Retry again, and it does. I'd never see the rule behind that.

#### Decision

Update the written rule, but not with the wording in the brief, which would make it wrong. It should say: while Farhelm
is running, a saved "Sign-in needed" mark on a host that isn't actually waiting for sign-in is cleared at that host's
next connection attempt, without Retry.

#### Why

- **The brief misdescribes the behavior:** it speaks of a mark "saved from an earlier run" that clears by itself. When
  Farhelm starts and finds the mark, it does the opposite. It keeps the host waiting until I press Retry or edit its
  connection settings, and the same rule already says so.
- **What is really cleared:** a mark that stayed behind because saving its removal failed after I had already retried.
  The code comments and the test describe exactly this.
- **Why it matters:** the option's wording could be read as contradicting the sentence before it, and an agent following
  it might remove the wait after a restart. The maintainer agreed on 2026-12-24 to correct wrong written rules for this
  reason.

It costs one sentence.

#### What the user would still run into

None from this change. If Farhelm quits before the leftover mark is cleared, the host waits for one more Retry at the
next start, as it does today.

#### Doubts

None. I checked this in the code and the test.

Option: B Confidence: confident Limits: none

### Q7: B, first answer

#### As the user

I cancel an SSH sign-in and expect Farhelm to leave that host alone, even after restarting. Later I press Retry and
connect successfully. If the network drops again, I don't expect to have to repeat that earlier Retry merely because
Farhelm failed to remember it.

Both expectations matter.

#### Decision

Update the rule to say that a running helm which knows the sign-in wait has ended clears a leftover saved mark on its
next connection attempt without another Retry. Preserve the existing rule that a newly started helm honors a saved
sign-in wait.

#### Why

The brief's reference to a leftover lock from an earlier run is too broad. On startup, the helm restores a saved freeze.
The cleanup applies when the running connection manager knows it isn't frozen but finds the saved mark still set, for
example after a failed attempt to clear it.

The revised test establishes exactly that distinction by marking an already connected host and dropping its connection.
Pressing Retry would have cleared the mark independently and hidden a broken cleanup.

The maintainer explicitly wants the written rules and implementation kept consistent. One sentence can explain the
existing behavior without weakening the promise that cancelling sign-in stops further attempts.

#### What the user would still run into

If the helm restarts before it repairs a failed save, it may ask for Retry again. With only the saved mark available, it
cannot distinguish that case from a genuine cancellation. Removing that inconvenience would require another durable
record of the user's action. It takes both a failed save and a restart before repair.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

I never see the written rules. In the app, if a leftover "Sign-in needed" lock somehow stayed saved from an earlier run
even though my host is no longer waiting on sign-in, Farhelm clears it automatically on the next connection attempt so I
do not get stuck clicking Retry after a restart. I want that helpful cleanup to stay intact in future updates.

#### Decision

Update the written rule for "Sign-in needed" (`R-MX1T3`) so its text explicitly states that a leftover persisted lock is
cleared automatically on the next connection attempt without needing Retry.

#### Why

This follows the maintainer's 2026-12-24 ruling on written rules directly: when the spec and implementation are out of
sync, bring them into consistency. Today `R-MX1T3` in `crates/farhelm-helm/src/client/CONTRACT.md` already lists
`a_stale_persisted_freeze_is_cleared_on_the_next_pass` in its `enforced_by` line, yet its prose only says the freeze
lasts until an explicit retry or settings edit. An agent reading the rule without checking `lift_stale_sign_in_freeze`
could treat automatic cleanup of a stale persisted lock as a violation and remove it. Adding one sentence to `R-MX1T3`
has negligible cost and pairs naturally with Q6 in a single tiny spec update.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q8: A, first answer

#### As the user

This work changed only tests and written rules, so there is nothing for me to notice.

#### Decision

Nothing else needs to happen beyond Q6 and Q7.

#### Why

I read the report, its landing notes and the list of files each commit changed. I read two of the repaired tests in
full, not all of them. All twelve findings are settled, and the report says each repaired test was seen to fail when its
protection was removed. The remaining points don't need work:

- **A slow failure:** if the uploaded file's name is wrong, that test reports it only after five minutes. It delays a
  real failure and hides nothing.
- **A test that can't catch every fault:** the one about a host's state and its connection. The rule now says that part
  rests on review, as the triage outcome asked.
- **An unrelated unreliable test:** the landing run found one, about a session whose terminal program refuses to start.
  It is already recorded in `FLAKES.md` and `TODO.md`, with a fix that worked in 400 of 400 tries.
- **Configuration bundles with credentials and hosts:** these are tested on each side separately, not end to end. That
  was planned, and I see no sign of a problem.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q8: B, first answer

#### As the user

I wouldn't see a change from this plan. I'd care if a later release quietly broke file transfers, signed me into the
wrong attempt, reopened a tunnel after its host changed, or resumed contacting a host I'd removed.

I didn't find another user-facing problem in these changes.

#### Decision

No further follow-up beyond Q6 and Q7 is needed.

#### Why

The repaired tests exercise the distinctions that matter. For example, the tunnel test reconnects the same host with the
same session still present, so a missing session cannot explain the refusal. The configuration test deletes the saved
template before importing it, so an existing template cannot disguise a failed restore.

The report also records that removing each protection made its test fail. The remaining limits are described honestly.
The test of a host's state and connection cannot observe every intermediate change, and the rule now assigns that part
to review. The sign-in completion test uses a supplied result through the production code that files it under the right
attempt.

The upload test's five-minute delay on a failed assertion is real. The stand-in host deliberately leaves the connection
open when its script ends. The delay affects a failing test and cannot turn that failure into a pass. The maintainer's
ruling on minor faults in development tools supports leaving it.

#### What the user would still run into

None in the app. A maintainer diagnosing an upload regression may wait for the timeout. Watching the stand-in's task
alongside the request would remove that delay. It occurs only when the test is already failing.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

None of the changes in this test-strengthening plan alter how Farhelm behaves today. What I care about is that the
protections these tests guard—refusing transfer redirects, cleaning up failed credential-bearing exports, keeping tunnel
approvals bound to one connection, preserving uploaded filenames, avoiding spurious phone alerts, and keeping long waits
for sandbox-building creates—will now reliably fail a test if a future change breaks them.

#### Decision

Nothing else needs to happen beyond the two small written-rule updates in Q6 and Q7.

#### Why

Inspecting all nine commits, the plan, and both reports confirms all twelve triaged test gaps were repaired cleanly and
each repaired test was verified to fail when its underlying protection was removed. The remaining limitations noted in
the reports do not warrant new work: `R-VDBMV`'s single-threaded sampling limit was explicitly resolved by documenting
review coverage as the maintainer decided; the configuration round-trip test intentionally omits credentials and live
hosts to avoid dialing; the pre-existing 5-minute timeout when the upload test's scripted peer panics only slows failure
reporting and hides no fault; and the unrelated flaky test seen during landing
(`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already being tracked separately in
`FLAKES.md` and `TODO.md`.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none
