# Installer retries a failed connection for up to ten more minutes and reports the second request’s error as the first

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When a release lookup stalls, the installer can stall again just to explain the failure. If the connection recovers it
discards the original cause.

## Details

Review report update-1/f1 on 699f85a98cb9af20e0e6524bdfd4e4222c9e623d

Corrected the test reference after checking final line numbers. Trace scripts/install.sh:899-903,980-985. Both discard
stderr then call report_unreachable on empty or 000 status. Lines 269-300 repeat the GET under the same 600-second
limit. A connected server that sends no response can consume both full budgets. A different HTTP error on retry is
printed alongside the original connection diagnosis, while a successful retry usually leaves no cause. Capture the first
curl diagnostic separately from its body and status and avoid the second request. Adjust
scripts/test-install-sh.sh:2668-2678 to expect a single request and check the original cause.

Synthesis: Scope is the script when it fetches latest or checksums. The desktop updater sets both overrides at
crates/farhelm-desktop/src/updater.rs:1813-1814, bypassing both requests at scripts/install.sh:885-886,976-977. The
silent curl fixture verifies two requests but cannot distinguish their causes. Remote host Update uses a separate
provisioning path.

Suggested bucket: other because adds delay and potentially incorrect diagnostics on connection failures. Confidence:
confirmed by source.

Possible cover: none

Proposed drop: none
