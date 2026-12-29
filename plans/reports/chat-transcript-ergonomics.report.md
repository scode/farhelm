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
