# Stop and suspend for sessions with their own Tensorlake sandbox

## What this was about

With no extra terminal tabs open, Stop could end an agent immediately and leave its sandbox running and billing without
warning. The session menu and open session now offer **Stop and suspend** instead. The helm also refuses plain Stop from
the UI on those sandboxes. I found no remaining silent plain Stop path through the row, header, menu or bulk controls,
including when host information disappears between drawing a button and sending the request.

## Things you should know

- As agreed, the clicked agent working is the one activity signal ignored for this action. On a connected, otherwise
  quiet sandbox with a fresh, complete session list and no open tabs, one click stops that agent and suspends the
  sandbox. Other sessions freeze until Resume, as the control explains. Other activity, unknown or stale status and
  incomplete information still prompt. Skip session confirmations can bypass the open-tabs question alone.
- Suspension stops CPU and memory charges. Snapshot storage still bills. If cleanup was incomplete, Farhelm skips
  suspension and explains what was left. If Stop succeeded but suspension failed, it reports that separately. In either
  case assume the sandbox may still bill. The row and header offer **Suspend** with a fresh activity check. The menu
  already has it. Recovery never repeats Stop.
- If the helm has no result after 20 seconds, either stage may still be underway. Check the session list and Hosts
  before acting. Farhelm neither retries nor infers success. A supervisor Stop timeout remains a Stop failure.
  Suspension or deletion clears the notice, as does a new session action. A bulk skip preserves it.
- Bulk Stop leaves these sessions marked and explains skips in a mixed selection. It also skips hosts it can't verify.
  When all targets are excluded, hover over disabled Stop for the reason. Missing host information also disables
  individual Stop. Ordinary hosts, standalone Tensorlake sandboxes and Podman keep plain Stop. The agent CLI still stops
  just the session and can leave the sandbox billing.
- At 650 pixels with a tunnel indicator, the toolbar uses **Stop & suspend** and drops two decorative icons to fit.
  Hosts hides Update and Rerun for stopped machines. Podman gets one automatic start when its host is available.
  Tensorlake requires manual Resume if reported stopped. A disconnected container host now gets a wait message.

## Open questions and possible follow-ups

Each provider decides whether Stop must suspend and whether to start a stopped machine automatically. The host lookup
checks connectivity only and runs again when a start finishes. No new host-kind or Tensorlake settings checks decide
billing. The row and header now distinguish failure from uncertainty, but you still have to check individual hosts. A
lost connection alone tells you nothing about charges, and a failed launch might leave a machine with no session row.

I recommend Step 1b next. Show running and possibly billing sandboxes together in the main window, including
disconnected hosts and launches with no session. That would tell us whether users can find every machine that needs
attention before we consider automatic suspension. As agreed, add the running-cost policy when that display uses it. The
effort brief is unchanged and no next step was scheduled.

The docs refresh has a note about standalone sandboxes and bulk exclusions. Separately, on an ordinary host with stale
information, the menu can still offer plain Stop when the header disables it. That discrepancy predates this work.
Shared screenshot references remain unchanged, so the changed confirmation scene may differ until refreshed.

## PRs

