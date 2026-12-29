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

### Landing

When Restore was too tall to show even without the shortcut line, it could hide the shortcuts and count for every other
command. I fixed that in the menu and added a regression test. If hiding the shortcuts and count lets the full Restore
warning fit, Farhelm still hides them. If the warning cannot fit either way, shorter commands keep the shortcuts and
count. The independent three-part review found the mixed-height case. A fresh review of the fix passed. For an empty
permission search the report's picture changes no longer apply. I inspected both themes and restored the two original
references locally. No empty strip remains.

The later changes to approval cards and dictation on main share screen space with these controls. An active recording
still takes precedence and copying a request never answers it. File names are reserved when offered, independently of
the terminal upload behavior.

This round covers prompts and forms, terminal input and scrolling, Hosts, credentials and sign-in, and command-line
errors. I compared all five stacks with one another and intervening changes on main, independently of a second review
covering the same changes. I kept each plan's removals in the shared task list and effort index.

`python3 -B scripts/spec-for check` passed on the rebased stack. Rust formatting, instruction links, test delay
rationales, changelog format and task assignments passed on the combined tree. Two earlier plans
(save-template-recreated-original and uninstall-manual-advice) cite a missing Testability and tests heading. Neither
plan changed here. The SSH worker was unreachable, so I used x86-64 Ubuntu boats. The recorder ran
`cargo nextest run --locked -p <crate> --lib -E 'test(/<filter>/)'` with four slots and no retries.

- On d16cd5d9 all 3,055 selected GUI tests passed without runtime skips (`farhelm-gui`,
  `direct_agent::|terminal::|voice|hosts::|credential|sign_in`, 256513fa-c585-4b55-aa4d-e867134f603d). Later edits
  affected screenshot references, prose and a helm fixture. Before the fixes,
  `an_oversized_restore_keeps_the_foot_for_other_commands` (758498c0-eff7-4535-95dc-07944af91d20) and
  `a_voice_upload_leaves_enter_to_the_user_for_unknown_status` (aedece79-d5af-42d5-8e3b-c2e9e69442d3) reproduced the
  menu and dictation problems.
- For `farhelm-helm`, `provisioning::|credential_delivery`, an interrupted attempt gave no usable result or recorder ID.
  On 67fc0774, 632 of 633 passed (599973cb-b323-4780-9f95-44f6a3e52d4f). The wake test
  `automatic_updates_wake_without_a_window` passed in isolation (ac1f60a6-953b-4ce5-9944-774c36072886). After isolating
  the first connection in the fixture, all three `automatic_updates_wake|automatic_failed_run_is_not_retried` tests
  passed on a9600db7 (b571e404-16ef-4d3b-8c10-11642faa3194). No runtime skips.
- `python3 scripts/check-gui-goldens.py` caught two empty permission menu changes
  (d1699e25-e864-4123-bc06-7274023e0daf). I inspected both after a full `--update`
  (8b023c25-54c3-428e-82ee-89e23b77ab67). The full comparison passed on ade4819d (2ad95b21-2f36-4b97-93b3-f40146b2e754).
  Only comments and spec text changed afterward.

I skipped the full workspace and on-demand CI. The checks above cover the interactions and landing fixes. The delivery
checks still cover unchanged behavior.
