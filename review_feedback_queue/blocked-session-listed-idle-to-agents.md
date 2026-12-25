# A session that reported itself blocked is listed as idle or running to other agents

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent reports that it is blocked. The app marks its session red and Waiting. The user asks another agent which
sessions need them. That agent's list says idle or running for the blocked session, with nothing to show the report. Its
answer leaves out the one session that needs the user and contradicts the window.

## Details

`agent_session` (`crates/farhelm-helm/src/agent_requests.rs:5256-5275`) fills the status from `row.info.status` alone,
although the row carries the blocked mark. The app asks `SessionRow::effectively_waiting`
(`crates/gui/farhelm-gui/src/session_list/status.rs:315-318`). `AgentSession.status` is documented as "The status word
the UI shows" (`crates/farhelm-proto/src/lib.rs:3338-3344`), which is not true for such a row. There is no other column
or JSON field for it.

Fix: add a blocked field to the JSON and show it in the table, or list the session as waiting. A separate field is
safer: Restart asks only about the agent's own status (R-ZHVGQ), and an agent that reads "waiting" for a working session
would expect no question. Mention it in the manual.

Suggested bucket: `other`, because the app itself is right.

Confidence: confirmed from source.

Possible cover: R-ZXCRA (`CONTRACT/session-status-row.md`) says that a blocked session reads as waiting "everywhere the
app shows a status", which does not name this list. R-3N5WK leaves the reported status unchanged for Restart and similar
rules, without addressing the list.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
