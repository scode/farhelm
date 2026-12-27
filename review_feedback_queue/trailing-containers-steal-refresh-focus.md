# A hidden Containers reply can replace the sandbox Refresh fallback while a dialog covers Settings

Reviewed commit: 9a98887502508cbb1a4c667bc2ea7626d8cdcbc4

## TLDR

Dismissing a dialog after a sandbox disappears can put keyboard focus on a different control, possibly another Delete,
instead of Refresh.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l4` at `crates/gui/farhelm-gui/src/settings/choices.rs:86`.

Source only. Clarification after checking settings/editing.rs:1258-1263 and 1160-1179: use an unsaved Tensorlake key
draft, so the close question keeps this page visible and outstanding list reads do not hold close. With that draft,
refresh Tensorlake, visit Containers for its first read, return to Tensorlake and focus a Delete before the replies.
Escape opens the save question (crates/gui/farhelm-gui/src/settings/editing.rs:1266). The ordered reads can now remove
the sandbox, then return a successful hidden Containers list (settings/tensorlake_sandboxes.rs:300,
settings/containers.rs:210-218,295-306). Both call settings/choices.rs:86-97 without checking which section is drawn.
layers.rs:1883-1890 overwrites the single fallback. On Keep editing, focus.rs:2181-2191 rejects the hidden Refresh and
2225-2228 uses general recovery, contrary to R-F17SX. Verify by extending the covered case in
settings/tensorlake_sandbox_tests.rs:630 with the second reply. Only register fallback for a list drawn in the layer or
key it to the lost control.

Suggested bucket: other, uncommon keyboard misdirection, a further confirmation still required.

Confidence: confirmed by source for losing the fallback, exact nearest control depends on layout.

Possible cover: none

Proposed drop: none
