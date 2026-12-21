## What this was about

Antigravity (ACP) can report a permission change through its configuration alone. Farhelm listened to the older mode
interface, so Guarded could fail to start and the session list could miss a switch to unrestricted operation.

Farhelm now reads and switches modes through the
[ACP configuration option](https://agentclientprotocol.com/protocol/v1/session-config-options) that
[Google documents](https://antigravity.google/docs/ide/extensions/acp/). This applies to new sessions, Restart,
reopening a conversation and `/clear`. Replaying old messages cannot confirm the starting mode or turn on the YOLO mark.

## Things you should know

- Guarded prefers `auto` and accepts `default`. Auto can approve edits and safe commands without asking. Antigravity's
  [permission rules](https://antigravity.google/docs/permissions/) still apply.
- A successful Guarded switch has to confirm an active, listed asking mode before Farhelm sends a prompt. An empty
  success stops setup even if the conversation opened in Default. A refusal can leave a confirmed asking mode in effect.
  The existing recovery rule for lost output during `/clear` still lets setup continue if the last known mode in the new
  conversation was an asking mode. If the new conversation opened in Plan and the switch reply is lost before any asking
  mode is reported, setup stops. Leaving an asking mode while applying the model or effort also stops setup, even if the
  agent switches back.
- As agreed, there is no fallback for builds that only offer the deprecated interface. Those builds can fail Guarded
  setup. The release fragment flags this risk for curation even though the plan requested no release highlight.
- The YOLO mark remains a best-effort warning. A mode ID or name containing “yolo”, “bypass”, “skip” or “dangerous” can
  trigger a false positive or rule a mode out of Guarded. Other names can escape detection. When you request a switch to
  a flagged mode, the YOLO shield can appear even without confirmation. A bare acknowledgment, a reply listing the
  option without a current value or a lost answer can each trigger it. A replacement menu omitting the entire option
  doesn't confirm a switch. The shield can stay on after switching back or clearing. The status line can only name a
  mode still on the menu.
- Saved sessions keep working, including old switches already in progress. The timing work had already introduced
  checkpoint format 5. This change keeps formats 1 through 5 and their fixtures intact. Mode switches cannot overwrite
  saved model or effort choices. Steering and instruction delivery are unchanged.

## Open questions and possible follow-ups

I recommend one opt-in trial before planning direct Codex support. The fixtures establish that Farhelm can keep
permission state separate from model settings, including when a menu changes during a switch. They can't establish which
Antigravity builds return the required confirmation. Check a real turn with an approval, parallel work, a failed
command, a reconnect and a clear. Live trials spend vendor turns and were outside this plan.

If that works, plan Codex launch, interaction and recovery against its own approval and sandbox controls. The shared
status display can carry the result. The ACP IDs and keyword heuristic don't transfer to Codex or the Claude Agent SDK.
Leave pinned child rows deferred until a harness provides reliable identity and recovery. This work supplies no new
child activity evidence.

## PRs

- [#5860](https://github.com/scode/farhelm/pull/5860/changes) Confirm Antigravity permission modes through ACP
  configuration.

## Checks run, reused and skipped

- Ran recorded nextest with four slots and no retries. On `4a6f087f`, 435 tests passed across the supervisor, fake agent
  and end-to-end suites (`test(direct_agent) | binary(=fake_acp)`, run `ac1b6482-555c-446d-b5d9-447927ac2075`). This
  covered Guarded, lost replies, restoration and live session interaction with a fake agent. Reused that coverage
  because only warnings, comments and matching assertions changed. Reran
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::acp::)'` on `a7335dfb` for those changes. All
  143 passed (`39f3c13a-feab-4aed-98d6-18cdac458db9`).
- Earlier development runs `28dbf861-8b1f-4a05-a0fc-a758e8385189` and `56db0616-74ed-445a-9bd9-31f10617b691` used the
  same direct-agent and fake-agent selection but skipped the login-shell check under zsh.
  `cargo nextest run -p farhelm --test e2e -E 'test(=direct_agents::the_protocol_survives_a_login_zsh)'` passed with an
  isolated zsh in `1dec429d-93f0-4dbc-b205-6623b714dd15` and in the 435-test run. The evidence summary found all five
  runs.
- Ran all-target Clippy with warnings denied, rustfmt, dprint and diff checks for the changed source. The spec, TODO,
  changelog, instruction and test-delay checks passed. The spec checker reported 406 warnings and the instruction
  checker flagged an existing archive citation. No new routing issue remained.
- Skipped real vendor sessions without opt-in. No GUI, installer or provisioning changes warranted wider tests.

## Review gate

Opus 5.5 at high effort reviewed the PR. I fixed duplicate mode handling, clarified legacy replies and added withdrawal
coverage. I kept the existing lost-output recovery rule described above. Both spec reviewers found bypass evidence could
be lost in long labels or an intervening menu update. A fresh delta review verified the fixes. I corrected the warning
about withdrawn modes locally. The Gemini 4 Neon high wording review led to four further wording corrections, including
distinguishing an unconfirmed switch from a refusal.
