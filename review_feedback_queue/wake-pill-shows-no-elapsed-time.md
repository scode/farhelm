# Launching on a suspended host shows no elapsed time and offers no way to stop

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user launches on a sandbox that was suspended overnight. The launcher closes and a pill says "Resuming <host> and
connecting — your session will start once it's ready". It stays exactly the same until the host is ready, which can take
more than two minutes. Every other slow launch counts seconds and names the session. Here the user cannot tell slow from
stuck, cannot stop a launch on the wrong host, and cannot start another session meanwhile.

## Details

`WakePill` in `crates/gui/farhelm-gui/src/launcher/pill.rs:325-372` holds the host, the provider's verb and a spinner.
`ProgressPill` in the same file also holds when the launch was sent, a clock that redraws every second and the session
name. The wake sentence is also used for Restart with and Replace with, though Restart with starts no new session.

How long it can last: the helm allows a Tensorlake resume 120 seconds
(`crates/farhelm-helm/src/tensorlake/lifecycle.rs:211`), and the launcher's own 60-second budget is paused while the
provider works (`launcher/launch/wake_state.rs`, `Budget` and `ResumeWait::observe`).
`a_504_before_the_provider_phase_keeps_the_launch_preparing` in `wake_tests.rs` pins that a 75-second provider phase
ends nothing. `entry::new_available` is false throughout.

Fix: give the wake pill the same seconds counter, counted from the press, and the session name. Offering Cancel would be
safe, since no create has been sent yet, but pills take no input (R-FQ0R9), so it needs another place.

Confidence: confirmed from source. Suggested bucket: `other`; the wait is bounded and normally succeeds.

Possible cover: R-EZK2T specifies that the launcher shows its own Resuming preparation, and R-VQZWW the paused budget.
R-E733N asks for elapsed seconds once the launch request has waited, which starts after the wake. None accepts the
missing time or the missing way out. `environment-launch-blocks-all-launches.md` is about the same lack of Cancel for a
new environment.

Found by the whole-product user-experience review. Source reading only; nothing was run.
