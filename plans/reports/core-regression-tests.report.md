## What this was about

A trailing code review found 14 places where a test either did not check what it claimed, or where an important path had
no test at all. In each case a real regression could have shipped with every test green. The maintainer triaged all 14
as "fix code" on 2026-12-12 and asked for one draft PR per item, each reviewed by a single fresh reviewer, with a block
only if a fix turned out unexpectedly complex. None did.

The stack changes tests and one test-only reader. It changes no product behavior, so no PR carries a changelog fragment.
Its only spec-file edits are two dependency declarations, added at the spec review's request (see below). Each PR also
takes its item off the review queue. The gaps it closes:

- **Hook log reading.** The reader tests use for the hook log left the conversation and source inside the detail of
  "write-failed" lines and of refused sub-agent reports. The Antigravity write-failure test therefore asserted that a
  line naming a conversation named none, and passed.
- **Uninstall.** The pin test could not tell the confirmed setup connection's pin from the planning pin.
- **Marked-session menu.** Nothing showed that the menu stays open through an unrelated listing update. Live sessions
  push those constantly.
- **Host-add approvals.** Nothing covered the user approving an agent's host add with Tailscale on, the path the feature
  exists for.
- **Claude restarts.** Two untested paths:
  - a restart whose fresh-start command fails its checks (it must still resume);
  - a restart that carries extra instructions (they must reach the relaunched start hook, and a later plain restart must
    not repeat them).
- **ntfy alerts.**
  - Nothing pinned the switches that gate a blocked alert, which posts the agent's own words to the user's topic.
  - An over-long criteria save was checked for its refusal message but not for leaving the stored settings alone.
- **Closing Settings while something is still out.** Untested paths for:
  - a credential delete that the helm refuses;
  - a custom agent delete, answered or refused;
  - a Tensorlake key clear;
  - a failed Tensorlake key test.
- **Cmd+W twice on a closing tab.** The test's description claimed more than it checks.
- **Retired Cursor test.** It launched `cursor-agent` by bare name, so on a developer's machine it could start a real
  installed Cursor.
- **Transcript links on a Mac.** A direct-agent test claimed that Cmd+Control-click opens a transcript link on this Mac.
  A real Mac never delivers that click as a primary click: Control-click arrives as a right click.

## Things you should know

- **Two manifest edits.** The plan meant to edit no spec file. The whole-stack spec review found two modules whose code
  PR 01 touches without declaring crates that code already used: the hook-report reader uses `farhelm-proto`, and the
  hook calls the supervisor store's clock. Both gaps predate this stack. PR 01 now adds the two `depends` entries, so
  reviews of those files also pull in those crates' contracts. No rule text changed.
- **Not rebased.** The stack is built on main as of 6a4f99ba and was not rebased, per the instruction to leave the
  careful rebase to landing. At pick time, other plans' open PRs touched nearby code. All of it looked mechanical:
  - tunnel and transcript-link PRs near PR 14;
  - a restructure of the terminal tab-close function whose comment PR 12 edits;
  - a renaming of the custom-agent footer's element names, which PR 10's tests click.
- **PR 10: two routes end the wait.** A close that waits on a custom agent delete can resume through either of two
  routes: the delete's reply, or the agent's editor being retired when its catalog entry goes. So the "answered" test
  would still pass if the reply-route resume were removed. The "refused" test is the one that would catch that; a
  mutation check confirmed it.
- **PR 12: guard kept.** Cmd+W pressed twice: the check that refuses to close an already-confirmed tab again never
  triggers on any current path, so today it is dead code. I kept it and documented it as a guard against re-asking or
  re-sending a close, rather than removing product code in a test-only stack. The triage criteria allowed either.
- **PR 14: right clicks and the spec wording.**
  - What a Mac really delivers for Cmd+Control-click, a right click with Cmd held, is now covered and does nothing.
  - Two separate checks keep that right click inert, so the test fails only if both break. If they do, a third check
    turns it into a refused click, which the test also catches. Mutation runs confirmed both.
  - The optional clarification of the direct-agent spec's "any other click" to "any other primary click" was not made,
    so the stack stays free of spec edits. Reading "click" as primary click is already the general convention.

