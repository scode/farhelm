### What this was about

A refused checkout save erased the folder or post-clone command, so a typo could cost a whole script. Settings, Host
settings and the launcher now keep the text and the reason. Editing resumes after a successful reload. If that read
fails, Retry only reads the setting.

### Things you should know

If someone else saved a different value, you can compare it with your draft. Keep my edit lets you save over that value.
It writes nothing by itself. Discard takes the saved value. A further change prompts another comparison. Use default
still clears a host override explicitly. The launcher previews the saved folder while you correct the default, including
on a host with its own folder.

If a reload matches what you typed, there is nothing left to save. Settings still shows a failure you missed before
closing, even if another field failed in the meantime.

### Open questions and possible follow-ups

None.

### PRs

- [#7067](https://github.com/scode/farhelm/pull/7067/changes) keeps refused checkout edits available for correction.

### Checks run, reused and skipped

- On Linux, ran `cargo nextest run --locked -p farhelm-gui --lib` filtered to Settings, Host settings, checkout behavior
  and draft handling. Five tests initially failed on unavailable buttons, a missing close explanation and a clipped test
  control. The focused rerun left one launcher failure. Presenting each frame before the simulated press fixed that
  test. The isolated case passed, then all 788 selected tests passed. After review fixes the expanded runs passed all
  790 and then 791 tests. The final wording rerun passed all 791 at `604f6245` (`ea0ccc29-045f-4337-a241-8405e93b0d3e`).
  The two failed runs were `a3542c32-4e10-4497-a49d-403131ba791b` and `4e75930b-b95c-4e7a-9aea-eb3ef8f82bf8`.
- Ran the spec, agent instruction, changelog, Rust and Markdown formatting and test delay checks. All passed. The spec
  checker reported existing warnings outside the changed rules.
- Reused no test results from other changes. Skipped unrelated suites and screenshot updates because the change concerns
  checkout save interactions and no reference scene depicts the new comparison.

### Review gate

Opus caught problems with failure messages, button availability and test coverage. The whole-plan spec review found a
possible silent change to a folder with a trailing space and a close that could hide a refusal. The first follow-up
found the two-field case. Fixed those issues and verified the final changes by independent delta review. The wording
review clarified the preview, both host default labels and the Keep my edit tooltip. I checked those text-only changes
locally against the reviewed rules.
