# Single-session Stop and suspend / Suspend silently drops without feedback when the user moves on during activity check

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

If you click Stop and suspend (or Suspend) on a sandbox or container session and switch sessions or press a key while
Farhelm checks host activity in the background, and that check finds a reason to ask for confirmation, the confirmation
does not open and nothing appears on the session row or header. The action vanishes silently while the billed sandbox
keeps running.

## Details

Bucket: `high` (borderline `high`/`other`; leaves a billed sandbox running with zero feedback after the user clicks Stop
and suspend; triage may lower to `other` if treated as minor UX). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Single-session Stop and suspend / Suspend silently drops without feedback when the user moves on during the activity check

Reviewer record `billing-stop-gui-and-bulk/f3` (finding, log line 6); location:
`crates/gui/farhelm-gui/src/session_list/environment.rs:502`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 (extended to sandbox header Stop and suspend and post-Stop
Suspend recovery in 82a0b97e2253e7871281e7e8d2fccbffb64572d3, #5797) Suggested bucket: high (could be other if
considered minor UX; leaves a billed sandbox running with zero feedback after user clicks Stop and suspend) Confidence:
confirmed proposed_drop: none possible_cover: R-54J4H (known gap on how waiting items announce themselves, though
hosts/lifecycle.rs and bulk_environment.rs both announce moved-on activity checks on their rows)

TLDR: If you click Stop and suspend (or Suspend) on a sandbox or container session and then switch sessions or press a
key while Farhelm checks the host's activity in the background, and that check finds a reason to ask for confirmation,
the confirmation does not open and nothing appears on the session row or header. The action vanishes silently while the
billed sandbox keeps running.

Details: In `crates/gui/farhelm-gui/src/session_list/environment.rs:495-511`, `begin_shown` runs an async
`GET /api/sessions?host=<id>` via `read_activity`. When `asks` is true, it invokes the caller's `ask` closure:

- `crates/gui/farhelm-gui/src/session_pane/header.rs:788-797`: calls `pane.ask(...)` and discards its `bool` return
  value (`let _ = pane.update(...)`).
- `crates/gui/farhelm-gui/src/session_list/menu.rs:1428-1440`: calls `list.ask_about_row(...)` and discards its `bool`
  return value (`let _ = asking.update(...)`).
- `crates/gui/farhelm-gui/src/session_list/outcome.rs:205-213`: calls `crate::prompt::ask(...)` and discards its
  `Option<LayerId>` return value.

