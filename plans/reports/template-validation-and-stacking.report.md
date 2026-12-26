## What this was about

You could save a launch template and only find out when you used it that its folder was relative, its model ID contained
spaces, or its agent couldn't use a setting. And stacking templates could hide a YOLO warning. For example, a resume
command marked “not YOLO” could overwrite the answer for a start command that still bypassed safety checks.

The Templates editor, Save as template and agent writes now share the same checks. Farhelm trims outer whitespace from
model IDs and rejects blank IDs, internal whitespace and current built-in models offered only by other agents. A folder
must be an absolute path, `~` or a path under `~/`. A template can still leave the agent type open or name a well-formed
model outside the catalog.

## Things you should know

- If a template names an agent, its model, effort, approval mode and initial prompt must be settings that agent
  supports. An agent gets the bad fields and remedies together before you see an approval request. On edit, omission
  keeps a setting. Passing `default` explicitly resets a supported setting. To remove one, use `--clear-model`,
  `--clear-effort`, `--clear-permissions` (also clears custom flags) or `--clear-prompt`.
- Existing templates stay listed. You can export, import, repair or delete them and undo a deletion. Farhelm doesn't
  rewrite stored values.
- A YOLO answer covers both start and resume. When a command remains, a later “not YOLO” cannot erase its warning or
  answer for an unanswered command. A retained nonblank resume command counts even when hidden. Adding an unanswered
  command to a “not YOLO” stack makes the answer unknown. An existing YOLO warning survives that addition. Clearing just
  the resume command leaves the answer alone.
- As agreed in planning, agents following older instructions may see refusals. A template write that supplies a start
  command or nonblank resume command needs `--yolo` or `--no-yolo`, even on create or when repeating the same command.
  If a launch still needs an answer, the app asks and the CLI refuses. An explicit launch flag overrides the combined
  answer for both lines. Use `--no-yolo` only if neither bypasses safety checks.
- The new edit flags change the wire protocol from 119 to 120 on this stack. The number may move at landing if another
  protocol change lands first.

## Open questions and possible follow-ups

- A template saved without a launch kind and containing only an agent type can still become a command template through
  `--command`. That predates this change. Restricting that conversion would change which edits are allowed and needs a
  separate decision.
- At the next docs refresh, qualify “later wins” in the launch templates and keyboard shortcuts guides with the YOLO
  exception above. Code plans leave those pages to the docs flow.

## PRs

