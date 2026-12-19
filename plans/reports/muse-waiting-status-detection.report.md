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

### Landing

#### What else landed

This was the only plan in its round. Since the plan's base, main gained terminal-host-high-water-tests (#5759), which
adds two terminal host tests and updates both hosts' test documentation, plus queue and TODO bookkeeping. None of it
touches the code, specs or tests this plan changes, and the landing's independent review of this stack against what main
gained found no interaction. The rebase applied without conflicts and left the plan's changes as the executor delivered
them, apart from where its TODO entry removal sits in the file.

That review also traced the new Muse screen rules against the captured screens and found them consistent. It noted a few
limits worth knowing, none of which blocks the landing:

- A Muse question whose form has no header line above its choices would not be recognized. The one captured question has
  a header, and nothing shows that Muse draws one without it.
- The launcher still offers the retired Spark model, so the drift tests swap in Ember and keep Spark's list of effort
  levels. Only the status and model checks ran live, so whether Ember accepts every one of those levels is unproven. The
  launcher fix is the report's existing follow-up.
- Settings now says Muse covers questions and approvals. With Muse's automatic approval reviewer on, which is the
  default for Guarded launches, an approval that the reviewer passes on to the user has not been captured, so that
  layout is not confirmed. The plan decided to show Muse approvals as Waiting, as Claude and Codex approvals already
  are, even though that layout is uncaptured, and the spec records it as unverified.

#### The landing's spec review

The spec review ran, because main had gained code since the plan's base. Three reviewers each took part of the rules
this change touches. Two found nothing to fix. The third found that the rule saying the screen readers are tested
against real captured screens now claimed more than the tests show. The new Muse rule that reads a running tool call as
Working is tested only on a screen assembled from two captures, and the rule's list of uncaptured layouts did not
include it. The landing fixed that (next section).

The reviewers also noted optional items:

- The docs pages for Muse, the agent comparison and the session list still say Muse reports only the folder-trust
  question. The plan's note for the next docs refresh names all three.
- The Settings sentence "Other agents never show as waiting" was already inaccurate before this plan, since a session
  marked blocked shows as waiting for any agent. The report lists this as a follow-up.
- The changelog entry says Muse is recognized when it asks permission to run a command. That holds for the captured
  prompt, but the release curation may want to soften it given the approval reviewer limit above.

#### Fixes the landing made

The rule on captured screens (R-554ZY) now says that some layouts have no capture yet and are tested on hand-made or
assembled screens. It names the Muse running-tool layout alongside the four layouts already listed. A fresh reviewer
checked that edit and found the list still incomplete: Claude's Stop hook timer and Muse question controls wrapped
across rows are also tested only on edited screens, and the hand-made fixture files were not counted. The landing
applied that reviewer's replacement text (folded into #5760), which names them too, and no longer claims an exact count.

Both edits change only spec text, not behavior or tests. The second one was not sent back for another review. It is the
reviewer's own proposed text, and it only lists layouts that the tests and fixtures it names already cover with
hand-made screens. The Stop hook timer and wrapped question controls are already recorded as limits in their own rules.
It weakens no user-facing guarantee; it records what the tests already do. The spec check still reports no errors, and
the routing check since the reviewed revision brought no new rules into the review.

Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the plan's stack rebased onto the latest main with the landing's fixes (`8a3f59ef`), which is the
tree that landed: `python3 -B scripts/spec-for check` (0 errors),
`cargo fmt -p farhelm-supervisor -p farhelm-proto -p farhelm-gui -p farhelm -- --check`, `dprint check` on the changed
Markdown, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py` and `python -B scripts/check-test-sleeps.py` (no unexplained delays). All passed.
`git diff --check` on the stack's changes reports only the trailing blank lines of the six new captured screens, which
hold the terminal's empty rows; main's existing captured screens report the same. After the merges, the landing
confirmed that main matches the tested tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the rebased stack at `1ccb989f`, before the landing's fixes. Those
fixes changed only spec text, so the runs cover the code that landed. Both passed:

- `cargo clippy --all-targets -- -D warnings`.
- The recorder run of
  `cargo nextest run -p farhelm-supervisor -p farhelm-proto -p farhelm-gui --lib -E 'test(agent_kind::) | test(screen_fixtures) | test(waiting_alert_support) | test(the_waiting_switch_names_the_agents_whose_waits_are_read)'`
  (run 79c75e61-6567-4bd6-977a-5ea48cd70eb3, 146 passed, one more than the executor's first run of the same filter on an
  earlier revision of the stack). This includes the Settings wording test, which the executor had reused from an earlier
  revision.

Reused: the executor's run of the non-ignored drift tests (99bd0d81-834d-48fb-8cae-c5c47dc6d781, 101 passed) with its
model selection rerun (c7fc70d1-3d82-4f6a-b3b2-7d8b201b6ff0), and its live Muse 1.5.1 drift runs of `screen_status`
(14242be7-c023-4c98-89d4-9fa76e278256) and `model_selection` (aa6144c2-a609-4bb6-abe0-cf1c62226494). They are the
executor's evidence for the drift tests as delivered; the rebase changed none of the plan's code, and main gained only
terminal host tests since they ran, which these tests don't use.

Skipped: the full workspace suite and the desktop, installer and GUI rendering suites, since the plan changes the
supervisor's screen reader, one shared type's answer for Muse, Settings wording and opt-in drift tests; and further live
agent runs, which spend vendor turns and need a separate opt-in.
