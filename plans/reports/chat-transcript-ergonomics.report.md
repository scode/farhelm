### What this was about

Copying a command from an agent’s reply could paste its age along with it. A failed command could hide the error at the
end of its output, and expanding the output could jump straight past the lines you wanted to read. Tab could also take
you through tables far above the prompt.

### Things you should know

Reply ages stay on screen and available to screen readers, but no longer appear in copied selections. Other timings
still copy. Running, unfinished, failed and cancelled commands show the last 12 retained lines. You can reveal earlier
lines above them. Successful commands show the first 12 again.

Opening work pauses automatic scrolling for the group. Closing a drawer inside it keeps your place. Close the group or
return to the bottom to follow new output again. Tab skips tables outside the visible area. If you scroll a focused
control offscreen, it keeps focus until you move away or the control disappears.

A new test confirms that switching back to the fifth most recent chat preserves open work, the reading position and the
new-lines count. As agreed, visiting a sixth chat can still cost you that state in the oldest chat. Revisit that limit
when SQLite stores conversations, so a temporary solution doesn’t have to keep more chats connected.

### Open questions and possible follow-ups

Keep the user experience effort open. The five reports are resolved within the agreed scope. The copy change leaves
selection itself alone. I recommend one investigation next, checking the reports that dragging past the edge fails to
scroll and that new output moves the selection. Both involve who controls scrolling during a drag. Verify them together
before deciding whether they need a shared fix. They were outside this plan’s five findings.

A reviewer traced a separate existing behavior in the code. Pressing Enter after scrolling a focused Copy table button
out of view may still copy that table. I haven’t reproduced it. This plan covers which controls Tab reaches and who
keeps focus. Changing activation would require checking the shared rule for actions on hidden controls. The Antigravity
guide also still says only “N more lines”. Include “N earlier lines” in the next docs refresh because code plans leave
those pages to the docs workflow.

### PRs

