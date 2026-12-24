# The test that approving a host add contacts nothing cannot detect contact

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the user approves an agent's request to add a machine, approval is only meant to let the app's normal add flow
continue. The test that says approval by itself contacts nothing would still pass if approval did start contacting the
machine. The code is correct today.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/agent_listing_real_stack.rs:393`.

The doc of `host_add_cli_reports_accepted_edited_destination_and_declined`
(`crates/farhelm/tests/e2e/agent_listing_real_stack.rs:305-309`) says 'Approval itself does not contact/install a host'.
The check (389-402, 'approval alone performs no host installation or registration') is that the host list keeps its
length and has no row for either destination, read once right after the command exits. The approved destination is
`user@approved.invalid`, which cannot resolve. Adding a host discovers first: `probe_owned` contacts the destination
(`crates/farhelm-helm/src/provisioning/service.rs:1107` on), and a host is registered only if a supervisor answers or
the user confirms a setup plan (`provision_host`, `crates/farhelm-helm/src/provisioning/http.rs`). So a helm that began
discovery on Allow would try to reach the address, fail, and list nothing. The check would catch only a helm that
registers the row directly. The helm's own test, `host_add_validates_edits_and_has_one_receipted_winner`
(`crates/farhelm-helm/src/agent_requests.rs:18171-18259`), likewise only compares the number of hosts at the end.
Product code is right: `host_add_for_agent` (`agent_requests.rs:3727-3769`) waits for the answer, sends the receipt and
replies, and for a host add `answer_approval` (`crates/farhelm-helm/src/approvals.rs:759` on) only validates the edit
and builds the verdict.

How to verify: read the two tests beside `probe_owned`.

Fix: give the helm's test a provisioning backend that counts probes and assert none ran, and narrow the end-to-end doc
to registration.

Reviewer's suggested bucket: other. A test gap over correct code.

Confidence: confirmed by source for the two tests named. A search of `agent_requests.rs` and `approvals.rs` found no
test that counts probes; other files were not searched. No mutation was run.

Possible cover: none known.
