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

### Landing

The independent second read found no issue. A separate full audit caught a case where the user deliberately replaced all
of `/clear x` with `/clear` through an input method. Farhelm kept the result as a message. The editor now tells the
conversation where composition began. When the committed text changes, the conversation can tell whether the replacement
included the command name. Restoring the original bytes still counts as a possible cancellation. Fresh review checked
this distinction. Transcript selection uses a separate path. These tests exercise the editor handlers. They don't
establish what a particular desktop input method sends.

A possible follow-up predates this change. On Wayland, cancelling composition at the end of a recalled prompt may end
history navigation even when the text stays the same. Pressing Down could then fail to restore the draft selection. The
reviewer found this by reading the code. It needs a live reproduction.

#### Checks across the five plans

I reviewed launcher validation, Antigravity history, transcript selection, session warnings after Rename and literal
prompts after cancelled composition together. Independent readers checked interactions across the plans. The final
combined tree was `450c6b36` (working copy `366f984f`). I compared each rebased stack with its tested version outside
the plan records.

I used the test recorder on Linux x86-64 with four nextest slots and retries off. The first run,
`e56f39e6-a5a5-4c62-a216-d02314bca291`, tested `94b0b0ec` on `21a1dd22` before the last fixes. Nextest counted 6,819
passes out of 6,820 selected. One counted pass skipped its login shell check because zsh was missing. The custom agent
test failed on an outdated catalog expectation. I kept the unaffected launcher field and path results because the later
fixes left their validation unchanged.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(/^(direct_agent|launcher|host_text|selection|components::tests::text_input|session_list|session_cache|direct_agents|session_lifecycle|launch|agent_kind|launches|service::core::tests::direct_agents)::/) | test(rename) | test(disputed_launch) | test(permission_reply) | test(restart) | test(launch) | test(model_id) | binary(spawn_cli)'`

After all fixes, the corrected catalog test passed alone in `053ef656-65eb-4775-a757-19a06199c2dc`.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(a_custom_named_start_uses_the_catalog_and_restarts_after_removal)'`

Run `0dff166d-8623-449c-a3c7-3ec596e24a0e` passed 4,611 of 4,612 selected tests with no runtime skips. This included the
login shell check with an isolated copy of zsh and the corrected catalog test.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(/^(direct_agent|direct_agents|session_list|components::tests::text_input|service::core::tests::direct_agents)::/) | test(rename) | test(restart) | test(launch_order) | test(held_row) | test(a_listing_during_a_restart_keeps_the_session_as_last_listed) | test(unreadable_tab) | test(restarting) | test(a_custom_named_start_uses_the_catalog_and_restarts_after_removal) | test(permission_summary) | test(disputed_launch)'`

The remaining test had passed in the first run. After aborting the first supervisor, the fixture reported that a
supervisor was already running when it tried to start the second. It failed before reaching the changed listing
behavior. All ten isolated repetitions passed without skips on the same tree in batch
`01f3503a-91e1-49dc-ac45-3fc258cf72f7`. I couldn't reproduce the failure or establish its cause.

`python3 scripts/hunt-rust-tests.py --repeat 10 --timeout 100 --execute -- cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone)'`

The following checks passed with 371 spec warnings and no errors. I left unrelated suites out because these changes were
covered by the selected tests.

`git diff --check origin/main HEAD && python3 -B scripts/spec-for check && python -B scripts/check-test-sleeps.py && cargo fmt --all -- --check && python3 scripts/check-agents-md.py && python3 -B scripts/todo-picker.py check && python3 releasing/check-changelog.py format && git diff --name-only --diff-filter=AM origin/main HEAD -- '*.md' | xargs dprint check`
