# Deleting an exited session kills a job its agent left running, unasked and unsaid

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to start a training run or a preview server in the background and then ends the agent. The job goes
on, and the session's row says only that it exited. Days later the user tidies up and deletes the ended sessions.
Nothing asks, because nothing seems to be alive, and the job is killed. Nothing in the app had told the user that it was
still tied to the session.

The documentation says that every destructive confirmation names what will actually be stopped.

## Details

Bucket: `highest`, though a rule makes the behavior deliberate. Running work that belongs to the user is ended by an
ordinary route without a warning. `high` is defensible: the job must have outlived its agent, many agents end their own
background jobs when they exit, and most jobs can be started again.

A session whose agent has ended and that lists no tabs is deleted from the list without a question
(`crates/gui/farhelm-gui/src/session_list/delete.rs:9` and `79`). The header's Delete asks only "Delete anyway:"
(`delete.rs:108`). The guard it sends checks the agent and the tabs, not other processes. The host then ends every
process of the session that it can find. Stop on such a session does the same
(`crates/farhelm-supervisor/src/service/handlers.rs:1236`), and
`stop_kills_a_reparented_daemon_with_no_live_root_to_walk_from` (`crates/farhelm/tests/e2e/session_lifecycle.rs:4068`)
pins it.

Replace ends such jobs too, and says no more about it. For an ended agent its question says only "replacing discards the
conversation", and for a live one "replacing kills the agent and discards the conversation"
(`crates/gui/farhelm-gui/src/session_list/replace.rs:80-131`). Replace with in the launcher shows no warning at all when
the session has ended (`replace.rs:149-152`).

The documentation (`website/src/content/docs/docs/using/stop-restart-resume.mdx`, "Confirmations and skipping them")
makes the promise quoted above. Its paragraph on Stop mentions background jobs, and the one on Delete names only the
agent and terminal tabs.

Fix: when an ended session still has processes, say so on the row ("exited, background jobs still running") and ask
before Delete or Stop. Replace and Replace with should name the jobs as well. On Linux hosts with systemd the session's
scope answers that cheaply. At the least, say it in the Delete and Replace questions and in the documentation.

Rules: R-A4QZ1 (`CONTRACT/destructive-consent.md`) lets consent for an ended session cover leftover jobs, as an
exception to R-MSEN9. It gives no reason and does not say that the user need not be told. A fix that asks would change
it. R-M5PQW (`CONTRACT/process-cleanup.md`) accepts that such a session reads as ended.
`interrupted-sessions-deleted-without-question.md` is about another missing question at the same place.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
