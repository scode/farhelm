# Clicking another session or shell tab wipes the kept slash pick before the switch occurs, letting Enter run Farhelm's `/clear` on return

Reviewed commit: 609f0cbc0a479a5147b9b54cba4ed522eeacfcee

## TLDR

If you pick an agent's `/clear` (or another command) from the slash menu over `/clear`, then click another session in
the sidebar or a shell tab to switch away and later come back, pressing Enter immediately runs Farhelm's
`/clear`—discarding your queued prompts and clearing the conversation—instead of refusing the lost pick. The menu closes
on mouse-down before the click finishes switching away, so a single frame renders in between and misclassifies the
session/tab switch as an explicit menu dismissal.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Clicking another session or shell tab wipes the kept slash pick before the switch occurs, letting Enter run Farhelm's `/clear` on return

Reviewer record `slash-menu-navigation-and-picks/f4` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:954-970`.

Reviewed commit: 609f0cbc0a479a5147b9b54cba4ed522eeacfcee Suggested bucket: highest (normal pointer click to switch
sessions or tabs wipes the preserved slash pick, so returning to the session and pressing Enter runs Farhelm's `/clear`,
discarding queued prompts and starting a new conversation in place of the agent's `/clear` or another picked command).
Confidence: confirmed proposed_drop: none possible_cover: none TLDR: If you pick an agent's `/clear` (or another
command) from the slash menu over `/clear`, then click another session in the sidebar or a shell tab to switch away and
later come back, pressing Enter immediately runs Farhelm's `/clear`—discarding your queued prompts and clearing the
conversation—instead of refusing the lost pick. The menu closes on mouse-down before the click finishes switching away,
so a single frame renders in between and misclassifies the session/tab switch as an explicit menu dismissal. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b`:

1. Commit `609f0cbc` added `PromptDraft::pick` and `Slash::lost` so that switching away from a direct-agent session
   (whether the view is parked under R-CZFGC or recreated from `PromptDraft`) preserves the menu's pick as a lost pick
   rather than letting Enter fall back to Farhelm's `/clear` (R-51AQN, R-F8PMQ; see
   `a_view_made_again_keeps_the_menus_pick` in `direct_agent/tests.rs:11157-11220`).
2. Both sidebar session rows (`crates/gui/farhelm-gui/src/session_list/row.rs:528-542`, calling `selection::switch_to`)
   and terminal tab buttons (`crates/gui/farhelm-gui/src/terminal/set.rs:1801-1805`, calling `set.choose`) switch on
   `.on_click(...)` (`MouseUp`), NOT on `MouseDown`.
3. However, the slash-command popover's outside-press handler in `crates/gui/farhelm-gui/src/layers.rs:2628-2638` closes
   the popover on `MouseDown` (`on_mouse_down_out` -> `close_as`) and notifies the stack, scheduling a redraw.
4. In a normal pointer click (typically 50–150 ms between `MouseDown` and `MouseUp`, spanning multiple 60 Hz frames),
   GPUI redraws while the mouse button is still held down on the sidebar row or shell tab button. During that frame, the
   current `DirectAgentView` is still mounted and its editor anchor is still drawn
   (`anchor.drawn_bounds().is_some() == true`).
5. `DirectAgentView::render` (`view.rs:4728-4741`) calls `self.slash.follow(window, cx)` (`slash.rs:954-970`), which
   sees `self.is_open == false` and `anchor_drawn == true`, returns `Some(Closed::ByUser)`, clears `self.highlighted`,
   sets `self.dismissed = true`, and calls `self.keep_draft(cx)` (`view.rs:4739`), which overwrites `PromptDraft::pick`
   with `None`.
6. When `MouseUp` arrives and `.on_click(...)` switches to the other session or shell tab, neither the parked view nor
   `PromptDraft` carries the pick anymore. Returning to the session and pressing Enter runs Farhelm's `/clear`
   (discarding queued prompts and opening a new conversation).
7. Notably, this also creates a timing-dependent split: an instantaneous (<1 frame) click switches before `render` runs
   and preserves `lost_pick`, while an ordinary >16 ms click wipes it. The unit tests
   (`a_view_made_again_keeps_the_menus_pick`) missed this because they call `h.remount()` directly rather than
   simulating a pointer click on a session row or shell tab. Caveats: `Slash::follow`'s doc comment (`slash.rs:939-945`)
   treats an outside press as a user dismissal (`Closed::ByUser`). If the user deliberately clicks neutral empty space
   in the transcript to dismiss the menu without switching away, treating it as a dismissal makes sense; clicking a
   control outside the pane (a sidebar session or shell tab) is intended to switch away, not to authorize Farhelm's
   `/clear` over a previously picked agent command. Even if outside-press dismissal were argued to be intended for
   non-switching clicks, it directly defeats the stated goal of commit `609f0cbc` for the primary pointer path of
   switching sessions and tabs. How to verify: In a test with a session pane/sidebar (or tab strip), pick agent `clear`
   over `/clear`, dispatch `MouseDown` on a shell tab button (or another session row), render one frame (`redraw`),
   dispatch `MouseUp` on that button to switch away, switch back to the agent tab/session, and observe
   `view.lost_pick(cx)` is `None` and Enter sends `DirectAgentInput::NewConversation`. Fix: Either treat outside-press
   closes of the slash menu as non-dismissing for conflicting picks (only explicit Escape dismisses a conflicting pick,
   or distinguish Escape from outside-press in `layers`), or do not drop a conflicting pick on an outside press
   (requiring either Escape or an edit to let the draft stand in for a conflicting pick).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-navigation-and-picks/f4` (finding), group `slash-menu-navigation-and-picks`, findings log line 11
