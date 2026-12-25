# A failed tunnel's 'retrying in 30s' never counts down

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

One of a host's tunnels to your side cannot start, for example because a program on the host already uses the port. You
stop that program and watch the host's details, which say "Tunnels failed (retrying in 30s)". The number still says 30
after 10 and after 29 seconds, and also while Farhelm is trying again. You cannot tell whether anything is happening or
when the next try comes.

## Details

The retry loop in `crates/farhelm-helm/src/tensorlake/tunnels.rs:186-194` publishes `Retrying` with the delay in seconds
once, right after a failure. It then sleeps for that long and tries again without publishing anything. The delay doubles
from 1 second up to 30. `tunnel_lines` in `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:364` prints the pushed
number and uses no clock.

A fix: publish the time of the next attempt and count down to it with the shared one-second clock (R-43P5B, R-SCPF4), or
drop the number and say "retrying", as the sidebar's words already do (`tunnel_warning`, same file, line 187). The
second is much smaller. A way to retry the tunnels at once would help more: today the user has to reconnect the host,
which on an SSH host is done by its Retry.

The state is a wire type, so a new field for the due time has to follow the rules for the GUI interface.

Confidence: confirmed from source. Suggested bucket: `other`. The number is wrong by at most 30 seconds.

Possible cover: none found. R-S6T33 specifies the delays and says nothing about what is shown.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
