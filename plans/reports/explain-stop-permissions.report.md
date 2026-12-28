## What this was about

An agent could be told to reload a window it doesn’t have. And if you chose Always allow on a Stop showing zero tabs,
nothing explained that the permission could survive a refusal and let the next Stop close tabs.

## Things you should know

The refusal says nothing in that session stopped and asks you to check its tabs. The agent’s instructions tell it to ask
you before retrying because its session list doesn’t show tabs. An older supervisor can still send the old wording. The
advice can’t prevent a blind retry.

If the dialog shows zero tabs when you answer, Farhelm refuses that Stop if a tab opens before the check or it can’t
verify the count. Either permission, once saved, stays on. A new Stop it covers can close tabs without asking. Requests
already waiting still need an answer.

“Always allow on … only” lets agents manage sessions on the requesting host. “Always allow from …” also covers other
hosts and launch templates. You can turn these off in Host settings. Host changes, new sandboxes or containers and Codex
resumes with an active or uncertain goal still need approval. The broader permission doesn’t lift sandbox, container,
YOLO or wrapper restrictions. These permissions and Stop checks are unchanged.

In a short window, you can now page through the approval text from Copy ID. This works on all approval dialogs. If
scrolling hides a focused button, Enter or Space brings it back before you can press it.

## Open questions and possible follow-ups

The separate refusal when an ended agent has started again still mentions a “display”. I left that wording in the review
queue because this plan covers tab refusals.

## PRs

- [#7174](https://github.com/scode/farhelm/pull/7174/changes) explains Stop refusals and lasting session permissions.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop guidance and host permissions' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --lib --bin farhelm -E 'test(/^(approvals::|hosts::settings::|agent_instructions::)/) | test(/closing_a_gone_placeholder_needs_tab_consent_before_stop|launch_directory_recovery_moves_only_the_unknown_terminal/)'`
at `42729df4`. In `d9796704-2b45-4679-b3d0-805e615a7f23`, 280 of 281 passed. The recovery test expected “terminal tabs
open”, a phrase the first edit dropped. I restored it and ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop guidance and host permissions' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --lib --bin farhelm -E 'test(/launch_directory_recovery_moves_only_the_unknown_terminal|closing_a_gone_placeholder_needs_tab_consent_before_stop|each_permissions_help_follows_its_switch|scroll_keys_reach_the_stop_grants_from_copy_id/)'`.
All four passed in `9fc2965b-1faa-44d6-8669-b5c8c63c6816`. I repeated the original selection at `093a6e53`. All 281
passed in `c5476adf-73d7-434a-8ec1-8b6eccbe4236`.

Rust and Markdown formatting, whitespace, TODO, agent instructions, test delays and changelog checks passed. The spec
checker reported 366 warnings and no errors. I skipped unrelated suites and screenshot captures because the saved scenes
don’t show these Stop choices or permission descriptions.

## Review gate

Opus caught the refusal mismatch and missing exceptions. Gemini reviewed the wording. I clarified who can act inside a
session’s sandbox or container and when the tab check applies. Spec review found the keyboard gap and the possibility of
pressing a hidden answer. After the full review, two rounds of spec review verified the subsequent changes. The final
round found no remaining issues.
