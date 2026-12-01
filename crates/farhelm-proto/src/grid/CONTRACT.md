+++
summary = "Grid stream format: how a terminal reaches its viewer as styled runs; JSON control and binary row/frame/history payloads, bounds, tolerance of unknown fields; golden fixtures replayed by proto and the GUI grid model."
implements = ["terminal-core","terminal-links"]

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/code-too-long.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/focus-missing-in.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/key-mac-not-bool.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/key-too-long.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/key-undefined-modifier.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/mouse-down-no-button.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/mouse-unknown-kind.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/mouse-wheel-button-2.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/mouse-x-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/paste-missing-last.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/paste-too-long.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/text-too-long.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/invalid/unknown-type.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/tolerated/key-mac-false.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/tolerated/key-unknown-field.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/focus-in.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/focus-out.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/key-all-modifiers.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/key-longest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/key-mac.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/key.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/mouse-down.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/mouse-move-no-button.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/mouse-up-right.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/mouse-wheel-down.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/paste-last-empty.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/paste.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/input/valid/text.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/ascii-width-mismatch.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/ascii-width-mismatch.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/color-below-default.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/color-below-default.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/color-between-palette-and-rgb.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/color-between-palette-and-rgb.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/color-past-rgb.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/color-past-rgb.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/cursor-past-cols.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/cursor-past-cols.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/cursor-past-rows.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/cursor-past-rows.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/empty-text.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/empty-text.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/frame-cols-past-largest.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/frame-cols-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/frame-rows-past-largest.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/frame-rows-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/frame-shift-past-rows.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/frame-shift-past-rows.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/history-cols-past-largest.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/history-cols-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/history-run-past-cols.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/history-run-past-cols.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-history-count.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-history-count.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-row-count.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-row-count.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-row-length.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-row-length.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-run-count.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/huge-run-count.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-cursor-shape.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-cursor-shape.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-discriminator.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-discriminator.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-link-utf8.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-link-utf8.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-text-utf8.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-text-utf8.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-wraps.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/invalid-wraps.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/link-id-too-long.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/link-id-too-long.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/link-out-of-range.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/link-out-of-range.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/link-uri-too-long.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/link-uri-too-long.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/non-ascii-width.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/non-ascii-width.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/noncanonical-background-default.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/noncanonical-background-default.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/noncanonical-foreground-default.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/noncanonical-foreground-default.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/overlapping-runs.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/overlapping-runs.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/reserved-cursor-flags.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/reserved-cursor-flags.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/row-length-before-next-field.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/row-length-before-next-field.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/run-end-past-largest.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/run-end-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/screen-y-past-largest.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/screen-y-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/text-past-cell-budget.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/text-past-cell-budget.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/too-many-links.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/too-many-links.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/trailing-message-byte.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/trailing-message-byte.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/trailing-row-byte.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/trailing-row-byte.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/truncated-header.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/truncated-header.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/truncated-integer.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/truncated-integer.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/truncated-row-text.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/truncated-row-text.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unknown-kind.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unknown-kind.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unknown-row-flags.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unknown-row-flags.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unsafe-first-line.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unsafe-first-line.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unsafe-last-line.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unsafe-last-line.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unsafe-revision.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/unsafe-revision.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-frame-cols.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-frame-cols.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-frame-rows.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-frame-rows.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-history-cols.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-history-cols.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-width.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/invalid/zero-width.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-00.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-00.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-01.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-01.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-02.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-02.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-03.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-03.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-04.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-04.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-05.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-05.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-06.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-06.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-07.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-07.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-08.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-08.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-09.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-09.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-10.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-10.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-11.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-11.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-12.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-12.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-13.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-13.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-14.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-14.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-15.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/corpus-15.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/field-leading-bom.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/field-leading-bom.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame-bar.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame-bar.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame-shift.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame-shift.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame-underline-cursor.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame-underline-cursor.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/frame.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-empty-at-last-line.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-empty-at-last-line.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-full-width.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-full-width.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-last-line.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-last-line.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-wrapped-with-trailing-blanks.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history-wrapped-with-trailing-blanks.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/history.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/optional-fields.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/optional-fields.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/rows-blank.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/rows-blank.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/rows-empty.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/rows-empty.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/rows.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/rows.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/wide-wrap-padding.bin"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/binary/valid/wide-wrap-padding.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/clipboard-missing-last.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/clipboard-unknown-target.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/hello-history-cap-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/hello-missing-history-cap.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/hello-rows-past-largest.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/hello-zero-cols.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/missing-type.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/not-an-object.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/state-default-color-as-default-bg.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/state-missing-default-fg.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/state-missing-exit.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/state-palette-default-fg.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/state-unknown-exit.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/state-unknown-mouse-mode.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/invalid/unknown-type.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/tolerated/hello-unknown-field.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/tolerated/state-unknown-field.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/clipboard-first-part.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/clipboard.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/hello-limits.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/hello.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/history-reset.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/state-click.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/state-drag-alt-screen.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/state-exited.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/state-running.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/output/valid/state-signaled.json"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/src/grid_tests.rs"
tag = "move"
reason = "grid format tests; belong in src/grid/"