- [#7299 — Copy replies without ages and keep your place in command output](https://github.com/scode/farhelm/pull/7299/changes)
- [#7308 — Skip offscreen tables and verify reading position across chat switches](https://github.com/scode/farhelm/pull/7308/changes)

### Checks run, reused and skipped

The recorder ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::) | test(focus::) | test(session_pane::)'` for
all three broad runs. The focused runs used the same command with the filters below.

The first GUI run caught a jump when collapsing output (60c1b421-0106-424a-b82e-770b22006135). After the fix, all 165
focused tests passed at `658d9827` (732747fa-dce4-4dc6-ab57-ec46478cb3db) with
`test(collapsing_a_body_keeps_the_following_reply_in_place) | test(direct_agent::tests::bottom::) | test(direct_agent::tests::work::) | test(direct_agent::transcript::)`.

At `7072dc2c`, 1,905 of 1,906 chat, focus and session pane tests passed (09c2c3ec-0194-4cce-b143-c3f08c5b5884). The
keyboard test expected a jump that its Tab sequence no longer made. At `4ef5affc` the revised screen-reader test passed,
but the simulated mouse wheel missed the narrowed pane (f644327b-fd6b-4eeb-962b-caa54464da4c) with
`test(a_jump_draws_what_it_goes_to_at_once) | test(a_screen_reader_that_connects_late_gets_every_row)`. With the pointer
centered, the jump test passed at `2495c4a7` (a9ca1cc0-8184-4a07-8e5c-4b6048e3614c) with
`test(a_jump_draws_what_it_goes_to_at_once)`. After review fixes, all 1,906 selected Linux GUI tests passed at
`586717b8` (ebecd337-bf5d-41ec-9c24-bf01bb7bee28). The published drafts have the same combined files as that rerun.
`cargo clippy --locked -p farhelm-gui --all-targets --no-deps -- -D clippy::expect_used` passed with three warnings
about an existing large enum variant and two test clones.

Full GUI image comparisons with `python3 scripts/check-gui-goldens.py --jobs 16` passed at `658d9827` and `4ef5affc`
(613c971e-5856-4d10-95d4-c26b1ae28eb9 and 4fb645e8-e2f9-43f7-99ce-5ddac1fa9bac). I reused the latter comparison because
the only subsequent change to executable code replaced an assertion about a drawer just created with a conditional that
sets the same preview count. Formatting, test delay, changelog, TODO, instruction and spec checks passed with two
citation warnings and 364 spec warnings. I limited runtime checks to the affected GUI code. The tests simulate Mac
keyboard settings on Linux.

### Review gate

Opus High reviewed each PR. I fixed the collapse jump, restored the screen-reader test’s focus check and clarified which
control keeps focus offscreen. The whole-stack spec review at `2495c4a7` found a prohibited `expect` in drawer layout,
ambiguous wording about where shortening notices appear and comments repeating shared keyboard rules. I fixed and
verified those locally. Each shortened file keeps its own notice, and the count of omitted parts stays at the end.
Gemini 4 Neon High found no wording issues across the final stack.

### Landing

Both PRs merged. The round also landed shared-control-feedback and chat-backend-diagnostics.

Since the work began, main had gained session-list-nav-switcher, which changed the session list and quick switcher, and
mac-second-display-restore, which decides where a Mac window reopens. Neither touches the chat transcript. The merge
conflicts were only in the to-do list and in the index of the user experience effort. I kept every removal and corrected
the index's counts.

**What I changed.**

- **Jumps to the start of the output.** This plan puts the button that shortens a running or failed command's output
  above that output. Two things could then take you back up to it while you were reading further down. One was an agent
  correcting a finished command to failed while the button was at the top of your view. The other was the output getting
  shorter than the line you were on, which can happen while Codex is still running a command. Now what comes after the
  command stays where it was on your screen in both cases, as it does without this plan. If nothing comes after it yet,
  you see the end of the output. One new test and one extended test cover this.
- **Small corrections.** Three notes about other findings still described what this plan changed, or pointed at reports
  it resolved.

**Reviews.** I read the whole change. A fresh reviewer checked it against the specification, and another compared it
with the round's other two plans and with what main had gained. Both found the first jump, and nothing else that had to
be fixed. The first reviewer took the half of the specification that covers the chat transcript, plus every rule the
plan names. For the other half I relied on the executor's full review. Fresh reviewers also checked my scrolling fix.
They found cases that my earlier versions got wrong, and the final version had nothing left to fix.

**Leftovers.** Three leftovers from the executor still stand, and my reviewers found one more:

- **Dragging a selection.** Dragging past the edge of the chat doesn't scroll it, and new output moves the selection.
  The executor left both because they were outside this plan's five findings. They are in the effort's list of findings.
- **Enter on a table you scrolled past.** If you scroll a focused Copy table button out of view, pressing Enter may
  still copy that table. Nobody has reproduced it. It isn't on the to-do list or in the effort's list. I left it because
  the right answer depends on a rule shared by all hidden controls. I recommend including it when that rule is next
  looked at.
- **Losing your place in a hidden chat.** This one is from my reviewers, who found it by reading the code. It is an
  exception to the report's statement that switching back keeps your reading position. You're inside a command's output
  at the very end of a chat and switch away. While you're gone, the output shrinks to a few lines and a long reply
  arrives. When you come back you can be somewhere in that reply. It only happens if the output was never longer than 12
  lines, or if a failed file read is later corrected to completed. Main does the same today and nothing is lost, so I
  left it. It isn't on the to-do list, and I don't recommend a follow-up.
- **The Antigravity guide.** It still describes only the first 12 lines of a command's output, not the last 12 that a
  running, failed or cancelled command shows. Plans like this one don't edit those pages, so it waits for the next
  documentation refresh.

**Run at landing.** The slow checks ran on Linux cloud machines, because the test worker couldn't be reached. They
covered all three plans together, on the finished version unless I say otherwise.

- All 7,831 of the desktop app's unit tests passed (`6a1e4f5a-6945-45c0-a5f9-887f715e7dab`). Another 28 tests run only
  on request. Most are speed measurements, and a few are parts of the screenshot comparison.
- The screenshot comparison passed (`8a495644-cf4c-45dc-9383-7498bb3250a2`). No executor had compared the three plans
  together.
- All 3,225 of the supervisor's tests and the end-to-end tests for chat, checkouts and launches passed
  (`8ca25aea-b732-4d24-9f5c-c7048fcb8f9f`). One of them skipped itself because the machine had no zsh. It passed in a
  second run with zsh (`2047c98c-87a0-460d-bce3-3ee7ff35a239`). The first run was before my corrections, but in the code
  these tests cover the corrections only added two blank lines.
- I also ran the two tests of the scrolling fix I made to chat-transcript-ergonomics (its own landing notes explain it)
  with one part of the fix taken out at a time. Both failed without the main part. Without the part for output that has
  nothing after it, the test that covers that case failed (`9ee9a0c7-681b-47c3-909b-d12d5b9f98a8`,
  `e2fc2404-fbe2-4e06-a1fe-bf6038739721`).
- The lint passed for the desktop app, the supervisor and the `farhelm` command. I allowed three kinds of warning that
  main already had (`large_enum_variant`, `err_expect` and `cloned_ref_to_slice_refs`), because fixing them means
  changing code these plans don't touch.
- The tests of the script that agents use to drive the desktop app passed, all 98 of them. They also ran before my
  corrections, which don't touch what the script uses. These tests don't keep a run id.
- The specification, changelog, instruction, to-do list, test delay, formatting and whitespace checks passed.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib \
  --test spare_builder --test agent_host_entry --test e2e -E '<selection>'
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(correcting_an_expanded_command_to_failed) | test(a_command_finishing_keeps_the_body)'
scripts/boat/boat-tests.ts goldens --lease <lease> --out <directory>
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
cargo clippy --locked -p farhelm-supervisor -p farhelm --all-targets -- \
  -D warnings <3 older lints off>
python3 -B scripts/test-gui-agent.py
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing from the executor. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I ran nothing on a Mac. The unit tests simulate its keyboard settings, and the change has no other
Mac-specific code.
