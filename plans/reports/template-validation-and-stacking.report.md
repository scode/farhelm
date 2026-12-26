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