## Open questions and possible follow-ups

- **Same false claim in the terminal.** The terminal's own test for Cmd with another modifier still claims a
  Cmd+Control-click opens the address. The terminal's link press is also primary-button only, so a Mac never takes that
  path there either. Worth its own review item.
- **Direct-agent restart untested.** A Restart with extra instructions is covered for terminal Claude sessions only, not
  for a direct (structured) agent session.
- **Marked menu and activity stamps.** No test shows that a newer activity stamp on an unread marked row keeps the
  marked menu open.
- **Bare vendor names in other end-to-end tests.** Several launch codex and other vendor CLIs by bare name, with only a
  home-directory PATH setup. That is the same exposure the Cursor test had. Not audited here.
- **Spec bookkeeping not done.** A few rules could now name the new tests as their enforcement: the blocked-alert gate
  (R-3NW63), the over-cap criteria refusal (R-0880Z) and the restart extra instructions (R-5VGK6). That bookkeeping was
  left out to keep the stack free of spec edits.
- **Existing clippy warning.** The helm crate has one: an unused function in its ntfy module. It fails a strict
  `cargo clippy -D warnings` on the helm and the crates that depend on it. No PR here added a warning.
- **More missing dependency declarations.** Two module manifests still leave out modules their code uses, both gaps
  older than this stack:
  - the supervisor's conversation-capture module uses the supervisor's core and status modules;
  - the `farhelm` agent client uses the hook module. The stack's own files use neither, and declaring them would pull
    large contracts into every review of those modules for the first time. That is a call for a change to those files,
    so it was left out here.

## The PRs

1. #5546: read the conversation and source on write-failed and refused sub-agent hook log lines, and assert them in the
   Antigravity test.
2. #5552: the uninstall pin test checks the confirmed setup connection's pin, not just ssh options both pins share.
3. #5554: the marked-session menu stays open through a listing update that changes none of its actions.
4. #5559: approving an agent's host add with Tailscale on is accepted and reported as a Tailscale host.
5. #5562: a Claude restart resumes when its fresh-start command fails its checks; a dangling transcript link counts as
   present.
6. #5564: a blocked ntfy alert goes out only with the master and blocked switches on.
7. #5566: an over-long ntfy criteria save leaves every stored setting as it was.
8. #5567: a Claude restart's extra instructions reach the relaunched start hook, once.
9. #5569: a credential delete the helm refuses stops the Settings close that waited for it.
10. #5572: closing Settings around a custom agent delete: goes on at the reply, stops at a refusal, lands on Add custom
    agent.
11. #5576: closing Settings while a Tensorlake key clear or key test is out.
12. #5577: the Cmd+W double-tap test says what it covers; the tab-close guard is documented.
13. #5578: the retired Cursor test runs its own fake `cursor-agent` by absolute path.
14. #5583: Mac transcript-link tests cover only clicks a Mac delivers as primary clicks, plus the right click it
    delivers for Cmd+Control.

## Checks

Run now, through the test recorder, narrowest selection per PR (run ids; all passed unless noted). Each run was
`cargo nextest run -p <crate> --lib -E '<the changed tests or their module>'`, with `--test e2e` for the `farhelm`
end-to-end tests, on 4 slots with no retries:

- **#5546:** `cargo nextest run -p farhelm-supervisor --lib` (hook report tests) and
  `cargo nextest run -p farhelm --test e2e` (hook tests and the Antigravity write-failure test): 89a12777, 801a389b,
  ba2b56ec.
