## What this was about

If you kept Farhelm on a second Mac display, quitting or restarting to update moved it back to the primary display. Even
a window a pixel past the edge could shrink to the default size. Farhelm now remembers the display and keeps a fitting
size when it has to center the window.

## Things you should know

- The window follows the same physical display even if you change which display is primary. If the saved rectangle still
  fits that display, Farhelm restores its exact position. If only the position no longer fits, it centers the window at
  the saved size. A maximized window reopens maximized. Zoom returns it to its ordinary size if that still fits. Native
  fullscreen stays temporary.
- The plan called for remembering one display. If you launch with that display unplugged, the window opens on the
  primary display. Once that placement is saved, reconnecting the monitor won’t move the window back. If the size itself
  won’t fit, Farhelm uses a smaller centered window.
- When macOS supplies no stable display identifier, Farhelm keeps the last known display and position while updating the
  ordinary size. Without a remembered display, it uses the primary one. Existing saved windows open on the primary
  display until Farhelm remembers a display. Wayland still controls placement on Linux.

## Open questions and possible follow-ups

I recommend stopping this part of the user experience effort after one native Mac check. Move a window between displays,
zoom before it settles, quit and reopen. It should reopen maximized on the destination display, with the last settled
ordinary size behind it if that size fits. Repeat after swapping the primary display and after unplugging the saved
display. Linux can test the placement decision and the values sent to the window system, but only AppKit can show the
actual placement, including how it handles the menu bar for a nearly full-height window.

The offscreen size loss and forgotten monitor shared the same restore code. I removed the matching feedback, effort
finding and TODO. I found no further display finding in the effort index and no reason to add a shared control or
separate layouts for each monitor. Other session controls have different causes and can proceed in their existing plans.

## PRs

- Keep a fitting window size when the saved position fails [#7294](https://github.com/scode/farhelm/pull/7294/changes)
- Remember the Mac display and restore the window there [#7304](https://github.com/scode/farhelm/pull/7304/changes)

## Checks

- On the Linux worker, `python3 scripts/record-test-run.py` wrapped
  `cargo nextest run --locked -p farhelm-desktop --lib -E 'test(/window_state::tests::|desktop_quit_closes_configuration_bundle_scratch/)'`.
  The first upload raced the feedback file removal and ran no tests. Run `285a852f-4706-4310-acfc-3ea70dd9259e` found an
  outdated Wayland test expectation. The revised `wayland_centers_size_without_saved_position` passed alone in
  `16f382ef-3ddb-4ee3-bcb3-3dc42c9818ea`. All 22 passed in `fef4a367-2b8c-43f1-ba16-6c4b117f6cbd`.
- I added `-p farhelm-gui` and the `desktop::tests::` and `bootstrap::tests::` filters. Run
  `cbf6606b-6589-41d3-8d53-44318be359ef` caught a moved test fixture at compile time. After correction 79 passed in
  `9f565718-2a6d-4252-b5a2-fc7f9d90d6fe`. With `frame_host_round_trips_the_display_across_a_move` added, all 80 passed
  in `ac0eff24-7de7-4832-8d6e-d73083b63c44`.
- The recorder ran `python3 -B scripts/gui-lifecycle.py` in `313cf606-bfa7-457a-82ff-43366882b7eb`. Every step passed,
  including saving a frame and restoring its size. I skipped the full suite because the changes are confined to window
  placement. I reused the lifecycle check at `d0823661` because the later fix affects only Mac launches.
- After the spec review, all 81 passed with the new regression test in `d016c072-11a9-4659-9fc1-f38dbc8a6bb9` at
  `ac65d31f`. I reused these tests and Clippy at `d2a0c256` because only comments changed after each check.
- `cargo clippy --locked -p farhelm-desktop -p farhelm-gui --all-targets` passed with warnings only in unchanged files.
  `cargo fmt --check`, `dprint check` on changed Markdown, `git diff --check`, the test sleep checker, TODO picker
  check, changelog format check, instruction check and `scripts/spec-for check` passed. Warnings include wording about
  current behavior, unrelated headings and routing references.

## Review gate

Opus high reviewed each PR. I corrected the Wayland test, added a check for the display identifier through the app
callbacks, and updated comments and the changelog. No in-app text changed, so I skipped the wording review. The two-part
spec review found that an ordinary frame filling a replacement screen can look maximized to macOS. Farhelm could wait
indefinitely for an ordinary frame and forget the move. I fixed that case and added a regression test. The follow-up
review confirmed the behavior and found one more outdated comment, which I corrected locally.

### Landing

Both PRs merged with no conflicts and no changes by the landing monitor. This was the only plan in the round. Since the
plan was built, main had gained only updates to the plan queue and this report, so nothing else could interact with it.

**One effect the report leaves out.** Farhelm counts a Mac window that almost exactly fills the usable part of its
display as maximized. That was already so. If your saved display is gone and your saved size happens to fill the
replacement display, the window opens there at that size, but Farhelm then remembers it as maximized. The next launch
opens it maximized, and Zoom brings back the ordinary size. This is the case the report says was fixed under "Review
gate". That fix makes Farhelm remember the new display. It doesn't stop the window from being remembered as maximized. I
left this alone because it follows from the existing rule and nothing is lost.

**Still untested on a Mac.** I agree with the executor's recommendation of one check on a Mac with two displays before
you call this part of the effort finished. The automated tests cover which display and size Farhelm chooses and what it
asks the window system for. They can't show where macOS actually puts the window. I left the check over because the
executor and I both ran on Linux. It is not on the to-do list.

**Reviews.** I read the whole change and what main had gained, and found no bugs. I skipped the usual second spec review
and the independent review of how plans interact, because all the conditions for skipping them held:

- the executor's full review covered the whole change. It led to one behavior fix, which got its own follow-up review,
  and that review's only finding was an outdated comment;
- this was the only plan in the round;
- main had gained only queue bookkeeping;
- the change merged is line for line the change the executor delivered.

**Run at landing.** The specification, changelog, to-do list, instruction, test delay, formatting and whitespace checks
passed on the exact version that merged.

```sh
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 -B scripts/todo-picker.py check
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** I reused the executor's results, because main gained no code after the plan was built and the merged change
is the one the executor tested:

- all 81 window placement tests (`d016c072-11a9-4659-9fc1-f38dbc8a6bb9`) and the lint. According to the executor's log,
  only comments changed after each of them;
- the Linux test that saves the window's size, restarts the app and restores it
  (`313cf606-bfa7-457a-82ff-43366882b7eb`). The one behavior fix made after it applies only to Macs.

**Skipped.** I ran no tests again, because they would have run on the same code. I skipped the desktop app's other unit
tests, since no code outside window placement uses what changed. I skipped the screenshot comparison because nothing is
drawn differently, and the wording review because no text in the app changed.
