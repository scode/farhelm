# With a block selection whose top row is empty, Cmd+X starts a template sequence and Ctrl+C clears the draft

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a multi-line box the user can Alt-drag a rectangular selection across lines. If its top line has no text in the
selected columns, the app acts as if nothing were selected. In the Mac launcher's Initial prompt, Cmd+X then starts a
quick-launch sequence instead of cutting, and in a directly integrated agent's prompt editor Ctrl+C clears the whole
draft. Pressing Up brings the draft back.

## Details

Bucket: `other`. It takes an Alt-drag block selection with an empty top row, and no text is lost for good.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-5/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:557`

selection_empty (crates/gui/farhelm-gui/src/components/text_input.rs:557) asks only Kit's selected_range(), which is the
ACTIVE selection (gpui-base-1.1.0 src/input/base/state.rs:4375-4377; Selections::active in src/input/base/cursor.rs
returns the first element). A multi-line Kit field can hold several selections: an Alt press sets column_select_start
(on_mouse_down, state.rs:3027 on) and a drag calls build_columnar_selection (state.rs:2976 on), which makes one
selection per display row, clipped to that row's own text, and installs them top row first, so the top row becomes the
active one. When that row ends before the block's left column, the active selection is empty while others are not. Kit's
own Copy and Cut look at ALL selections (is_copyable, state.rs:984-986; copy, 3708; cut, 3723), so Kit would copy or cut
the text. Our capture-phase interceptors stop the action first, on selection_empty: the Mac sequence prefix
(text_input.rs:1335-1343), the Linux prefix chord (1344-1358), the Linux interrupt (1378-1387) and the Mac interrupt
(1389-1404). Routes: the launcher's Initial prompt is a growing box (launcher/view.rs:835) drawn through launcher_input
(view.rs:2254), which installs on_unselected_prefix (view.rs:1839) while Save as template's panel is closed; the agent
composer installs on_interrupt (direct_agent/view.rs:8325), whose handler empties a non-empty draft with set_text
(direct_agent/view.rs:4084-4098), wiping the undo history. It passes the text on as HistoryExit::Interrupt (4094), which
stores it as a kept draft (HistoryExit::apply, 1949 on) that the prompt history lists (history_entries, 4598), so Up
recalls it. R-NJ651 (CONTRACT/templates-quick-launch.md:414 on) says the prefix starts a sequence only when no text is
selected and with a selection keeps the normal Cut. Side effect of the same mismatch: the counting listener is
registered before the prefix listener and uses is_copyable (text_input.rs:1314-1328), so a Cut that is then swallowed is
still counted as a clipboard write, which makes a file-contents copy that is still reading stand down although nothing
newer was copied (R-1JGRX; R-KB6F9 says fields note Copy and Cut only when Kit will write). Verify: by source; the
existing prefix tests use a single-line field only (components/tests/text_input.rs:1124-1138), which never holds a
second selection, and the clipboard-count test has no field with a prefix handler. Fix: make selection_empty true only
when every selection is empty (Kit's selections(), state.rs:4393), and add a multi-line case to the prefix and interrupt
tests.

Reviewer's bucket suggestion: other. It needs an Alt-drag block selection with an empty top row; no text is lost for
good. Confidence: confirmed from source, not run. Possible cover: none known. PasteTarget's docs note that Kit reports
only the active selection (text_input.rs:317), but only about pastes.
