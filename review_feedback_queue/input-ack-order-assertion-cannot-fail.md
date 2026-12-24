# The acknowledgement-order check in a terminal host test can never fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test named for the order in which typed input is acknowledged has an order check that is true by arithmetic. There is
no user-visible defect.

## Details

Bucket: `other`. Test quality only; the client's own validation would still catch a host that broke the rules.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/terminal_host_client.rs:650-654`, `inputs_are_acknowledged_in_order`.

The test asserts that the inputs `counts.resolved()` calls resolved form a prefix of the four. `InputCounts::resolved`
is `self.written + self.discarded >= ticket.end` (`crates/farhelm-supervisor/src/hosts/client.rs:397-399`) and the
ticket ends increase, so the resolved ones form a prefix for any counts at all.

The neighboring check that the written count never goes down is already enforced below the test:
`InputWindow::acknowledge` in `client.rs` turns a decreasing total, or one that ends inside an `Input`, into
`ClientError::Malformed`, which the test's `unwrap()` would report. A host that broke the acknowledgement rules would
therefore still fail this test, but through the client's validation and not through these assertions. Delivery order is
really tested, by the order of the lines in cat's output.

Fix: drop the prefix check, or assert that `written + discarded` always equals some ticket's end. It must not require
one acknowledgement per input: `crates/terminal-host/SPEC.md`, "Input", says one `InputAck` may cover several.

Confidence: confirmed from source, not run.
