### What this was about

While holding Right Option to dictate, you had no indication that pressing another key would discard the recording. That
key also kept its usual action. You could cancel a recording and answer an approval dialog with the same press.

### Things you should know

The recording bar now shows “Keep holding and press any other key to cancel.” while the microphone opens and while it
listens. Screen readers get the same instruction. It disappears when you let go, including when a tap switches to
hands-free recording.

You chose to dedicate one side of a modifier to dictation. During that hold Farhelm consumes the cancelling key and its
repeats. Right Option+1 cancels without answering or scrolling to an option. With Right Option up, Left Option+1 still
works with a draft once the approval dialog has been on screen for 400 ms. Changing the shortcut moves the exception to
the side you choose. A shortcut recorder and an open menu's Escape handling keep priority. Farhelm can't prevent an
action macOS or an input method already took.

### Open questions and possible follow-ups

The next refresh of Keyboard shortcuts and Work in a session should explain that Right Option+1 cancels a hold and Left
Option+1 can answer with Right Option up. Code plans leave those pages to the docs refresh. No open product decisions.

### PRs

- [#5877](https://github.com/scode/farhelm/pull/5877/changes) shows how to cancel and keeps that press from triggering
  another action.

### Checks run, reused and skipped

- `cargo nextest run -p farhelm-gui --lib` filtered to voice, recording, focus, actions and permission layout passed 188
  tests (dbe6d78f-1131-4c89-90ad-1f9cdbd7d6be). The new permission test initially assumed an option was clipped and
  advanced the clock before presenting the request. It now verifies clipping and presents the request before timing the
  guard. The clipping assumption failed in 9e1ec9de-d03c-4a9c-8352-15fd3ea8477c and
  67f7077d-e8cb-4f2b-b8d5-c4c80401256b. The guard timing failed in fbc0b2b5-0e56-42ca-b10a-304333c71ab8 and
  e046476e-2613-4509-a6ce-49aae8a79bcc.
- Inspected both themes in the full GUI render (84a95af8-f1a1-4e55-98ba-332dc178da56). Only the two voice images
  changed. Published both and checked them with `check-gui-goldens.py --scene voice-input`
  (dc46298a-47d3-4d07-aae2-f6ba479cf81e). Reused this comparison from 4e32bdbb because the later Escape fix changes key
  handling and tests only.
- GUI Clippy with warnings denied, Rust formatting, dprint, test delay, TODO and changelog checks passed. The spec
  checker reported no errors and 380 warnings. The reviewers found no outstanding issues in scope.
- Skipped the unrelated workspace tests and installer checks because the change stays in the GUI. Linux tests use
  simulated key events and a fake microphone. They can't verify native Mac event delivery, the Mac-only positive Command
  shortcut checks or a real microphone.

### Review outcome

Opus 5.5 found that Escape could leave a recording active behind a menu and that hands-free cancellation could swallow a
different Escape shortcut. Both were corrected. Spec compliance was reviewed, then verified via delta review after
fixing the half-second protection against a second Escape when a repeat or guarded tap cancels a new recording. Gemini 4
Neon found no issues with the hint or screen reader announcement.

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained only plan queue records, TODO entries and review
queue entries; the two earlier voice plans (the microphone icon and the ten-minute recording limit) landed before it
branched, and the executor built on them. The landing monitor and a separate reviewer each read the change against what
main gained and found no interaction. The rebase left the change exactly as the executor delivered it.

#### The landing's spec review

Skipped, because every condition for skipping held: the executor's final spec review was complete and its one fix was
verified by a follow-up review, this was the round's only plan, main gained only bookkeeping files, and the rebase did
not change the plan's diff.

#### Fixes the landing made

None.

#### Left for later

Two review queue items from before this plan touch the dictation code it changed. The landing left both alone, because
fixing or editing a queued item belongs to review triage, not to landing this plan. Carry these two cautions into the
triage of those items:

- The item about a voice error staying up after a chord with the dictation modifier: its pointers into the code predate
  this change, and its suggested fix needs care. If the fix treats a dictation press that Farhelm refused (in a plain
  shell tab, say) as a recording in progress, this plan's new rule would swallow the next key as a cancel, and the shell
  tab would lose keys such as Right Option+Backspace.
- The item about the recording bar's readiness not being announced to screen readers proposes announcing the readiness
  text alone. Screen readers now hear the cancel hint as part of that label, so the fix should announce the whole label
  or the hint goes unspoken.

#### Checks

Checks run now, on the plan rebased onto the latest main (ce8672e8):

- On an arm64 Linux test machine, the whole desktop app library suite,
  `cargo nextest run --locked -p farhelm-gui --lib`, passed 4697 tests (run ddf167e4-da88-4912-b237-405897f9c84f). The
  executor had run only a filtered part of it, and this plan changes how every key press is routed before shortcuts see
  it. The four skipped tests are the three screenshot comparisons, which need the reference pictures, and the agent-mark
  image writer, which runs only on request.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
  without a reason), `python3 releasing/check-changelog.py format`, `python3 -B scripts/spec-for check` (no errors),
  `python3 -B scripts/todo-picker.py check` and `dprint check` on every changed Markdown file passed.

Reused from the executor, whose delivered stack was 3a903cd9: the desktop app's clippy with warnings denied, and the
screenshot evidence (the full Linux render, inspected in both themes, run 84a95af8-f1a1-4e55-98ba-332dc178da56, and the
comparison of the two changed voice pictures, run dc46298a-47d3-4d07-aae2-f6ba479cf81e). The picture comparison itself
ran before the executor's last Escape fix, which changed only key handling and tests (the executor's reasoning in its
report). Since 3a903cd9, main gained only plan queue records, TODO entries and review queue entries, and the rebase left
the change byte for byte as delivered, so those runs still cover what lands.

Skipped: the helm, supervisor, protocol and end-to-end suites, because the change stays inside the desktop app. A native
macOS build was skipped too: the Linux tests drive simulated key events and a fake microphone, which cover the routing
this plan changes, though not native Mac key delivery, as the executor's report says. On-demand CI was not run; landing
does not require it.
