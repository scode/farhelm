## Since the last review

This plan was delivered once before and blocked while landing. The landing monitor rebased the whole stack onto the
current main and pushed it, so every PR was rebased, but only PRs 1 and 7 changed beyond that:

- **PR 1 (#5425), changed.** Landing found that the exception letting an automatic update start beside another host's
  automatic update applied more widely in the code than in the rules. The rules said "an update whose sign-in the user
  has just answered"; the code starts early whenever the host's sign-in check succeeds, including when nobody was asked
  because the host's key became usable meanwhile (loaded into the SSH agent while the check waited, say). The monitor
  answered for you: accept the wider behavior and make the rules match, with no code change. The rule that automatic
  updates run one host at a time, the rule on fleet-wide limits and the helm's rule on the automatic slot now all say
  "an update whose sign-in check has just succeeded (normally on the user's answer)", and the detail names the
  unanswered case. The rules' change log records the decision, and the release note mentions the unanswered case. Two
  code comments say the same; no code changed. No test was added for the unanswered case (the monitor called one welcome
  but not required): the code admits every successful check the same way, and the existing test of the answered case
  covers that branch.
- **PR 7 (#5447), changed by the landing monitor while rebasing.** Main had tightened the wording of the rule on SSH
  host Credentials settings, so the monitor re-applied this PR's change onto the new text, made its short form say the
  warning always stays in Hosts details, and completed the list of rows that outrank a credential warning in the helm's
  rule on delivery warnings. Wording only, closed without another review.
- **PRs 2 to 6 (#5428, #5432, #5438, #5440, #5444):** rebased only. Their own changes are identical to what you would
  have reviewed before, apart from merging their bookkeeping entries with main's.

## What this was about

Seven review findings about adding, updating and connecting remote hosts, and about a host's credentials, each fixed as
you decided in triage on 2026-12-12 and approved at planning on 2026-12-13, one PR each:

1. **Background updates starving everything else.** With automatic updates on, the helm let at most four provisioning
   runs happen at once across all hosts, and automatic updates used the same four slots as setting up a host, a manual
   Update or Uninstall, Tensorlake setup and launching a new sandbox or container session. On a slow link four
   background updates could take every slot, and anything you started on any other host waited until one finished. As
   approved at planning, automatic updates now run one host at a time in a slot of their own, the four slots are left
   for work you start, and the rules now state these fleet-wide limits as the one accepted case of a host waiting on
   other hosts. A host waiting its turn for an automatic update stays free for anything you do with it, including
   updating it yourself.

   While building this, it turned out that one-at-a-time updates collide with the SSH sign-in that some hosts need
   before an automatic update can run. An answered sign-in stays usable for about a minute, so a host whose sign-in you
   answered while another host was updating would wait its turn and then ask you again. The plan blocked on that. The
   landing monitor answered for you and chose to start the answered host's update right away, beside the running one,
   still without taking one of the four slots, so automatic updates can now overlap by one per sign-in you answer while
   another update runs. The rules say so as an exception, and the promise that answering lets Farhelm run the update by
   itself keeps its wording, with no "you may be asked again" caveat. When landing, the monitor also decided that the
   exception covers a sign-in check that succeeds without asking you (see "Since the last review"). It recorded both
   answers in TODO.md's "Plan decisions to revisit".
2. **Oversized sandbox launches billed before refusal.** A new sandbox or container session whose title, command and
   prompt fit their own limits but not the 64 KiB they must fit together created the environment (billed, on
   Tensorlake), set it up, and was then refused by the new host and torn down; an agent asking for one got an approval
   card for a launch that could not succeed. The helm now runs the same combined check as the host, using the host's own
   accounting, before anything is created or shown.
3. **A retargeted host showing the old destination's refusal.** Editing a host's destination while its old destination
   was answering "Sign-in needed" or "managed by another Farhelm" could publish that answer on the edited host. The
   ownership one stuck: Retry, setup and update stayed refused until the helm restarted or the host was edited again. An
   answer from a destination the host no longer points at is now dropped. A helm starting with a remembered sign-in wait
   also no longer shows "Sign-in needed" again for a host you retried or edited in the moment it was starting up.
4. **A Tailscale toggle undoing "Sign-in needed".** Toggling Tailscale on a host waiting at **Sign-in needed** lifted
   the wait before the toggle had changed anything. When saving the new setting then failed, the unchanged host was
   tried again at once and asked you to sign in, and a helm restart no longer remembered the wait. The wait now survives
   the toggle unless the setting actually changed.
5. **Credential failures naming a host by an old name.** A failed credential replacement named the host by the alias it
   had when it connected, so a host renamed while connected was reported under its old name or its address. It now uses
   the current name, as every other place does.
6. **The SSH Credentials form getting out of step.** Four glitches in Host settings' Credentials section: after a
   refused save, untouched choices kept showing the old value and the next Save sent it back over a newer one; a change
   to the stored choices from elsewhere did not redraw the section, so Save looked ready but did nothing; Save waited
   for the credential catalog, so after a failed catalog read you could not save even a switch to None; and a refusal
   reason stayed up after it no longer applied, sometimes next to a Save button shown as busy. All four are fixed, apart
   from one rare case of the last one (under "Things you should know").
7. **A credential warning hiding a host's real problem.** For a host that cannot connect (wrong identity, owned by
   another helm, a protocol skew and the like), an undelivered-credentials warning turned its dot and status words
   amber, which reads as a passing advisory, and for a protocol skew it replaced the "Update required" row in the
   attention list with a "Credentials not delivered" row that had no Update, although updating is the only way out. As
   approved at planning, a host shown red because it cannot connect stays red, a required update ranks above every
   problem, and the credential or setup warning stays in Hosts details.

## Things you should know

- **Automatic updates across a large fleet take longer (PR 1).** They no longer run four at a time, and one slow host's
  update holds up every other host's automatic update, including a required one, for as long as it keeps making
  progress. Updating a host yourself still works meanwhile. The release note says so.
- **Starting an update beside the running one is not limited to a typed answer (PR 1).** The exception applies whenever
  the sign-in check for an automatic update succeeds. That is normally because you answered the prompt, but it also
  happens when the SSH connection succeeds without asking (a key that became usable meanwhile, say). Each waiting host
  has one sign-in check at a time, so each adds at most one extra update, and none takes one of the four slots. The
  rules now say so (see "Since the last review"). If you would rather only an answered sign-in start early, that needs
  new code to tell the two apart, and is a follow-up.
- **The launch size check for a managed checkout is a lower bound (PR 2).** Before the environment exists the helm
  cannot know the new host's checkout paths, so it counts them at their smallest. It never refuses a launch the host
  would accept, but a checkout launch close to the limit can still be refused by the new host after creation, as before.
  The release note says so.
- **Two rare timing cases remain from item 4 (PR 4).** While a Tailscale toggle saves the new setting, Farhelm keeps the
  host's connection paused for a few seconds. If that pause starts at the exact moment a connection attempt has stopped
  at the sign-in prompt but before the host has recorded that it is waiting, the host is tried once more after the
  toggle (before PR 4, any toggle during the wait did this). And if you press **Sign in** at the exact moment such a
  pause starts, before the host has recorded its wait, the press is lost and the host stays at **Sign-in needed**;
  pressing again works. Both need two things to happen within the same instant, closing them would mean reworking how
  the pause and the sign-in wait hand over, and neither loses a setting or a session (the lost press only needs
  repeating), so I left them. No follow-up proposed.
- **Pressing Sign in during a Tailscale toggle now counts (PR 4).** The finishing spec review found that PR 4, as first
  built, swallowed a **Sign in** pressed during the few seconds of that pause: the press reported success and the host
  came back still waiting. A press now clears the remembered wait before it reaches the host, so the host is tried once
  the toggle ends.
- **One case of the Credentials form's stale messages remains (PR 6).** After Save is refused because another operation
  on the host was running ("Not saved: another operation was in progress. Try again."), putting your choices back to
  what is stored leaves that message showing, next to a Save button that shows it has nothing to save, until you edit
  something. Rare and harmless; triage's completion criteria did not cover this route.
- **Docs.** The "Manage hosts" page changed one sentence for item 7 (a failed or required update's row). Nothing else in
  the docs states how many automatic updates run at once, so PR 1 left the docs alone.
- **Two Tensorlake helm tests fail on this machine, with or without this stack.** The helm tests
  `copied_supervisor_state_refuses_before_installation` and
  `late_ssh_discovery_cannot_admit_a_refused_tensorlake_install` failed at the stack's tip, and then failed the same way
  at the stack's base commit with none of this plan's changes (recorder runs 5c4d2829, 5265e87f, 2a2b4f79). They had
  passed in the same checkout about twelve hours earlier on an older base (runs af9a5de9, 4ae8c3d3), and that older base
  now fails them too (run e9d62043), so the cause is not in the code this stack or main changed. Something outside the
  code changed in between, and I could not tell whether it is this machine or something that would make main fail these
  two tests everywhere now. Either way, expect main to fail them on this machine. From their traces, both get past their
  checks that a refused Tensorlake host is never connected to, and time out in their last step, where the host the test
  then admits reaches its supervisor but never finishes connecting. I did not find the cause and did not fix it here,
  since it is outside this plan; the runs are kept. I recorded nothing in FLAKES.md or TODO.md: they failed every time
  here, so they are not an established intermittent flake, and a TODO entry is yours to ask for. Since then the landing
  monitor ran both at main itself, without this plan, on a second machine of a different architecture, and they failed
  the same way there (recorder run ed4a1c32, and run af32ef9d on this stack), so main fails them on more than one
  machine.
- **Main moved after this stack was first built.** The landing monitor's careful rebase brought the stack onto the
  current main, including your spec-module splits and spec-summary tightening, and found no conflict in behavior. Since
  that rebase, main gained only plan bookkeeping and a fix to the spec checker, so the stack was not rebased again, as
  the monitor's answer asked.

## Open questions and possible follow-ups

- **The two failing Tensorlake tests (above).** Main fails them on two machines, so they most likely fail everywhere,
  and the release checks would fail on them too. Options: investigate and fix them on main, or run CI on main once first
  to confirm before spending time on it. Recommendation: a fix on main, as a separate task; this plan does not touch
  them.
- **Screen readers miss the setup warning on sign-in rows.** A host's row in the attention list above your sessions
  names an unacknowledged setup or Update warning to assistive technology for every other kind of row, but not for the
  SSH sign-in row (R-R6TZG). This predates the plan; PR 7 documents it in the code. Recommendation: add the warning to
  that row's accessible label as a small follow-up.
- **The Credentials form's "another operation was in progress" message (above).** Options: hide it whenever there is
  nothing to save, or leave it. Recommendation: hide it, as a small follow-up; it is a one-line condition.
- **A sign-in your own action took over can be asked again.** When an automatic update and an Update or Uninstall you
  started on the same host both wait on that host's sign-in, your action goes first and uses the answer. If your action
  then does not go ahead (you do not confirm it, say), the automatic update comes back later through the ordinary
  automatic check rather than as an answered sign-in, so if another host's automatic update is running at that moment it
  waits its turn, and the answer can lapse and be asked for again. The same could happen before PR 1 when all four slots
  were busy. The answer to the plan's block (start an answered host's update right away, beside the running one) did not
  cover this case. Recommendation: leave it unless it shows up in practice.
- **Wording that could be tighter.** The helm has two separate pools of four slots: one for the runs themselves (setup,
  Update, Uninstall, launches), which item 1 is about, and one for the short checks that come first, where the helm asks
  a host what it has installed and works out what a setup or update would do. Automatic updates now have their own run
  slot, but their checks still share the pool of four checks with the checks for work you start. The automatic scan
  checks one host at a time, so it holds at most one of those four, and only while it talks to the host (it gives the
  slot back while waiting for a sign-in). A manual Update's check therefore waits only when four other checks are
  already running, and then for as long as one of them takes to talk to its host; I did not measure that on a slow link.
  The new rule on fleet-wide limits says automatic updates "never delay interactive provisioning" (R-WWEPC); its detail
  says the checks share their pool, and the summary wording is the one you approved. Options: reword the summary to
  "never delay interactive provisioning runs", or give automatic checks a slot of their own too, which would make the
  current wording hold at the cost of a third pool for a wait that needs four other checks running at once.
  Recommendation: reword it at the next wording change.
- **Some new tests are not listed under the rules they cover** (the retarget fix's and the alias fix's tests, under the
  rule that a host list never pairs an edited destination with the old connection's state (R-H7FQC) and the rule that a
  host's alias replaces its address everywhere but host details (R-SD8RV)). Adding them would only help future reviews
  find the tests. Recommendation: add them in passing.

## PRs

- PR 1, automatic updates get a slot of their own, with the exception for a sign-in check that has just succeeded: #5425
- PR 2, a launch's combined size is checked before the environment is created: #5428
- PR 3, an old destination's refusal no longer lands on a retargeted host: #5432
- PR 4, "Sign-in needed" survives a Tailscale toggle, and Sign in during one counts: #5438
- PR 5, credential failures name a host by its current name: #5440
- PR 6, the SSH Credentials form stays in step with its saves: #5444
- PR 7, a host that cannot connect stays red, and a required update stays above credential warnings: #5447

## Checks

This round, on PR 1's rule wording (it changed only rule text, its change log, the release note and code comments):

- `dprint fmt` on the changed Markdown files, `cargo fmt -p farhelm-helm -- --check`,
  `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/spec-for check --warnings` on the touched files: no errors and no new warnings.
- `cargo check -p farhelm-helm --tests`: clean.
- Reused from the landing round, which ran at the rebased stack with the same code (only rule text and comments differ
  since), as the landing monitor's record gives them: clippy over all targets and binaries, clean apart from the known
  `save_ntfy_config` warning on main; the supervisor's library tests (1970 passed) and the protocol crate's (363
  passed), on a second machine; the format, changelog, Markdown, spec and test-delay checks locally. The record gives
  neither the exact clippy command nor recorder run ids for those two test runs, so I cannot name them.
- Not rerun at the rebased stack: the helm and desktop test selections from the first delivery (below). The landing
  monitor's careful rebase found every PR's own changes identical to before apart from merging two rule files' text, and
  its review of what main gained found no interaction with this stack, so the first delivery's runs still apply. It did
  run the two Tensorlake helm tests (above), which fail on main too.
- Skipped: every runtime test this round. No code changed, only rule text and comments.

From the first delivery, run at the final tip of that round (#5447):

- `cargo fmt --all -- --check`: clean.
- `python3 -B scripts/spec-for check`: no errors (its warnings are all from before this plan).
- `python3 releasing/check-changelog.py format`: clean.
- `dprint check` on the 26 changed Markdown files: clean.
- `python -B scripts/check-test-sleeps.py`: no unexplained delays.
- `cargo clippy -p farhelm-helm --all-targets -- -D warnings -A dead_code`: clean. Without `-A dead_code` it fails only
  on `save_ntfy_config` in the helm's notification code, which is unused outside tests on main already and untouched by
  this stack.

Run at commit bd8ae56a and reused at the final tip. bd8ae56a was the stack's tip with every fix in place, the finishing
fixes to PRs 4 and 6 included. The only difference between it and the final tip is PR 4's last commit, which changes
only comments and the assertions of PR 4's new Sign in test, and that test's selection passed after the change (recorder
b66f2475, 206 passed):

- `cargo clippy -p farhelm-gui -p farhelm-proto -p farhelm-supervisor --all-targets -- -D warnings`: clean.
- `cargo nextest run -p farhelm-helm --lib` over provisioning, Tensorlake, the connection manager, credentials, aliases,
  holds, sign-in, hosts, sessions and the combined launch size (recorder e6580846): 1064 of 1068 passed. Two of the four
  failures came from a stale host binary in the build directory (it spoke an older protocol); after rebuilding it they
  passed (recorder 25befcfe). The other two are the Tensorlake tests under "Things you should know", which fail without
  this stack too.
- `cargo nextest run -p farhelm-supervisor --lib` over create admission (recorder dea0907f): 145 passed.
- `cargo nextest run -p farhelm-proto --lib` over launches and the create budget (recorder 7c4bd8d0): 95 passed.
- `cargo nextest run -p farhelm-gui --lib` over hosts and the session list (recorder 4e955aa4): 933 passed.

Per PR, while building: each fix's new tests were run failing without the fix and passing with it, for example PR 1's
answered-sign-in tests (recorder runs f6139e1b and 3ec19094 failing, be9e0ca0 passing), PR 4's Sign in during a toggle
(recorder run e03635a5 failing, ae682d79 passing) and PR 6's redraw on every push (recorder run 77ffde10 failing,
c18fcec9 passing).

Skipped:

- The workspace-wide test battery: the targeted selections above cover the code these PRs change, and nothing touches
  the installer or a database schema. PR 2 adds the shared size accounting to the protocol crate so the helm and the
  host count a launch the same way, but changes no message on the wire; the protocol tests listed above cover it.
- The desktop app's end-to-end smoke: none of its steps exercises the Credentials form, a Tailscale toggle or a host
  with a credential warning.
- The GUI golden screenshots: no scene draws what PRs 6 and 7 change. The only scene with a credential warning shows a
  connected host, which stays amber, and the host settings scenes show the Credentials form with its catalog read and
  nothing edited, which draws the same before and after.

## Review gate

This round: PR 1's rule rewording had a fresh spec review of its own, checking the change against every rule it touches
across the stack. It was reviewed, then corrected locally: the review was clean and only offered optional wording, which
I applied (three code comments that still named only the answered case, and the rule's ID added to its change-log
entry), with no further review since they change no rule's meaning. The code review gate did not run again: no code
changed, only rule text and comments. Before that, at landing, the monitor's own reviews of the rebased stack asked for
PR 7's two wording fixes described under "Since the last review" and raised the question that blocked the plan. PR 7 is
therefore reviewed clean at its first-delivery revision, then corrected locally by the landing monitor while rebasing
(wording only), with no fresh review of the result.

From the first delivery: every PR passed the plan's code review gate, a fresh Opus 5.5 reviewer at high effort. Every PR
was reviewed, then corrected locally: each round raised something, and every finding was fixed before the PR went up,
except PR 6's stale-message route above, which the reviewer agreed could stay.

- PR 1: four rounds. The first found two High issues, among them that a queued automatic update held its host busy for
  the whole wait (fixed by taking the automatic slot before the host is claimed); the second found the sign-in collision
  behind the block. The last round, after the decision, found four Lows and two Nits, all fixed.
- PR 2: one Medium (a test that did not reach the limit the way an agent's request does), one Low and three Nits, all
  fixed.
- PR 3: two Lows and four Nits, all fixed.
- PR 4: two rounds, five Lows and four Nits, then one Low and three Nits, all fixed; and a third review of the finishing
  fix below, one Low and five Nits, all fixed.
- PR 5: two Lows and three Nits, all fixed.
- PR 6: two Lows and three Nits, fixed except the route above; plus the finishing fix below, reviewed with PR 4's.
- PR 7: one Medium, three Lows and three Nits, all fixed.

Spec reviews: PRs 1, 2 and 7 edit rules and each had its own review; PRs 3 to 6 change no rule and needed none, though
the finishing review below said PR 4 was close enough to the sign-in rules that it should have had one, and served as
its review.

- PR 1: reviewed, then corrected locally. Its reviews raised the sign-in question that blocked the plan; after the
  decision a fresh review asked for one wording fix in a test's description, made without another review.
- PR 2: reviewed, then corrected locally. A first review asked for wording and a routing fix; a fresh review of the
  result asked only for three rule citations in code comments, made without another review.
- PR 7: reviewed clean at that revision. Two earlier rounds asked for wording and routing fixes, and the third, fresh
  review of the result was clean.

The finishing review of the whole stack (three reviewers, one per group of rules) was reviewed, then corrected locally,
with no fresh spec review of the fixes. It asked for three fixes, all now in the PRs: PR 7's rule for the Credentials
settings now names the case where a more important row takes the host (a wording fix); PR 4 now counts a Sign in pressed
during a toggle (under "Things you should know"); and PR 6's Credentials form now reads the stored choices straight from
the app's host list rather than keeping its own copy, which could fall behind. The last two do change behavior, but only
to bring the code in line with rules that stay as they were, and each is the fix the reviewers themselves asked for. The
review rules call for another spec pass only when a review's coverage was incomplete or a premise it relied on changed,
and neither happened here. The code review gate did review both (the third PR 4 round above), and their tests ran
failing without them and passing with them. The finishing review also left notes that need nothing now: the wording of
the rule on fleet-wide limits and the two rare timing cases from item 4, both above.

### Landing

#### What landed with it

This plan was the only one in its round. It reached landing twice. The first landing rebased it, fixed two rule
wordings, and blocked on one question, which the monitor answered on your behalf. The executor then made the rules match
that answer, and this landing merged the result.

Since the stack was first based, main gained these code changes:

- the plan clear-and-restart (#5450, #5451, #5456, #5464), which changed how the host keeps a cleared direct-agent
  conversation and when Restart refuses;
- spec tooling and spec-tree changes (#5454 to #5471, and #5482), which split several large spec modules into smaller
  ones, shortened rule summaries, and stopped the spec check from failing on rules that a delivered but unlanded plan's
  report cites. None of them changed product code.

Main also gained documentation and TODO.md changes, new review-queue items and plan bookkeeping.

The one place the two sides meet is the host's session-create code: this stack moves the 64 KiB size limit for a new
session, and the way it counts a launch, into the protocol crate so the helm can count an environment launch the same
way. An independent review read main's direct-agent changes against this and found no interaction: main adds no caller
of the moved code and does not touch session creation. Neither side bumps the protocol version or adds a database schema
step.

The first rebase left each PR's code unchanged. Its conflicts were all in text:

- the triage records, where both sides added entries: the landing kept both;
- the host service's spec manifest, where main and PR 2 each added a dependency: the landing kept both;
- PR 7's two edits to the rule on an ordinary SSH host's Credentials section (R-WTKZZ), where main had shortened the
  rule's summary: the landing re-applied PR 7's qualifier to main's shorter text, then corrected it (below).

The second rebase applied cleanly and left every PR's own changes identical.

#### Fixes made at landing

The first landing's spec-compliance review asked for two wording fixes in PR 7 (#5447). The landing made them without
changing code:

- **Where an undelivered-credentials warning shows.** Re-applied onto main's shorter summary, the Credentials rule's
  summary read as if a higher-ranked attention row hid the warning everywhere. It now says the warning always shows in
  Host details, and that the rail and the attention list follow the rule on how credential warnings reach the host view.
- **Which attention rows outrank that warning.** That rule (R-B3HPR) listed only a required protocol-skew Update as
  outranking the warning in the attention list. It now names every row the attention list ranks above a problem: an SSH
  sign-in, live setup, Update or uninstall progress, an environment's **Deleting** row, and a required Update.

Both were closed locally: the reviewer gave the text, the landing checked it against the code that ranks the attention
list, and the rule and routing checks found nothing new.

The same review found that the rule on automatic updates named only an answered sign-in as the exception that may start
beside a running update, while the code also takes that path when a sign-in check succeeds without asking you. Widening
the rule beyond the approved scope is a product call, so the landing blocked on it, and the monitor answered on your
behalf: accept the wider behavior and make the rules match, with no code change. The executor did that ("Since the last
review" in the report), and TODO.md's "Plan decisions to revisit" has the entry.

#### Review

The first landing ran the cross-plan review and the spec-compliance review on the rebased stack. The spec-compliance
review ran in four parts: the helm's provisioning, Tensorlake and environment rules; the host-operation, provisioning
and helm credentials rules with the host service; the GPUI and protocol rules; and the root rules with the change as a
whole. Every rule change you approved at planning matched its approved wording. A delta review then checked the
landing's own fixes, and raised the question above. This landing ran a delta review of what main gained since (a
spec-tool fix and bookkeeping) together with the executor's rewording, and an independent cross-plan review. That delta
review found the reworded rules match the answer and the code, and that main's spec-tool fix changes nothing this plan
relies on. It asked for one fix, which this landing made in PR 1 (#5425): a code comment on the automatic-update slot
still said only an answered sign-in starts early. It now says a sign-in check that has just succeeded, normally on your
answer. Comment only, closed locally; the rule and routing checks found nothing new. The cross-plan review found no
interaction.

Record-only findings not already in the report:

- **Narrow sign-in races in the connection manager.** New code comments admit two races around holding a host while it
  waits at Sign-in needed: a hold that lands between a dial stopping at the sign-in prompt and recording it, and a retry
  that lands just before the wait is stored. In either, the host can be tried again without your pressing Sign in. Both
  are narrower than before this plan. Writing them into the rules as accepted gaps would be your call.
- **Small additions that would help reviews.** The rule on an SSH host's Credentials section could list the new
  required-Update test. The launch-size rule's test list could include the Tensorlake recipe-launch test. The hosts
  view's notes could say that Save no longer waits for the credential catalog.
- **A narrower routing entry.** The session list now declares the whole environment-recipes product part, although only
  its rule on host marks (R-JP9V3) applies. Main has since added a way to declare single rules, which would route more
  narrowly.
- **A docs sentence.** "Manage hosts" says a failed credential delivery shows **Credentials not delivered** in the
  attention list. That stays true for a connected host, the ordinary case. A host needing a required Update now shows
  the Update row instead.

#### Things the report should now say differently

- **Code comments.** The report says every code comment now names the wider exception. One, on the automatic-update
  slot, still named only an answered sign-in; this landing fixed it (above).
- **PR 7's landing fixes were reviewed.** The report says they had no fresh review. The first landing's delta review
  checked them: it passed the Credentials summary and supplied the attention-row list the landing then applied.

#### Checks

Clippy and runtime tests ran in the first landing, on the SSH test worker (arm64 Linux), on the stack rebased onto the
main of that time. Since then the stack's code changed only in comments, and main gained no product code, so those runs
still cover the merged code. Each test run went through the test recorder with the pinned nextest, and the run IDs are
the recorder's:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- the host's library tests, `cargo nextest run -p farhelm-supervisor --lib`: run `cd251889`, 1970 passed (12 skipped,
  the usual fixture writers, helper children and measurements);
- the protocol crate's library tests, `cargo nextest run -p farhelm-proto --lib`: run `a6c8a67a`, 363 passed (1
  skipped);
- the two helm Tensorlake tests the report says fail, `cargo nextest run -p farhelm-helm --lib` filtered to
  `copied_supervisor_state_refuses_before_installation` and
  `late_ssh_discovery_cannot_admit_a_refused_tensorlake_install`: both failed on the stack (run `af32ef9d`) and both
  failed the same way on main alone, without this stack (run `ed4a1c32`). The cause is not this stack.

The executor's helm, GPUI and protocol test runs listed in the report still apply: main changed none of that code since
the stack's base, and both rebases left every PR's code unchanged.

Locally, on the final rebased stack:

- `python3 -B scripts/spec-for check`: 0 errors at every PR of the stack.
- `cargo fmt --all -- --check`: clean.
- `dprint check` on the changed Markdown files: clean. The triage archive was left out: main's copy already has older
  entries dprint would rewrap, and those records are frozen; this stack's own appended entries are formatted.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.

Skipped: the full workspace battery, the GPUI golden screenshots and the end-to-end smoke (for the reasons the report
gives), and a rerun of the runtime suites after the second rebase, which changed no code. Hosted CI runs only on demand
and was not run.
