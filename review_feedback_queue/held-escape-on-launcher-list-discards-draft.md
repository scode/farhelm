# Holding Escape to close one of New session's lists also closes the dialog and discards the draft

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the New session dialog, a list drops down under the folder field whenever that field gets focus. Pressing Escape to
put the list away, and holding the key a moment too long, closes the whole dialog as well and throws away everything
entered in it, a long typed prompt included. The app stops a held Escape after one step everywhere else, including for
the same dialog's inline search results and its save-as-template panel.

## Details

Bucket: `high`. A key held slightly too long throws away everything typed in New session, with no question. Unsaved form
input is not user-owned work under "Priority buckets", which keeps it out of highest. A long unsent prompt could be
argued otherwise.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-1/l12`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-RWZ0K says such a popover "closes alone" and R-X7RG1 says "one layer per press". The
code breaks both, and neither accepts it.

Location: `crates/gui/farhelm-gui/src/layers.rs:1704`

Confirmed by reading; not run.

1. Key binding actions run on every auto-repeat. The only thing that stops a held Escape after it closed a layer is the
   closing guard, armed by focus::note_closing (crates/gui/farhelm-gui/src/focus.rs:283) and checked in note_press
   (focus.rs:348). Dismiss is not in ONCE_PER_PRESS (crates/gui/farhelm-gui/src/actions.rs:1118).
2. close_taking (layers.rs, from about 1686) arms the guard in two ways only: directly, for a dismissed layer that does
   not take focus AND is a submenu whose trigger holds focus (the block ending at layers.rs:1714); or through
   focus::return_to, which needs a closed layer that took focus. A Popover::floating layer is neither: takes_focus is
   false, it is not a submenu, its container never holds focus, and window.focused is the launcher's field. So Escape
   closes the list and arms nothing.
3. The first repeat is then not swallowed: note_press returns false for a held key with no guard. It dispatches Escape
   again, the text field passes it on, focus.rs:1030 runs layers::dismiss_top, and the topmost layer is now the launcher
   dialog. launcher/view.rs, show()'s on_dismiss, stays only for a write in flight, inline command results or the save
   panel, so it answers Close. The draft goes with the dialog (launcher/view.rs:1786 'close the launcher, discarding its
   draft').
4. That a second Escape from the folder field does reach and close the launcher is what
   launcher/folder_list_tests.rs:646 escape_and_tab_close_the_list_first asserts for a fresh press; a repeat takes the
   same path. Reached from: every FieldList (launcher/view/field_list.rs:146: folder list, model list, checkout list,
   and command results when the window is narrow) and the host picker (launcher/view/host_picker.rs:346). The intent is
   stated in the code: launcher/search_view_tests.rs,
   a_held_escape_closes_inline_results_without_discarding_the_launcher, says inline results 'must fence held Escape just
   like a popover does', and the comment at the submenu block says it is there 'to keep a held Escape from going on to
   dismiss the parent'. The popover form does not do it. Test gap: held Escape is tested for dialogs
   (focus_tests.rs:1897), the tunnel pill (layers_tests.rs:2866), submenus (components/submenu.rs:312), inline results,
   the template highlight and the save panel, but for no floating popover. launcher/view_tests.rs:2484 and
   folder_list_tests.rs:646 use fresh presses only. Not affected as far as I can establish: a link display over a
   focused terminal (Escape belongs to the terminal, R-X7RG1) and the agent composer's slash menu (its text is not
   empty, so Escape takes back or interrupts nothing). Limits: needs a platform that marks repeats (macOS, Wayland). On
   X11 GPUI does not mark them (actions.rs:98), so there no held-key guard works for any layer. How to verify: a
   launcher test that focuses the folder field, sends a fresh Escape, then a held one, and expects the launcher and its
   draft to remain. Fix: in close_taking, on CloseCause::Dismissed call focus::note_closing(true, ..) for any closed
   layer that does not take focus, not only a submenu. Held-only keeps a quick second Escape working for the dialog, as
   R-RPNXY wants.

Reviewer's bucket suggestion: high. It loses entered text with no question and no way back, on an ordinary control, but
only when Escape is held past the keyboard's repeat delay. Could be argued highest if an unsent prompt counts as
user-owned work. Confidence: confirmed.

Possible cover: none known. R-RWZ0K says such a popover 'closes alone' and layers/CONTRACT.md R-X7RG1 says 'one layer
per press', which this breaks; neither accepts it.