- [#6801](https://github.com/scode/farhelm/pull/6801/changes) checks desktop saves and keeps older templates usable for
  repair.
- [#6807](https://github.com/scode/farhelm/pull/6807/changes) checks agent writes before approval and adds the four
  clear flags.
- [#6810](https://github.com/scode/farhelm/pull/6810/changes) preserves YOLO answers across stacked templates and
  requires an answer for new resume commands.

## Checks run, reused and skipped

- Ran recorded `cargo nextest run` selections on Linux for all Rust tests below. All 190 backend, CLI and protocol tests
  selected for templates, launches, YOLO, help and the agent manual passed on the final tree
  (8c7f1a15-4403-499a-a71e-95edd998dfb1).
- Reused the protocol pin, request digest and prompt input tests from ee4c199d (2edcb639-767e-49b0-a729-f8a365304463)
  and the older-template export and import test from adce7f43 (5d39acab-a05b-42f2-90a9-95c897751d0c). Later edits
  preserved the wire shape, input handling and stored format.
- Ran full `check-gui-goldens.py --update` passes on 56ea5195 and 6a9902fc (e43e7af9-ed36-42b4-a5c4-140400143043 and
  06a4b656-1c38-4f02-8d1a-ab895fada7dd). Inspected all 8 editor and 24 help image changes in both themes before
  publishing.
- An earlier editor test expected a relative folder to save (1a7ee9c0-0cf5-4dcc-a1ae-b41c03063a7a). Updated its valid
  example and asserted the refusal separately. The focused rerun passed (e1bc130e-8094-4bcc-9e16-860ea288c70c). An
  interrupted combined build (ec778e6c-d6be-4355-81eb-158a86e7fecc), two interrupted store attempts, a lint interruption
  and a rejected runner option provided no pass evidence. Those last four attempts returned no recorder ID.
- Ran Rust formatting, test delay, spec, instruction link, fragment and changed Markdown checks. They passed with
  existing spec and link warnings. Repository-wide dprint flagged seven unrelated files. Reused
  `cargo clippy --all-targets -- -D warnings` for the five affected crates from e15a104f because subsequent changes only
  adjusted text, assertions and screenshot references. Skipped the full workspace and end-to-end suites because the
  targeted checks cover the affected save paths, stacking, storage and rendering.
- All 596 desktop and protocol template tests selected with
  `cargo nextest run -p farhelm-gui -p farhelm-proto -E "test(/template/)"` passed
  (8a7608f7-f807-45c2-9c89-3c181a8e297b). The final `check-gui-goldens.py --scene "*template*"` comparison for template
  scenes passed (00e50066-ba4e-4723-b1f8-cc3cb4c4bace). Both runs and the final backend run used 86c9cd59, identical in
  content to 9e1f7533.

## Review outcome

Opus reviewed each PR at high effort. The fixes included showing actionable model errors first, explaining how to clear
stale settings and testing blank resume commands. The first and third PRs had independent follow-up spec reviews for the
updated panel behavior and quick launch rules. The second had local corrections to the spec wording. The whole-stack
spec review at 5a7a0e11 was followed by locally verified corrections to enforcement references and help text. No new
rules or paths required another review. The final Antigravity wording review found ten issues. All ten were addressed,
including the distinction between an empty folder path and an empty folder, and when the YOLO answer covers both
commands.

### Landing

#### What else landed

Five plans landed together in this round, this one fourth. The others are:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808)
- `config-transfer-follow-ups` (#6780, #6793 and #6804)
- `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806)
- `atomic-template-rename` (#6805 and #6809)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the move of many review findings into the user
  experience effort (#6796), and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

The container plan of this round can leave a template without a host. The new checks look at agent settings and folders,
not at the host, so you can still edit, rename and repair such a template. The rename plan of this round changes the
same editor. A rename there goes through the same checks as a save.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the five plans against each other and against what main gained. They found no bug and nothing that
needs a decision from you.

The landing changed no code of this plan. It did four small things:

- The list of modules that must follow the promises to running sessions now includes the code that combines templates
  and checks saves, so that a later change there gets checked against those promises (#6810).
- A list that maps old browser tests to today's tests still had the old name of one this plan renamed (#6801).
- One review finding that this plan narrows had moved into the user experience effort, and is edited there (#6807). In
  TODO.md only this plan's own entries are gone.
- The description of the protocol keeps main's newer wording for version 119 and adds this plan's sentence for 120
  (#6807).

Three fresh reviewers then checked the fixes of all five plans together. Two found nothing to fix. The third found one
sentence of a rule that no longer matched its details, in the file transfer plan. It was corrected after that, and
nobody reviewed that last correction.

#### What changed in the report

- The protocol number stayed at 120. The report said it might move.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- A template that holds nothing but an agent type can still be turned into a command template by an agent with
  `--command`. It was so before. The written rules say that an agent's edit can't switch a template between an agent and
  a command, so this may be a gap in that rule. It was left because an agent type alone can also belong to a command
  template, and which is meant needs your decision. Nothing tracks it.
- The docs pages on launch templates and keyboard shortcuts say that the later template always wins. The YOLO answer is
  now an exception. The executor left the pages alone because only a docs refresh may edit them. The next refresh works
  from the release notes, which have it.

The landing leaves nothing else.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit 894dab9f. Merging gives
the commits new ids. Some of the large runs are from commits a little before it:

- ce57921b is the version the reviewers read. After it, the landing changed when **Export configuration…** clears an
  earlier result, with a new test, restored one comment in the code, and changed rules, a review finding and a list of
  tests.
- bad55d0a has all of that. After it, only the summary of the rule on downloads changed.

On the test worker (Linux on arm64):

- On bad55d0a: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6472 passed, 19 are
  ignored by design (run 332b00fd-6b63-436e-9c5e-344cc0eb43d5).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  ce57921b, with 6471 tests (run 49d8d118-7256-4700-9673-928c25fe63b6).
- On ce57921b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  239b24f9-71aa-4659-92ac-4122a92894c6). Every step of the second passed (run 7fc93a52-f223-4764-9d0a-ada3dc614548).
  Neither exports a configuration, so the later change doesn't affect them.

On two rented cloud machines (Linux on x86_64):

- On 894dab9f: all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7928 passed,
  180 are ignored by design (run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that passed checked nothing,
  because it needs zsh and the machine had none. Two earlier attempts ended before any test started. One ran out of
  memory while compiling, and the other had a wrong option.
- On 894dab9f: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  a5fb3598-3590-4fa1-bce2-5a0c350b9dc8). They had also matched on ce57921b (run 5657fe06-489f-4cfd-8f4b-bbd7b169edc8).
- The tests of the export and import page, `cargo nextest run --locked -p farhelm-gui --lib` with a filter, while the
  landing fixed it: 67 passed with the fix (run 7f73a549-6a65-44d0-882b-0164fe7870fd), and the new test failed without
  it, as it should (runs 2996207b-afba-4dd7-901a-1b74d0d46cc1 and e174b114-296b-4b8f-94e6-a372500ce768). In an earlier
  run with the fix, the new test failed because the test itself scrolled too far (run
  c2e28f8d-976e-435e-9d7b-d653741e9993).

On the development machine:

- On 894dab9f, `python3 -B scripts/spec-for check` passed (0 errors).
- On bad55d0a, these passed: `python3 -B scripts/spec-for check` at each of the round's 16 commits,
  `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
  f7ffd507-dc0b-4bcc-86cb-8d4c902fc162), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
  formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Skipped:

- A Mac, a real network drive and a real remote container host. The tests use stand-ins for all of them.
- The project's own on-demand CI. Landing does not require it.
