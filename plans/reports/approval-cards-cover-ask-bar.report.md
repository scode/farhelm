## What this was about

When an agent asks Farhelm for something that needs your approval, such as starting a session, Farhelm's approval dialog
opens over the top of the session you are looking at. It doesn't take focus, so your keys still go to that session. If
the session is an Antigravity (Farhelm) one with a permission request of its own waiting above the prompt, the dialog
could hide that request in a short window or when the request was tall. The 0.4 second wait that protects you from
answering a request you haven't read kept running underneath. The next Enter or `y` could then approve something you
couldn't see.

On the planning page you chose that any open approval dialog holds back such a permission request, wherever the two are
on screen, and that the notice telling you that you answered an approval too late doesn't.

What changed:

- **While any approval dialog is open, the permission request takes no answer**, by key or by click. This holds from the
  moment the approval arrives, even before the dialog is drawn.
- **When the last dialog is gone, the 0.4 second wait starts over**, from the moment the request is shown again. With
  several approvals waiting, that is after the last one. An answer you had highlighted stays highlighted. A mouse press
  begun before the dialog doesn't count.
- **The request looks unanswerable meanwhile.** Its buttons are dimmed and the line that names the answer keys is
  hidden. Nothing moves.

## Things you should know

- **Execution added the dimmed look. The plan didn't mention looks.** Without it, a request in plain view would have
  gone on offering buttons and keys that do nothing for as long as a dialog was open. The buttons look as they already
  do while the app is reconnecting.
- **The answer keys go to the prompt while a dialog is open.** `y` types a "y", and Up brings back an earlier prompt.
  Enter would then queue that text for the agent, which gets it only after the permission request is settled. Until then
  Escape takes it back. Text left in the prompt also keeps `y`, `n` and Enter from answering the request once the dialog
  is gone, until you clear it. The code review suggested ignoring Up and Down there. Execution left them, because the
  plan keeps the prompt usable while a dialog is open, and the line that names the keys is hidden (the buttons still
  show their numbers, dimmed). I recommend leaving it that way.
- **An approval for one session holds back requests in all of them.** An unanswered approval from any agent, on any
  host, blocks the permission requests of every Antigravity (Farhelm) session in the app until it is answered or
  expires, which takes at most nine minutes. Another approval arriving meanwhile extends that. This follows from your
  choice.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Some docs pages are slightly out of date.** The page on approving agent requests says that waiting for approval
  doesn't block the rest of the app, and the keyboard shortcuts page doesn't say that the answer keys stop working while
  a dialog is open. Code changes don't edit those pages, so execution left a note for the next docs refresh. Nothing
  else to do.
- **The effort brief for slash commands and `/clear` still lists this gap** as open and tracked in the TODO list.
  Execution left it, because an ordinary code plan doesn't edit effort briefs. I recommend dropping that half of the
  sentence the next time that effort is reviewed.

## The PRs

- [#6044](https://github.com/scode/farhelm/pull/6044/changes): the whole change, with its tests, the rule changes you
  approved and the changelog entry. It also removes the TODO entry and the review queue item that reported the same bug.

## Checks

Run now:

- The app's tests for direct agent sessions, for sessions kept open in the background and for approval dialogs,
  `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent) + test(terminal::set) + test(approvals::) + test(voice_cancel_precedes_permission_answers)'`:
  949 of 950 passed (run `22868e48-8e0b-4f5d-a634-02120b3ee15e`). The one failure was a mistake in a new test, which
  measured the prompt editor in a way it doesn't support. After fixing only that test, the 25 tests about the wait and
  the dialogs passed, that one included (the same command with
  `-E 'test(approval_card) + test(late_answer_notice_alone) + test(restarts_the_guard) + test(the_guard_starts)'`, run
  `df6898ae-9754-4eb0-b7cb-c5cc80ebb57a`). The app's code is the same in both runs and in the PR.
- 12 deliberately broken versions of the new code, against the new tests: 11 were caught. The twelfth removes a request
  to redraw when the last dialog goes. The app redraws then anyway, so nothing changes. The plan asked for that request,
  and it stays as a safeguard.
- `cargo clippy` with warnings as errors, `cargo fmt --check`, the test sleep check, the changelog format check and
  `python3 -B scripts/spec-for check`: no errors.

The version before the code review passed all 949 tests it had then (run `88db3991-759e-4aad-a0f3-ae4e314284c8`). Three
other runs ran no test: two didn't compile because of mistakes in the new tests, and one was stopped right after it
started.

Reused: nothing.

Skipped: the golden images, since none shows an approval dialog open over a permission request and the request draws as
before without one. So nobody has compared the dimmed look with a reference image. The tests check that the buttons take
no press, that the key line is gone and that nothing moves. The supervisor, helm, end-to-end and installer tests were
skipped because their code didn't change.

## Review gate

- Code review (a fresh Opus reviewer at high effort): it found no way to answer a request while a dialog is open or
  during the wait after it. It had five findings: the buttons and keys that still looked usable, a test that couldn't
  fail for the reason it gave, two comments with a wrong explanation, an incomplete list in the code's documentation and
  an overlong changelog entry. All are fixed, except that Up and Down were left alone as described above. The fixes,
  including the dimmed look, came after this review and weren't sent back to it. The spec-compliance reviewers read
  them, and the tests cover them.
- Spec-compliance review (two fresh reviewers, over the whole change): clean, and nothing needed your decision. The
  three approved rule changes match your wording. The internal rule about answer keys also says how the request looks
  while a dialog is open, which the plan hadn't listed. The reviewers agreed that this doesn't need you. One of them
  noticed that the fixed review queue item was still queued. Removing it and adding the docs note came after this
  review. No code or rule changed after it.
- User-facing text review: skipped, because no wording in the app was added or changed.
