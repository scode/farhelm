## What this was about

Choosing another microphone could take longer than the error stayed on screen. A still level meter looked like a dead
microphone. And after an upload, the recording could disappear without telling you that the prompt still needed sending.

## Things you should know

- A microphone error stays up while you choose a replacement or read the permission instructions. You can dismiss it.
  “No audio recorded” still goes away on its own because it offers no microphone choice.
- With Reduce Motion on or the window inactive, the clock continues and the meter disappears. Its space stays empty so
  activating the window doesn't move Send or Cancel under your pointer.
- A terminal paste without Enter now gets a notice. When Farhelm can't tell what the agent is doing, it warns you to
  check for a question before pressing Enter. A second recording or microphone error can temporarily hide that notice.
  Testing caught a problem in my first implementation. Showing the notice could interrupt a second recording. The notice
  and microphone now have independent identifiers.
- In chat, answer a blocking question first, then press Enter in the prompt box to send. A permission request can stay
  open while you send from the prompt box. With focus on a permission answer, Enter can select that answer instead. The
  advice updates when the request clears. When you are browsing history, it tells you to press Down to return to the
  draft. Enter would send the recalled prompt. Dropping a file on a recalled prompt retires the advice because the
  recording moves into history with the displaced draft. During composition, the existing notice about the omitted
  instructions takes precedence.

## Open questions and possible follow-ups

I kept the terminal wording tied to what Farhelm knew when it pasted the prompt, as planned. If the agent asks a
question later, Enter can answer it. Updating the advice after delivery would change the agreed behavior. I recommend
reviewing that separately. The remaining dictation findings cover model support, warning before the recording limit and
naming the default microphone. These are separate decisions. I'd check whether the selected model accepts audio first,
since finding out after recording can waste a whole take.

## PRs

