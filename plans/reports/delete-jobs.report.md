### What this was about

A server or other background job can outlive the agent that started it. Deleting the session can stop the job even when
the session says it has exited. With no terminal tabs open, Delete in the session list can do this immediately.

### Things you should know

The help for Stop, Delete and Replace now warns that these actions can stop background jobs. This covers marked
sessions, Stop and suspend, and the launch button in Replace with. The existing questions for an exited session also
mention the risk, including the question opened by the Delete shortcut. This is a general warning. Farhelm does not
check which jobs are alive or promise to stop every job. No new question was added. Delete in the session list still
runs immediately for an ordinary exited session without tabs. Cleanup is unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#6896](https://github.com/scode/farhelm/pull/6896/changes) warns about jobs that can stop after the agent exits.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui` with four slots and no retries selected the session list,
  session pane and Replace with tests. Run 19ae057c-e3eb-4037-89c3-495b4679fcb2 had three stale Replace expectations
  among 1,391 tests. The corrected assertions passed in 72736baa-261d-48bf-a9fd-6614b6dac526 and
  88509c85-3c7b-4e51-b00a-2a9470fc1942. All 1,391 passed in 2da31e63-4fb6-47eb-9ead-57a511d77b4d, including a check that
  the exited row warns before the click and still sends Delete without asking. The final wording passed all 1,391 again
  (4e192244-a567-4f5b-a620-962a0df41cd0). Four interrupted attempts returned no results or recorder IDs.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` produced 822 images in 1744931d-c53f-40ea-9e12-5159a196b218.
  I inspected and refreshed four Stop confirmations in light and dark themes. The same command without `--update`
  matched the references on the final revision (c8a4096e-fe1d-4338-8af1-3802ffbb2029).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed at 9a9731a1. Reused because only text, its
  assertions, screenshot references and the archive link changed afterwards. Rust formatting, Markdown formatting on the
  edited entries and documents, whitespace, instruction, spec structure, test delay and changelog checks passed with
  existing warnings. Process cleanup tests were skipped because no cleanup code changed.

### Review gate

Opus High identified gaps in the existing questions and Stop and suspend help and stale test expectations. The draft
addresses them. Gemini 4 Neon High suggested clarifying which action can stop jobs and removing repeated labels in help.
All five edits are in the draft. Spec review deferred to landing (#6855).
