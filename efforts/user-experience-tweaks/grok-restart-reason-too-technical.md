# The reason why Restart is unavailable for a new Grok session is long and uses internal terms

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

For most agents the greyed Restart gives one simple condition, such as submitting the first prompt. For a new Grok Build
session it shows five or more sentences: Restart becomes available "once the saved records are verified", Grok "normally
reports its ID at startup", Farhelm must "confirm Grok's saved conversation", and updates to Grok can break this. The
user is not told plainly to send a message and wait for the first reply.

## Details

The first part comes from the Grok case of the readiness text (`crates/farhelm-proto/src/lib.rs:1992-2002`), which
includes the sentence about the ID. The app then appends a note about verification and, where it applies, an invitation
to send feedback (`verification_note` and `feedback_note` in `crates/gui/farhelm-gui/src/session_list/restart.rs`). The
same text is used for Restart with (`crates/gui/farhelm-gui/src/launcher/entry.rs`, `not_captured_reason`). The
condition is stated twice, in different words.

To verify, read the assembled text for a running Grok Build session without a captured conversation.

Fix: use one condition and at most one caveat, for example: "Restart becomes available after Grok's first reply, once
Farhelm has checked its saved conversation. A Grok update can break this until Farhelm is updated too." Drop the
sentence about the ID.

Suggested bucket: other. The information is present and true, and hard to read. Confidence: confirmed from source; the
text was assembled by reading.

Possible cover: R-1DHJ0 asks for the agent's name and for when Restart becomes available and does not prescribe these
words. R-S249S governs the hint about hook setup and does not cover this one.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
