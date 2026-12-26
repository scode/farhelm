## What this was about

When Antigravity (Farhelm) returned a prompt, a long quote could push the reminder to attach files again past the two
visible lines. The note also suggested pressing Up while an open question form used that key itself. The maintainer
asked to fix both together and check the note after Restart.

## Things you should know

Every reminder to re-attach missing files now has its own line below the note. It can wrap and has its own screen reader
label. It stays below an open question form. The Up hint disappears while the form replaces the editor and returns with
the editor for prompts that have text. File-only prompts never offer Up. A closed agent shows the file count without
suggesting either action.

The earlier change to keep typed messages removed the old lost-prompt warning. I checked the surviving notes. None says
the agent is still closed after Restart, so there was no tense change to make.

At the largest text size, buttons could run past the bottom of a short form with a kept recording and stacked settings.
I tightened spacing and shortened the warning about entering secrets and the attachment limit message. The settings keep
their normal text size. The form body scrolls while buttons and validation stay in view.

## Open questions and possible follow-ups

The free slot count in a refusal describes the moment you tried to attach too many files. It can go stale as you remove
files. I left that pre-existing behavior to the separate attachment-limit feedback because changing when the message
updates goes beyond fitting it in the pane.

The maintainer asked to leave the rare case involving two viewers alone. After Restart, if you take a queued prompt back
while writing something else, its note can replace the previous note and its count of lost prompts.

## PRs

- [#6823](https://github.com/scode/farhelm/pull/6823/changes) keeps file reminders visible and hides the Up hint during
  questions.

## Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'` through the recorder passed
  all 1,044 selected tests (6ffd3380-1203-4816-b7c9-11210c3a4230). The corrected real-font tests include a 320 by 420
  pane, maximum text size, recording, stacked settings and a validation error. They check the accessible label too.
- Earlier runs caught an overlap and a missing button in the returned prompt and form tests
  (7a859659-ede4-4649-9238-d4bb0d89854d), a stale inline count assertion in the same module selection
  (bf96a389-eb4d-49c3-8060-c72e6c94eb2d) and buttons outside the form with `-E 'test(a_form_hides_only)'`
  (c94e15eb-dd1c-4e0a-a8f1-1b0372b600a7 and 481c147c-0551-440b-885c-01f42e833cea). The focused form retry passed
  (72592b24-f823-437b-98a5-de5d93e0c34c) before the final module run.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` rendered all 820 pictures
  (8d1f873c-04e7-4433-b9bf-755ecff3ce6b). I inspected and published the changed references. These checks and
  `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed on 5f9ca132. Only the reference hashes
  changed afterwards.
- Formatting, changelog format, test sleep checks and `python3 -B scripts/spec-for check` passed (383 warnings, zero
  errors). Reused `python3 -B scripts/check-gui-lints.py` on 31eb5523 because the demo registrations and allowances were
  unchanged.
- Skipped the full workspace suite and CI because the change is confined to the prompt view. The fixtures supply the
  host events without spending live agent turns. I used the accessibility tree to check the label directly because the
  change uses the existing screen reader support. Speech output remains unverified.

## Review gate

Opus High found the short-form layout risk and wording and documentation issues. I fixed them and added coverage. The
spec review found that a form could shrink stacked settings and that the summary overstated when Up was hidden. I
corrected both. The combined PR and stack review was verified via a clean delta review at bfaefb28. The scope review
found no unnecessary mechanism. Gemini 4 Neon High via Antigravity found no wording issues.
