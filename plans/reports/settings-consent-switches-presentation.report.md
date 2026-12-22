## What this was about

A switch in Settings can change under you: the helm refuses a save and the switch goes back, or an agent or the command
line changes the same setting. If you pressed Space on a switch just as it changed, before the new value was on screen,
Farhelm saved the opposite of that new value rather than of the one you saw.

So pressing Space to turn a confirmation back on could turn it off, Farhelm could be allowed again to create billed
Tensorlake sandboxes without asking, and pressing Space to allow tunnels could close every open one. A code review found
this by reading the code, not from a report of it happening.

The switches for agents' folder trust and hook setup were already protected. At triage you chose to protect the others
too. On the planning page of 2026-12-22 you chose to cover all 18 preference switches that the helm saves, rather than
keep a list of the few that matter most.

Pressing Space on one of these switches, or clicking it, now does nothing until the switch's current value has been on
screen.

## Things you should know

- The wait lasts about one screen redraw, and only when the switch has just changed. A press in that moment is ignored
  without a message, and the next one works.
- It covers the 18 preference switches (skipping confirmations, host setup and removal, sounds, display choices and so
  on), the switch in Settings for keeping a spare cached checkout ready, the tunnel switch (Mac only), and "Create
  Tensorlake sandboxes without asking".
- "Install updates automatically" is also a switch in Settings, but it is not one of the 18 and is not covered. The plan
  did not name it; execution noticed it and left it out. The others are saved by the helm, which can refuse a save or
  pass on someone else's change. This one is saved on this computer at once, so only you change it. If you press it
  twice faster than the screen updates, the second press undoes the first. You accepted on 2026-10-10, as a general
  rule, that something pressed in the split second before the screen updates may still be carried out (R-5NHH8).
- How the switches look and what they save have not changed.
- No spec rule changed. Two of the lists that tell reviewers which rules apply to which code were each missing an
  existing rule, and now have it. For the Tensorlake settings it is acting only on what is on screen (R-G9KB0), as the
  plan asked. For Settings it is the rule about the **Check for announcements** switch (R-RASPD), which the spec review
  found missing. A separate finding in the review queue, about several rules missing from these lists, now leaves out
  the one fixed here and others that earlier work had already fixed.
- The change has its own changelog entry as a fix, because users can meet the bug. The plan called for no highlighted
  release note.

## Open questions and possible follow-ups

No questions. One possible follow-up came from the spec review: a small automatic check that would refuse a new
helm-saved switch in Settings without this protection. Execution did not build it, because it is a new tool and outside
what the plan asked for. Until then, a code or spec review has to notice the omission.

## The PRs

- [#5944](https://github.com/scode/farhelm/pull/5944/changes): makes the Settings switches act only on the value shown,
  adds tests, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run -p farhelm-gui --lib`, filtered to the tests that name settings, tunnels, folder trust or hooks:
  553 of 553 passed on the final code (run `d67eda0a-2acd-4051-85b5-7ea73b830820`). An earlier run of the same tests,
  before the code review's one fix, also passed (run `99a13acb-3b0a-4b9d-a878-d09851a40a53`).
- The same command, filtered to each of the four new tests, with the protection removed on purpose. Each failed as it
  should, by saving the opposite value: a preference switch (run `b528ed39-43b7-4a2c-aa03-bb04deaf0617`), the tunnel
  switch (run `bf5e4729-c96f-46d5-958e-352e78bb1a39`), the cached checkout switch (run
  `4ed4f178-7125-476c-ba80-7cdd97d029d0`) and the Tensorlake switch (run `826d3573-ed02-4092-967d-b4a977e2656b`). This
  was done before the code review's fix, which did not touch the tests or what they check.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed on the final code.

Reused: nothing.

Skipped:

- The wider test suites, because the change reuses protection the app already had and touches only Settings.
- Nobody tried it by hand in the running app. The moment that matters is about one screen redraw long, too short to hit
  reliably by hand. The tests press Space in a simulated window at exactly that moment. They do not try a click at that
  moment; a click goes through the same code.
- Nothing was built or run on a Mac, because this change has no Mac-only code. The tunnel switch appears only there, but
  it is built on Linux too, and its test tells the app it is on a Mac.

## Review gate

- The code review (a fresh Opus reviewer at high effort): it made one small point, now fixed. A switch whose value is
  not known yet was still set up to act if pressed, though it was disabled. It now has nothing to act on.
- The spec-compliance review: reviewed, then corrected locally (small corrections, checked without another full review).
  The change follows every rule it touches, and no rule text had to change. The review of the whole change asked for the
  second list entry described above. A second review, of that addition alone, agreed with it and asked for two
  corrections to the narrowed review-queue finding, which were made and checked without a third review because they are
  queue text only.
- The user-facing text review was skipped, because no wording in the app changed.
