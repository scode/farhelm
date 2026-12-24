# The close-tab shortcut can end a shell in a session that has come back but is not on screen yet

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user leaves a directly integrated agent's session while it is still sending a prompt, with one of its shell tabs
showing. Later the session they are in is deleted from elsewhere, and Farhelm switches back to the first one by itself.
If they press the close-tab shortcut at that moment, it acts on the shell tab of the session that just came back, which
they have not seen yet. With Skip session confirmations on, that shell and everything it runs end without a question.

## Details

Bucket: `highest`. A shell and everything it runs can be ended unasked in a session the user was not shown. It needs a
parked session with a shell tab chosen, skipped confirmations and a press within about one frame of the switch; rarity
does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-set-2/f7`, `gui-prompt-operations-1/f4`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: `trailing-session-switch-keeps-shell-tab-link-press.md` has the same function,
`SessionPane::park`, leaving another piece of the shown shell tab's state behind (a held link press). Its fix, calling
`tab_hidden` on the shown terminal, would not clear `shown_choice`. `R-5NHH8` accepts early input in general, but
`R-YT23K` keeps guards the spec names, and `R-M0DN7` names this one.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2773`

close_shown (set.rs:2767) trusts shown_choice, whose snapshot becomes 'shown' one frame after it is first drawn and
stays so for as long as later draws capture an equal value (ActionFrame::capture, crates/gui/farhelm-gui/src/prompt.rs,
'return last.clone()'). Nothing clears it when the strip stops being drawn: ActionFrame::clear is never called on it,
and set.rs:2053 is its only writer. An ordinary session gets a new TerminalSet each time it opens, so its record starts
empty. SessionPane::park (crates/gui/farhelm-gui/src/session_pane.rs:674) instead keeps the same set while another
session is open, and sync mounts that very set again (session_pane.rs:561-568). Its record still says the old tab is on
screen. If the tab, its name, its x and the skip setting are unchanged, the first draw after the return reuses that
snapshot. GPUI makes such a draw just to dispatch a key (vendor/gpui/src/window.rs:7249-7251), so the guard passes for a
frame the user has not seen.

Route: the set is parked when its agent surface holds submitted work, or a note naming an unsent prompt, as the
selection moves on. The return can be the user's own choice or an automatic one: the open session's removal selects the
next session, and sync does not distinguish the two when it takes the parked set. The shortcut is Ctrl+Shift+W on Linux
and Cmd+W on a Mac. With questions on, it asks about the unseen tab instead of closing it.

Why it is wrong: R-M0DN7 (CONTRACT/terminal-tabs.md) says the chord does nothing 'when the tab it would close was drawn
but is not yet on screen', and why: 'closing one the user never saw can end its processes unasked'. R-TS3VJ
(crates/gui/farhelm-gui/src/prompt/CONTRACT.md:189) names this chord as such a handler.

Verify: by source as above; not run. A GUI test could park a direct-agent session on t1 with questions skipped, remove
the open session by a push so the first one returns, dispatch CloseTerminalTab before show_next_frame, and expect no
DELETE. The existing race tests (tests.rs:4758-5240) never leave and return to a parked set.

Fix: clear shown_choice when a set is parked, so its first frame back has to be shown first.

Confidence: confirmed by source for the mechanism; timing unmeasured.

Possible cover: R-5NHH8 accepts early input in general, but R-YT23K keeps guards the spec names explicitly, and R-M0DN7
names this one.

Further support: `ActionFrame::capture` is at `prompt.rs:1254-1259`, and `ActionFrame::clear` (1277) exists so that an
owner can forget a snapshot. The direct agent's Escape had the same defect and was fixed: `tab_hidden` clears
`escape_frame`, and its comment (`direct_agent/view.rs:2411-2413`) describes this reuse. `park()` calls that
`tab_hidden` (`session_pane.rs:697`), but nothing tells the strip. The automatic return is `automatic()` in
`session_list/selection.rs`, called from `session_list.rs:652`; the open session can be deleted by an agent, the command
line or another window.

`R-MSEN9` (`CONTRACT/destructive-consent.md`) says a tab Close with its question skipped applies only to the tab on
screen at the click, so this is a consent rule and not only a matter of focus.

Checked and safe: when the returning set shows its main terminal instead, `Cmd+W` on a Mac falls through to the header's
Delete, whose own snapshot carries the session key and is captured afresh for the returning session
(`session_pane/header.rs:589`). The new-tab shortcut only opens a tab.

Tests: `the_close_chord_refuses_a_tab_shown_on_its_own_until_it_is_on_screen` changes the chosen tab inside one mounted
set, so the value differs and a new snapshot is made. `escape_waits_for_a_parked_surface_to_be_shown_again` covers the
parked return for Escape only; it could be extended with a chosen shell tab, checking that `strip_on_screen()` is `None`
after the return and before `show_next_frame`.

Related queue item: `trailing-session-switch-keeps-shell-tab-link-press.md` is another piece of a parked shell tab's
state that `park` leaves behind. Both can be fixed in `park`, but its fix does not cover this one.
