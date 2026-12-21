# Async-opened single-session Stop and suspend / Suspend prompt starts focus on Confirm and omits presentation wait

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

When you trigger Stop and suspend (or Suspend) from a sandbox or container session's header, row menu, or post-Stop
recovery button, Farhelm checks host activity asynchronously before deciding whether to open a confirmation prompt. That
delayed prompt starts keyboard focus on the destructive Confirm button and does not wait for its first frame to appear
on screen, so an Enter or Space keystroke arriving as the activity check finishes immediately terminates the session's
agent, closes its terminal tabs, and suspends the environment before you ever see the prompt.

## Details

Bucket: `highest` (confirmed destructive-consent / process-loss route: accepting an unpresented keystroke on the focused
danger Confirm button immediately stops running agents and closes open terminal tabs before the prompt is shown). From
the trailing review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Async-opened Stop and suspend / Suspend question starts focus on Confirm and lacks wait_until_shown

Reviewer record `billing-stop-gui-and-bulk/f2` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/session_list/environment.rs:647`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 (expanded to header Stop and suspend and post-Stop Suspend
recovery in 82a0b97e2253e7871281e7e8d2fccbffb64572d3, #5797) Suggested bucket: highest Confidence: confirmed
proposed_drop: none possible_cover: none

TLDR: When you trigger Stop and suspend (or Suspend) from a sandbox/container session's header, row menu, or post-Stop
recovery button, Farhelm fetches host activity asynchronously before deciding whether to open a confirmation prompt.
Because that delayed confirmation starts focus on the confirming danger button and does not wait for its first frame to
be shown on screen, an Enter key arriving just as the background reply opens the prompt immediately stops the session's
agent and terminal tabs and suspends the environment before you ever see the prompt.

Details: In `crates/gui/farhelm-gui/src/session_list/environment.rs:463-516`, `begin_shown` dispatches an async
`GET /api/sessions?host=<id>` (`read_activity`) for both `Verb::StopAndSuspend` and `Verb::Suspend` (invoked by the
session header's Stop and suspend button added in #5797 at `session_pane/header.rs:740-744`, the post-Stop Suspend
recovery button added in #5797 at `session_list/outcome.rs:199-214`, the header's Suspend button, and the row menu's
Suspend / Stop and suspend items). When the async read completes and `asks` is true (e.g., another session is working,
status is unknown/stale, listing is truncated/failed, or open tabs require confirmation), it opens
`environment::question(&asked, ui)`.

In `crates/gui/farhelm-gui/src/session_list/environment.rs:647-670`, `environment::question` builds the
`Question<Asked>` with neither `.starts_on_cancel()` nor `.wait_until_shown()`. Consequently, in
`crates/gui/farhelm-gui/src/prompt.rs:1870-1890` (`build`), `start` is `confirm_focus` (the danger `Stop and suspend` /
`Suspend` button) and `wording == 0 == drawn_wording`, so `Prompt::answer` (`prompt.rs:847`,
`let unseen = self.wording != self.drawn_wording`) immediately accepts `Enter`/`Space` or clicks on the confirming
button before the prompt's first frame has ever been presented on screen (`when_shown`).

This violates:

- `CONTRACT/keyboard-focus.md` `R-DJG9G` ('If the user has not moved on, a result may take focus and lands somewhere
  safe: a new session's terminal, or a question's harmless answer (Cancel), never the risky one.' / 'Questions that
  arrive later always start on their harmless answer.');
- `CONTRACT/helm-connection.md` `R-XRNS6` ('destructive confirmations and launches that retire a session act only on the
  action and consent already shown');
- `CONTRACT/destructive-consent.md` `R-MSEN9` ('A destructive confirmation authorizes only what the prompt on screen at
  the click said').

Note that `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:209` (Hosts -> Suspend, after the same `read_activity` read)
already calls `.starts_on_cancel()`, though it also omits `.wait_until_shown()`. Because Stop and suspend is destructive
(terminating the agent/shell and closing all open terminal tabs in addition to suspending the host) and is now the sole
stop control on session-owned sandboxes (#5797), accepting an unpresented keystroke on the focused danger Confirm button
is a direct destructive-consent / process-loss route (`highest`).

How to verify: Inspect `crates/gui/farhelm-gui/src/session_list/environment.rs:495-511, 647-670` and
`crates/gui/farhelm-gui/src/prompt.rs:365-378, 847, 1870-1890`. In a GPUI test, trigger `session-header-stop` on a
sandbox with 1 tab or 2 sessions, reply to `GET /api/sessions?host=2`, and before calling `show_next_frame`, observe
`focused_id(cx) == Some("prompt-confirm")` and dispatch `keys(cx, "enter")` — `POST /api/sessions/a/stop-and-suspend` is
sent immediately without the prompt ever being presented.

Fix: Add `.wait_until_shown()` (and `.starts_on_cancel()` per `R-DJG9G`, matching `hosts/lifecycle.rs:209`) to
`environment::question` in `crates/gui/farhelm-gui/src/session_list/environment.rs:647-670` (and add
`.wait_until_shown()` to `hosts/lifecycle.rs:209` as well so pointer clicks before first presentation are also gated).

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `billing-stop-gui-and-bulk/f2` (finding), group `billing-stop-gui-and-bulk`, findings log line 5
