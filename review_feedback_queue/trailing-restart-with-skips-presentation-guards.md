# Restart with skips availability and template-revision presentation guards

Reviewed commit: 15726900db24ed1587c33ce0fa48af6d5b0fc977

## TLDR

In Restart with on a working agent, pressing Space or Enter on a visually refused "Stop and restart" button right as a
waiting template applies or another operation finishes — or clicking right after a template shortcut applies — can stop
and restart the working agent before the applied template or available button reaches the screen.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Restart with skips availability and template-revision presentation checks

Reviewer record `visible-ctrl/f3` (finding, log line 3); location: `crates/gui/farhelm-gui/src/launcher/view.rs:1472`.

Reviewed commit: 15726900db24ed1587c33ce0fa48af6d5b0fc977 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: In Restart with on a working agent, pressing Space or Enter on a visually refused "Stop
and restart" button right as a waiting template finishes applying — or right as another operation on that session
finishes — can immediately stop and restart the working agent before the applied template or available button reaches
the screen. A click before redraw after a template applies can also stop and restart with the unseen template settings.
Details: Commit 15726900db24ed1587c33ce0fa48af6d5b0fc977 extended `SourceAction`
(`crates/gui/farhelm-gui/src/launcher/view.rs:586-591`) with `replace_available` and `template_revision` so
`Replace with` waits for presentation whenever availability flips from refused/busy to available or a template batch
applies. However, all three guards are restricted to `source.delete.is_some()`, which is always `false` for
`Mode::RestartWith(_)` (where `SourceConsent` has `stop_working: true, delete: None`): (1) `Launcher::apply_now`
(`view.rs:1159-1167`) only increments `self.replace_template_revision` (and withdraws `hook_question`'s launch) when
`source.delete.is_some()`. (2) `Launcher::render` (`view.rs:2630-2639`) computes
`replace_available: source.delete.is_some() && refusal.is_none() && !launch_busy`, which is unconditionally `false` in
`RestartWith`. (3) `Launcher::shown_consent` (`view.rs:1472-1480`) skips both `template_revision` and
`replace_available` checks whenever `action.consent.delete.is_none()`. Concrete trigger routes (source-verified, not
executed): Route A (template repair): Open Restart with on a working agent (`stop_working: true`) while the catalog read
is pending; initially `refusal(cx)` is `Some(...)` because no setting has changed yet (R-RXD4A). Click `launcher-launch`
("Stop and restart") to read the refusal; focus lands on `launcher-launch` and `source_frame` presents
`SourceAction { consent: { stop_working: true, delete: None }, replace_available: false, template_revision: 0 }`. Press
the quick-launch chord (queues a template that edits permissions/model/effort). When the catalog reply arrives,
`apply_now` applies the template so `refusal(cx)` becomes `None`, without incrementing `replace_template_revision`. On
the next redraw, `SourceAction` is unchanged, so `source_frame.capture` (`prompt.rs:1241-1247`) reuses the already-shown
`ShownAction` (`shown() == Some(...)`). A Space or Enter before presentation calls `shown_consent` -> returns
`Some(SourceConsent { stop_working: true, delete: None })` -> `press_at` sends `POST /api/sessions/<id>/restart` with
`stop_if_running: true` and the unseen template edits while the user still sees a refused button. Route B (busy source):
Open Restart with on a working agent, make an edit while another operation holds `OpKey::session(<id>)` (`refusal(cx)`
is `Some("Wait for this session's other operation to finish")`), click `launcher-launch`, and when that operation
finishes press Enter/Space before presentation — `SourceAction` never changed, so `Stop and restart` fires immediately
against the working agent. Route C (pre-redraw click after template): On a valid Restart with draft, a template shortcut
applies (e.g. changing permissions/model) and a click hits the pre-redraw `launcher-launch` handler; because
`template_revision` was not bumped and `shown_consent` ignores it, the click stops and restarts the working agent with
the unseen template settings. Violates R-MSEN9, R-6S5D7, R-DT3YT, and R-TS3VJ (`CONTRACT/destructive-consent.md`,
`CONTRACT/sessions-lifecycle.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`). Verification: mirror
`replace_waits_for_the_template_repair_to_be_shown`, `replace_with_waits_while_its_source_is_busy`, and
`replace_ignores_a_click_on_codex_after_a_template_selected_bash`
(`crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs`) for `Mode::RestartWith` on a working session. Fix: apply
the availability (`refusal.is_none() && !launch_busy`) and `template_revision` checks (and `hook_question` withdrawal if
reachable) to `Mode::RestartWith` (at least whenever `source.stop_working`, or for both `ReplaceWith` and `RestartWith`
uniformly via `source.delete.is_some() || source.stop_working`), not only `source.delete.is_some()`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `visible-ctrl/f3` (finding), group `visible-ctrl`, findings log line 3
