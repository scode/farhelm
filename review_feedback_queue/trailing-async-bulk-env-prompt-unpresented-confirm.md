# Async-opened bulk Suspend / Stop and suspend prompt starts focus on Confirm and omits presentation wait

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81

## TLDR

When you trigger bulk Stop and suspend (or bulk Suspend) from marked sessions, Farhelm queries host activity over the
network before opening the confirmation dialog. When the dialog arrives asynchronously, it places keyboard focus
directly on the destructive Stop and suspend (or Suspend) button and accepts activation before its first frame is drawn
on screen, so an Enter or Space keystroke arriving right as the activity read finishes immediately stops running agents,
closes open terminal tabs, and suspends all listed environments without you ever seeing the prompt.

## Details

Bucket: `highest` (confirmed destructive-consent / process-loss route: accepting an unpresented keystroke on the focused
danger Confirm button immediately stops running agents and closes open terminal tabs across every listed host before the
prompt is shown). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Async bulk Suspend / Stop and suspend prompt omits starts_on_cancel() and wait_until_shown(), letting an unpresented Enter/Space immediately stop agents and close terminal tabs

Reviewer record `bulk-env-gui/f3` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:726-739`.

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81 Suggested bucket: highest Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: When you trigger bulk Stop and suspend (or bulk Suspend), Farhelm first queries host activity over the network
before opening the confirmation dialog. When the dialog arrives asynchronously, it puts keyboard focus directly on the
destructive "Stop and suspend" (or "Suspend") button and accepts activation before its first frame is even drawn on
screen. An Enter or Space keystroke arriving right as the activity read finishes immediately stops running agents,
closes open terminal tabs, and suspends all listed environments without the user ever seeing the prompt.

Details:

- In `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:451-568`, `bulk_environment` dispatches async
  `GET /api/sessions?host=<id>` reads (`read_host_activity`), and when the last read settles, `after_activity` calls
  `prompt::ask_rewordable(question(value.clone()), ...)`.
- In `bulk_environment.rs:726-739`, `question()` constructs
  `Question::new(title, Answer::new(label, ..., Tier::Danger), value)` and omits BOTH `.starts_on_cancel()` and
  `.wait_until_shown()`.
- In `crates/gui/farhelm-gui/src/prompt.rs:1870-1895`, omitting `.starts_on_cancel()` sets
  `start = confirm_focus.clone()`, and omitting `.wait_until_shown()` initializes `wording = 0 == drawn_wording`.
- In `crates/gui/farhelm-gui/src/layers.rs:1412`, `layers::open_dialog` synchronously calls
  `focus::enter_layer(start, window, cx)`, moving keyboard focus immediately onto `confirm_focus` (`prompt-confirm`) as
  soon as `after_activity` opens the dialog.
- In `prompt.rs:845`, `Prompt::answer` checks `let unseen = self.wording != self.drawn_wording;`, which is `false`
  immediately upon open because both are `0`. Thus any `Enter` or `Space` arriving before the dialog's first frame is
  presented (or before the user reacts to the newly arrived dialog) immediately triggers `Which::Confirm` and dispatches
  `POST /api/hosts/{id}/stop-and-suspend` (terminating live agents and closing open terminal tabs across every listed
  host and freezing unmarked sessions) or `POST /api/hosts/{id}/suspend`.
- This violates:
  - `CONTRACT/keyboard-focus.md` `R-DJG9G`: "If the user has not moved on, a result may take focus and lands somewhere
    safe: a new session's terminal, or a question's harmless answer (Cancel), never the risky one." / "Questions that
    arrive later always start on their harmless answer." (Compare `hosts/lifecycle.rs:209`, which calls
    `.starts_on_cancel()` for Hosts' async Suspend prompt.)
  - `CONTRACT/helm-connection.md` `R-XRNS6`: "A key or click may act before a frame shows an arriving background update,
    but destructive confirmations and launches that retire a session act only on the action and consent already shown."
  - `CONTRACT/destructive-consent.md` `R-MSEN9`: "A destructive confirmation authorizes only what the prompt on screen
    at the click said."
- Note also: `bulk_environment_tests.rs:537,592,696,742` and `context_menu_tests.rs:384` explicitly assert
  `focused_id(cx).as_deref() == Some("prompt-confirm")` immediately after `answer(...)`, pinning this unsafe starting
  focus.
- Compounding interaction with `f1`: during the async `CHECKING` read on the marked bar, `.disabled(disabled)` drops
  focus off the bar button, and then `after_activity` pulls focus onto `prompt-confirm`.
- Verification: Mark a session with an open terminal tab on a sandbox, invoke
  `bulk_environment(..., Verb::StopAndSuspend, ...)`, answer `GET /api/sessions?host=2`, and deliver `Enter` before
  drawing a frame (or immediately after). Observe `POST /api/hosts/2/stop-and-suspend` is sent immediately without
  Cancel catching `Enter` and without waiting for the prompt's first frame.
- Fix: Chain `.starts_on_cancel()` and `.wait_until_shown()` on `Question::new(...)` in `bulk_environment.rs:726-739`,
  and update the tests in `bulk_environment_tests.rs` and `context_menu_tests.rs` to assert initial focus on
  `prompt-cancel` and verify an unshown `Confirm` is ignored until the first frame is presented.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-env-gui/f3` (finding), group `bulk-env-gui`, findings log line 13
