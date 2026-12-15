# Slash menu click handler (`press_slash_menu`/`click_slash_entry`) accepts clicks on a dirty, unshown frame where `/clear` shifted under the pointer

Reviewed commit: 8e579494f82e64e750bbf0a7b61426e0a5cf7a53

## TLDR

Because the slash menu is anchored at its bottom above the editor, when the agent withdraws a command the menu shrinks
downward and moves `/clear` down into the screen coordinates where an agent command used to sit. If any key event (such
as a key release or modifier change) causes GPUI to draw that shorter menu before it is presented on screen, a click
aimed at the agent command still shown on screen hits `/clear` in the unshown frame and immediately discards queued
prompts and opens a new conversation.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Related / `possible_cover`: `trailing-slash-default-live.md` (`plans/queue/direct-agent-slash-menu-origin.md` PR 01)
covers Enter on an unpresented default highlight and `trailing-clear-stale-click.md`
(`plans/queue/direct-agent-clear-recovery.md`) covers clicks after reconnect; neither covers
`press_slash_menu`/`click_slash_entry` acting on a dirty unshown frame drawn early by a key event after
`SessionMetaUpdated` shrinks the menu downward.

### Slash menu click handler (`press_slash_menu`/`click_slash_entry`) accepts clicks on a dirty, unshown frame where `/clear` shifted under the pointer

Reviewer record `slash-menu-navigation-and-picks/f2` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1075-1090`.

Reviewed commit: 8e579494f82e64e750bbf0a7b61426e0a5cf7a53 Suggested bucket: highest (note: requires a background
`SessionMetaUpdated` shrinking the menu plus any key event triggering GPUI's pre-key dirty draw before presentation
while the user clicks; the route is established in shipped code and runs `/clear`—discarding queued prompts and starting
a new conversation—where the user clicked a different agent command shown on screen). Confidence: confirmed
proposed_drop: none possible_cover: none TLDR: Because the slash menu is anchored at its bottom above the editor, when
the agent withdraws a command the menu shrinks downward and moves `/clear` down into the screen coordinates where an
agent command used to sit. If any key event (such as a key release or modifier change) causes GPUI to draw that shorter
menu before it is presented on screen, a click aimed at the agent command still shown on screen hits `/clear` in the
unshown frame and immediately discards queued prompts and opens a new conversation. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b`:

1. The slash menu is anchored above the editor (`Anchor::capped_to_room_above` -> `Placement::Above`, `slash.rs:870`,
   `layers.rs:726-732`). When the menu has fewer rows than `MENU_MAX_HEIGHT` (260 px), its bottom stays fixed above the
   editor while its top moves down whenever the agent withdraws a command. For example, over `/cl` listing `/clear` (row
   0), `clean` (row 1), and `cleanup` (row 2), withdrawing `cleanup` shifts `/clear` down into the exact pixel bounds
   previously occupied by `clean`.
2. In GPUI (`gpui-pre-0.3.12/src/window.rs:6293-6296`), `Window::dispatch_key_event` (handling `KeyDown`, `KeyUp`, and
   `ModifiersChanged`) calls `self.draw(cx)` when `self.invalidator.is_dirty()`, replacing `self.rendered_frame`
   (including hitboxes and mouse listeners) WITHOUT presenting the frame to the screen. Subsequent mouse events
   (`window.rs:6213-6247`) hit-test and dispatch listeners against `self.rendered_frame`.
3. In `SlashMenu::render` (`slash.rs:1406-1421`), `list.on_mouse_down` passes `DrawnIn { draft: shown.draft.clone() }`
   to `DirectAgentView::press_slash_menu` (`view.rs:2691-2702`) -> `Slash::press` (`slash.rs:1075-1078`). `Slash::press`
   checks only `self.is_open(window, cx) && drawn_in.draft == draft`, and `Slash::release` (`slash.rs:1087-1090`) checks
   only `self.is_open(window, cx) && pressed.as_deref() == Some(draft)`. Neither checks whether the frame being clicked
   was actually presented (`self.presented` / `prompt::when_shown`), even though commits 7be36015 and f20848fc already
   record `self.presented` (`Frames`) via `prompt::when_shown` to guard arrows and Enter against the exact same
   unshown-frame hazard (R-G9KB0, R-TS3VJ).
4. Unlike `R-5NHH8`/`R-XRNS6` (which allow an action to act on the already-shown frame before a background update
   appears), here the click acts on a newly drawn, unshown layout that replaced the row under the user's cursor, running
   a destructive `/clear` the user never saw at those coordinates (violating R-G9KB0, R-TS3VJ, and R-DT3YT). Caveats:
   Triggering this requires `SessionMetaUpdated` changing the menu's row layout, a key event
   (`KeyUp`/`KeyDown`/`ModifiersChanged`) causing GPUI to draw the dirty frame early, and the pointer press+release
   landing before the next presentation. How to verify: Draw `/cl` with `/clear`, `clean`, `cleanup`, show the frame,
   record `clean`'s center `at`, deliver `SessionMetaUpdated` withdrawing `cleanup`, dispatch a harmless key event
   (e.g., `ModifiersChanged` or `KeyUp`) so GPUI draws the 2-row frame without calling `show_next_frame`, then dispatch
   `MouseDown` + `MouseUp` at `at`: `click_slash_entry` executes `DirectAgentInput::NewConversation`. Fix: Guard
   slash-menu row presses/clicks with a shown-frame check (e.g., attach a `ShownAction` / `prompt::when_shown` gate to
   the drawn menu frame or verify in `Slash::press` that the frame's `Rows` and scroll offset match `self.presented`,
   refusing a press on an unshown layout change).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-navigation-and-picks/f2` (finding), group `slash-menu-navigation-and-picks`, findings log line 3
