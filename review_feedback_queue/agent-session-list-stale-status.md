# The session table leaves the status blank when Farhelm does not know it, and does not explain "(stale)"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent creates a session on another host and lists the sessions right away. The status cell is empty, so the next
column is easily taken for the status. If the host later loses its connection, the row reads "idle (stale)", and the
agent may report that the work has finished although the word is only the last one known. The manual warns about what
Restart does to an "unknown-status" session, but no row is ever labelled unknown.

## Details

`status_word` (`crates/farhelm-helm/src/agent_requests.rs:5353-5363`) maps an unknown status to an empty string, and
`session_status_cell` (`crates/farhelm/src/render.rs:360-365`) prints it as it is, or " (stale)" alone when both apply.
`host_cell` in the same file avoids an empty cell because one "reads as a rendering bug". `AgentSession::stale` means
that the host is not connected now (`crates/farhelm-proto/src/lib.rs:3355`). The manual uses "unknown-status"
(`crates/farhelm/src/agent_instructions.rs:142-143`) and never mentions stale or a blank.

The code comment explains that the word "unknown" would look like a verdict. "(not known yet)" or a dash avoids that.
Fix: print such a placeholder in the table, spell stale as "(host disconnected)", and give both a line in the manual.
The JSON values can stay. The test `status_words_match_the_ui_and_unknown_renders_as_nothing` pins the empty wire value,
not the table.

Suggested bucket: `other`, because the state is usually brief and the gap is small.

Confidence: confirmed from source for what is printed. The misreading is likely.

Possible cover: R-3RDST says that an unclassified session shows no status, but it is about the row in the app
(`CONTRACT/session-status-row.md`).

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