- [Keep microphone errors visible while choosing an input](https://github.com/scode/farhelm/pull/7336/changes)
- [Hide the meter when motion is off](https://github.com/scode/farhelm/pull/7343/changes)
- [Explain why a dictated prompt still needs sending](https://github.com/scode/farhelm/pull/7352/changes)

## Checks

- I rebased after a host restart. The intervening changes to chat output, table focus and agent diagnostics preserved
  the recording and submission paths. The only patch differences were surrounding counts in the effort index.
- On Linux, `python3 scripts/record-test-run.py` wrapped
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/voice::tests::|session_pane::tests::voice|terminal::attachments::tests::|direct_agent::tests::(voice|wrapped_ask|questions::)|voice_error|voice_dismiss|voice_no_audio|voice_pill|voice_.*microphone|room_for_answers|narrowest_pane|recording_save_warning|startup_ask|voice_upload|dictated_prompt/)'`.
  All 360 selected tests passed at `0ff370a0` in `cd6da19b-a1dd-4d0c-88b4-c22aac372641`. After the wording changes at
  `b213787d`, the same command with `test(/direct_agent::tests::(voice|questions::)/)` passed all 103 tests in
  `274912ca-8dae-48c3-95ab-c90dd21d8bc4`. I reused the other cases because only chat wording and its assertions changed.
  The previous 359-test run before the file-drop fix passed in `6199e533-edf8-4de3-a836-efaf4abb81e6`. A 35-test
  follow-up caught clipped permission advice in `14de8d22-f578-4585-827a-eaaf17cb7f8e`. Its focused retry passed in
  `a8c7385e-0e27-495a-b97b-a71f36845515`.
- Earlier runs caught a missing test selector and a lost microphone completion. The host restart cleared the original
  local test archives. I reran the affected cases, including the focused no-audio test in
  `4efd9baf-2f54-466f-a056-a0f004fa84ea`. The light and dark microphone screenshots were updated via
  `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` (recorded run
  `f3f0a1eb-30bf-4826-a54f-0fb2d20e1dab`) and inspected before the restart. The later changes leave those scenes
  unchanged. A temporary rendering check at the 320-pixel minimum showed the full question instruction in
  `79b054e2-ca2c-4d22-9902-892b69b5526e` (`test(/measure_question_advice_at_minimum_width/)`). The open picker itself
  needs macOS, so Linux tests cover the persistent error but cannot verify the native picker stays open.
- `cargo fmt --check`, Markdown formatting, diff whitespace, TODO, changelog, instruction and test delay checks passed.
  `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` stopped on an existing large enum in the protocol
  crate. Without denying warnings it passed with warnings only in unchanged files. `python3 -B scripts/spec-for check`
  reported 364 warnings and one unrelated error. The terminal input and scroll plan cites an undefined reading-place
  rule (`R-SA04J`) on the base too. I left that plan and the protocol untouched because neither belongs to this change.

## Review gate

Opus high reviewed the three drafts. I addressed focus and repeated clicks, the tight layout beside questions, recording
callbacks and tests for when notices disappear. The two-part spec review caught the file-drop case and the need to
specify where Enter sends while a permission request waits. I fixed both and clarified the difference between starting
and stopping dictation and between copying and clearing the draft. Independent follow-up review checked the changes.
Gemini 4 Neon reviewed the wording and I applied all three suggestions.

### Landing

When a question is open, the question can own Enter and Down. Advice after a withheld send now accounts for that and for
a pending permission request. Pressing Dismiss on one voice message and releasing over its replacement leaves the
replacement open. I also linked both regression tests from the voice rules.

I ran a full independent spec review in two parts. Independent reviewers checked the later fixes against the affected
rules. The wording review helped clarify the advice after a withheld send.

This round covers launch and Trash errors, Settings and ntfy, dictation, approval dialogs and startup. I checked the
combined changes against each other and intervening changes on main with an independent reader. The launcher and SSH
changes on main preserve the same failure and retry boundaries. The plans share Settings, the session pane, screenshot
references and the effort index. I kept the entries from each plan and checked the result together. Two fixes to the
spec checker let reports quote a question from a plan whose rule is still in draft. The checker still checks goals and
decisions immediately.

`python3 -B scripts/spec-for check` passed on the rebased stack. The draft terminal rule no longer caused an error. On
the combined tree I checked Rust formatting, test delays and spec warnings. I reused the preceding instruction,
changelog and TODO checks because the later edits only changed Trash diagnostics, their tests and a test reference. I
skipped a full workspace run and on-demand CI because the changes since delivery are covered by the targeted checks
below and the executor checks above.

The SSH test worker was unreachable. On x86-64 Ubuntu 24.04 boats I used the test recorder with
`cargo nextest run --locked -p <crate> --lib -E 'test(/<selection>/)'` with four slots and no retries. These combined
checks passed without runtime skips.

- `farhelm-supervisor` at 2986c70c, `^launch::|spare_take|checkout|trash`, 259 passed
  (5659f5b9-e615-46ba-8b44-953958dba06d). I reused the unchanged launch coverage and checked the later checkout changes
  at e85015f7 with `spare_take|checkout_trash|trash_remover|fast_forward|ready_checkout`, 68 passed
  (62ad9af7-b741-4aa7-b563-4182c2a998d9). For the last recovery change I ran `trash_remover|checkout_trash` at f5c1e6cc,
  44 passed (4ce5d0e8-6343-49e7-b27d-4aeeb42d9300). I repeated that selection at 4ac9bdc6 after separating relative
  names from older errors, 44 passed (9c58e137-c9c8-4aef-b54b-2f666941850e).
- `farhelm-helm` at 2c81bccf, `ntfy|config_bundle`, 114 passed (b035d068-1611-4312-b6ed-bc0d4eb38b29). No later edit
  changed how the helm checks or saves those settings.
- `farhelm-gui` at e85015f7, `voice|dictat|ntfy|approvals::|operations::|a_keyless_sends_answer`, 449 passed
  (1945f83a-7858-4d35-a368-8680b5f904c7). Later GUI edits only changed Trash notices. I ran `rail_notices::|trash::` at
  4ac9bdc6, 119 passed (de6ca710-4e8e-4a62-b622-1ae05dd47d86).
- After the final wording correction I reran `startup_identity_failure` in `farhelm-supervisor`
  (82c78485-f0a4-4501-bf82-4c30cdddbd9d) and `old_cleanup_reasons` in `farhelm-gui`
  (14af8828-efe3-403b-8baf-a0bce0947914) at 43833b6d. Only line wrapping in those assertions changed afterwards.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed at 38369135 (328da727-dc1f-437e-8dc3-bc7e76d15b30). The last
  changes handle older saved errors and folder verification failures. The notice scene uses a plain permission error,
  which still renders unchanged.
