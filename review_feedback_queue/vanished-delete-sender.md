# A shared Delete reports nothing on surviving siblings when only the sender has disappeared

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the session used to request a whole sandbox Delete disappears just before the helm handles it, the sandbox can remain
billable and its other marked sessions lose their marks without explanation.

## Details

### Source from `bulk-actions/l9`

Change under review: 1582bb592020110f1446aabbab78b4677a35f7ce

Location: `crates/gui/farhelm-gui/src/session_list/environment_delete.rs:309-336`

The 404 is not proof that the environment is gone. In crates/farhelm-helm/src/sessions/sandbox.rs:570-590 resolve_owner
runs before host removal. sessions.rs:854-874,780-785 and lib.rs:2007 return 404 for just the missing session. An
earlier session-only Delete can complete late (sessions.rs:4424-4458, sessions/sandbox.rs:329-335), or a host can
reconnect with a changed list after the whole-environment question was shown. The affected interval is after GUI
dispatch and before the first cache lookup. In
crates/gui/farhelm-gui/src/session_list/environment_delete.rs:261-264,309-336 the sender's result is discarded before
bulk.rs:1574-1586,1635-1650 can copy it. Compare bulk_tests.rs:2830-2883, which checks only a per-session 404. Check a
shared request with the sender gone but its sibling and host retained. Keep the sender's deletion handling and explain
the unperformed whole Delete on surviving siblings (R-87FAP). Do not silently retry through another session.

Synthesis route refinement: sessions/sandbox.rs:312-330 explicitly handles a prior session-only Delete whose reply was
lost. With stale a and surviving b, disconnected at the question (environment_delete.rs:128-136), a fresh list on
reconnect replaces the cache (manager.rs:15953-15956,16544-16594). Dispatch must still see a while resolve_owner first
reads after that replacement. No lock spans GUI confirmation and helm lookup. The UI may receive the new list before the
404 (ui_channel.rs:1115-1135), but bulk.rs:1684-1695 still clears b absent new marking choices. Discovery correction:
the ordering is possible in production. crates/farhelm-helm/src/manager.rs:7421-7438 awaits the replacement transaction
before returning a changed refresh. store.rs:11062-11082 deletes just the departed key even on a truncated refresh. Thus
an identified host can already lack the sender when sessions.rs:858 reads it, before the GUI receives the corresponding
change. No specific race frequency or runtime observation is needed.

Suggested bucket: other, narrow diagnostic race. Confidence: confirmed from source for the stated interleaving.

Possible cover: R-AJ1SR covers a late failure after a whole Delete exceeded its bound, not this timely refusal.

Proposed drop: none
