# The test that an unknown terminal kind is refused fails for a missing field instead

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test guards against attaching the wrong terminal when a newer peer names a terminal type this build does not know. The
test would keep passing if that guard were removed, so such a regression would go unnoticed.

## Details

Bucket: `other`. A test gap; the product code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-proto/src/lib.rs:9605`.

`unknown_terminal_selector_kind_fails_decode` (`crates/farhelm-proto/src/lib.rs:9605-9624`) builds an `attach` body with
an unknown selector kind `holo` and expects only that `parse_control` errors. `ControlMsg::Attach` has had a required
`stream: StreamKind` with no serde default since protocol 97 (`lib.rs:4925-4928`), and the body has no `stream`. If
TerminalSelector (`lib.rs:2325-2339`) gained a catch-all that maps unknown kinds to Agent, the frame would still fail on
the missing field and the test would stay green. No other test covers an unknown selector kind (a search of crates/ for
the kind and the test name finds only this one). Its sibling at `lib.rs:9520-9539` was updated with `stream`.

Verify: read the two bodies side by side.

Fix: add "stream": "grid" to the body, and assert that the same body with kind `agent` decodes, or that the error names
the unknown variant.

Confidence: confirmed by source; not executed.

Possible cover: none.
