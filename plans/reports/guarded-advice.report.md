## What this was about

When an agent tried to start a session on a host that asks before YOLO launches, Farhelm gave the same refusal for
several different reasons. The only remedy it named would let every agent on the host start YOLO sessions. You asked for
safer options first.

## Things you should know

The refusal now says what Farhelm could verify. For example, Goose defaults to YOLO. The agent can choose Approve, Smart
approve or Chat instead. If Farhelm cannot reproduce a saved session's start or resume command, the message suggests
starting fresh or using Clone in the app. It doesn't assume an update caused the mismatch.

The permission checks are unchanged. An agent still cannot confirm on your behalf. Command launches still need the host
setting even with `--no-yolo`. So do agents that only support YOLO. Changing the setting cannot make an agent copy a
legacy session that lacks the necessary launch choices.

## Open questions and possible follow-ups

An interrupted managed checkout can still use its original launch after a template edit. The refusal describes that
launch. It doesn't say whether a retry key is safe to change. The manual covers that distinction separately because
using a new key after a lost reply can duplicate work. Changing retry handling was outside this guidance fix.

## PRs

- [#6880](https://github.com/scode/farhelm/pull/6880/changes) suggests safer launches after a YOLO refusal.

## Checks run, reused and skipped

- On Ubuntu x86-64, recorded `cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins` with filters for YOLO,
  the agent manual and a forged clone. All 42 selected tests passed (8817dbf0-95a0-4b34-a85d-4ff85fd21773). After review
  fixes, included legacy cloning too. All 43 passed (a47d1073-5142-41ea-9def-e1c4d7bbd364) and passed again on the final
  wording (4960080e-b3ab-4927-a480-e36a9b73ace3). No earlier run was reused.
- Rust formatting, changed Markdown, changelog format, instruction links, test delays and spec structure passed. Only
  the appended archive section was checked for formatting because older entries have unrelated differences. The spec
  checker reported 386 warnings, including pre-existing dependency and citation warnings on touched files.
- Skipped the full suite and native macOS testing because the change is confined to shared refusal text and local CLI
  guidance.

## Review

Spec review deferred to landing (#6855). Opus High found no blocking issues. This PR clarifies the retired-agent message
and strengthens tests for legacy copies and the manual's permission examples. The final Neon High review led to seven
wording corrections, including naming the full commands and explaining missing launch choices without guessing the
cause.
