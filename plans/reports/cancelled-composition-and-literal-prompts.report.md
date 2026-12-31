# Keep a returned or recalled /clear literal after cancelling composition

## What this was about

After the upload fix in [#7280](https://github.com/scode/farhelm/pull/7280/changes), the maintainer asked whether
cancelling an input method edit could still turn a message into a command. It could, even without an upload. In a GUI
test, cancelling at the end of a returned `/clear` and typing a space made Enter request a new conversation. It now
sends the message, including the space. The same protection applies to messages recalled from history.

## Things you should know

An empty update from the input method could make the next keystroke look like it replaced the whole message. The editor
now finishes that update before handling the next edit. Deleting a selected argument leaves the command name alone.
Replacing the name itself still lets you run the command, even if you paste the same word over it.

In `/clear /clear`, deleting the first copy and the space makes the remaining word a command. Deleting the space and the
second copy keeps the first word literal. The editor now checks where the deletion started.

## Open questions and possible follow-ups

Which desktop input methods send this sequence in practice remains unverified. I used the GUI input handlers and checked
the request Enter produced, as the plan asked. Those tests control the input sequence and cannot establish which desktop
configurations trigger it.

I kept the existing behavior when an input method commits the original spelling of the selected word. Enter still sends
a message in that case. Treating an unchanged composition as a deliberate replacement could turn a cancellation into a
clear. The plan covered cancellation and intentional paste. A separate decision would be needed to treat unchanged input
method commits like pastes.

## PRs

- [#7513](https://github.com/scode/farhelm/pull/7513/changes) keeps the next edit separate from cancelled composition.

## Checks run, reused and skipped

Both regression tests failed before the fix (bd0bad51-b257-44bc-a9b3-6cd3537a372c) and passed with the first fix
(69dc26db-7557-466f-add2-7a8e57c50044). The editor reported the space at byte zero instead of six, and the chat
requested a new conversation. I added coverage for an empty update without prior composition and for deletion of a
selected argument after review.

The repeated-word test failed on the first draft (34a2c6f8-78b6-4a52-b733-585a5619eaac). Enter sent a message after
deletion of the first copy. With that fixed, all 1,559 direct chat and text input tests passed at `0fc8109d`, including
uploads, remounts and intentional replacement. I used a Linux worker with four slots, no retries and
`python3 scripts/record-test-run.py` running
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^components::tests::text_input::/)'`
(c20bf554-5242-43e8-a061-8b46100f2a14). I reused those results because only comments and tests changed afterward. I
reran both expanded tests at `310b48c7` for returned messages and deletion after a multibyte character and both passed
(fd02c2e7-6a59-4e8b-a819-9d3cf8e25ce4).

The focused runs used the same command with these filters after `-E`.

- Before and after the first fix,
  `test(cancelled_composition_preserves_only_untouched_clear_messages) | test(composer_edit_after_empty_preedit_starts_at_the_caret)`.
- On the first draft, `test(cancelling_over_one_of_two_identical_words)`.
- On the final revision,
  `test(cancelling_over_one_of_two_identical_words) | test(composer_edit_after_empty_preedit_starts_at_the_caret)`.

I skipped unrelated suites and screenshots because the change affects editor events and leaves layout and the protocol
alone.

Rust and Markdown formatting, whitespace, instruction links, changelog, TODO, test delays and spec checks passed. The
spec checker reported 370 warnings.

## Review gate

Opus caught the empty update without a prior mark and the selected argument case. The whole-stack spec review found the
repeated-word bug at `8e354bb5`. I fixed it and both shards passed independent delta review at `0fc8109d`. Opus found no
remaining blocker. I checked the final test and comment changes locally. I skipped the wording review because no in-app
text changed.
