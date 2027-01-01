# The Clear summary leaves out how a malformed trigger affects held messages

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The specification summary can lead an implementer to release messages into a conversation the user did not request.
Current code handles this case.

## Details

Review report launch-5/l12 on 8a609aff58a320743a42720e738552d83c95797a

In crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:800–807 R-BWGME says “honor even unexpected or late resets”
and “Return waiting prompts for recall on timeout or reset.” But :2944–2945 adds “A malformed or different UUID cannot
confirm the request. Remember an unexpected reset across adoption and mark the new conversation in every snapshot until
the next reset”. A reader treating a supplied but unparsable trigger like an omitted one would honor the reset, clear
the host queue, and mark it requested. On a single advance,
crates/gui/farhelm-gui/src/direct_agent/outbox.rs:491–496,522–531 then releases the separate viewer-held draft. The
protocol requires the marker but does not specify the malformed-ID distinction. Compare claude/clear.rs:170–178 and
claude/mod.rs:3485–3511. Add the trigger distinction and persistence requirement to the summary, or point explicitly to
the trigger and snapshot cases in detail.

Suggested bucket: other, specification only.

Confidence: confirmed by source and text.

Possible cover: R-A70GF and the protocol snapshot rule explain how to consume the flag.

Proposed drop: none
