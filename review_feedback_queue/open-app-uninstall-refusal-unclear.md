# Uninstalling while Farhelm is open refuses with a lock file, not a clear reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone starts the uninstall while Farhelm is still open and confirms. They get an error whose first words are the path
of a lock file held by another process. It does tell them to quit Farhelm. It does not say that nothing was removed, and
it does not say that this is the moment to stop running sessions. They quit and retry, it succeeds, and their agents are
left running with nothing to show them.

## Details

The text is built in `acquire_one` (`crates/farhelm/src/uninstall/locks.rs:313-319`). It speaks of a helm, a word this
user does not know. The sentence for a held supervisor lock (`:320-329`) and the one about an older installer
(`:188-195`) also leave out that nothing was removed, unlike most refusals of this command.

Fix: lead with the state and the step, for example: Farhelm is still open, so nothing was removed; stop your sessions in
Farhelm, quit it, then run uninstall again. Put the lock's path after that as evidence.

Confidence: confirmed from source.

Suggested bucket: `other`. The remedy is there. The missing words steer people into leaving agents running, which
`uninstall-leaves-agents-without-owner.md` records.

Possible cover: R-FTED3 and R-4MCFN specify that locks are checked after the confirmation, so the timing is intended.
R-697Z8 asks that a held lock is reported as a held lock.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
