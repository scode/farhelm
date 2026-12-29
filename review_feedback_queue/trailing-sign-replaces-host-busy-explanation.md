# Sign in replaces its host-busy explanation when an unrelated launch starts

Reviewed commit: ecf293d1eb1f20e0cf1cae5c6950eb53c0adc0a3

## TLDR

During a pending retry, starting a session elsewhere can make Sign in say to wait for that launch even though the host
itself is still busy.

## Details

Review hosts-4/l3 at ecf293d1eb1f20e0cf1cae5c6950eb53c0adc0a3

CONTRACT/launcher-flow.md:545-551 (R-X9EF2) requires keeping the other reason.
crates/gui/farhelm-gui/src/sign_in.rs:516-526 returns the launch reason before consulting the host key, used at 573-585
on all three surfaces. Retry itself uses Work::RetryHost (hosts/remedies.rs:124), which does not block a new launch as a
registry change (operations.rs:417-440). While its reply and host refresh are pending the old Sign-in needed row can
remain. The test sign_in_says_what_it_waits_for_on_every_surface checks each hold separately. Check overlapping holds
with a RetryHost first and a launch second. Check the host key first after the open-question exception.

Suggested bucket: other, wrong temporary advice only. Confidence: likely, assumes the host push can lag a second user
action while a Retry remains out. Static analysis only.

Possible coverage: none
