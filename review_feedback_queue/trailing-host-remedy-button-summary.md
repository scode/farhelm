# R-NBDPZ summary omits the required placement of the Host settings button after the remedy

Reviewed commit: 0cdcd20bca4440821787f03766bbcc84810d8e0d

## TLDR

The short host-row spec permits placing the new action away from its explanation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-2/l1` at `CONTRACT/hosts-ui.md:73-74`.

Corrected summary location at range end. CONTRACT/hosts-ui.md:73-74 says “actions open from the row or avatar menu;
details show per-row facts (list in detail)”. Lines 410-411 require “On an ordinary SSH host, a changed identity's
remedy is followed by a button that opens Host settings.” CONTRACT/settings-and-preferences.md:325-332 requires a button
but does not specify order. Putting it before the remedy satisfies both summaries and fails the detail. Mention the
following inline button in the summary. hosts.rs:1016-1038 implements the detail.

Suggested bucket: other, spec only.

Confidence: confirmed by source.

Possible cover: R-9BKQW covers presence only.

Proposed drop: none.
