### What this was about

In Restart with…, typing a model and clicking Permissions could move the controls under the pointer. Applying the model
could add a Changed marker or remove an effort option before the click finished. Farhelm now applies the model on press
and keeps the controls in place until release. If the new model doesn't offer the effort you pressed, Farhelm tells you
to choose another. Review caught a case where hitting Enter during that press could still restart the session. The fix
prevents that restart.

### Things you should know

- Reopening Model selects your custom ID. Type to replace it, copy it, or move the caret to edit it. The list stays
  unfiltered until you type. IDs containing invisible characters still show those characters spelled out and can't be
  edited in place.
- A refused launch identifies the incompatible saved model, effort or permission and marks the field when visible. If
  the agent is fixed and the field hidden, the message suggests starting fresh with Replace with….
- When Restart with… needs a conversation, it names the conversation ID, session ID or session file the agent accepts.
  Without it you can close the dialog and use Replace or Replace with… in the same folder. **Replacing deletes the
  current Farhelm session.** You lose the ability to restart it from Farhelm. The agent may still have the conversation.
- On the Command tab, declaring a custom agent explains why Runs in YOLO mode is fixed at Yes. Switching back restores
  your answer. Disabled radio labels are dimmer. While Save as template is open, template rows are dimmed and explain
  why on hover or Enter. Finish or cancel the save to use them again.
- Confirm YOLO launch used to say Start even for replacement. The answers now say Start, Restart or Replace. “Replace as
  YOLO anyway” confirms a fresh session without the agent asking before acting. Restart still warns when it will stop a
  working agent. The permissions, confirmation order and host preference are unchanged.
- A pending launch canceled by a setup change tells you to launch again without guessing who changed the setup.

### Open questions and possible follow-ups

All eight assigned findings and their TODO are gone. The model fix showed why visible text alone doesn't tell you what
Launch will use. I recommend one investigation next, before scheduling fixes for the nine remaining launcher reports.
Check whether typing a repository and pressing Tab still leaves it unselected where Enter selects it, and when a model
search offers to name the session instead. Recent launcher changes may have altered both. These cases were outside the
eight verified findings. The plan separately excluded advice about which folder a conversation ID belongs to. That needs
verification in each agent's own UI.

### PRs

- [#7518 Keep model edits and clicks on target and identify unsupported choices](https://github.com/scode/farhelm/pull/7518/changes)
- [#7519 Explain unavailable choices and how to restart](https://github.com/scode/farhelm/pull/7519/changes)
- [#7520 Name the action in YOLO confirmations and explain canceled launches](https://github.com/scode/farhelm/pull/7520/changes)

### Checks run, reused and skipped

Recorded Linux runs of `cargo nextest run --locked -p farhelm-gui --lib` used overlapping selections.

- Model, restart, request, view and template tests passed 439/439 at 2129dde0 (badcf397-3bba-4c67-9824-fddde436af5c).
  Guidance, search, radio and template tests passed 486/486 at dfc199ea (104d28bb-6688-4a72-8e26-7bc498559cd8). The
  revised Yes tooltip passed at 9f44caf6 (a3b716e5-5988-4613-8a3b-86543e59d6f7).
- Confirmation, cancellation and session tests passed 889/889 at 610f9ea3 (0ace18d5-e39a-4277-96e1-c842c71607db). At
  that revision `test-gui-e2e-smoke.py` passed 10 tests (cfa8b0a0-1d0c-458f-85c3-ff1b66c87ccc) and `gui-e2e-smoke.py`
  passed 48 steps including YOLO Replace (83718d04-9ac2-4b5a-8d14-4873c976265b). Headless Mutter skipped clipboard
  paste.
- Inspected and published 16 light and dark reference changes for disabled controls, launcher guidance and Replace. Full
  `check-gui-goldens.py` comparison passed at af77c8c3 (d6aab9af-ac82-4fad-8e57-a6b461355b22). Reused these checks where
  later edits left the behavior and scenes unchanged. The Enter guard and two transient notices don't appear in those
  scenes.
- Reproduced the Enter bug (8cb7fc5b-7b87-4f9b-810b-78930ede782a), reran the exact case after fixing it
  (334d9de6-912e-4c90-9a3a-1001dbe5179a), then passed 89/89 restart tests at 13006f39
  (9ced553d-3a4a-4dc8-b426-397d675ae14d). Both wording tests passed at 7ae884da (e6e4a37b-443a-48a5-8b79-3433f7ead02d),
  identical in content to the delivered tip.
- Formatting, test delay annotations, agent instructions, changelog fragments, TODO links, diff checks and spec checks
  passed (371 unrelated spec warnings). GUI Clippy on all targets with `--no-deps` passed at 13006f39 with no warnings
  in edited files. Strict `-D warnings` failed on existing large enums and cloned references in unchanged protocol and
  GUI code. I left those unrelated changes out. Skipped the full workspace suite because the changes affect launcher
  interactions and copy, covered by the targeted checks.

### Review gate

Each PR had an independent Astra medium review. Fixed effort button movement, advice for a locked agent, hover help and
screenshot differences. The whole-stack spec review at 6c3ad984 found the Enter bug and two incomplete rule summaries.
An independent delta review verified the repairs at 13006f39. Gemini 4 Neon High via Antigravity suggested two wording
improvements. Both went into #7518, keeping the explanation of which agents offer the model. I verified those final
wording and assertion changes locally through 9fdafe48. No outstanding findings.

### Landing

This was the only plan in the round. Main gained only plan records, including the queue update, this report and
approvals for other plans. All three patches matched the delivery, and the complete diff was byte for byte identical
after rebase. The goal was unchanged. No landing fixes were needed.

I skipped another interaction review and spec review on that basis. The execution log confirms both readers covered the
stack at `6c3ad984`. An independent review checked the Enter fix and the two corrected rule summaries at `13006f39`. The
final local check covered two messages and their matching assertions through `9fdafe48`.

I reused the recorded Linux runs listed above because the rebased tree at `dc3ad4bb` matched `9fdafe48` outside the plan
records. For `cargo nextest run --locked -p farhelm-gui --lib` I used the results at `2129dde0`, `dfc199ea`, `9f44caf6`
and `610f9ea3` only for cases unaffected by later edits. The 89 Restart tests at `13006f39` covered the Enter repair.
The two wording tests at `7ae884da` covered the final messages. The executor verified the tree match to the delivered
tip.

The smoke checks at `610f9ea3` still cover the confirmation actions. Clipboard paste remains unverified in that run. The
screenshot comparison at `af77c8c3` still covers the layout because the repaired Enter case and transient notices don't
appear in those scenes. I didn't repeat runtime tests or run the full workspace suite since the rebase introduced no new
behavior.

The following checks passed on the rebased stack. The spec checker reported 371 warnings and no errors.

`git diff --check origin/main HEAD && python3 -B scripts/spec-for check && python -B scripts/check-test-sleeps.py && cargo fmt --all -- --check && python3 scripts/check-agents-md.py && python3 -B scripts/todo-picker.py check && python3 releasing/check-changelog.py format && git diff --name-only --diff-filter=AM origin/main HEAD -- '*.md' | xargs dprint check`
