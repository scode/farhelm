# Suspending an already suspended sandbox is explained as "unavailable in the host's current state"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks sessions in three sandboxes, one of which is already suspended, and presses Suspend. The question lists
that one as skipped, with the reason "This action is unavailable in the host's current state".

The plain answer is that it is already suspended, which is what the user wanted. The text leaves them wondering whether
something is wrong or whether they should wait. The same words appear while a sandbox is still suspending or resuming,
and when Resume meets one that is already running.

## Details

`eligible` (`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:77-119`) checks at lines 97-99 whether the
sandbox or container is changing state or is already in the wanted state, and answers both cases with one general
reason, `Blocker::WrongVerb` (`crates/gui/farhelm-gui/src/session_list/availability.rs:140`). The question draws it
under the skipped sessions (about line 858), and `explain` (line 319) writes it on the row afterwards. The function has
the actual state at hand, and `environment_ui.rs` already has texts for a changing and for a suspended environment.

How to verify: mark sessions of one running and one suspended sandbox, press Suspend, and read the skipped section.

Fix: say "Already suspended" or "Already running" where that is the case, and use the existing texts while the state is
changing.

Possible cover: R-MVW5B and R-BTHWQ require a reason for each skipped session. They do not give these words.

Suggested bucket: other. The reason is vague and does no harm. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
