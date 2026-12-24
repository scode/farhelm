# A container that Podman creates but cannot start hides Podman's reason and suggests an impossible Resume

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Podman creates a new session's container but cannot start it, the launch fails with a message that says the
container is 'created' and to use Resume if it was stopped or paused. Podman's actual reason is thrown away. Farhelm
normally removes that container and its entry before showing the message, so there is nothing left to resume.

## Details

Bucket: `high`. On an affected host every container launch fails with a message that names no cause and offers a remedy
that cannot work. No data loss was established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/environment/podman.rs:1557`.

create() runs `podman run --detach` through self.run (`podman.rs:1531-1540`), which builds an error holding Podman's
status and stderr (674-681). It then inspects the reserved name (1544-1550). The arm at 1557,
`(Err(_), Some(info)) => info`, drops that error whenever the container exists. For a detached run without --rm, Podman
leaves the container behind when the start step fails (OCI runtime error, cgroup or network setup failure), so this arm
is reached with a status other than running. The ID is recorded and the ensure at 1592-1596 fails with
`the container is created; use Resume if it was stopped or paused`. The caller propagates it with `?`
(`provisioning/tensorlake_add.rs:718`). The launch's failure branch then removes the fresh environment through
`forget_host_locked` and publishes `Not launched. {error:#}` as the run's message (`tensorlake_add.rs:1297-1336`), so
this text reaches the user after the container and its row are gone. create() does not log the run error. The (Err,
None) arm (1558-1572) and the failed-inspection arm (1549) keep the reason, and so does the image helper path
(`podman/build.rs`, helper(), from 807), so this arm is the exception. Contradicts R-0GZCQ (every failed operation
surfaces a concrete, actionable error).

Test gap: the shared model already produces this case, a failed session run that leaves an `exited` container
(`podman/failure_tests.rs:638-640`), and `normal_launch_rolls_back_prepare_create_proxy_attach_and_session_failures`
drives it, but asserts only that the message starts with `Not launched.`
(`provisioning/session_launch_failure_tests.rs:781-784`). Asserting that the message contains the injected failure would
show the loss.

Fix: keep the run error, and when info.status is not running, report it with the state as context; log it when the
container is running.

Confidence: likely. The control flow is confirmed from source; Podman leaving the container behind after a failed
detached start is upstream behavior not observed here, though the repository's own test model assumes it.
