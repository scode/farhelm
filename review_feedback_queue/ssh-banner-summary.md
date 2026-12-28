# Interactive SSH summary omits the banner override needed to show browser checks

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A client following only the sign-in summary could leave users waiting for a browser check that never appears.

## Details

### Source from `ssh/f5`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/client/CONTRACT.md:121-122`

R-9RGY3 at crates/farhelm-helm/src/client/CONTRACT.md:121-122 requires an interactive master but omits the mandatory
LogLevel=INFO at :397-401. Inheriting a quiet log level while meeting that summary hides the banner carrying the link.
Include the override in the summary. Current implementation and ssh/tailscale.rs:1849-1857 enforce it.

Suggested bucket: other, spec only. Confidence: confirmed by text.

Possible cover: none

Proposed drop: none
