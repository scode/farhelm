# The test that a second container create is refused passes without the refusal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm refuses to send a second container create while an earlier, unanswered one may still be running. The test
written for that refusal would stay green if the refusal were deleted, so a regression could create a duplicate attempt
unnoticed.

## Details

Bucket: `other`. Test gap; the shipped code has the refusal, and no route to harm was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/environment/podman/tests.rs:530`.

`lost_session_create_records_login_and_refuses_an_automatic_second_run` (`podman/tests.rs:459`) makes its retry inside
the settle window with create(&binding, None, &Progress) and asserts only `is_err()` (about line 530). In create
(`podman.rs:1501-1506`) the settle-window check is followed at once by
`selected.as_ref().context("the container disappeared before setup; launch again")?`, which fails for None whatever the
window says. With the window check removed, the call still errors, the pending facts are untouched, and the final
assertion of exactly one systemd-run still holds. The later retry with a real artifact first sets `pending_create_at` to
0, outside the window, so it does not cover the check either.
`absent_session_create_settles_only_a_completed_confirmed_refusal` (`failure_tests.rs:1734`) checks the same window for
destroy (`podman.rs:1748-1751`), not for create, and
`absent_helper_create_allows_immediate_rebuild_only_after_definite_refusal` covers recipe helpers
(`podman/build.rs:931`). A search for the refusal's words and for `pending_create_at` found no other create test.
R-S1AE1 (`CONTRACT/environments-containers.md`) lists this test under `enforced_by`. To verify: read those lines. Fix:
retry inside the window with Some(prepared artifact) and assert the 'may still be running' message.

Route to harm: none today that the reviewer could establish. The only shipped caller of create for a container is the
launch task (`provisioning/tensorlake_add.rs:718`), which always passes Some(..) and acts on the row that launch just
registered; the setup rerun path there takes only Tensorlake hosts. So this is a test gap over a defensive check, not a
live fault.

Confidence: confirmed by source reading (not by running a mutated build).
