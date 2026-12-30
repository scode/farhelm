### What this was about

When a chat agent stopped responding, the message could sound like a temporary network problem. Farhelm now says when it
can't reconnect and points to Restart if the session offers it, or Replace otherwise. If the agent quits while starting,
the error says to use Restart if available or Replace to start over, before showing the agent's own output. The closed
chat stays readable until you replace it. Replace creates a fresh session and deletes the old one. It won’t restore that
conversation, so copy anything you need first.

### Things you should know

Antigravity (Farhelm) marks each part of a reply or thought it can't display. Startup banners appear with startup
output. If Farhelm refuses a permission request, the warning names the action when known and suggests a remedy where one
is available. The approval rules stay the same.

An agent can turn down a setting change while you're reading earlier messages. The editor now repeats the host's refusal
when it could concern the setting. It doesn't blame a particular command because the host doesn't identify one. If the
wait ends without confirmation, a reader above the latest messages gets a hint to check there without losing their
place. If voice input also needs attention, its advice appears separately so neither message hides the other. When a
question must be answered first, the command stays in the editor.

### Open questions and possible follow-ups

All six findings and the task are resolved. I recommend stopping here for this group. A separate report describes a
first launch on a host where the user hasn’t signed in to Antigravity. They may see only “Setup failed” and the agent’s
error, with no sign-in screen. Check one thing before planning more work. Can Farhelm reliably tell a signed-out agent
from one that failed for another reason? The startup messages alone don't establish that. I left sign-in advice out as
agreed.

### PRs

- [#7406](https://github.com/scode/farhelm/pull/7406/changes) explains startup failures and permanent loss of contact.
- [#7407](https://github.com/scode/farhelm/pull/7407/changes) marks missing content and explains permission refusals.
- [#7410](https://github.com/scode/farhelm/pull/7410/changes) uses menu labels in setting warnings and shows refusals
  beside the editor.

### Checks run, reused and skipped

The first draft passed 297 startup, status and closed-chat tests (`78f3aff3-3f91-4621-8284-9dbea9013e77`). The second
passed 258 agent protocol tests (`ce61a9d0-9273-4cad-9d74-b2835016ff91`), then 260 after review fixes
(`a3314736-6790-4e62-82f4-3d7889c2d956`). The combined run passed all 2,299 selected tests
(`0541049f-125e-4659-acf5-aeb2e9e1e3f0`). The recorder ran
`cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(/direct_agent::/) | test(/service::status::/)'`
on `e3645a2b`, whose tree matches `9b604ac2`. These tests exercise the affected chat and session status paths. I skipped
unrelated suites and live vendor sessions because the tests inject the relevant agent replies and failures directly.

After review fixes, 551 tests covering Antigravity replies, voice input and settings passed on `231e914f`
(`0d112898-415e-4ca2-be25-3782e20c6bfe`). The chat GUI run on `d5e11772` failed two of 1,466 tests
(`ff4eff15-e106-4ddf-aaa4-f9fb0212aaa6`). Both looked for voice advice in the old refusal row. I kept the same wording
and announcement assertions, pointed them at the voice row and reran both successfully on the tree of `3b0757e1`
(`1c91e4af-12c9-4124-8c59-a7f6e39d5c61`). I reused earlier coverage for unchanged paths. The last edits beyond those
test lookups removed an unused argument and linked a test from the specification. No selected test reported a runtime
skip.

Formatting, test-delay, specification, task index, instruction and changelog checks passed. Strict Clippy stopped on an
unchanged enum in the shared protocol. Checking just the supervisor and GUI exposed existing enum, error handling and
cloning warnings. Clippy passed on `85928fed` for both crates with only `large_enum_variant`, `err_expect` and
`cloned_ref_to_slice_refs` allowed and dependencies excluded. Only wording and matching expectations changed afterward.
All 417 selected protocol, closed-session and editor notice tests then passed on `eefa4ddc`, the tree of `d3de6bd3`
(`0ac35802-70fd-4840-a5ba-3a8c14e0c8af`).

The recorder ran these selections in order. Both protocol-only runs used the same command.

```sh
cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(/direct_agent::runtime::tests::/) | test(/service::status::tests::/) | test(/direct_agent::tests::a_closed_/) | test(a_lost_connection_names_the_current_way_forward) | test(a_file_dropped_on_a_closed_surface_is_refused) | test(an_agent_that_exited_leaves) | test(a_paste_into_a_closed_editor)'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/direct_agent::acp::/)'
cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(/direct_agent::/) | test(/service::status::/)'
cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(/direct_agent::acp::/) | test(voice) | test(dictation) | test(/direct_agent::tests::action_notes::/) | test(a_late_setting_refusal) | test(a_lost_connection_names_the_current_way_forward)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(voice_advice_follows_a_question) | test(voice_advice_tracks_an_open_optional_form)'
cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(/direct_agent::acp::/) | test(/direct_agent::tests::action_notes::/) | test(a_lost_connection_names_the_current_way_forward) | test(closed)'
```

### Review

The first and third code reviews found no issues. The second led to keeping distinct warnings when the diagnostics list
fills, recovering missing titles from running calls and testing what actually reaches the log.

The whole-stack specification review caught gaps in the summaries, diagnostic limits and overlapping notices. Follow-up
reviews checked the fixes, including a recording that starts while a setting remains unconfirmed. I verified the final
test lookups, specification link and unused argument removal locally. The wording review led to six edits across the
three PRs, including clearer loss of contact, less repetition in permission refusals and complete sentences for refused
settings. I verified these wording changes locally against the same rules.

### Landing

Main changed dictation feedback and how sessions offer Restart and Replace. A refused setting and voice advice can
appear together. A lost chat points to the recovery action available for that session. The other plan in this round
changes how host errors appear, separately from the notices in chat. I reconciled the remaining report counts. The
executor's recommendation to investigate how to recognize a signed-out agent separately still applies.

The independent cross-plan review and the full three-part review of this stack found no product conflict. I fixed and
verified line wrapping in the draft release notes locally. No wording changed.

The SSH worker was unreachable. The recorder ran these checks on x86_64 Linux boats at `4ff4b23f`, the combined tree of
`b5039a74`.

- `cargo nextest run --locked -p farhelm-helm -p farhelm-supervisor --lib -E …` passed all 2,530 selected tests for
  environments, connections, hosts, provisioning, agent requests, direct agents and status
  (881353ae-051f-4397-8b85-16d0b111d644).
- `cargo nextest run --locked -p farhelm-gui --lib -E …` passed all 5,396 selected tests for host text, settings,
  launch, notices, hosts, session lists and panes, and chat (9eefdd25-d93c-40f6-8a91-38ee627ce6b2). Neither selection
  reported runtime skips.
- `python3 scripts/check-gui-goldens.py --jobs 16` matched 892 pictures (926c816f-10bd-446a-9c82-6d53418d0306).

I reused these results on `191483d7` and the final `84e4cab9`. The additional changes on main affected instructions, an
instruction checker and records. Both plans’ patches stayed identical until the release note formatting pass. I skipped
the full workspace suite, live agent sessions and native Mac tests because the interaction was in how the app reports
failures. The selected tests inject those failures and exercise the affected views.

`git diff --check`, `cargo fmt --all -- --check`, `dprint check …`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format` passed.
`python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py` passed with warnings.
