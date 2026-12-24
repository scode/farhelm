# A link card keeps saying another tunnel action is in progress, and that line can hide the real refusal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On the Mac, pressing Tunnel and open a second time while the tunnel warning is up puts "Another tunnel action is already
in progress" on the card. The line stays after the warning is cancelled or allowed, when it is no longer true. If the
warning's Allow then sends the card's answer and the app's helm refuses it, the card still shows the old line and never
the actual reason.

## Details

Bucket: `other`. The usual effect is a false status line. Hiding a real refusal needs a further rare failure, and
nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/approvals/region.rs:310`

Region.refused is set at region.rs:386 for Pressed::AnotherTunnelAction and cleared only by another press on a card's
answer (region.rs:361), by choosing another header (choose, region.rs:287-291) or when the request goes (observe,
region.rs:266-272). Region::card (region.rs:307-323) shows it before Operations::failure, on the stated premise that it
is the newer ('it was set by the last press'). That premise fails for Tunnel and open: its answer is sent by the
warning's Allow (tunnel.rs:131-142, answers::start_unpaused), which does not go through Region::answer. Sequence with
shipped controls: consent off; press Tunnel and open on the card (warning opens); press it again on the card, which
stays usable beside the warning (layers/CONTRACT.md R-JTDP4; tunnel_tests.rs
a_press_while_a_tunnel_warning_is_up_asks_nothing_and_says_why calls this press easy to make); press Allow tunnels. The
consent is saved, the answer goes out; if it is refused other than by 410 (the helm's 409s at
crates/farhelm-helm/src/approvals.rs:804-857: connection no longer live, session no longer belongs to the connection,
consent turned off, or a store error; or a transport failure), the failure is on OpKey::approval(id) but the card shows
the stale local line. Contradicts R-0GZCQ (every failed operation surfaces a concrete, actionable error). Without a
refusal the stale line alone is a false status after Cancel. The two tests that cover the line (tunnel_tests.rs
a_press_while_a_tunnel_warning_is_up_..., a_press_while_the_consent_is_being_saved_...) drive tunnel_and_open directly
and never look at the region's line afterwards.

Verify: in region_tests' fixture press Tunnel and open twice, Allow, reply 204 to the preferences save, 409 to the
answer, and read the card's refusal line. Fix: clear Region.refused when the raised warning goes or when an answer for
that id starts (observe the operation store), or show whichever is newer.

Reviewer's bucket suggestion: other. The refusal route is rare; the common part is a false status line with no harm.
Confidence: confirmed from source (not executed). Possible cover: none known; the field's doc comment says 'shown on
that request's card until the next press', which documents the mechanism but not the hidden refusal.
