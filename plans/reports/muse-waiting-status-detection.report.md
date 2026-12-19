# Muse Code questions and approvals

## What this was about

A Muse session could look idle while it waited for an answer. Farhelm now shows Waiting for the question form and shell
approval prompt seen on Muse Code 1.5.1. Both can trigger the existing waiting sound and ntfy alert. The model picker
leaves the previous status alone. Only the startup trust question raises the folder-trust hint.

## Things you should know

The live test confirmed both prompts in the session list with Ember 1.1. It interrupted the question and left the
command unapproved. The test disabled Muse's sandbox and automatic approval judge for that launch. Production launches
are unchanged.

The captures cover a single question with choices and a single-stage shell command. Muse edited files without asking,
and its automatic reviewer approved a separate escalation probe itself. Separate edit approvals, escalations shown to
the user, multi-stage commands and multi-question layouts remain unverified. A transcript ending in a perfect copy of
the active form can look like a question. A prior prompt that looks like the composer can hide a shell approval.

## Open questions and possible follow-ups

The launcher still lists the retired Spark contributor model. The maintainer asked to use Ember for tests, so the
launcher catalog remains a separate follow-up. A docs refresh note flags the Muse guide, agent comparison and session
list pages that still describe trust-only coverage.

Settings already says other agents never show as waiting, though a session marked blocked can appear that way. The agent
list in that explanation also falls outside Settings search. Neither issue affects the new alerts.

## PRs

- [#5760](https://github.com/scode/farhelm/pull/5760/changes) recognizes the captured prompts and includes Muse in
  waiting alerts.
- [#5763](https://github.com/scode/farhelm/pull/5763/changes) checks live Muse waits and switches Muse drift tests to
  Ember.

## Checks run, reused and skipped

The recorded commands below are in run order. The first run includes the reused Settings check and the second covers the
revised screen reader.

```sh
cargo nextest run -p farhelm-supervisor -p farhelm-proto -p farhelm-gui --lib -E 'test(agent_kind::) | test(screen_fixtures) | test(waiting_alert_support) | test(the_waiting_switch_names_the_agents_whose_waits_are_read)'
cargo nextest run -p farhelm-supervisor --lib -E 'test(agent_kind::) | test(screen_fixtures)'
cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'
python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status --category model_selection --harness muse
cargo nextest run -p farhelm --test e2e -E 'test(real_agent_capture::drift::model_selection::)'
```

- Captured six screens with the terminal host at 133 columns and inspected the scrubbed screens and titles.
- Recorded nextest runs with four slots and zero retries. The first 145 tests passed
  (21c5c300-ffd9-4b2d-b6bc-66bccc07264c). Reused the Settings check from 9f65fb2ee5cc because the alert grouping and
  text stayed unchanged. All 145 supervisor reader and fixture tests passed after the reader changes
  (cfaad2b9-5045-47f5-b852-de95d6818669).
- All 101 non-ignored drift tests passed at cbf085642fe6 (99bd0d81-834d-48fb-8cae-c5c47dc6d781). Reused the unchanged
  cases and reran the three model selection tests after sharing the catalog filter. All passed
  (c7fc70d1-3d82-4f6a-b3b2-7d8b201b6ff0).
- Live Muse 1.5.1 with `--no-upgrade` passed `screen_status` (14242be7-c023-4c98-89d4-9fa76e278256) and
  `model_selection` (aa6144c2-a609-4bb6-abe0-cf1c62226494). No other paid categories ran. These two cover the requested
  live behavior.
- Rust and Markdown formatting, spec, instruction, changelog and test delay checks passed with nonblocking spec and
  instruction warnings. Skipped the full battery and external notification delivery because the notification transport
  and scheduling did not change.

## Review gate

Opus 5.5 high reviewed each PR. Corrections included recognizing the captured Calling tools indicator, testing dialog
precedence and wrapped controls, and aligning the model test with live selection. The first PR's spec review led to
locally verified capture instructions and comment corrections. The second changed only tests, documentation and the TODO
list. All three whole-stack spec reviews were clean at 714521ec95fc. Gemini 4 Neon high found no issues with the changed
Settings wording.