When the user moved on (`R-8E0C9`) during the `read_activity` round-trip (e.g., clicked another session or pressed a
key), `prompt::ask_anchored` / `prompt::ask` rightly declines to open the layer (`R-V4P1S`), returning `None` / `false`.
Unlike `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:146-149` (which records `MOVED_ON`: "Session check finished in the
background. Choose Suspend again to confirm." on the host row) and `bulk_environment` (`R-BTHWQ`: "If the user moved on,
explain on the rows instead of asking or sending anything requiring consent (R-V4P1S)"), single-session `begin_shown`
discards the refusal and records nothing on the session row or header. (Similarly, if a launch starts on the host during
`read_activity`, `environment.rs:505` returns early without recording the reason on the row.)

This violates `CONTRACT/keyboard-focus.md` `R-V4P1S` ("The result shows up where it belongs (the session's row, a
question card on its session) or as a notice the user can click") and leaves the user with no indication that Stop and
suspend did not run and their sandbox is still running and billing.

How to verify: Inspect `crates/gui/farhelm-gui/src/session_list/environment.rs:495-511`,
`session_pane/header.rs:788-797`, `session_list/menu.rs:1428-1440`, and `session_list/outcome.rs:205-213`, and compare
against `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:140-150`. In a GPUI test, click `session-header-stop` on a
sandbox with 1 tab (or 2 running sessions), switch to another session or press a key before replying to
`GET /api/sessions?host=2`, reply 200, and observe no prompt opens, no POST is sent, and
`outcome::current_line("a", cx)` is `None`.

Fix: Have `ask` return whether the prompt opened (or distinguish moved-on as `hosts/lifecycle.rs` does with
`Asked::MovedOn`), and when the prompt does not open because the user moved on (and nothing is in flight on the session
key), record an explanatory note on `OpKey::session(&asked.key)` (preserving any existing `Tone::RecoverSuspend` /
`Tone::Notice` via `Operations::skipped` or similar so recovery isn't lost on the recovery-button path).

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `billing-stop-gui-and-bulk/f3` (finding), group `billing-stop-gui-and-bulk`, findings log line 6

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-actions-2/f2`, `gui-list-actions-3/f1`, `gui-list-core-1/l4`,
`gui-list-nav-1/f3`, `gui-session-pane-1/l3`, `gui-prompt-operations-2/f1`.

Found again by the whole-codebase review at 4e37eb7dfda23b360aa77897bab84c00336c7631, by several reviewers
independently. The defect is unchanged. This adds:

- Current lines: `begin_shown` is `crates/gui/farhelm-gui/src/session_list/environment.rs:468-528`. The callers that
  discard the result are `session_list/menu.rs:1429-1449`, `session_pane/header.rs:816-838` and
  `session_list/outcome.rs:201-217`. Hosts explains the case at `hosts/lifecycle.rs:69-72` and 239-252, the marked
  action at `session_list/bulk_environment.rs:566`.
- The window: GET /api/sessions is served from the helm's cache without waiting on a host (`list_sessions` in
  `crates/farhelm-helm/src/sessions.rs`) and is read out of order with commands, so the window is normally very short.
  No source limit makes it so when the helm is busy, and nobody measured it. The reviewers suggested other for this
  reason.
- Any key press or click inside Farhelm counts as moving on (R-8E0C9; `layers.rs:1378-1380`). Stop and suspend with tabs
  open always needs the question (`stop_asks`, `environment.rs:502`), so there every press inside the window is dropped.
  The header also opens nothing once another session is open (`header.rs:903-905`).
- The second silent exit, `environment.rs:515`: when `lifecycle_refusal`(asked.host) is set, for example because a
  launch on that host started during the read, the callback returns and discards the words it was just given ('A session
  is still starting on this host. Try again once it finishes.', `launcher/launch.rs:236-255`). A launch still being
  prepared does not hold the host yet, so it can reach that state while the read is out without any new input. The
  marked bar returns the same words as a reason (`bulk_environment.rs:98-99`). The send in `hosts/lifecycle.rs` is
  itself silent on a launch.
- The similar silent return in send (`environment.rs:792`) is a backstop. No shipped route was found that reaches it
  with a refusal, because the questions carry `disabled_while`(`lifecycle_refusal`) and `Prompt::answer`
  (`prompt.rs:835-866`) re-evaluates that at the press.
- Rules: besides R-V4P1S, R-97RYH says an action the user started is never lost silently. R-ETMN8 asks for the recheck,
  not for silence.
- Tests: `hosts/environment_tests.rs` `a_suspend_read_after_the_user_moved_on_says_so` covers the Hosts panel, and its
  doc says a silent drop 'would leave the user wondering what their press did'. Neither
  `session_list/environment_tests.rs` nor `session_pane/environment_tests.rs` covers a moved-on press or a launch
  starting during the read. `session_pane/environment_tests.rs:176`
  (`a_suspend_question_waiting_on_activity_does_not_follow_the_selection`) asserts that no layer opens and no Suspend is
  sent, and does not check that the user is told.
- Fix: a fix in the shared `begin_shown` covers all three callers: note the Hosts wording, or the refusal's words, on
  the session's key as `Work::Suspend` or `Work::StopAndSuspend`, unless other work holds the key.

Confidence: confirmed from source; not executed.
