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
