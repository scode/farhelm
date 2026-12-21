# Make an Antigravity (ACP) turn easy to follow

## What this was about

Coming back to an Antigravity (ACP) session, you had to scan a string of reads and searches to find out what was
happening. Long results stopped after a preview. On a short screen a permission request could crowd out your draft.

The header now shows a pending question first, then the latest known unfinished tool and the number of others, then
reported thinking, else working. It drops stale activity after a gap. Adjacent successful reads and searches fold
together. Open the group for individual results and click the line count to see the rest of a long result or thought.
Copy follows what's visible. The view keeps your place and remembers manual folds for surviving items across trims and
reattachment. If reconnecting is how Farhelm first learns the agent is ready, the line you were reading can still move
up when startup notices disappear. The plan kept this existing exception because rebuilding from a snapshot discards the
old row positions.

## Things you should know

- Commands stay open. You wanted successful commands folded, but the interface audit found that Antigravity can report a
  completed tool without confirming exit zero. The folding rule is tested with explicit confirmation. No current event
  supplies it. No protocol or stored history changed.
- A tool announcement doesn't establish that execution started or that several tools are running in parallel. In a
  narrow pane the title shortens first. The turn number can disappear visually before the header uses smaller type. The
  accessible name keeps the turn number and omits the ticking clock.
- Permission details shrink first. When answers scroll, a shortcut for a clipped choice scrolls to it. Press again once
  the whole choice is visible. A click must start and end on a fully displayed choice. A tap without matching press
  evidence cannot approve. A label taller than the available space can be read by scrolling but can't be chosen until it
  fits. Make the window wider or taller. The 400 ms guard and slash-menu choices are unchanged.

## Open questions and possible follow-ups

Continue with the already planned timing work on reply ages and elapsed work and wait times. Then I recommend one opt-in
live trial with parallel work, a failure, an approval and a reconnect before planning direct Codex support. The GUI
tests establish layout and interaction, but can't establish which events a real agent will supply or how well the pacing
works. Recheck voice input once dictation and timing are together. Voice layout was outside this plan.

Keep delegation visible as a tool. Don't plan pinned child rows until the agent reports current child identities and
states across reconnects. A finished delegation call doesn't say the child stopped. Leave steering policy to the
interface audit review because overlapping prompts lack reliable attribution. The next docs refresh should mention the
second keypress for clipped choices in the session guide. This plan excludes user guide edits.

## PRs

