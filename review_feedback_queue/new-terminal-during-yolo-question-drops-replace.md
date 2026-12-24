# New terminal stays available during a Replace's YOLO question and can make its answer vanish

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After Replace, a host that asks before launching without approvals shows a question on the page. Every other action on
that session is refused meanwhile, except New terminal. If the user opens a terminal and answers the question before the
terminal has opened, the question closes, nothing is replaced and nothing says so. The host's setting may already have
been changed by the answer.

## Details

Bucket: `other`. A Replace is dropped silently inside the short window in which a new tab opens. Nothing is lost and the
user can press Replace again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-actions-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2072`

All of this is from source; nothing was executed. R-DEXZZ (`CONTRACT/sessions-lifecycle.md:26`): 'While a session has an
open lifecycle confirmation or pending request, another lifecycle action, New terminal or Clone on it is refused'. New
terminal's button refuses on `delete::busy` || `layers::focus_layer_open` (`terminal/set.rs:2072`), and its comment
(2068-2071) reasons that 'any question, dialog or menu holding the keyboard covers the first'. The YOLO question is
inline: `prompt.rs` `ask_inline_inner` builds it without opening a layer, so `focus_layer_open` is false for it, and
`delete::busy` (`session_list/delete.rs:481`) looks only at requests in flight. The shortcut has the same gap:
`main_view.rs` `keyboard_held_elsewhere` (181-184) checks layers and composing, and `open_from_shortcut`
(`terminal/set.rs:2736-2743`) checks inert and `delete::busy`. The other actions use `menu::refused`, which includes
`replace_yolo::open`.

Route: open a running session whose saved launch is YOLO on a host that asks; header or row Replace, confirm; the helm's
refusal opens the inline question; press New terminal (or Cmd+T / Ctrl+Shift+T); answer the question while POST .../tabs
is unanswered. Both use `OpKey::session` (`set.rs` `open_tab`; `replace.rs` `start_sent`), so start returns Busy and
`replace.rs:402` only writes a debug log line, after the question has closed. R-08Z5Q's detail
(`session_list/CONTRACT.md:415-421`) requires that an open question's answer 'show a refusal if the operation cannot
proceed (R-0GZCQ, R-M9ES0)' because a silent drop 'would look like success'. For the permanent answer,
`stop_asking_then_launch` (`launcher/view/yolo_question.rs`) sends the host write first and launches only from its
reply, so the setting is saved although no Replace is sent. The window is normally as short as one tab open, longer on a
slow host.

Test gap: `lifecycle_tests.rs` `an_open_yolo_question_refuses_the_sessions_other_lifecycle_actions`, named in R-DEXZZ's
`enforced_by`, lists the menu and header actions but not New terminal; `terminal/set/tests.rs`
`new_terminal_is_refused_while_a_lifecycle_question_is_open` and
`the_new_terminal_tab_chord_is_refused_where_new_terminal_is` use only the header's Stop question, which is a layer.

How to verify: read the lines above, or add `ADD_ID` and the chord to the YOLO test.

Fix: have the button and the shortcut also refuse on the open inline question (`menu::refused`(key)), and have
`replace.rs` `send_as` leave a note with `NotStarted::BUSY_REASON` on Busy.

Reviewer's suggested bucket: other; nothing is lost, the user can press Replace again, and the timing window is short.

Confidence: confirmed from source, not executed.

Possible cover: none known. A confirmed Delete, Stop, Replace or Restart is dropped in the same way by a different
route, a drag released under the open question.
