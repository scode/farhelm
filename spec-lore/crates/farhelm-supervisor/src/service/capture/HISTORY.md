# History: crates/farhelm-supervisor/src/service/capture

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol changes

- undated (R-1Q22S): protocol changelog for the report discriminator and the kind vocabularies: protocol 28 introduced
  the required closed-enum report discriminator that the doorway gates on; protocol 29 added Grok to that closed enum
  together with its agent-kind and launch-harness variants; protocol 65 added Muse's agent kind and report discriminator
  (its launch harness already existed); protocol 80 added Antigravity to all three vocabularies; source: I0443.5

## Attribution

- 2026-12-24 (R-ARERC, R-T2GB1): the maintainer decided that Restart resumes a conversation it once saw ("Fix all"). A
  report of a session published without a terminal used to be put back on every pass, about ten times a second, because
  only a terminal the supervisor holds could name the agent's process. The plan ties such a report to its launch by the
  socket name the launch had recorded. The outcome had suggested saving the launched program's identity; the socket name
  needs no new saved state, and sessions already running have one. Source: triage outcome
  `trailing-stale-report-file-terminal-less-spin-loop.md`, plan `agents-start-behind-wrappers`.
- undated (R-GXVKN, R-4425D): a closed attempt, PR #830, tried recognizing Claude by its image or by the injected
  `--settings` hook, and shows where following either leads: Claude's native binary is named after its version and npm
  installs run under `node`, and the injected hook is a vendor detail that may change on its own; source: I0444.5

## The silent-hook warning

- 2026-12-24 (R-JWRWJ): the 65 seconds start at the first recognized work after the Enter for Codex and Muse, and an
  ended launch is passed over. The clock used to start at the Enter for every agent, so typing only `/model` in a new
  session led to a false warning. Ignoring lines that start with a slash was the cheaper alternative and was not taken.
  Source: triage outcome `slash-command-triggers-silent-hook-warning.md`, plan `status-follows-the-agent`.

## Vendor observations

- undated (R-R4BC1, R-HAQ7A): Claude Code 2.1.310 was observed reporting the current conversation on `Stop` before and
  after `/clear`; `/clear` itself emitted `SessionStart`, with no intervening `Stop` in that observation. A native
  background sub-agent completed through `SubagentStop`, while the surrounding `Stop` callbacks carried the parent's ID
  and no `agent_id`. These observations do not establish behavior for other Claude versions or every permission mode;
  source: I0444.16
- undated (R-NEACN): Antigravity CLI 1.5.13: the main transcript's first record has `source: USER_EXPLICIT` and
  `type: USER_INPUT`; child transcripts may be absent at SessionStart and begin with a system message when written;
  source: I0450.35
- undated (R-36P1Z, R-FK6ZG, R-X04V0): vendor verification behind the instructions pointer. Claude Code and Codex were
  both checked before it was built, and both inject a `SessionStart` hook's plain-text stdout into the model's context.
  Claude Code (<https://code.claude.com/docs/en/hooks>): "For most events, Claude Code writes stdout to the debug log
  and doesn't show it in the transcript. The exceptions are `UserPromptSubmit`, `UserPromptExpansion`, `SessionStart`,
  and `PostModelSwitch`, where Claude Code adds plain-text stdout as context that Claude can see and act on." Codex
  (<https://learn.chatgpt.com/docs/hooks>), under `SessionStart`: "Plain text on `stdout` is added as extra developer
  context" (event-specific; most other Codex hook events say plain stdout is ignored). Muse 1.4.14 also feeds
  SessionStart stdout into developer context, verified in the offline-provider run. Successful and deliberately failing
  hook commands produced no hook output on the observed Muse terminal; source: I0454.4
