# Wayland paste summary promises conversion and warnings in cases the detailed contract exempts

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The short rule can lead an implementer to warn about pastes that should stay silent. The exception for a field already
containing a carriage return has since been added.

## Details

### Source from `messages/f2`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99 and 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61

Location: `CONTRACT/terminal-links.md:34`

R-5W6NH lines 34-39 name only agent forms as the exception to Windows conversion. Lines 194-197 also preserve foreign
Wayland returns in a box already holding one. Following the summary breaks
crates/gui/farhelm-gui/src/components/tests/text_input.rs:989-999. The closing warning at :38-39 likewise omits failed
and already dropped reads and overlapping pastes at :203-205, contrary to direct_agent/tests.rs:14724-14779 under the
same GUI source directory. Include those cases and lone CR explicitly or point to those specific exceptions in the
summary.

Suggested bucket: other, contract consistency with concrete contrary behavior.

Confidence: confirmed by source

Possible cover: none

Proposed drop: none

Coverage check against bcdbb36d CONTRACT/terminal-links.md:35-42,210-215 R-5W6NH. The summary now covers lone returns
and the external Wayland exception. It still promises a notice without the detail’s exclusions for failed reads,
previously dropped pastes and potentially superseded requests.
