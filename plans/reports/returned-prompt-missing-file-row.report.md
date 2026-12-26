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

### Landing

#### What else landed

Four plans landed together in this round, this one second. The others are:

- `slash-menu-keeps-the-pick` (#6812 and #6821)
- `recent-agent-views` (#6818)
- `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).
- `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).

The plan on the slash menu, in this round, and the plan on file transfers both add things around the message box: a
label for a picked command, a copy of hidden characters, and buttons on the upload messages. The note, its reminder and
an open form still find their room beside them, except in the case under Leftovers.

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs. One more read the four
plans against each other and against what main gained. They found no confirmed bug and nothing that needs a decision
from you.

The landing changed no code of this plan. One rule and three comments still said that the note itself says how many
files to attach again. They now say that the reminder below it does (#6823). These are changes to one rule and to
comments only. I checked them against the code myself, and nobody else reviewed them.

#### What changed in the report

- "Buttons and validation stay in view" has an exception, described under Leftovers.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

Found by the landing:

- In a very small pane, the button that takes a form to its next question can be pushed out of view. One reviewer
  suspected this and I confirmed it with a trial test. The trial had all of these at once: a pane of 320 by 420 pixels,
  the largest text size, a returned message with a missing file, a kept recording, the settings stacked on top of each
  other, a failed upload, and a form on its second question, which asks for typed text and showed an error. On the
  form's first question the button stayed in view. I didn't try fewer of these together. The tests of this plan cover
  the same case without the failed upload, and there the button stays in view. Dismissing the upload's error should
  bring the button back, and so should a larger pane or smaller text. I didn't try those. I left it because someone has
  to choose which of the warnings gives way. I didn't check whether main had the problem before this plan. Nothing
  tracks it.
- The reminder says how many files to attach again, but not which ones. The reviewer who read the plans together noted
  that this remains. I left it because it is outside this plan and a finding about it already waits for triage
  (`returned-prompt-loses-its-files`).

From the report:

- The number of free attachment slots in a refusal can be out of date once you remove files. The executor left this to
  the finding about it that waits for triage.
- With two viewers of one conversation, after a Restart, a note can replace an earlier note and its count. You asked to
  leave this alone.
- Nobody listened to the reminder with a screen reader. The tests check only the text it gets. The executor left speech
  unchecked because the reminder uses the screen reader support the app already had.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit c9127fb9. Merging gives
the commits new ids. Commit 348c726b is the version the reviewers read. After it, the landing changed only comments in
the code, rules, two draft release notes and four findings that wait for triage, so the runs on it still count.

On the test worker (Linux on arm64):

- On c9127fb9: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6538 passed, 19 are
  ignored by design (run c212ddd0-7033-4ed3-8c91-90d471f14749).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  348c726b, with 6538 tests (run 79570152-6ea2-4c8c-ba29-89754b32a3d8).
- On 348c726b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  c15018fc-2fe2-456e-bd3e-8de53cfc2d5f). Every step of the second passed (run d2b84c06-57bf-4688-a68a-1a2c2488f158).

On two rented cloud machines (Linux on x86_64):

- On 348c726b: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  894fcd4f-7210-487f-b6ca-f9c36026ff6a).
- On 348c726b: the unit tests of the areas the plans touch, `cargo nextest run --locked -p farhelm-gui --lib` with a
  filter; 3992 passed (run d049cd36-dc37-4e25-a86d-f40da8da172e).
- On c9127fb9 with a temporary change to one test, which does not land: the trial behind a leftover of
  `returned-prompt-missing-file-row`, a form in a very small pane beside a failed upload. It failed on the button that
  is out of view (run bad3283a-ec5b-42f0-9ae7-c323d39130e4). Three earlier attempts never got that far, because the
  trial itself was wrong (runs 3fb06a04-8ea1-45aa-89f7-2d7ffb2c74da, 4367a583-1e4d-4d13-ab96-c89942e595cd and
  dc331fe6-8104-4c41-889e-51af86b23cd3).

On the development machine, on c9127fb9, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 8 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
4aaceb34-e39d-4dd8-9da9-4e9d7e2ae3c7), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The
archive of triage decisions is left out of the formatting check, because it already fails that check on main.

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from the last round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts because main changed only
  plan files after that commit, and outside the app the four plans change only one comment in the code.

Skipped:

- A Mac, a real agent and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
