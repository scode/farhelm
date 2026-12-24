# Stopping the supervisor while it tidies a repository's cache throws away the good ready checkout

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm's supervisor is stopped or updated in the short time it is tidying the cache of a repository whose ready
checkout is already in place, it deletes that ready checkout. The next launch in the repository does a full clone
instead of the fast path.

## Details

Bucket: `other`. Only the next launch's speed is lost, and the window is short (a cache-only attempt in progress at the
stop).

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-3/f3`. Source and contract analysis only, unless the text says
otherwise.

attempt()'s final cleanup computes keep_ready = !*stopped.borrow() && builder.keep_ready(...) and then calls
discard_if_cache_free(cache, repo, keep_ready.then_some(root)) (spare_builder.rs:407-421). On a stop keep_ready is
false, so root is None and discard_except evicts every recorded location's ready slot. That is right for a building that
was never published, but a cache-only attempt runs precisely because prepare() found a valid ready spare from an earlier
attempt (spare_checkouts.rs prepare returns Ok(None); spare_builder.rs:381-385). That spare was complete, recorded and
still wanted. Handle::drop also clears the desired map (spare_builder.rs:161-172), so keep_ready would be false without
the stop check too.

Route: serve_until_stopped selects on SIGTERM/SIGINT/SIGHUP/the stop tether; the serve future, which owns the Handle, is
dropped when that select ends, and stop_in_order then runs for up to several seconds on the live runtime
(service/core.rs:17805-17835), which gives the worker time to kill the guard and run the discard. The spare is moved to
a trash name and removed; if the process exits part-way, the next startup removes the rest.

Verify: a worker test with a ready spare and an attempt held in the cache-only helper, drop the Handle, then check that
the ready slot is still there.

Fix: on stop, remove only unpublished building directories and leave ready slots; the next startup already handles
leftovers.

Confidence: confirmed by source reading that the code takes this path; that it finishes before the process exits is
likely, not observed. The evidence on the runtime: stop_in_order is awaited on the same runtime
(service/core.rs:17803-17819), and on_owned_runtime then drops that runtime, which waits for blocking jobs already
started (service/core.rs:17746-17760). So a discard that has started runs to completion. An async step of the attempt
not yet reached when the runtime drops is cancelled, so the harm still depends on the discard starting before
stop_in_order returns.

Possible cover: none. R-348NA lists what removes spares (startup leftovers, 30-day eviction) and R-9D6XX the switch and
root change; a supervisor stop is in neither.
