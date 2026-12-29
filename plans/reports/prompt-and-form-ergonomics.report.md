### What this was about

Switching sessions left the cursor at the start of a chat draft. A click on a shortened filename could remove the
attachment, and pasted files could reuse numbers. The slash menu hid its shortcuts. Question forms sometimes advertised
keys that did something else or left a preselected answer below the fold. A user checking a permission request had to
retype paths or commands.

### Things you should know

- Typing resumes at the end of a restored chat draft. Hover shows the whole escaped filename. Only × removes an
  attachment. Chat and terminal paste numbers survive switches within the same UI session.
- The slash menu keeps its shortcuts in the menu. It shares the count of lines below with forms and permission cards.
  Form hints follow focus, including Other, multiline answers and buttons. A selected option scrolls into view once on
  opening or changing steps. This includes returning after Replace left a waiting question on the activity line. You can
  still scroll away and press Enter. The agreed behavior keeps Enter working as before.
- As the maintainer requested, Copy on a pending permission request puts the original title, paths and body or diff on
  the clipboard. Characters shown as escapes on screen can be invisible when pasted. Hover warns when the text contains
  hidden characters. Copy does not grant permission. Inspect the pasted text before running a command.

### Open questions and possible follow-ups

- The security model page says copies preserve the displayed escapes. I left a note for the docs pass because code plans
  cannot edit that page. It needs the permission request exception above.
- All six findings and the corresponding TODO are gone. The shared overflow indicator addressed the repeated layout
  problem. I found no basis for closing other reports. In particular, a user still has to retype an address from a
  waiting question. I recommend planning just that next step. Copying the agent's question and options would help
  without putting the user's unfinished answers on the clipboard. Selecting individual lines gives finer control but
  takes more work. The permission request decision didn't settle what to include on a form. I would settle that before
  extending Copy.

### PRs

- [#7350](https://github.com/scode/farhelm/pull/7350/changes) Restore the draft cursor and make attachment removal
  deliberate.
- [#7354](https://github.com/scode/farhelm/pull/7354/changes) Keep slash menu shortcuts and the remaining line count
  visible.
- [#7358](https://github.com/scode/farhelm/pull/7358/changes) Show relevant form keys and selected options, and copy
  permission requests.

### Checks run, reused and skipped

- I ran `cargo nextest run --locked -p farhelm-gui --lib -E <selection>` through the recorder with four slots and no
  retries for the selections below.
- All 92 question tests passed on e42d2d72 after the screen reader wording change
  (487486f1-56c4-4f18-a340-2003d6a065d4). The test for reopening during Replace failed before the fix
  (cfa713f5-3d7e-418f-9231-d46de48c3740). Both Answer and a later automatic return now reveal the suggestion, even if
  the settings wrap after a resize.
- Reused 133 form and settings tests on 5c941df3 (2a6a36c4-a5fe-493c-a699-280c2e68bd2d). Only the spoken review label
  changed afterward. For unaffected chat, transcript, permission, attachment and session behavior I reused the 1,829
  passing GUI library tests on 37e3d8d9 (6a49357e-eada-4818-9178-3bb0e7957a50). Later behavior changes concern reopening
  and measuring forms. These were local Linux nextest runs. Interrupted runs and work lost on restart count for no
  coverage.
- For both screenshot runs I recorded `python3 scripts/check-gui-goldens.py --update`. I inspected and published the 18
  changed menu images from c01e7145 (c19ed2e3-f202-4be0-bcbb-f59c57b3e4ef) and 32 form and permission images from
  e2cee79f (f70f4ced-2367-4e7b-85a5-2092d8aa893b). The later hidden-session transitions and spoken label don't change
  those scenes. I skipped unrelated runtime suites because the changes are confined to the GUI.
- Formatting, change fragments, TODO links, instruction checks, whitespace and all 335 test delay checks passed. The
  spec checker still rejects an unknown reference in the terminal input plan (R-SA04J). It was present at the base and
  belongs to a different plan.
- Strict Clippy stopped at the existing large protocol enum. Allowing that exposed two existing slice suggestions in
  untouched tests. I left those outside this plan. Clippy passed with only those two lints allowed.

### Review gate

Each PR had an independent Opus high review. I addressed the findings. The whole stack was reviewed, then verified via
delta review through 5c941df3. Review caught a retained selection hidden after a session switch and a width change that
could clip it a frame later. Gemini 4 Neon at high effort found one wording issue. I corrected it locally on e42d2d72 so
a screen reader announces “Review answers” with the count on that screen.