[[owns]]
path = "crates/farhelm-proto/src/grid.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the manifest claims each of the 200-odd golden fixture files by exact path (about 7.8 KB); the rules themselves are about 9 KB"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "11 one-line rule summaries put the summary at 27% of the file, over the 15% share"
+++

# Grid streams

How a terminal reaches its viewers: the supervisor interprets the terminal host's output and sends the screen as rows of
styled runs. The format, its bounds and its golden fixtures are in `crates/farhelm-proto/src/grid.rs` and
`crates/farhelm-proto/grid-fixtures/`; the GUI's grid model replays those fixtures in place.

## Summary

**What a grid stream is**

- R-HJEGZ: Every terminal attachment's data channel carries a grid stream: rows of styled runs from the supervisor's
  interpretation of the host terminal's output.
- R-D8EV6: The grid stream format is not permanent: it changes with ordinary protocol bumps, unlike the terminal host's
  protocol and snapshots.

**Framing and decoding**

- R-VMZVR: Rows, frame and history are binary records marked by a zero byte then kind (1 rows, 2 frame, 3 history);
  controls and all viewer input stay JSON.
- R-N619G: A peer never accepts the former row-bearing JSON as a fallback; the hello's protocol check must refuse
  mismatched helms and supervisors before an attachment starts.
- R-ZNM9G: Row flag bit 1 (wide-wrap padding) requires bit 0; unknown bits are refused; copy, selection and link
  detection omit that column but keep ordinary spaces.
- R-JA2Q5: Present default foreground/background colors are refused, while an explicit default underline stays distinct
  from absence.
- R-29ZYE: Binary grid decode is hardened: bounds before allocation, checked reads, counters within JavaScript's exact
  integers; unknown kinds, bad UTF-8, truncation, trailing bytes are errors; no style or hyperlink dictionary survives a
  message.
- R-DRV2Q: Packing counts the actual binary envelope, rows and links against the 32 KiB target and 1 MiB hard bound; a
  row over the target goes alone.

**Pause, stall and their limits**

- R-HXE7S: The supervisor ends an attachment that stays paused past its 60 s stall timeout, counted from the pause (what
  ends a client that stopped reading).
- R-1ARWD: The stall timeout sets a slowest still-reading client: about 47 KB/s locally in catch-up, 10 KB/s with little
  in flight, about 110 KB/s over ssh if the link holds about 4 MiB more (a figure that moves with the link); deadline
  rearming is not built (accepted gap).
- R-0FJN8: Huge rows (alone in messages up to 1 MiB) can overflow the 16 MiB budget and end the attachment as stalled,
  shown with Reconnect; per-attachment credits are not built (known gap).

## Rules

### R-HJEGZ: Every attachment is a grid stream

The terminal runs in a terminal host and the supervisor interprets its output. Since every attachment carries a grid
stream, `Attach`, `Attached` and the client's terminal socket say nothing about stream kind, and `SessionInfo` and
`TabInfo` report no terminal kind.

enforced_by: test:crates/farhelm-proto/src/lib.rs::attached_json_shape_is_pinned,
test:crates/farhelm-proto/src/lib.rs::a_session_cached_with_terminal_kinds_still_decodes, review

### R-D8EV6: The format follows the protocol version

The terminal host's protocol and snapshots are permanent; this format is not.

