# A printed URL directly beside a live chat label can lose its click target

Reviewed commit: dbdbb4828acdc21740a8394d151285b196eade9f

## TLDR

When a Markdown link includes its trailing space inside the label and a printed web address follows immediately, the
reader sees two separate destinations but only the label responds.

## Details

Review chat-9/l8 at dbdbb4828acdc21740a8394d151285b196eade9f

Static source in crates/gui/farhelm-gui/src/direct_agent/. transcript.rs:3962-3980 checks for an empty trimmed label but
preserves the trailing space. With a short plain label ending in a space and an ordinary printed URL starting at the
next span, grid-model's URL match starts exactly at label.end. links.rs:158-193 treats this as nonoverlapping and
qualifies the label. But linked at 341-361 uses inclusive comparisons against every label and drops that match before
constructing Web. The prior exclusion for touching line controls remains applied to the new live labels, even though
INTERNALS.md:156-159,1504-1509 (R-NFHM0) excludes touching line controls and crossing matches, and
CONTRACT/direct-agents.md:1014-1022 requires ordinary printed links. Compare tests.rs:14785-14805, which concerns a fold
control. Use strict overlap for live web labels, keeping inclusive exclusion for controls and ensuring shortened paths
cannot touch a live link.

Suggested bucket: other — unusual formatting leaves an address available for manual copy. Confidence: confirmed by
source.

Possible coverage: none
