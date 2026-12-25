# A launch card can no longer succeed after its target host reconnects, but still offers Allow

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start a session on a remote host. The card waits. Meanwhile the connection to that host drops and comes
back, after a change of network or a short sleep. It is the same machine. The card still looks normal and offers Allow,
but it can no longer work. The user presses Allow, the card goes away and nothing starts. The agent retries, the same
card appears again, and the user wonders why the first answer did not count.

## Details

Bucket: `other`. It needs a reconnection during the wait, and a retry works.

`approve_launch` (`crates/farhelm-helm/src/agent_requests.rs:2838-2952`) reads the target's connection number before it
asks (`2863`) and refuses on any difference afterwards (`2936-2943`). Every reconnection changes that number. While a
request waits, the helm watches only the asking host's connection (`crates/farhelm-helm/src/approvals.rs:568-578`), so
the card is not withdrawn.

A fix compares the identity of the install, so that a plain reconnection to the same machine keeps the approval. The
other option is to withdraw the card with a reason when the target's connection changes.

Confidence: confirmed from source.

Coverage: `R-VRPSF` specifies the refusal, with the reason that "the approval was for the machine the card named". A
reconnection to the same install is still that machine, so the reason does not fit this case. `R-YART0` and `R-YB868`
are related.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