- [#5796](https://github.com/scode/farhelm/pull/5796/changes) guards plain Stop at the helm and distinguishes failures.
- [#5797](https://github.com/scode/farhelm/pull/5797/changes) replaces Stop and offers recovery on individual sessions.
- [#5798](https://github.com/scode/farhelm/pull/5798/changes) excludes billed and unresolved sessions from bulk Stop.
- [#5799](https://github.com/scode/farhelm/pull/5799/changes) separates automatic start from Resume availability.

## Checks run, reused and skipped

Recorded Linux runs used `python3 scripts/record-test-run.py` with four nextest slots and zero retries for Rust.

- At `16223ae2`, `cargo nextest run -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib` filtered to the session list,
  pane, operations, lifecycle, manager, sessions, offers, host identity, stopped states, environment and combined Stop
  tests passed all 1,362 selected tests (`64d6c80c-1d2a-4240-bc86-a24cc01dc222`). This covers the interactions and final
  wording, including the disconnected-host fix first checked in `54299e75-fd79-4b76-9bd8-b379fad81192`.
- Reused the protocol and UI channel tests from the helm and protocol library run at the first PR's tree (`5dbe83b1`,
  `5013850f-1ba2-4750-a220-4c73b8e9ce97`). Later edits left marker forwarding unchanged. GUI library selections at
  `3cc1ae5b` and `b87dde50` passed 1,024 and 1,032 tests (`16d83ce1-129e-4e41-8e8c-aeb25ff6db59`,
  `7109d762-7190-40cd-8663-140b63bf1f91`). Reused terminal tab coverage because later changes left tab handling intact.
  The 476 checks at `84e2c085` (`6f1ed7c1-049d-44bc-8f3f-f79d614e662a`) preceded the wait-message correction. The final
  run covers it.
- `python3 scripts/check-gui-goldens.py --update --scene stop-while-launching-confirmation --scene stop-and-suspend-outcomes`
  captured both themes at the second PR's tree (`e6492719-af9a-4763-970a-1d50bbfddf8e`). I inspected the light layouts.
  Later edits don't change the scenes shown. This was local visual inspection only.
- Initial GUI failures exposed fixture, focus, and narrow toolbar problems. Fixed and retested. Interrupted runs were
  retained and excluded as evidence. The record `plan/disposable-billing-safe-stop` lists their IDs. No live paid
  sandbox, full release suite or CI run. Scripted providers and focused UI tests cover the changed decisions without
  incurring charges.
- Formatting, all-target Clippy with warnings denied for those three crates, test delay checks, changelog format, TODO
  links, agent instructions and spec checks passed. Spec checks reported 441 warnings and the instruction checker
  flagged an unrelated archived heading reference. No new routing issue surfaced.

## Review gate outcome

All four PRs passed Opus 5.5 high review after corrections. Independent spec reviews covered each PR and the full stack.
Review caught a bulk skip overwriting recovery and a refusal pointing to a hidden Resume. Both fixes were verified by
delta review. Gemini 4 Neon high raised 12 wording issues across the stack. I addressed them in the owning PRs and
verified the copy and matching test changes locally. No consent rule changed in that pass.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained only this plan's own queue line and delivered
report, so no other change could interact with it, and there was nothing for a separate cross-plan reviewer to examine.
The rebase applied cleanly and left the plan's changes exactly as delivered.

#### The landing's spec review

It was skipped, as the landing rules allow when all four of these hold: (1) the executor's whole-stack spec review was
complete and ended with no open findings (its one fix, an error message that told the user to use Resume on a
disconnected container host where Resume was not shown, was verified by a delta review, and the later wording fixes were
checked locally); (2) this was the only plan in the round; (3) main gained only queue bookkeeping since the stack's
base; (4) the rebase changed nothing in the plan's diff.

#### Fixes the landing made

None. Nothing in the executor's report was made untrue by the landing.

#### Checks

Checks run now, on the stack rebased onto the latest main. These passed:

- `python3 -B scripts/spec-for check` (0 errors)
- `cargo fmt --all -- --check`
- `dprint check` on the 21 added or changed Markdown files
- `python3 releasing/check-changelog.py format`
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py` (no errors; its one warning is about an archived triage record this plan does not
  touch)
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes

After the merges, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: the executor's runs, listed in the report above, chiefly the final recorder run of the session list, session
pane, operations, helm and protocol library tests (1,362 passed, run `64d6c80c-1d2a-4240-bc86-a24cc01dc222`), the
locally inspected confirmation and outcome screens, and all-target `cargo clippy` with warnings denied for the helm,
protocol and GUI crates. They still apply: the rebase left the plan's changes exactly as delivered, the landing changed
nothing, and main gained no code since the stack's base.

Skipped: wider suites, since main gained no code and the executor's runs cover every changed decision; a run against a
live, billed Tensorlake sandbox, for the reason the report gives; and on-demand CI, which landing does not require.