- [#5848](https://github.com/scode/farhelm/pull/5848/changes) groups exploration and expands long results.
- [#5849](https://github.com/scode/farhelm/pull/5849/changes) shows the current operation and keeps approvals beside the
  draft.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::)'` with four slots and no retries. All
  502 selected tests passed on the final stack (1cd1abbe-991b-47c3-b9f7-724b3c252f6f), including fractional display
  scaling, clipped presses, replay, scroll position and copying. No prior run substituted for this check.
- An early header test compared fractional widths exactly (7bf0f544-dddf-469a-8d9f-3dab2579f7f0). The corrected test
  passed alone (664e2657-c2e5-47bb-a25b-a2c61d15a75a). A build caught a removed test helper
  (733add7f-3d10-44d7-96b1-ae8a9f19a1b1). Restoring it for tests fixed compilation.
- At maximum text size a refused command and full attachment list left answers clipped
  (7283e00d-14a8-43b2-9e79-f304bd53a753, 5fb612a6-5307-4c80-afbe-7f7243d6f749). The exact case passed after compacting
  the warning and using more width (5c0ebe4c-2ffc-4928-8a14-e8c4fcee9e81). `scripts/summarize-test-runs.py` found all 15
  selected records.
- Rust formatting, GUI Clippy with warnings denied, Markdown formatting, changelog, TODO links and test delay checks
  passed. The spec checker reported no errors and 425 warnings. The instruction checker reported no errors and one
  existing archive citation warning.
- Skipped screenshot updates because no golden scene draws this transcript. Used real text layout tests instead. Skipped
  live vendor trials without opt-in and the full release suite because only desktop presentation changed.

## Review gate

Opus 5.5 high reviewed both PRs. Repairs included preserving the old folded default for cancelled reads, separating
repeated tool identities, matching fractional display edges and keeping the chosen text size where possible. Both PRs
and the full stack were reviewed, then verified via independent delta reviews. The final Gemini 4 Neon high wording
review led to two locally verified edits, clarifying the group tooltip and fixing spacing for a blank title.

### Landing

#### What else landed

This plan was the only one in its round. Since its stack was based, main gained the `disposable-auto-suspend` plan
(#5834, #5837, #5840): billed Tensorlake sandboxes now suspend themselves after an idle timeout, Farhelm records why a
sandbox paused, and a status rule was reworded to list the places where a session's status changes behavior. Main also
gained TODO and effort-brief updates. The rebase applied cleanly and left this plan's own changes unchanged.

The landing monitor and an independent reviewer read the two sets of changes against each other and found no
interaction. The new turn header is built from the agent's own events, not from the session's status, so the reworded
status rule does not govern it. Nothing this plan adds counts as user activity for the idle timer, and nothing needs to:
scrolling to a clipped answer sends nothing to the agent. An Antigravity session in a suspended sandbox still shows as
unreachable, with its answer buttons disabled. Main changed no file this plan's PRs change.

Two things for later, neither this plan's to fix:

- The idle auto-suspend rule says a pending approval keeps a sandbox awake. That means Farhelm's own approval cards. An
  Antigravity permission request, which this plan calls an approval in its commit title, does not keep the sandbox
  awake. That matches the decision recorded for idle auto-suspend (a waiting agent may be suspended), but the rule's
  wording could be read the other way. A later wording pass on that rule could say "a pending Farhelm approval card".
- The turn header's elapsed time counts from the turn's start to now, so across an idle suspension it includes the time
  the sandbox was frozen. The pending `antigravity-acp-turn-timing` plan reworks elapsed and waiting times but does not
  mention suspension, so whether frozen time should count is still open. It is that plan's area, not this one's.

#### The landing's spec review

It ran in full on the rebased stack, because main gained product changes since the stack was based. It came back clean:
every rule edit matches the plan's approved list and the recorded decisions, including the stricter rule that a
permission choice must be fully visible before a key or click can answer it. It also checked the rule changes main
gained and found none that this plan's changes break.

It noted two optional additions for a later spec pass, neither needed for this plan: the product-level rule on
permission requests could repeat that a choice must be fully visible before it can answer (today that is stated in the
GUI module's own rules), and the Antigravity harness rules could say that commands stay open because Antigravity never
confirms a zero exit. Both are rule edits outside the plan's approved list, so the landing monitor left them for a later
spec pass.

#### Fixes the landing made

None.

#### Checks

Checks run now, on the rebased stack on the latest main (the tree that merged, apart from later bookkeeping):

- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` on an arm64 Linux test machine (passed)
- `cargo nextest run --locked -p farhelm-gui --lib` through the recorder, four slots, no retries, on the same machine:
  4597 passed, 4 skipped (run 3df1f2a8-61da-42b3-819d-48309b592aca). The skipped tests are the screenshot golden tests,
  which run under their own script, and a helper that writes harness mark images.
- `cargo fmt --all --check`
- `python3 -B scripts/spec-for check` (no errors)
- `python3 releasing/check-changelog.py format`
- `dprint check` on the plan's Markdown files and `TODO.md`
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py`

After the merge, the landing monitor confirmed that main matches the tested tree outside bookkeeping files (`TODO.md`
and two effort briefs, changed by a docs PR, #5851, that merged during the landing).

Reused: the executor's run of the Antigravity transcript tests and its wording and layout runs (listed in the report
above). The rebase left the plan's own diff unchanged, and the full GUI library run above covers the combination with
main.

Skipped: the screenshot golden check, because no golden scene draws the Antigravity transcript and the rebase changed no
scene. No live Antigravity trial, which needs the maintainer's opt-in. Other crates' suites, because the plan changes
only the desktop GUI and main's changes were checked when they landed. On-demand CI, which landing does not require.
