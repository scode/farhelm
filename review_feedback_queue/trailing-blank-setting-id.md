# A whitespace-only setting ID can leave a labeled setting with no readable value

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

A reported setting can appear as just Model, with no readable value beside it or in its accessible name.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/l12` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:9156–9170`.

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394` adds the labeled strip, reusing the existing fallback.

Trace a current model ID of ordinary spaces with no matching choice or a blank choice name.
crates/farhelm-supervisor/src/direct_agent/transcript.rs:118–130 accepts nonempty ordinary spaces and acp.rs:6651–6670
retains the current ID. Under crates/gui/farhelm-gui/src/, direct_agent/view.rs:6647–6653,9156–9170 falls back to the ID
verbatim. host_text.rs:107–110,156–161 escapes ordinary spaces unchanged for both outputs.
direct_agent/view/prompt_strip.rs:175–182 uses that value for the name too. tests.rs:20178–20211 covers only visible
fallback IDs. Use an explicit placeholder from crates/farhelm-proto/src/text.rs:309–317 when the fallback itself is
blank, preserving the original ID for operations. Check both drawn and spoken values.

Suggested bucket: other, rare ambiguous display.

Confidence: confirmed by source, no execution.

Possible cover: R-QHC43 requires showing reported settings. Separate from an unreported current value because this one
is reported.

Proposed drop: none
