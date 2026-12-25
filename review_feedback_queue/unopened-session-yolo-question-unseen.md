# A Replace question for a session that isn't open can wait where nobody sees it

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

On a host that asks before launching without approvals, Replace leads to a question in the session's sidebar row. If
that session isn't the open one and its row is hidden (by a filter, a collapsed group, or Hosts in the list's place),
the question shows nowhere. The Replace waits for an answer, and nothing tells the user so.

## Details

Bucket: `other`. The Replace doesn't happen until the user shows the row again or opens the session. Nothing is lost and
nothing starts unasked.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `hidden-row-yolo-question-disables-header.md` is the same hidden row while its session is open. PR 6 of its plan,
  `plans/queue/session-pane-cards-offer-help.md`, shows the question at the open session. The plan says that for a
  session that isn't open "the question waits unseen, as today".
- That PR's new text of R-1QBY8 says that such a question "is in view only while the sidebar lists that row". This
  states today's behavior. It doesn't call it accepted, and the plan says so.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:148` (`shown`)

`shown` gives a question asked from the row to the row only. One asked from the open session's header or recovery card
goes to the row while that session isn't open. Neither case asks whether the sidebar draws the row. The docs of `shown`
say that the question "must never be shown nowhere", and the NOTE that closes the module docs (`:43`) says that a
question on a row the list leaves out "waits there unseen".

Two ways to get there:

- Choose Replace from a row's menu for a session that isn't open. Then filter the list, collapse the group or open
  Hosts, before or after the question arrives.
- Choose Replace in the open session's header, and open another session before the reply arrives, while the first one's
  row is hidden.

What the rules say: R-1QBY8 (`CONTRACT/launch-agent-options.md`) asks for "a prominent confirmation at the starting
control", scrolled into view. R-FYHV7 (`CONTRACT/sessions-lifecycle.md`) has lifecycle results survive switching
sessions. No rule accepts a question that is out of sight.

Verify: in `session_list/lifecycle_tests.rs`, start from `a_yolo_refused_replace_asks_the_launchers_question_in_its_row`
with another session open. Collapse the group and look for the question. By reading, it is drawn nowhere, while
`replace_yolo::open` still returns true.

Fix: needs a small decision. The maintainer's answer to the question that settled the open-session case was that
"Whatever was dropped or refused is reported where you acted, or in the notifications if you have moved on". Following
it, a notification could say that the Replace waits for an answer and open the session, where PR 6 shows the question. A
mark on the collapsed group would cover only one of the three ways to hide a row. Build it after PR 6, which adds the
test for whether the sidebar draws a row, and correct the NOTE and R-1QBY8 with it.

Confidence: confirmed from source.

Possible cover: none. The module NOTE and the plan's R-1QBY8 text describe the behavior without accepting it.
