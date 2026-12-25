# A tunnel on a port below 1024 is saved without a warning and then normally never starts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You want programs on an SSH host or in a sandbox to reach a web service at its usual port, so you enter 443 or 80 as the
port on that machine. The form accepts it and saves. On an ordinary account the system does not allow such a port, so
the tunnel never starts. Hosts says "Tunnels failed (retrying in 30s): cannot bind TCP tunnel port 443: Permission
denied". Nothing tells you to choose a port of 1024 or above, and "retrying" suggests that waiting could help.

## Details

`check_tunnels` in `crates/farhelm-proto/src/recipes.rs:1014-1042` refuses port 0, port 22 and duplicates. Host settings
and the recipe editor share it, and the box's help says "A port from 1 to 65535"
(`crates/gui/farhelm-gui/src/components/tunnel.rs:177`).

The supervisor binds `127.0.0.1` with the port as its own user and returns the system's error
(`crates/farhelm-supervisor/src/service/tcp_relays.rs:104-113`). The helm treats every failure alike and retries with a
delay that grows to 30 seconds (`crates/farhelm-helm/src/tensorlake/tunnels.rs:186-194`). Because all of a host's ports
are bound together, its other tunnels stay down too (recorded separately).

Sandboxes and containers run the supervisor as an ordinary user as well, and no code under `crates/` was found that
lowers the system's limit for them.

A fix: warn beside the field that ports below 1024 usually need administrator rights on that machine, and turn a
permission error into that advice. Refusing low ports outright would be wrong, since a root account or a host set up for
it can use them. The warning also fits the recipe form, where the failure otherwise shows only after a sandbox exists.

Confidence: likely. The missing check, the error text and the retry are confirmed from source. The premise that was not
verified is that the host or environment keeps the usual rule that ordinary accounts cannot open ports below 1024 on
`127.0.0.1`. An image, the sandbox provider or a host's Podman configuration can change it.

Suggested bucket: `other`. The message names the port, and an experienced user recognizes the cause.

Possible cover: R-MV2BV and R-W6A8Z specify the port checks and R-S6T33 the retries. None mentions low ports.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
