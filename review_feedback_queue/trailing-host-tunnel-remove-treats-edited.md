# Host tunnel Remove treats an edited row matching another saved row as unchanged

Reviewed commit: 980938f5ae61e017e233d779d4714804287c4a66

## TLDR

Returning from an approval can put focus on Remove and let Enter erase a tunnel the user just edited.

## Details

Review hosts-18/l3 at 980938f5ae61e017e233d779d4714804287c4a66

All paths relative to crates/gui/farhelm-gui/src/. With stored mappings A and B, edit B to C and A to B. Both draft
ports can be distinct. hosts/settings/tunnels.rs:126–135 compares the whole draft and knows it is unsaved, but 459–478
looks up B by the current typed port, so components/tunnel.rs:256,372 classifies the first row as unchanged. Remove can
regain focus under R-EN4P4 and deletes that row by key (188–194), losing the edited mapping from the intended pair.
Track the original mapping per stable row key (166–175), updating baselines on reload/save, like the recipe editor.
Check the card return with two edited rows, including a new row matching another stored mapping. Clarification after
reading hosts/INTERNALS.md:271–274, R-VJ0D4. The list is one draft across pushes. The proposed keys are local to an
editing session only. Even a newly appended row can consume the baseline of a different existing row. The saved B
remains recoverable in storage, but the unsaved edit to the pair is lost. focus.rs:3003–3025 prefers the unmarked Remove
before fallback.

Suggested bucket: other, uncommon loss of easily retyped form input. Confidence: confirmed by source only.

Possible coverage: none