enforced_by: review

### R-VMZVR: Binary records and JSON controls

The `rows`, `frame` and `history` messages are fixed-field little-endian binary records. The controls are `hello`,
`state`, `history_reset` and `clipboard`.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::json_rows_frame_and_history_are_refused_on_the_wire,
test:crates/farhelm-proto/src/grid_tests.rs::binary_fixtures_match_the_rust_encoder_and_refusal_premises

### R-N619G: No JSON fallback

Replacing the row-bearing JSON with binary records is an incompatible wire change, which is why the hello must refuse
the mismatch. The desktop app needs no check of its own.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::json_rows_frame_and_history_are_refused_on_the_wire,
test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch

### R-ZNM9G: Wide-wrap padding

Bit 1 of a row's flags marks the unused last column left when a wide character wraps; bit 0 marks a soft wrap. Copy,
selection and link detection omit the padding column even when it has its own styled run.

Why: an older receiver would either reject the bit or infer padding from the next row and lose a printed space, so the
bit needed a protocol bump.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::padding_without_a_soft_wrap_cannot_be_encoded,
test:crates/farhelm-proto/src/grid_tests.rs::invalid_fixtures_are_rejected_for_their_own_reason,
test:crates/gui/farhelm-grid-model/tests/model.rs::copy_and_word_selection_respect_the_padding_bit,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_styled_padding_run_is_outside_the_printed_url

### R-JA2Q5: Default colors

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::invalid_fixtures_are_rejected_for_their_own_reason,
test:crates/farhelm-proto/src/grid_tests.rs::color_wire_values_and_their_gaps

### R-29ZYE: Hardened binary decode

Counts and lengths are bounded before allocation or slicing, and every read checks the remaining bytes. Shared row,
color, link and ordering validation still applies. Text and message-local hyperlink strings are length-prefixed UTF-8,
and no style or hyperlink dictionary survives a message.

enforced_by:
test:crates/farhelm-proto/src/grid_tests.rs::every_binary_prefix_is_refused_until_the_complete_message_arrives,
test:crates/farhelm-proto/src/grid_tests.rs::every_bound_accepts_its_limit_and_refuses_one_past_it,
test:crates/farhelm-proto/src/grid_tests.rs::invalid_fixtures_are_rejected_for_their_own_reason,
test:crates/farhelm-proto/src/grid_tests.rs::binary_fixtures_match_the_rust_encoder_and_refusal_premises, review

### R-DRV2Q: Packing

A whole row that exceeds the target still goes in a message of its own.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::message_size_limits_are_inclusive_and_enforced_on_both_sides,
review

### R-HXE7S: The stall timeout

The resume's own wait in the helm's shared writer queue, behind other input, uploads and control messages, comes out of
the same 60 seconds.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_pause_past_the_stall_timeout_ends_the_stream,
test:crates/farhelm-supervisor/src/service/connection.rs::repeated_pause_spam_never_moves_the_stall_anchor

### R-1ARWD: The slowest client the stall timeout allows

From the pause a client must drain the 512 KiB between the marks plus whatever was already on its way (up to the
supervisor's writer queue, 64 messages of about 32 KiB, and what the link holds) within the 60 seconds. That is about 47
KB/s locally during a scrollback catch-up, the realistic case for a pause, since the sender then fills its writer queue;
about 10 KB/s when little was in flight, such as live output that falls behind slowly; and about 110 KB/s over ssh if
its channel window and socket buffers hold about 4 MiB more, a figure that moves with however much the link actually
holds.

Accepted gap: rearming the deadline while the client keeps draining would remove the floor, but needs the helm to report
progress and the supervisor to act on it, a protocol and supervisor change; the marks keep the floor low enough without
it.

enforced_by: review

### R-0FJN8: Huge rows can overflow the budget

The pause leaves 14 MiB of the budget for what arrives after it, plenty at the sender's 32 KiB packing. Rows too large
for that packing go alone in messages of up to 1 MiB, and a writer queue full of them (output that makes huge rows) can
exceed the budget; that ends the attachment as stalled, and the desktop app shows it as any stall, with Reconnect, until
the user reconnects.

Known gap: the budget stays the hard bound; per-attachment credits that would avoid it are not built.

enforced_by: review
