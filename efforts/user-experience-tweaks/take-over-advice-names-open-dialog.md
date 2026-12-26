# Taking over a host for an agent ends in advice to use the dialog that is already open

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user asks an agent to add a build machine that their other computer's Farhelm manages. They press "Review host…",
the dialog "Add host" opens, and they press Add. The dialog answers "Another Farhelm (ab12) manages this host. Add it
yourself with Add host to take it over." They are in Add host already, and the fields are theirs to edit, so they press
Add again and get the same line. Nothing tells them to close this dialog and open Add host from the Hosts panel, which
would offer to take the host over.

## Details

Bucket: `other`. It is uncommon and the user can find the way out.

The dialog keeps its agent origin for as long as it is open: `crates/gui/farhelm-gui/src/hosts/add.rs:1033` sends
`from_agent` with every probe, also after the agent's request was accepted. The helm refuses such a probe
(`crates/farhelm-helm/src/provisioning/service.rs:1304-1310`). The user's own add of the same host asks whether to take
it over.

A fix words the refusal for where the user is, such as "Close this, then choose Add host in the Hosts panel to take it
over", or offers a button that opens an ordinary Add host with the same values.

Confidence: confirmed from source.

Coverage: `R-D625E` says that an agent's request cannot take over and that "the refusal directs the user to Add host".
It does not say that the pointer may name the dialog the user is in. `add-host-hides-take-over-remedy.md` in the queue
is the user's own add with a missing remedy and has another trigger.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