- **#5552:** provisioning uninstall tests: a965196a, 7898b0c6.
- **#5554:** context menu tests: d06f7210, 919e3fc9 (18 passed).
- **#5559:** host-add approval tests: fdeb0222, 1f0ba4fe.
- **#5562, #5567:** the supervisor's Claude restart tests: 91e11249, d6abc572, 64fe1b37 (10 passed).
- **#5564:** the proto ntfy tests: 29badd40. a64f9cef selected no tests (wrong filter) and is not evidence.
- **#5566:** the helm ntfy tests: 688c82fb.
- **#5569:** credential tests: 0afc6367, 20858a5b.
- **#5572:** the Settings module tests: d6ab1553 (102 passed), 6e148599, b22fff33.
  - Mutation check: da9fa909 failed, as intended.
- **#5576:** Tensorlake tests: d10de888, ade12883, a6018579, and 7b04a637 after the spec-review fix (16 passed).
  - c67ed0f5 failed while the test was being written: it used the wrong way to reach the Sessions page, fixed before the
    push.
  - Mutation check: 44874a24 failed, as intended.
- **#5578:** the retired Cursor end-to-end test: 79356c23, with no runtime SKIPPED.
- **#5583:**
  - the direct-agent module tests: 63ee2b7b, then 68fbba4a (211 passed);
  - mutation checks ca61b671, 7b5d63b9 and e30eb90b failed as intended.
- **Every changed Rust test:** `cargo clippy` on the touched crate (no new warnings), `cargo fmt --all`, and
  `scripts/check-test-sleeps.py` (0 unannotated).
- **Spec checks:** `scripts/spec-for check` at the tip of PR 13, of PR 14, and of the stack after the spec-review fixes:
  0 errors. The check should also have run before PRs 01 to 12 were created. It was missed there, but the run at PR 13's
  tip covers everything below it.

Reused: PRs that only changed comments after their last test run keep that run. Those are #5566 (688c82fb), #5578
(79356c23) and #5583 (68fbba4a).

Skipped:

- **#5577:** no runtime tests, since it changes only comments; clippy on the GUI crate ran.
- **No full test battery:** each PR's narrow selection covers the tests it changes.
- **No CI:** it runs only on demand.

## Review gate

- **Code review.** Each PR had one fresh Opus 5.5 reviewer at high effort with the plan's charter.
  - All 14 ended at approve or approve with nits, and the nits were applied.
  - #5577 first came back "changes needed": its new comment misdescribed when the guard holds. It was reworded and
    approved on re-review.
- **Spec-compliance review.** One full review of the whole stack ran before delivery: three reviewers, one per part of
  the spec tree.
  - It found nothing that needs the maintainer and no behavior that departs from a rule.
  - It asked for two dependency declarations in PR 01's module manifests, and for corrected rule citations in test
    comments in PRs 10 and 14. These were applied in their PRs. One optional note was applied too: PR 11's failed
    Tensorlake key test had its fake helm answer "bad request", which the helm sends only when no key is saved; it now
    answers with the server-error reply the helm gives when the account refuses a saved key.
  - The manifest edits and the Tensorlake test change were then verified by a fresh delta review (two reviewers). It
    came back clean, apart from the older manifest gap under follow-ups, which I left for the reason given there.
  - One more docstring wording fix that both of its reviewers noted was corrected locally.
  - In the terms used for these reviews: reviewed, then verified via delta review, with one wording fix corrected
    locally.

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained several plans, some of which changed the very behavior
these tests exercise:

- tunnels-and-transcript-links: transcript link clicks now behave like terminal ones, and the tunnel consent warning
  stays up until its save is stored.
- settings-dialogs-and-focus: a Settings close stopped by a refused save scrolls to the refused control, close-save
  changes, and per-page names for the custom agent footer's buttons.
- terminal-tabs-menus-and-streams: how a terminal tab closes and when the tab strip is inert, focus after a marked
  menu's action, and Shift+F10 on a marked row.
- direct-agent-startup-and-replay, direct-agent-runtime-stability, launcher-and-template-fixes and
  experimental-agent-labels: elsewhere in the supervisor, the transcript view and the launcher.

This was the round's only plan.

The rebase conflicted in the shared triage and review-queue records, where both sides were kept, and in one place in the
code: main had added a test (a tunnel open refused after switching sessions) right above the Mac transcript-click test
whose description the fourteenth PR rewrites. Both were kept.

