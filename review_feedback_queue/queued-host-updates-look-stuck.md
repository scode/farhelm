# Hosts waiting for their turn to update look stuck

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with eight hosts presses Update all. Four move through their steps. The other four show '0/6' with a clock that
keeps counting, and every step says Pending. Nothing says that Farhelm works on four hosts at a time and will get to
them, so they look broken. The time shown at the end includes the wait.

## Details

A run is published as running with every step pending before its task waits for a free place
(`crates/farhelm-helm/src/provisioning/service.rs`, `launch_claimed_run`, about 2905 to 2935; `MAX_CONCURRENT_RUNS` is
4). Nothing sets a message while it waits. `status()` and `counts()`
(`crates/gui/farhelm-gui/src/hosts/progress.rs:294-369`) then give zero done and no current step, and the clock starts
when the run is first seen.

Verify: start five runs with a backend that does not finish. Fix: publish a waiting state or message while a run is
queued, show it in place of the step name, and start the clock when the work starts.

Suggested bucket: `other`, because it needs more than four hosts at once and the updates do go ahead.

Confidence: Confirmed from source.

Possible cover: R-WWEPC accepts the waiting itself and says nothing about showing it.
`release-download-shows-no-progress.md` and its plan mark the payload step as running with 'Downloading Farhelm'; that
starts only once the run has its place, so the queue stays unexplained.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
