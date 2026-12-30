### What this was about

System Default didn't tell you which microphone your Mac was using. You could also reach the ten-minute dictation limit
in mid-sentence with no warning. Settings and the microphone menu now show the current default when known. The timer
turns amber at 9:00 and shows the limit. Settings explains it before you start.

### Things you should know

The recording button shows the expected microphone while macOS asks for permission, then names the microphone that
actually opened. The name comes first so it remains visible on a narrow button. Hover help and the accessible name give
the full label. If the name can't be read, the label returns to System Default. You can still pin the same device
separately.

The timer stays silent for screen readers and the warning leaves Cancel and Send in place. When a permission request and
a save warning leave too little room, the amber timer shows elapsed time alone. Hover help and its accessible name
include the limit. At ten minutes Farhelm still stops and keeps the recording locally for Send or Discard.

### Open questions and possible follow-ups

Both reports and their task are resolved. The microphone menu and Settings share the same naming rules, and both
recording surfaces share a timer. I recommend stopping there. The remaining dictation report asks how to warn when a
model can't use audio. That depends on what Farhelm can reliably know about a model, outside this change. If pursued,
first check that one question before planning the warning.

### PRs

- [#7398](https://github.com/scode/farhelm/pull/7398/changes) names the default microphone in Settings, the menu and the
  recording button.
- [#7399](https://github.com/scode/farhelm/pull/7399/changes) warns in the final minute and explains the limit in
  Settings.

### Checks run, reused and skipped

- The first run used the same nextest selection below and passed 302 of 303 tests
  (`6290ecd6-302d-4214-bf04-9c3a278c7b9b`). The new chip test expected a complete text fragment despite truncation.
  After checking the visible prefix and ellipsis separately from the full tooltip, the isolated test passed with
  `-p farhelm-gui -E 'test(voice_pill_names_the_bound_default)'` (`94cde66e-d080-4a37-9627-6cee71bdc82f`). The combined
  run passed all 306 selected tests, including the narrow composer and stationary buttons
  (`6a0e594a-b36c-48f9-9dea-1bdd695d899c`). The recorder ran
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -E 'test(voice) | test(recording) | test(microphone) | test(ask_details_shrink_before_wrapped_buttons_) | test(dictation)'`.
  Reused that result from `ecdea083` because only the screenshot example, its references and spec summaries changed
  afterward.
- The recorder ran `python3 scripts/check-gui-goldens.py --update` for both drafts. All 892 pictures matched for the
  first (`2fb0e6a6-55a6-4daf-887d-c6f2cb25c13a`). I inspected and published 14 changed pictures for the second
  (`1e735c48-b623-4c0e-b741-d91a29a261d1`) and verified every reference against the captures.
- Formatting, changelog, task index, test delay, instruction and spec checks passed. Strict Clippy stopped on an
  unchanged protocol enum. The desktop and GUI all-targets run passed with dependencies excluded and two existing
  categories allowed (`large_enum_variant` and `cloned_ref_to_slice_refs`).
- The workers ran Linux. The macOS-only device code had source review only. I skipped native compilation and real
  microphone checks because no Mac was available to this slot. The hosted uninstall job would build the desktop library
  but mostly exercises unrelated installation and removal.

### Review gate

Both drafts passed code review after the requested screenshot update. Whole-stack specification review found two
summaries that needed to spell out the unknown-name fallback and compact warning. I corrected them locally and verified
them against the reviewed rules and code. The wording review was clean.

### Landing

Main added Copy beside approval requests. The delivered screenshots had the new microphone and timer layout but lacked
Copy. I refreshed four references after inspecting the combined layout in both sizes and themes. The Settings changes
preserve search and focus on the microphone controls. The template changes use separate controls.

The two-part independent review caught a stationary pointer over the compact timer. The limit hint now appears when the
last minute starts even if the pointer hasn't moved. I added a regression test and had the change independently checked.

I reused the desktop coverage of the 306-test selection at `ecdea083` (6a0e594a-b36c-48f9-9dea-1bdd695d899c). The
microphone selection and capture code hasn't changed since that run. The new timer check runs in the GUI suite. Native
Mac behavior still has only source review.

I checked templates, Settings and dictation against one another and intervening changes on main. A separate review
reached the same conclusions. All three stacks had full independent spec reviews followed by reviews of the landing
fixes. I kept the other plans' changes in the task list, effort index and spec history.

The SSH worker was unreachable. The recorder ran these checks on x86-64 Ubuntu boats with no runtime skips.

- `cargo nextest run --locked -p farhelm-gui --lib` passed 8,022 tests on 4ad530ed
  (2645a623-9754-46eb-84de-fc97d0da1b72). Nextest skipped 28. I reused that run outside the Settings and voice changes.
  Adding `-E 'test(settings::) | test(voice::) | test(voice_final_minute_fits_above_the_draft)'` passed 878 tests twice
  (974688bb-5c79-4308-a485-685b526b653d and 351f430d-4ff8-42b2-a5bd-1c44177aa634) and 879 with the extra Delete case on
  ececf3c4 (53727183-24d3-44c3-bba0-314bd02b9317).
- `python3 scripts/check-gui-goldens.py --update` produced the same four altered approval scenes on both runs
  (4dadbe2e-fa36-4f03-9e18-db5ce046eed7 and 3fb7bb16-287d-4d8f-b84a-8d0930c327f2). I inspected them, published the
  second set and ran the full comparison without `--update`. All 892 matched on ececf3c4
  (bab78dc4-137e-4090-a752-a9190d33fb72).

Rust and Markdown formatting, test delay rationales, changelog, task assignments and instruction links passed with two
unrelated missing heading warnings in earlier plans. `python3 -B scripts/spec-for check` passed on the rebased stack. I
skipped workspace-wide tests and manual CI because the selected checks cover the interactions and fixes. The earlier
strict Clippy failures were in unchanged code.
