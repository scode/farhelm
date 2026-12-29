# A late setup or update refusal can dismiss a concurrently published Adopt or Take over offer

Reviewed commit: b9979d92e53afdb3b7c6edbfed98661b7ef1c655

## TLDR

Hosts can briefly offer a remedy, then reconnect on its own and make that choice unavailable or refuse a press.

## Details

Review hosts-6/l1 at b9979d92e53afdb3b7c6edbfed98661b7ef1c655

Source only. At crates/farhelm-helm/src/provisioning/service.rs:4333-4343 the separate state read can see Connecting. On
another worker the actor can then publish its offer at crates/farhelm-helm/src/manager.rs:5646-5664 or 5671-5693 before
nudge_now at 4186-4196 sends the retry. Both frozen branches consume any nudge as a user decision and start an active
dial. If that dial fails the offer is lost. The late-refusal test settles the offer before the read. Check by following
that interleaving. Give refusal-only retries a distinct actor-side guard that ignores them in either frozen state while
preserving explicit retries. Synthesis extension, shipped route: crates/gui/farhelm-gui/src/hosts/offers.rs:607-619
permits manual Update while connecting, crates/farhelm-helm/src/provisioning/http.rs:279 routes to planning and
provisioning/service.rs:2187-2229,2302 allow Connecting through the initial check and probe independently. The embedded
helm runs Tokio Runtime::new (lib.rs:1543), so the actor can publish between two synchronous reads even without a yield.
An ownership result can also be awaiting learn_manager at manager.rs:5675 when the nudge is sent. Its stored watch
change is consumed at :5693 via :4631-4635. The lost offer can require a further Retry. No claim of adopting the wrong
machine.

Suggested bucket: other, a narrow race with recoverable missing action. Confidence: confirmed by source.

Possible coverage: R-89MR5 requires preserving the offer and does not accept a race.
