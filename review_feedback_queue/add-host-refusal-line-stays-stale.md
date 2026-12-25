# An approval card keeps saying another dialog is open after the user closed it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

With Settings open, the user presses "Review host…" on an agent's card. The card says in red "Another dialog is open.
Close it first, then try opening Add host again." They close Settings. The card still says that another dialog is open.
The same happens with "Wait for the current host change to finish". A user who takes the line at its word looks for a
dialog that is not there or keeps waiting.

## Details

Bucket: `other`. Pressing the button again works.

`Region.refused` is set when a press is turned down (`crates/gui/farhelm-gui/src/approvals/region.rs:354-402`) with the
words of `NotOpened::reason` (`hosts/add.rs:233-243`). Only the next press of an answer, choosing another request, or
the end of the request clears it. Closing the dialog or finishing the host change does not.

A fix clears the line when the dialog or the host change that caused it ends. It is best made together with
`stale-tunnel-busy-line-hides-refusal.md`, which is the same line set by a tunnel action. The plan for that item says
that it does not build this part because no finding covered it.

Confidence: confirmed from source.

Coverage: `stale-tunnel-busy-line-hides-refusal.md` covers the tunnel form only. `R-G4PW5` and `R-XKQCM` require a
refusal with a reason and do not say how long it stays.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
