# Show agents each session's saved launch settings

## What this was about

Ask an agent to replace several Codex sessions with Claude Code on low effort while keeping their permissions. The
session list used to give it only an agent label, and even that said `custom` for OpenCode, Bash, Zsh and Cursor. Those
four now have their own labels. With `farhelm agent sessions --json` the agent can also read the saved launch and see
which permissions to pass for each replacement.

## Things you should know

The new `launch` object shows what Clone and Replace without launch flags copy. A stale row shows the last known
settings. Changes inside a session don't show up here. For example, plain Restart of Codex (Farhelm) keeps the last
confirmed model and effort choices even when they differ from what's listed.

As agreed, agents on attached hosts can read the model, effort and custom agent ID as typed. Agents in a session's own
sandbox or container still see only sessions there. Treat the text as untrusted. A custom agent's ID stays separate even
if it matches a built-in name. A wrapper shows only as `wrapper: true` and custom permission flags as
`permissions: custom`. The listing omits commands, wrapper text and the flags themselves.

A replacement with launch flags starts from a new description. The manual tells agents to repeat the settings the user
wants to keep, ask for the wrapper prefix and use a template for the **new** agent to keep custom flags. Changing the
agent after applying a template drops those flags.

If the user didn't specify permissions for a new agent, pass the old session's listed mode if supported. Ask which mode
or template to use if the mode is unsupported, is `custom`, or is missing. A new shell takes no permissions.

- No `launch` tells you nothing about the old settings. Commands, legacy sessions and conflicting records omit it. Older
  components can also drop it.
- A `launch` for an agent with no `permissions` means the saved mode is missing or unsupported. Farhelm treats the old
  launch as YOLO for safety. That doesn't authorize choosing YOLO for its replacement. Ask in both cases above because
  omitting the flag could silently select a different default.

The JSON schema stays at version 8 as agreed. The table gets the corrected labels and no new columns.

## Open questions and possible follow-ups

None.

## PRs

- [#7570](https://github.com/scode/farhelm/pull/7570/changes) identifies sessions by their recorded agent or shell.
- [#7571](https://github.com/scode/farhelm/pull/7571/changes) shows saved launch settings and explains how to keep them.

## Checks run, reused and skipped

On Ubuntu 24.04 x86-64, the recorder ran `cargo nextest run --locked` with four slots. The first PR passed 226 helm
agent request tests (run `1c01c333`). On the combined stack at `14c33a44` the same selection passed 231 tests
(`ee91adf4`), including disputed records, hidden arguments and sandbox visibility. The protocol, CLI, spawn, rendering
and replacement selection passed 625 (`bfc40c06`). All 45 end-to-end tests selected for the agent relay, launches and
real session listing passed (`3c07b13e`). I reused those results for everything outside the manual because the later
edits there were comments and spec wording only.

Three builds stopped on signal 15 before testing (`868a8f42`, `6c258ebc`, `6497c788`). The cause is unknown. The
combined runs passed with incremental compilation off and three build jobs. One manual rerun selected a nonexistent
library target (`737c5164`). With the corrected binary and CLI selection, 75 passed after the spec review (`548f2b67`)
and 75 passed again on `e80eb8c2` after wording review (`3a1ae6d7`). No runtime skips appeared in the selected tests.

Formatting, whitespace, changelog, TODO, instruction, test delay and spec checks passed. The spec checker reported 378
warnings and the instruction checker two stale references in the Replace plan. The warnings concern existing rules
outside this change, and code PRs cannot edit the earlier plan. I skipped CI and the broader workspace and GUI suites
because the focused runs covered the changed CLI and relay paths and no GUI behavior changed.

## Review gate

Opus at high effort reviewed each PR. I applied the review fixes, including the warning that passing a literal `default`
as a model or effort flag resets the choice. The second code review clipped long rule index lines. The separate
four-part spec review covered the full indexes and stack at `14c33a44`. I corrected the guidance on confirmed choices
and custom flags, aligned the summaries on disputes and permissions, and verified the edits locally. Gemini 4 Neon at
high effort reviewed the CLI wording. I applied both suggestions on chat names and wrapper wording.
