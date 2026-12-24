# The check that a custom permission clears the remembered default cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test claims that launching with custom permission flags resets the permission mode the New dialog preselects. It would
still pass if such a launch left the old mode, for example YOLO, in place, because nothing was remembered before it.

## Details

Bucket: `other`. A test gap with no current misbehavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-store-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JY8JV declares the leak half as `enforced_by: review`, so that half has no promised
test. No rule accepts a test that claims the check and cannot make it.

Location: `crates/farhelm-helm/src/store.rs:13788`

`only_an_explicit_selection_shapes_history_and_remembered_defaults` (starts `store.rs:13561`) asserts
`remembered_permissions` is None after the Goose launch (13750-13758), then records the custom launch and asserts None
again (13788-13797) with the message 'custom clears the default memory rather than leaking its words into a new dialog'.
Nothing sets a mode in between, so None proves no clearing. The leak half cannot fail through this read either:
`HelmStore::preferences` filters the stored word with `is_known_remembered_permissions_word` (`store.rs:7126`), which
returns false for 'custom' (`store.rs:2048-2051`), so a stored 'custom' also reads as None. The production code is
currently right (`record_launch_history`, `store.rs:236-240` and 309-318). A search for `LaunchPermission::Custom` in
crates/farhelm-helm/src showed no other test of this effect in the store or session tests.

Fix: record a YOLO or approve launch and assert that premise just before the custom launch, and read the raw column for
the leak half.

Confidence: confirmed by source reading; the test was not run or mutated.

Possible cover: R-0S4WZ and R-4VQPH name this test as their enforcement. R-JY8JV
(`crates/farhelm-proto/src/launch/CONTRACT.md:379`) says the read, its write validation and the successful-create
projection all exclude Custom, '`enforced_by`: review', so the leak half is declared as review-only there. R-RMC2Y
(`CONTRACT/launch-agent-options.md:462`) covers clearing by a harness default or a forced YOLO and does not mention
Custom. None accepts a test that claims the check and cannot make it.
