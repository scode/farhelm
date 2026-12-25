# A machine that never answers is reported as 'SSH sign-in timed out'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The most common mistake when adding a host is an address with a wrong digit, a sleeping machine or a VPN that is down.
After 15 seconds Farhelm says 'SSH sign-in timed out · SSH started: yes'. No sign-in ever began. The user checks
passwords and keys and does not think of the address or the power switch. Update and Uninstall on a listed host that is
off say the same.

## Details

The check opens SSH with a limit of 15 seconds (`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:31`). When it
runs out, `expired()` (`crates/farhelm-helm/src/ssh_sign_in.rs`, about 795 to 807) names the step 'SSH sign-in timed
out', also when no question was asked. `classification`
(`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:635-648`) and `gui_reason` (668 to 684) use the same words. The
code can tell the cases apart, because `BeforeQuestion` means that no question was reached.

When SSH itself reports an unknown name or a refused connection, the text is the better 'SSH could not connect or log in
to the host'. A test in `crates/farhelm-helm/src/provisioning.rs` (about 7285 to 7310) pins the sign-in words for a
silent peer. A short connect timeout in the user's own SSH configuration also gives the better text.

Verify: read `expired()` and its caller. Fix: for a time-out before any question and without SSH output, say 'The host
did not answer within 15 seconds. Check the address, that the machine is on, and your network or VPN.'

Suggested bucket: `high`, because it is a common failure, often met on first use, and the message points at the wrong
cause.

Confidence: Confirmed from source and the test for the wording; not observed running.

Possible cover: R-WAPH7 covers the uncertainty between connecting and signing in and does not call silence a sign-in.
`plans/queue/ssh-sign-in-completes.md` does not change this text.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
