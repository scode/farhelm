# Delete of a failed chat goes ahead over a tab Farhelm can't read, which R-9BG71 says it refuses

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

A chat agent shows an error, and the session also has a shell tab that Farhelm can no longer talk to. The user confirms
Delete. Farhelm deletes the session and ends what runs in that tab. The written rule says Delete refuses in that case.
Either the app or the rule is wrong, and someone has to say which.

## Details

Bucket: `other`. The Delete question the user answered covered closing the tabs, so I have not established that anything
is ended without consent. What is established is that the code and a confirmed rule disagree. A route that ends a tab
the question did not cover would make this `highest`.

Found while planning the triage outcomes at `5fb7c4acd1cc918b52ef17057b21a7127ee8b30c` and recorded at the maintainer's
request on 2026-12-24. Source and contract reading only; nothing was executed.

Coverage check when recorded: not covered. The plan `deletes-finish-or-say-why` names this disagreement and leaves it
alone because no triage outcome settles it. `trailing-hung-shell-tab-blocks-close-and-delete.md` is the neighboring case
where the agent has ended normally, and there Delete refuses. No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/farhelm-supervisor/src/service/core.rs:15018`

`still_alive_for_delete` handles `DeleteGuard::FailedRun { run, refuse_if_tabs_open }`. When the failed run still has
its host and `refuse_if_tabs_open` is false, it settles the session's recorded hosts, refuses only on
`unreadable_agent_host()` (`session_hosts.rs:1047`), and otherwise returns `GuardedDelete { recheck: false }`. It never
calls `untold()` (`session_hosts.rs:996`), the check that refuses an unreadable tab and that the other guarded Deletes
reach. With `recheck: false`, `sweep_roots` (`session_hosts.rs:853`) doesn't refuse the tab later either. The code does
this on purpose: its comment says an unreadable tab is recovered as an ordinary Delete recovers it, citing R-JTD92.

`DeleteGuard::for_session` (`crates/farhelm-proto/src/lib.rs:3525`) sets `refuse_if_tabs_open` only when the row listed
no tabs. So this happens only when the row showed tabs, and the question then covers them. With no tab listed, or with
the failed run's own host gone, Delete still refuses. Replace uses the same guard.

What the rules say:

- R-9BG71 (`CONTRACT/destructive-consent.md`) gives Delete and Replace an exception for failed-run preconditions, then
  says that "unreadable recorded hosts" (other than the session's own main terminal when the request may stop the agent)
  "and open terminal tabs still refuse before teardown". `spec-lore/HISTORY.md` records that wording as confirmed on
  2026-12-13; the 2026-12-22 change made the exception for the main terminal only. The same rule also says that a
  warning that explicitly covers all tabs still covers them, so it doesn't read cleanly on its own.
- R-JTD92 (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) says a guarded Delete refuses an unreadable host
  and an unconditional one ends its process. A failed-run Delete is guarded, so the comment's citation doesn't settle
  it.
- R-NNGTQ says an unreadable tab still refuses.

Verify: an end-to-end test with a failed direct agent and a shell tab made unreadable, deleting with the guard
`DeleteGuard::for_session` produces. I found tests for an unreadable agent host under this guard and for an unreadable
tab under the other guards, but none for this combination. That was a search by name, not an exhaustive one.

Fix: a decision first. Either make this branch refuse on `untold()`, or keep the behavior and give R-9BG71, R-JTD92 and
R-NNGTQ the exception. The outcome recorded for `trailing-hung-shell-tab-blocks-close-and-delete.md` leans toward the
second for a tab whose process Farhelm still tracks: a confirmed Delete ends the hung tab without another question, and
still refuses when the question didn't mention the tab or Farhelm lost track of the process.

Confidence: the code path and the disagreement are confirmed from source; not executed. How the unreadable tab's process
is finally ended was read in the rules (R-FYA95), not traced in the code.

Possible cover: the sentence in R-9BG71 about a warning that covers all tabs. It doesn't mention unreadable tabs, and
the sentence that does says they refuse.
