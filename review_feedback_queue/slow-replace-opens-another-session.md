# A Replace that takes over 20 seconds opens an unrelated session instead of the replacement

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user replaces the session they have open on a slow host. After 20 seconds Farhelm says that the host did not answer
and that the request is still being carried out. The user waits. When the host finishes, the old session disappears and
Farhelm shows some other session they visited earlier. The new session they asked for is only another row in the list,
and nothing says that the Replace worked. The other session's terminal can also take the keyboard, so a user who expects
the fresh session and types their first instruction sends it to an unrelated agent, which may act on it.

## Details

All in `crates/gui/farhelm-gui/src/` at the reviewed commit:

- The helm answers 504 after 20 seconds and continues (`crates/farhelm-helm/src/sessions.rs:3969-3981`, used by Replace
  near 5411). The app settles that as a refused operation.
- `settle_sent` (`session_list/replace.rs:480`) returns on any refusal. Only `settle` (502-529), which runs on a timely
  success, opens the replacement, because only that reply names it.
- `SessionList::settle` (`session_list.rs:599-604`) keeps an open session that left the list only while
  `replace::in_flight` holds. It no longer does after the 504.
- `selection::automatic` (`session_list/selection.rs:212`) then picks from the visit history. The replacement was never
  visited, so an older session wins.
- R-S0XCJ gives the keyboard to the shown session's terminal when nothing else holds it.

A fix keeps treating the Replace as pending after the deadline reply, keeps the pane on the source, and opens the
replacement when it arrives. For that the helm has to tell the app which session replaced which, for example in the
pushed session. To verify, answer a Replace with a 504 in a GUI test, then push a list without the source and with the
replacement, and check which session is selected.

Confidence: confirmed from source, not observed running. Suggested bucket: high, because input can reach the wrong agent
and the user loses their place. It needs a Replace slower than 20 seconds, and how often that happens was not measured.

R-WPQ75 and R-H7K1G say that a completed Replace opens its replacement if the source is still selected. They do not
mention this case and do not accept it. Related: `repeated-slow-replace-starts-two-agents.md`,
`replace-with-form-outlives-its-source.md`. This came from the whole-product user-experience review.
