### What this was about

When an agent in an Antigravity (ACP) session asks for permission, the request appears above the editor, and Farhelm
ignores answer keys and clicks for its first 400 ms on screen. That pause keeps a key you were already pressing from
approving something you haven't read.

The pause also ran while you couldn't see or answer the request: behind the card shown while a host is unreachable or
reconnecting, under a dialog, in a window that wasn't active, and behind another tab or session. By the time you came
back it had long run out, so your first key or click could approve the request, in some cases before it was even back on
screen. For example, a request arrives behind an open dialog, you close the dialog with Enter, and a second Enter
approves the first option.

In triage you chose to fix the behavior and the rules together, so that the pause starts only from a clear view of the
request in an active window. The planned rule wording came from that decision.

### Things you should know

- After you close a dialog or a menu that takes focus, return to the window, reconnect, or switch back to the tab or
  session, the request waits a fresh 400 ms before it takes an answer. Every option must also have been shown in full
  again.
- The click that brings an inactive window forward no longer answers a request, even if it lands on an option. You need
  a second click after the pause.
- The highlighted option stays where you left it if the request hasn't changed. Moving a highlighted Reject back to the
  Allow listed first would have been the bigger risk.
- Opening the slash menu doesn't restart the pause, because it takes no focus and doesn't hide the request.
- A click that lands just after a dialog opens or the window goes inactive, but before the screen shows it, does
  nothing.
- The rule text is close to the plan's, with one phrase put more plainly: "the check that an option has been shown in
  full" instead of "per-option visibility presentation" (R-N40W8). The meaning you approved is the same.
- A related item in the review queue, about switching away from a session and back, is now narrower. This change fixes
  its permission-request half. Its other half, where Escape can act before the session is back on screen, has its own
  plan in the queue.

### Open questions and possible follow-ups

- One case still isn't treated as covering the request. When an agent asks Farhelm itself for approval (to start a
  session, say), its card is drawn over the top of the session. In a short window, or with a long permission request,
  the card can cover part or all of the request, whose pause keeps running underneath. A key you press could then answer
  a request the card was hiding. This comes from reading the code; I didn't reproduce it. I left it because neither your
  triage decision nor the approved rule names that card. Counting it as a cover would be a small addition, and I
  recommend it.

### The PRs

- [#5961](https://github.com/scode/farhelm/pull/5961/changes): starts the pause over whenever a permission request comes
  back into view.

### Checks

Run:

- 1,057 tests of the desktop app's session, Antigravity (ACP), tab and window-activity code, all passing (recorder run
  `18166f01-24bd-4bf7-b0d3-f3f0ba146fb0`, `cargo nextest run -p farhelm-gui --lib --locked` with a filter). One comment
  was reworded afterwards. Ten of the tests are new.
- Eight deliberate breakages of the fix, one run each. Each made the tests written for it fail (recorder runs
  `246e3c8c-01ea-47cf-a5e2-26063e860e89`, `47f046f1-368a-43a4-8a2b-9abc0e054f10`,
  `a3a0bd30-dfca-4799-b018-2e76bdd0f6be`, `2cfdf604-dbda-4f45-9e54-8ce7bfd0b4e0`,
  `19ff2bcf-c109-436c-b5e7-d6e467080135`, `9440462b-bdb0-4312-ab52-f75852d78bac`, `f95a6e74-032d-41f5-aa91-5c54a3ddc2b1`
  and `c31d9499-03ad-4183-904d-2422e9d2b184`). They covered the redraw under a dialog or in an inactive window, hiding
  the session, the view dimmed while its host is unreachable, reconnecting, the check at the click, the slash menu, how
  the app decides that its window is active, and a window that draws nothing while inactive. The first seven ran before
  the code review; the fix itself didn't change after it.
- `cargo fmt --check` and `cargo clippy` with warnings denied for the desktop app's crate, the test-sleep check, the
  changelog format check, the spec tree check and the TODO assignment check, all passing.

One run failed during the work: the first version of the click-before-a-dialog test left focus outside the dialog it had
opened, and the test harness refuses that state (recorder run `f9060ec9-9d79-4639-963a-f4ec2cf623ce`). The fault was in
the test and it was corrected there.

Reused: none.

Skipped:

- End-to-end, installer, provisioning and host-side tests. Only the desktop app's handling of its own permission bar
  changed; nothing sent to a host did.
- The rendered-image comparison. Nothing is drawn differently.

### Review gate

- Code review (Opus, high effort): no defect in the fix. It found one gap in the tests (nothing covered a window that
  draws nothing while inactive), two tests that didn't check their own starting point, the related queue item that
  needed narrowing, and a missing change ID in the archived triage record. All were fixed.
- Spec-compliance review of the whole change: reviewed clean, then corrected locally. It suggested three small wording
  changes (a code comment, a rule citation and a stale reference in a queue item), which I made without another review
  because no code or rule meaning changed. It raised the approval card above as well.
- User-facing text review: skipped, since no wording in the app changed.

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

None of the other changes affects the pause. Two plans that landed after it (#5957 and #5960) change the slash menu, and
an open slash menu still doesn't count as covering the request.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. Both found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**Farhelm's own approval card can still cover a permission request without restarting the pause.** The executor's report
describes this and recommends a small fix. I left it for the same reason the executor did: neither your triage decision
nor the approved rule covers that card. I agree with the recommendation.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.
