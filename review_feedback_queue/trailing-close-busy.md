# A previous tunnel close can erase a new Cmd-click refusal before it appears

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

A tunnel finishing its close can erase the explanation of a later failed Cmd-click.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The independent check (DR30) left the timing unclear. An already visible refusal can disappear throughout the pending
close, which could make the rare-glitch filter too narrow.

Reviewer `link/l34`, log line 115, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/terminal/tunnels.rs:450-460,504-509`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f, follow-up 15dfec7d3947ce15fb3031627d42efb60defb2b5, checked
at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.

TLDR: While a tunnel is closing, asking to open another link can do nothing and leave no visible explanation, even if
you stay in the same session.

Details: Under crates/gui/farhelm-gui/src, terminal/tunnels.rs:481-494,529-550 starts a close on the session key. A
disclosed transcript link can still be used with consent (direct_agent/links.rs:754-774, terminal/tunnels.rs:371-408),
since neither the gesture nor the hint checks closing. Operations::admit (operations.rs:1048-1056) refuses the second
action as Busy. terminal/tunnels.rs:440-462,322-326 writes that reason to failures. When the older close batch ends,
:504-509 unconditionally replaces failures with its own vector, empty on success. If this happens before the next paint
there is no notice at all, otherwise the notice disappears with no newer action. This can also replace the later message
with an unrelated earlier close error.

R-14Z7Z CONTRACT/open-url-and-tunnels.md:94-95,357-364 and R-97RYH CONTRACT/helm-connection.md:33-34,158-162 require
reporting. Keep the busy refusal separately from the accumulated batch result, or disable opening with a visible
explanation while busy.

Check a Cmd-click on another visible link with Close pending, then close success before redraw.

Bucket other.

Confidence confirmed from source for loss of the busy message, conditional timing for no frame. No execution.

possible_cover: existing shared terminal handlers, new ACP route, distinct from l5 and l12 as there is no switch or
Dismiss. proposed_drop: false. Basis: no exception for an earlier command clearing a later refusal. The pill list can
close during a batch: terminal/tunnels.rs:606-633 and R-Z7T07 CONTRACT/open-url-and-tunnels.md:96-97,366-368 do not
freeze the rest of the UI during a close, and terminal/tunnels.rs:1086-1107 gates only close controls.

R-0GZCQ CONTRACT/global.md:223-235 has no best-effort exception for the busy rejection. The loss occurs in :506 before a
refresh completes.
