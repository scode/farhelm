# The all-tabs Delete contract contradicts the adopted-process rule when a socket has a new occupant

Reviewed commit: fe5abe14313233ec638701c928efbb9ea235d5a2

## TLDR

The product spec promises refusal if another terminal answers at a tab’s socket. A confirmed Delete can instead finish
by ending just the original tab and leaving the other terminal alone.

## Details

Review terminal-2/l5 at fe5abe14313233ec638701c928efbb9ea235d5a2

R-9BG71 at CONTRACT/destructive-consent.md:180-189 states both rules without qualifying the socket refusal. R-MARCS at
crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:316-319 explicitly forbids judging the replacement for a held
socket, consistent with R-FECXS:219-224. Trace a listed unavailable tab retaining its adopted process.
crates/farhelm-supervisor/src/service/session_hosts.rs:650-669 skips its record for settlement, :711-725 excludes it
from fresh checks, :1664-1696 permits it with tab consent. Restrict the foreign socket refusal in R-9BG71 to sockets no
runtime holds and state the adopted-tab exception alongside the main terminal exception. No reason to contact a
replacement.

Suggested bucket: other, contradictory behavior specifications. No wrong process termination shown. Confidence:
confirmed by source and contracts.

Possible coverage: R-MARCS specifies the implemented side of the contradiction.
