### What this was about

The launcher closes when the host accepts a session. If the agent then failed to start, the first message could vanish
with the launcher. The decision was to let users copy it even without an editor or a conversation to resume.

### Things you should know

Copy first message works on the failed session, even if its host has since gone offline. The desktop keeps the original
text until you quit or the desktop session resets. It never sends that copy automatically.

An integrated agent can report a read, a definite loss or an uncertain handoff. Farhelm releases the copy on a confirmed
read. If a new environment starts but Farhelm can't identify its session, the launcher keeps the draft and warns you to
check the session list before launching again.

### Open questions and possible follow-ups

For terminal agents, even a launch error can come from a program that ran. I kept delivery uncertain because the host
doesn't say whether the agent read its arguments. After an exit without a captured conversation, Farhelm says the first
message may have reached the agent and asks you to check before sending it again. A normal exit with a resumable
conversation hides that warning. Otherwise you can see it even after a successful session. I kept Copy available there
because the same exit can follow a failed start. More precision would need new host evidence outside this plan.

### PRs

- [#6968](https://github.com/scode/farhelm/pull/6968/changes) keeps the first message available after a failed start.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -E 'test(/first_message|launch_tests::|card_tests::|drafts::/)'`
  passed 118 tests on 1603fac2 (ff7d7e6a-65a8-4632-aac7-5bc5a5753710).
- After review,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/launcher::|direct_agent::|session_pane::|drafts::|templates::|notices::/)'`
  passed 3,077 tests on the tree in 4a56171a (07a4e981-4c81-4398-914d-ce81569d267e). Both runs used four slots and no
  retries. They used simulated hosts, so they cover desktop recovery and absence of replay without a live agent.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` failed on an unnecessary clone in an existing test
  for agent action notes. The same line is on main. I left it alone because it exercises unrelated commands. Adding
  `-W clippy::cloned-ref-to-slice-refs` gave the same error. With `--force-warn` for that lint the check finished with
  only that warning.
- After the wording changes,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/first_message|environment_launch_tests::|main_view_tests::|card_tests::|ended_draft/)'`
  passed 101 tests on 0f3ede10 (c5886794-bf07-4cb1-a861-5ef75a0b86e1), also with four slots and no retries.
- Formatting, changelog, instruction, test delay and spec checks passed with 384 existing spec warnings. I reused the
  broader suite from 4a56171a for unchanged behavior. Only the archive link, wording, tooltip selection and a text
  assertion changed. No existing screenshot scene submits a first message and then fails to start, so I skipped
  screenshot tests.

### Review gate

Opus High found warnings after normal exits and during a restart, and gaps when a host went offline or the new
environment's session couldn't be read. I corrected these locally and added regression tests. Gemini 4 Neon High
suggested clearer recovery instructions and tooltips. I applied all four suggestions. Spec review deferred to landing
(#6855).
