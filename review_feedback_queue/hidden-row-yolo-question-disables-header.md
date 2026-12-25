# A Replace question hidden with its row keeps the open session's header actions disabled

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a host that asks before launching without approvals, Replace from a session's row menu puts a question in the sidebar
row. If the user then filters the list or collapses the group, the question is no longer on screen anywhere. Stop,
Restart, Replace, Clone and Delete in that open session's header stay disabled, and nothing says that a question is
waiting.

## Details

Bucket: `other`. The user is confused by disabled actions until they clear the filter or expand the group. Nothing is
lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-actions-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Only a code NOTE says that a filtered-out row's question 'waits there unseen'. No spec
rule accepts it. (crates/gui/farhelm-gui/src/session_list/replace_yolo.rs module NOTE)

Location: `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:141`

shown() (`replace_yolo.rs:141-151`) draws a `Surface::Row` question on the row only: '(`Surface::Row`, `Surface::Header`
| `Surface::Card`) => false', even when the source is the open session. open() (`replace_yolo.rs:156-158`) ignores
visibility, and `menu::refused` (`menu.rs:825-831`) includes it, so SessionAvailability.busy is true
(`availability.rs:222`) and every header action gets the generic busy reason (`availability.rs:268`). The question is
inline, not modal, so the list's filter and group headers stay usable while it is open. The opposite case is handled on
purpose: a header question moves to the row when the source is not open because 'the question must never be shown
nowhere' (shown()'s docs, citing R-FYHV7). The module NOTE (`replace_yolo.rs`, end of the module docs) says a
filtered-out row's question 'waits there unseen', but no spec rule accepts it: R-1QBY8 asks for a prominent
confirmation, and R-FYHV7 wants a result 'on the source row and at the top when reopened'. The test
`lifecycle_tests.rs:1673` pins the refusal of the other actions with the question visible only. Way out for the user:
clear the filter or expand the group.

Fix: draw a row question in the header when the source is open and its row is not listed. Verify by reading shown(),
open() and `menu::refused`.

Reviewer's suggested bucket: other (confusing, self-healing, nothing lost).

Confidence: confirmed from source; not observed running.

Possible cover: none in the spec; the module NOTE states the behavior.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that the greyed buttons
mislead in more cases than a row that the filter hides. Their help says "Wait for the current action on this session to
finish." (`crates/gui/farhelm-gui/src/session_list/availability.rs:138`), while nothing is running and only an answer
frees them.

The other cases are these. The row is listed but scrolled out of view, so drawing the question in the header only "while
its row is not listed" would miss it. A bulk Replace can leave several rows with questions at once
(`crates/gui/farhelm-gui/src/session_list/replace.rs`). The recovery card's own Replace question holds the toolbar in
the same way (`refused` in `crates/gui/farhelm-gui/src/session_list/menu.rs:825-829`); there the question is in view,
and only the words are wrong.

So the two halves of the recorded outcome are better done together: draw a row's question in the header or card whenever
that session is open, whatever the list shows, and give an open question its own reason, such as "Answer the question on
this session first". R-DEXZZ specifies that the actions are refused, not these words. Confidence: confirmed from source.
Suggested bucket: `other`.
