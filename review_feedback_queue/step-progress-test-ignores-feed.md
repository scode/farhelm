# The test for per-step setup progress passes even if steps never notify the window

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test that says it proves a setup run notifies the window at each step would still pass if steps stopped notifying
it; the window would then show a frozen progress list while this test stays green.

## Details

Bucket: `other`. Test only, with partial cover elsewhere.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-6/l1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:14242`

`initial_revision` is taken at `provisioning.rs:14242`, before probe and `start_add`. `start_run` bumps the feed
unconditionally when it admits the run (`crates/farhelm-helm/src/provisioning/service.rs:2917`). So
`revisions.changed().await` and `*revisions.borrow_and_update() > initial_revision` (14268) are already satisfied by
admission, whether or not `set_step` (`service.rs:4228-4246`) bumps. Nothing later in the test looks at the feed: the
completed, skipped, degraded and failed states are read through `wait_finished`. The doc comment 'Step transitions
publish feed revisions' (14228) is therefore not checked. Verify by reading: with the bump at `service.rs:4245` removed,
every assertion of this test still holds.

Fix: once backend.entered shows the first step held in Running, mark the receiver seen, release the step, and require a
further change whose reread shows that step finished; or count bumps with `observe_bumps` per transition. Partial cover
elsewhere: the UI channel test around `crates/farhelm-helm/src/ui_channel_tests.rs:1935` calls `set_step_for_test` and
expects a pushed change, so `set_step`'s own bump is protected; what is unprotected is that the run loop publishes every
transition through it.

Confidence: confirmed from source.
