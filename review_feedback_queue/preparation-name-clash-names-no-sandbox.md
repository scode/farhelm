# A leftover sandbox that blocks snapshot preparation is not named

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Adding a host or launching a sandbox session fails after two minutes with 'a sandbox still occupies the recipe's
preparation name; remove it in Tensorlake or retry later'. Tensorlake's dashboard may list many sandboxes, and the
message does not say which one to remove. Farhelm's own list of leftover sandboxes does not show it.

## Details

The message is at `crates/farhelm-helm/src/tensorlake/build.rs:1792`. The same refusal for a snapshot build names the
sandbox (`:884`). Settings leaves it out because its name belongs to a saved recipe
(`crates/farhelm-helm/src/tensorlake/orphans.rs:145-172`, R-EE48X).

To verify, compare the two messages. A fix puts the sandbox's name into the text, as the build does.

Confidence: confirmed from source.

Suggested bucket: `other`. It is rare, but the only remedy cannot be followed as it is worded.

Possible cover: R-EVWJS and R-JDKE0 say that such a sandbox needs cleanup in Tensorlake, not that it may go unnamed. The
filter for rare glitches might apply. It was not used, because the block lasts until the user removes the right sandbox.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
