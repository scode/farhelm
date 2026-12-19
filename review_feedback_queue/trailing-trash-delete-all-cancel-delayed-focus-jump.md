# Cancelling Trash Delete all jumps focus asynchronously onto an unconfirmed entry Delete button after 400 ms

Reviewed commit: a03284c3dbfbdce0be79d94d6e0c4eb342a714c1

## TLDR

On macOS (where clicks do not move focus to buttons), if keyboard focus is on an individual archived checkout's Delete
or Retry button when you click Delete all (or a host's Delete all on), cancelling or dismissing the confirmation does
not return focus immediately. Focus stays or lands on another control (such as Close, with a visible focus ring, or the
dialog container) during the 400 ms settle pause, then jumps onto the individual checkout's immediate, unconfirmed
permanent Delete button 400 ms later with no presentation guard, so pressing Enter or Space right after the jump
permanently deletes that archived checkout. A matching delayed focus jump also happens when prior focus was on another
host's Delete all on button that became unavailable during a background refresh.

## Details

Bucket: `highest`. Borderline `highest`/`high` — placed in `highest` under the unattended bucketing rule because a
delayed 400 ms focus jump from a visibly focused control (such as Close) onto an immediate, unconfirmed
permanent-deletion button with no post-jump presentation guard creates an established route to accidental permanent
deletion of an archived checkout containing user-owned work. Triage can move it to `high` if it judges the accidental
Enter/Space press after the 400 ms jump too narrow. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Cancelling Trash Delete all when prior focus was a disabled entry Delete or another host's Delete all leaves focus elsewhere and jumps it asynchronously once enabled (including onto unconfirmed permanent Delete after 400 ms)

Reviewer record `direct-agent-and-trash-focus/l3` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/trash/dialog.rs:274`.

- Reviewed commit:
  `a03284c3dbfbdce0be79d94d6e0c4eb342a714c1 (also present at pinned tip 9236782a9d43bff28bef935e336314d2cd6887aa)`
- Suggested bucket: highest (borderline between `highest` and `high`: the delayed 400 ms focus jump from a visibly
  focused control like `Close` onto an immediate, unconfirmed permanent-deletion button with no post-jump presentation
  guard creates an established route to accidental permanent deletion of an archived checkout containing user-owned
  work; surfacing the higher bucket per `review_feedback_queue/AGENTS.md`, "Priority buckets". If triage judges the 400
  ms jump requires an unlikely accidental Enter/Space press, it would move to `high`).
- Confidence: confirmed (all code paths verified directly in source; not executed).
- `proposed_drop`: none
- `possible_cover`: none

1. Entry Delete / Retry button case (deterministic on every cancel/dismiss; Turn 2 verified every step in source):
   - Each archived checkout's Delete/Retry button (`crates/gui/farhelm-gui/src/trash/dialog.rs:943-953`) is built with
     `Button::new(...)` without `.focus(...)`, so `Button::render` allocates a persistent keyed `FocusHandle` with
     `tab_stop(true)` via `focus::control_handle` (`crates/gui/farhelm-gui/src/components/button.rs:992-998`,
     `crates/gui/farhelm-gui/src/focus.rs:1983-1991`). Crucially, `focus::control_handle` runs unconditionally on every
     render BEFORE `if enabled` (`components/button.rs:1447`), so the keyed `FocusHandle` stays alive while disabled and
     `WeakFocusHandle::upgrade()` always succeeds.
   - When focus sits on that entry button and the user clicks Delete all or a host's Delete all on under the macOS click
     rule (`click_focuses_controls == false`), `TrashDialog::prior_focus` (`trash/dialog.rs:274-292`) captures the entry
     button's `FocusHandle` as `prior` and passes it to `prompt::ask_inline_returning_to` and `Asked.prior`
     (`trash/dialog.rs:210-243`).
   - While the confirmation is open, `deletes_allowed` is `false` (`trash/dialog.rs:490-494`), so the entry button is
     rendered `.disabled(true)` (`trash/dialog.rs:951`). Disabled buttons skip `focus::track`
     (`components/button.rs:1447-1461`), so `layer.contains(&prior, window)` is `false`.
   - When the user cancels or dismisses the confirmation, `Prompt::close` (`prompt.rs:969-974`) or
     `TrashDialog::dismissed` (`trash/dialog.rs:307-318`) calls `focus::focus_in_layer(&prior, &mark, window, cx)`.
     Because `prior` is not tracked in the current frame, `in_layer` returns `InLayer::Wait` (`focus.rs:810-831`) and
     `focus_in_layer` parks `state.pending = Some(Pending { target: prior, chosen: mark })` (`focus.rs:674-685`).
   - On the next frame, `self.asked` clears (`trash/dialog.rs:483-485`), changing `layout(snapshot, question)`
     (`trash/dialog.rs:329-330, 359`), so `self.fence` sets `self.settled = false` and starts the 400 ms `SETTLE` timer
     (`trash/dialog.rs:338-346`). Thus `deletes_allowed` stays `false` and the entry button stays `.disabled(true)`
     (untracked) for 400 ms across all three dismiss paths:
     - Escape on `prompt-confirm`: `prompt-confirm` vanishes and `focus::recover` (`focus.rs:1969-1979`) runs
       `apply(Move::Recover(&target))`, moving focus to the closest remaining enabled control while explicitly
       preserving `state.pending` (`focus.rs:1485-1511`: `if !matches!(target, Move::Recover(_))`).
     - macOS click on `Cancel`, `Close`, or header close: the press lands on the dialog container (`OnPress::Focus`),
       leaving focus on the container while `state.pending` waits.
     - Tab from `prompt-confirm` to `trash-close` then Escape (`TrashDialog::dismissed`): `trash-close` does not vanish
       so recovery does not run, leaving focus visibly on `trash-close` (with its keyboard focus ring) while
       `state.pending` waits.
   - 400 ms later, the `SETTLE` timer fires (`trash/dialog.rs:341-345`), setting `self.settled = true` and redrawing the
     entry button enabled (`focus::track` -> `record()`). `record()` sees `state.pending` matches the entry button
     (`focus.rs:1157-1161`) and queues `window.defer(cx, apply_pending)`. Immediately after the frame swaps in,
     `apply_pending` (`focus.rs:843-858`) checks `has_moved_on` (still `false`) and calls
     `apply_and_reveal(Move::To(&entry_delete_focus))`, jumping focus onto the immediate permanent Delete button
     (`R-HVZFM`).
   - No `ActionFrame` / `when_shown` presentation guard intervenes: `activate_on_enter_or_space`
     (`crates/gui/farhelm-gui/src/components/mod.rs:457-473`) invokes `Handles::delete` (`trash/dialog.rs:423-444`)
     directly on any fresh Enter or Space press, and because `dialog.settled` is `true` and `dialog.open_question(cx)`
     is `None`, it immediately dispatches `button.delete(host, &id, cx)` with no confirmation.

2. Non-asking host "Delete all on" button case:
   - `TrashDialog::asked_by` (`trash/dialog.rs:119-121, 244, 556`) and `host_section` (`trash/dialog.rs:731-738`) still
     only keep the _asking_ host's button `.busy(unavailable)` instead of `.disabled(unavailable)` (left over from
     before #5683, when the asking button was always the return target). If prior focus was Host A's "Delete all on" and
     the user macOS-clicked global Delete all or Host B's "Delete all on", and Host A becomes unavailable during the
     question (e.g. a background re-read), Host A is `.disabled(true)` on cancel. The same `InLayer::Wait` ->
     recovery/stale-focus -> delayed jump occurs whenever Host A's refresh finishes.

Violates `CONTRACT/checkouts-trash.md` (`R-SD38R`: cancelling or dismissing returns focus to where it was before it
opened) and `CONTRACT/keyboard-focus.md` (`R-DK175`, `R-1AA63` / `R-DJG9G`: delayed jump onto an unconfirmed destructive
control after focus visibly sat on another control).

How to verify: In an in-process GPUI test in `crates/gui/farhelm-gui/src/trash/dialog/tests.rs` (with
`set_click_focuses_controls(false)` and normal settle pause, not `without_pause`), Tab to `trash-entry-delete-1-c1`,
click `trash-delete-all`, then either press Escape (or Tab to `trash-close` and press Escape): observe focus immediately
after Escape is NOT `trash-entry-delete-1-c1` (it is on the recovered control or `trash-close`), then advance the clock
by `SETTLE` (400 ms) and observe focus jump onto `trash-entry-delete-1-c1`, where pressing Enter immediately sends the
unconfirmed delete request. For Case 2, focus `trash-host-delete-1`, set macOS click rule, click `trash-delete-all`,
trigger a re-read on host 1 (`host.pending = true`), press Escape, and observe `trash-host-delete-1` is disabled and
focus recovers elsewhere rather than returning busy to `trash-host-delete-1`.

Fix: Keep the control `prior` points to focusable via `.busy(unavailable)` (like `delete_all` and `asked_by` already do,
for both the prior host's "Delete all on" button and the prior entry's Delete/Retry button while held/settling — keeping
only that specific `prior` handle busy so `R-A06TZ`'s scroll-stop invariant still holds when all actions are
unavailable), OR ensure `TrashDialog` does not leave a `Pending` focus move dangling across an async settle/refresh
timer when the prior control is unavailable on the close frame (keeping `prior` busy lets `focus_in_layer` land
immediately on the close frame as `cancelling_returns_focus_to_delete_all_while_it_is_unavailable` requires).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-and-trash-focus/l3` (finding), group `direct-agent-and-trash-focus`, findings log line 10
