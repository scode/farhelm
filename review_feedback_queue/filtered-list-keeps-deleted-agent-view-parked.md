# With a filter on or a cut list, a deleted session's hidden agent view stays attached and keeps retrying

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user has a filter on the session list and a session whose directly integrated agent still has a prompt on its way.
The session is deleted. Farhelm moves on but keeps its hidden view and tries to reconnect it about every 30 seconds,
although nothing can open it again, until the filter is cleared or the connection resets.

## Details

Bucket: `other`. A leftover hidden view, its lease and a retry about every 30 s. No user data is lost beyond what the
Delete removes.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-nav-1/f4`, `gui-session-pane-1/l6`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: That item has the same symptom from another cause: prune_parked does not run when only the
parked session's row changes. Here it can run and still keeps the view, because a filtered or cut listing proves
nothing. Fixing one does not fix the other. (trailing-parked-direct-agent-stops-pruning.md)

Location: `crates/gui/farhelm-gui/src/session_pane.rs:685`

The list treats a selected session as gone on any of three proofs (`session_list.rs:595-601`):
`session::listing_proves_gone`, `selection::absent_while_named` (an available, uncut listing under a query that names
it), or this window's own successful Delete (`deleted_here`). `SessionPane::park` (`session_pane.rs:683-689`) and
`prune_parked` (737-741) use only `listing_proves_gone`, which is false while the listing is filtered (counts.matching
is set) or truncated (`session.rs:302-310`). So on the other two proofs the pane parks the set when
`DirectAgentView::parks_on_switch` holds (`direct_agent/view.rs:2555`: a prompt on its way, a retraction or a put-back
waiting, or an unsent-prompt note on a run that still takes prompts). After that the set goes only when its work settles
and no note is left. If the agent's end arrives live, `drop_unsendable` (`view.rs:3395-3418`) clears the prompt but
writes a note naming it, `names_unsent_work` stays true, and the park observer (`session_pane.rs:703-709`) keeps the
set. This is the case park's own docs say must not happen: 'A session the store already proves gone or shows retired is
never parked', because 'a deleted session's ended agent, keeping its note up, could otherwise leave holding the lease'.
R-CZFGC (`direct_agent/CONTRACT.md`) also says the surface is retired when 'the store' shows the session gone.

Test: `terminal/set/tests.rs::a_parked_surface_goes_when_its_session_does` pushes a complete, unfiltered listing only.

Verify: repeat that test's setup with a filter choice in force and the open session absent from the filtered answer, and
check the stream's phase.

Fix: pass the selection's own verdict to the pane, or keep one shared proof that includes the named-query and own-Delete
evidence.

Reviewer's suggested bucket: other. No user data is lost beyond what the Delete removes; the cost is a kept view, its
shell tabs' streams and a lease in this window.

Confidence: confirmed from source, not executed (what the helm does to the stream is settled below).

Possible cover: none found. R-269TH and `session.rs:290-297` accept that a question or editor about a hidden deleted
session stays open, not a parked surface.

**The helm does not end the stream.** The supervisor detaches every viewer with 'session deleted' and code Other
(`crates/farhelm-supervisor/src/service/teardown.rs:1018-1027`). `detach_stops` treats Other as a drop to retry
(`crates/farhelm-helm-client/src/terminal.rs:604-610`). Every later attach of the main terminal is refused as NotFound,
which `refused_attach_notice` also reports as Other (`crates/farhelm-helm/src/terminal.rs:311-366`), so the retries
never end. The view only marks prompts on their way stale at a new attach and settles them at its snapshot
(`direct_agent/view.rs:3472-3495`, 3436-3448), and no snapshot comes. If the agent's end arrives live first, the prompt
is cleared but a note stays, and `names_unsent_work` keeps a set that is already parked (`session_pane.rs:703-709`). A
set still open when the end arrives live is not parked, because `parks_on_switch` ignores a note on a closed run
(`view.rs:2555-2557`).

**The fix needs more than the selection's verdict.** That covers only the session that was open. A session already
parked is not named by the query, so under a filter no listing can prove it gone. It also needs this window's own Delete
as evidence, and an ending the stream can recognize, such as a detach code for a deleted session.

**The same filter hides interruption and retirement.** The store then holds only the listed rows and the open session,
so a parked session that the filter leaves out has no row, and `card::shows` and `retired::is` answer false for it
(`session_pane/card.rs:120-122`, `retired.rs:41-49`). Its set stays attached although R-S4T8H and R-CZFGC want it
dropped. When the user opens that session again, the set is mounted until its row arrives, and then goes.

**Relation to the queue:** `trailing-parked-direct-agent-stops-pruning.md` is a second cause with the same symptom:
there `prune_parked` does not run at all. Both must be fixed for the view to go at once.
