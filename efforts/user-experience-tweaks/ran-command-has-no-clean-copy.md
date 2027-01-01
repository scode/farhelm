# A command the agent ran has no one-click clean copy

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9 (narrowed after #7512)

## TLDR

Character-level selection in #7512 lets you drag over just the command text in a folded command row without picking up
`run ` or status/time labels. Selecting or triple-clicking the whole row still includes the `run ` prefix word, opening
the row still shows only later lines and output rather than the bare first line, and there is still no one-click Copy
command action on the row.

## Details

The word before the command (`run `) is still part of the row's text (`tool_word`,
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`), so triple-clicking or dragging from the start of the row
includes `run ` before the command (and paths in read/edit rows still carry their verb prefix). Separate status and time
labels are now omitted everywhere on copy (#7512). The open drawer still lists only later lines of a multi-line command,
the locations, and the output, so the first line of a command appears only in the header.

Fix: offer a one-click Copy command action on a command row, or exclude the verb prefix when selecting a single tool
row.

Suggested bucket: `other`. Dragging carefully over the command already works, so this is a small convenience.
Confidence: confirmed from source.

This came from the whole-product user-experience review of the reviewed commit and was narrowed after #7512 landed
character-level selection and removed status/time labels from transcript copies.
