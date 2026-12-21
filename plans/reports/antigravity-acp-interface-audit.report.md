### What this was about

When you return to an Antigravity (ACP) session, a folded command can hide a failure and a new prompt can make ongoing
work look finished. The audit checked what Farhelm can tell from the documented interface. It records the evidence and
decisions for review in [the effort brief](../../efforts/direct-agent-experience.md#interface-audit-findings). No
behavior or rules changed.

### Things you should know

- Keep command results expanded. A completed execution means the tool succeeded. Neither
  [ACP v1](https://agentclientprotocol.com/protocol/v1/tool-calls) nor
  [Google](https://antigravity.google/docs/ide/extensions/acp/) guarantees exit zero or a usable exit field for this
  integration.
- Google says another prompt steers the same turn. Farhelm starts a new one, ignores the earlier reply and carries
  active tools forward. It can miss an error or reset the clock too early. The rolling docs don't establish reply order
  or background process survival across supported CLI versions.
- Guarded prefers Auto, which can approve edits and safe commands. Google documents both Auto and Default. It gives no
  guarantee that looking for words like “skip” in a label identifies a permission bypass. A mode change reported only
  through configuration can escape detection.
- A question in chat doesn't trigger Waiting. Only a permission request does. Google supports separate question forms
  that Farhelm doesn't request.

### Open questions and possible follow-ups

The maintainer asked for evidence before changing the adapter. The following choices affect permissions, interaction or
recovery and were left for review.

- Plan permission handling and prompt handling separately in the next sitting. Prefer exact documented mode IDs through
  configuration, pausing prompts on unknown modes even if fewer switches work. Queue prompts until the previous reply
  for now. Immediate steering preserves responsiveness but needs documented rules for matching replies.
- Reject incompatible protocol versions. Refuse to reopen if the returned conversation ID differs from the saved one.
  Otherwise later prompts could go to a different conversation. A new conversation can work live yet have an ID Farhelm
  can't save. Prefer warning that Restart can't recover it over refusing live use.
- Use documented setting IDs and leave missing values unconfirmed even if a choice can't carry over. Send instructions
  only with negotiated append support. That may leave sessions without Farhelm guidance, but the current custom field
  has no verified delivery guarantee.
- The transcript plan can proceed with command results open and without the conditional command outcome change. Defer
  timing that needs reliable turn boundaries. Consider separate question indicators later because they need a product
  decision on how to distinguish them from approvals. The separate investigation covers whether Antigravity reliably
  identifies active subagents so they can stay visible above the prompt. This audit covered the parent session only.
  Defer direct Codex support until the Antigravity surface shows current work and pending approvals clearly across
  reconnects.

### PRs

- [#5845](https://github.com/scode/farhelm/pull/5845/changes) records the interface audit and removes its TODO.

### Checks run, reused and skipped

- Passed `dprint check efforts/direct-agent-experience.md TODO.md` for formatting,
  `python3 -B scripts/todo-picker.py check` for assignments and `python3 -B scripts/spec-for check` for structural
  checks (zero errors, 425 warnings across the repository).
- No checks reused. No executable changes, so no runtime tests. No opt-in live trials. Observations alone can't
  establish support.

### Review gate

Opus 5.5 at high effort reviewed the audit. Corrections cover the older mode interface, question forms, permission
rules, configuration and version caveats. The combined PR and whole-stack spec review was clean at `7c23143bb2b7`. It
recorded the existing gaps described above. The in-app wording review was skipped because no in-app text changed.
