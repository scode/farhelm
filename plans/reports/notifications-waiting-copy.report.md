## What this was about

Settings → Notifications said that agents outside the listed set never show as waiting. Any agent can report that it is
blocked. Its session then shows as waiting, even if Farhelm can't detect its questions or approvals automatically. The
note now explains that the separate **Agent is blocked** switch controls those alerts. Alert delivery hasn't changed.

## Things you should know

Search now finds the waiting switch by the kinds of prompts Farhelm can detect. The terms follow the capabilities of the
built-in agents. As agreed, search skips the generated lists of agent names so typing “Claude” or “Claude folder trust”
still goes to Claude Code first.

- “Trust” and “folder trust” now find Notifications before the agent trust settings because results follow section
  order. Include the agent name to go straight to its settings.
- The new keywords match from the start of a word so “OMP” won't match “prompts”. Existing text still matches
  substrings, so “Pi” can still find “Topic”.

## Open questions and possible follow-ups

The session list guide still describes Muse Code as detecting only folder trust. It also detects questions and
approvals. The next docs refresh can correct that. A comment in the shared agent definitions could also clarify that a
lack of automatic detection doesn't prevent an agent from reporting a block.

## PRs

- #5779 clarifies the waiting alert and makes it searchable by supported prompts.

## Checks run, reused and skipped

- On c2b1a746, 338 Settings and notification tests passed with
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/) | test(ntfy)'` (a155b74f-32dc-4b5d-8c31-1cda0eb66c63).
  This covers agent names, prompt keywords, ordinary push alert terms, excerpts and focus. An earlier revision passed
  336 (e1c0b840-c09c-444d-9f25-73053ccc514d).
- The first screenshot update was interrupted (e1e6f2d7-435f-4380-b9c1-8d0bd34ccc56). A full Linux
  `check-gui-goldens.py --update` completed on c2b1a746 (6713a189-619b-4739-b705-8f64d5bd1818). I inspected all changes.
  The longer note shifts the scrolled form in the edited and unsaved Settings scenes in both themes. Comparing
  `settings-notifications*` and `settings-unsaved` passed on 2b7b04c7 (a75171c8-5d6b-482d-88b5-92b3978e4523).
- Ten SSH sign-in pictures also differed from their references. The comparison for `ssh-sign-in-*` on the base already
  failed (8d5cb7e9-6ec2-49a7-b9c8-ea5506585cf6). All ten new captures matched those base captures byte for byte. I left
  the SSH references alone. A full comparison still needs those updated separately.
- On the final wording (2fb1fcb2), all 338 tests passed again (4070368c-c874-4b1a-a171-43c7ae25510d), as did the same
  Settings screenshot comparison (7e50b3ad-1f6b-4ee8-a9d2-0ecef51874ac).
- Reused GUI Clippy with warnings denied, workspace formatting and TODO checks from c2b1a746. Only picture references, a
  spec summary and a string with its matching assertion changed afterwards. The final static run stopped after dprint,
  spec, agent instruction and changelog checks passed. Checked the changed Rust file's formatting, test delays and spec
  routing separately. Skipped wider runtime suites because only Settings copy and search changed.

## Review gate

Opus 5.5 found no blocker. Its review prompted explicit coverage of generic trust searches and clearer wording. The
combined spec review caught the OMP collision. A fresh review of the changes verified the fix. I then aligned the spec
summary with the detailed word-start rule and verified it locally. Gemini 4 Neon flagged one ambiguous reference to
alerts. The note now says which switch controls alerts for blocked reports.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained two code changes, both landed in the two rounds
just before this one: the Muse model catalog update (#5776, plan `muse-model-catalog`) and the placeholder token for
Claude Code API endpoints without a token (#5777, plan `claude-tokenless-endpoint`). Neither touches the desktop app,
the list of built-in agents, or what each agent can be detected waiting for, which is what the new note and search terms
are built from, and neither changes a Settings screenshot. The landing monitor and an independent reviewer each compared
this plan's change with those two and found no interaction.

The rebase met one conflict, in TODO.md: the Muse change and this plan had each removed its own entry from the same
list. The landing kept both removals. Apart from that, the stack's diff after the rebase is the one the executor
delivered.

#### The landing's spec review

It ran, because main had gained two code changes since the stack's base. A fresh spec review of the rebased stack, which
also checked what main gained, was clean. It noted that the Settings search rule says more than the wording you approved
at planning: prompt terms match only from the start of a word, ordinary text still matches anywhere, and a search for
"trust" lists Notifications before the agents' trust settings. The review judged these refinements that keep your
approved guarantee (an agent's name still leads to that agent's own settings) rather than new decisions, and the report
already tells you about the "trust" ordering. Its other notes were optional: the Settings guide's description of search
is a little less complete now, for the next docs refresh.

#### Fixes the landing made

None beyond the TODO.md conflict above. Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the stack rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p farhelm-gui -- --check`, `dprint check` on the changed
Markdown (TODO.md included), `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays) and
`git diff --check` on the stack's changes. All passed. After the merge, the landing confirmed that main matches the
tested tree apart from the queue's own files.

The recorder run of `python3 scripts/check-gui-goldens.py --scene 'settings-notifications*' --scene 'settings-unsaved*'`
(run c3b5aee3-4fba-46cd-8b3c-a3e196efe9e8) passed locally: the Notifications and unsaved-changes Settings screenshots,
light and dark, match the updated reference screenshots pixel for pixel.

These ran on an arm64 Linux test machine against the same tree. Both passed:

- `cargo clippy --all-targets -p farhelm-gui -- -D warnings`.
- The recorder run of `cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/) | test(ntfy)'` (run
  b23995da-a856-46e2-b3d0-28992425e853, 338 passed, no runtime skip messages), the executor's selection. It covers the
  new note's exact wording and the search tests for prompt terms, "trust", agent names, and "OMP" (searching for the OMP
  agent no longer finds the waiting alert through the word "prompts").

Reused: none of the executor's runs; the runs above repeat its selection on the rebased stack.

Skipped: the full screenshot set. The executor's full update changed only these scenes; the ten SSH sign-in pictures
that also differed were already failing before this plan (see the report), so a full comparison would fail on them
regardless, and main gained nothing in the desktop app since. Also skipped: the end-to-end suites, since only Settings
copy and search changed.