The cross-plan review, the monitor's and an independent one, found one interaction with no textual conflict. Main
renamed the custom agent page's Delete button to a per-page name. The tenth PR's new tests for closing Settings around a
custom agent delete still clicked the old name, so all three would have failed at their first click. The test worker
confirmed it: those three were the only failures. The landing changed the one name in that PR's shared test setup, and
the three now pass.

It found no other interaction. It checked these against main's changes:

- The comment the twelfth PR adds on the terminal tab-close guard still describes main's restructured close path.
- The fourteenth PR's right-click-then-plain-click test still holds with main's per-copy link displays.
- The ninth and eleventh PRs' Settings close tests still match main's scroll-to-refusal and close-save changes.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in three shards. Two came back clean. The third found one thing to
fix in this work. The conversation-capture module's manifest, which the first PR already edits, does not declare two
supervisor modules its code uses: the session core and the status module. A change to how Restart is offered would not
have pulled capture into its review, although capture computes that offer through the status module. The gap predates
the plan, and the executor's report had left it as a follow-up. The landing added both to the manifest in the first PR.
That widened what reviews of this change route, so a delta review covered it. It came back clean: capture's code already
used both modules on main, and nothing in the plan's changes to capture touches what those two modules promise.

The button-name fix in the tenth PR changes no test's claim and no rule, so it closed locally without another review.

So: reviewed, then verified via delta review (the manifest), and corrected locally (the test's button name).

The reviews recorded points that need nothing now:

- Several rules could name the new tests as their enforcement.
- The plan file lists a few settings rules under the wrong module file. The plan is frozen, so this is left as is.
- Two rule gaps predate the plan: when the marked menu closes because its actions changed, and where Settings goes after
  a custom agent is deleted. The tenth PR pins the latter in a test.
- Two new test doc-comment lines run past the usual line width.

Two corrections to the executor's report:

- Under "Open questions and possible follow-ups", the item on more missing dependency declarations: the landing did the
  capture half. The `farhelm` agent client's use of the hook module is still undeclared.
- The "Spec bookkeeping not done" item pairs rule IDs with the wrong tests. The blocked-alert gate is R-0880Z, the
  over-long criteria refusal falls under R-FN3SH and R-8FS5D, and the restart extra instructions under R-6K6BY and
  R-WZ1M0.

#### Checks

Checks run now, on the rebased stack:

- On the arm64 Linux test worker, before the landing's fixes: `cargo clippy --workspace --all-targets` clean apart from
  one warning already on main; `cargo build -p farhelm --bins`; the library and binary unit tests of every crate whose
  tests changed, through `python3 scripts/record-test-run.py`
  (`cargo nextest run -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --bins`,
  31984d0e: 8845 passed, 3 failed, and the 3 were exactly the tenth PR's tests that clicked the renamed Delete button);
  the end-to-end modules the plan changed, `hook_identity`, `agent_listing_real_stack` and `structured_launches`
  (`cargo nextest run -p farhelm --test e2e` filtered to those three modules, 24a4f5a5: 70 passed, none skipped at
  runtime).
- On the test worker, after the fixes: the desktop app's whole Settings test module
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/)'`, b69598f9: 308 passed, the three fixed tests among
  them).
- Locally, at the final head: `python3 -B scripts/spec-for check` (0 errors; fewer warnings than main);
  `cargo fmt --check`; `dprint check`; `python3 releasing/check-changelog.py format`;
  `python -B scripts/check-test-sleeps.py` (0 unexplained); `python3 scripts/check-agents-md.py`.

Reused: the clippy, build, library and end-to-end runs above were on the head before the fixes. Since then only one test
element name and one manifest line changed. The Settings rerun covers the name change, and the manifest has no runtime
effect, so they still cover the final head.

Skipped: the desktop screenshot goldens, because no drawing code changed; the full test battery, because the plan
changes tests, one test-only log reader and two manifests, which the runs above cover.
