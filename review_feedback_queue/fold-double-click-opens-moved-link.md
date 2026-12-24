# Double-clicking a thought, a recording or the more-lines control can open a link that moved there

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Opening some folds in the transcript can put a web address where you just clicked. If that click was the first half of a
double-click, the second half opens the address in the browser. Tool calls and groups are protected against this;
thoughts, recordings and "… N more lines" are not.

## Details

Bucket: `other`. A web page the user did not aim at opens in the browser; nothing is lost. The agent can choose the
address, so a security reading is possible, but queued items with the same consequence are split between the two
buckets.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-transcript-1/f6`, `gui-direct-view-2/f3`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: R-NFHM0 and R-Z6HX9 list a line, a tool call's drawer and a group. Neither says that
thoughts, recordings or the more-lines control are left out on purpose.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:6955`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

The drawer click handler calls links.line_toggled only for FoldKey::Tool, Group and WorkGroup (view.rs:6955-6962).
Thought and Recording fall through to toggle_drawer (6963), which sets no hold (6699-6711). folded_at is set only in
table_moved and line_toggled (links.rs:925, 942), so links.pressed (1185-1210) takes the second press as an ordinary
one, and a direct web address needs no earlier hover (1213-1218).

Routes: (1) opening: while a folded row is cut, none of its links can be clicked (R-NFHM0), so a click on an address in
the cut preview folds the drawer open. The open heading starts at the same place and its address is live. (2) closing:
an open heading wraps (view.rs row, title width 0.6 beside the stat), so closing it from its second line brings the next
row up under the pointer. Closing a long thought near the end of the transcript also moves rows down as the scroll is
clamped, which is what the group test relies on. A recording has route 2 only, since its heading offers no link.

Why wrong: R-NFHM0 (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md) gives the purpose: 'This keeps the second
click of a double-click from following a link the first click just moved into place.' It and R-Z6HX9 list a line, a tool
call's drawer and a group, so the rule's list has the same hole as the code; neither says that thoughts are accepted.
The tests cover a line and the two groups only (tests/work.rs, toggling_a_group_holds_back_the_link_it_moves).

Is it deliberate? Nothing found says so. The guard came with path shortening for Tool alone (bedf7a542) and gained the
two groups in b359d2984; neither message mentions the other kinds.

Verify: a snapshot with a thought whose first line starts with an https address and is longer than the pane; open the
work, click the address, click again at the same point, and read the opened URL.

Fix: call line_toggled for every drawer kind, and say 'any drawer' in both rules. One change covers every fold kind: the
'… N more lines' control (FoldKey::Full) and the thought and recording headings reach the same handler
(view.rs:6943-6964) and miss the hold through the same matches! list. The hold itself needs nothing new, since
line_toggled stores only the pointer position and works for any row. Replacing the list with a plain call is enough,
because every key that heads a drawer moves rows. Each control still needs a test of its own: opening Full puts output
line 13 where the control was, while opening a thought makes a link live that was cut.

Confidence: confirmed from source, not executed.

More on the routes:

- `FoldKey::Full` (`… N more lines`): opening puts line 13 exactly where the control was (`transcript.rs`,
  `drawer_into`, 2507-2536), at any scroll position.
- A thought's heading stays put while the reader is scrolled up. While the transcript follows its newest rows, which is
  the usual state, `follow_tail` scrolls to the bottom on every frame (`view.rs:8905-8907`). If the transcript overflows
  the pane, the heading moves up by the height of the opened lines and body lines can land under the pointer. Those are
  plain host rows (`transcript.rs:2152-2174`, `body_row` 2493), which can hold links.
- A recording moves the same way. Its opened rows are the instruction's lines and the path (`transcript.rs:2085-2111`).
  The text is the user's own, so this matters less.

To verify the more-lines control, open a tool drawer whose 13th output line starts with an https address and
double-click the control. Extend the double-click test near `tests/work.rs:950`.

Possible cover: none. The lists in R-NFHM0 and R-Z6HX9 omit these folds without saying that this is accepted.
