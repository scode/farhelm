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
