# A stopped container's one automatic start is used up by a 'host is busy' refusal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises to start a stopped container once by itself. If the container stops while Farhelm is still busy with
it, for example during an update, that start is refused as busy without Podman being asked, and Farhelm counts it as the
attempt. The container stays stopped until the user presses Resume.

## Details

Bucket: `other`. No work is lost, the reason is shown and Resume works; it needs the container to stop during another
operation.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-manager-1/f5`, `helm-manager-2/f1`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-JXX48 says 'Repeated observations do not retry the start.' That speaks of a failed
start; here none was made, and R-3B3G0 promises one attempt whenever the container is found stopped with its host
connected. The queue file trailing-stopped-host-auto-start-after-release-await.md is about the same arm but a different
defect (a start made after the state changed).

Location: `crates/farhelm-helm/src/manager.rs:5411`

`HostActor::run`'s Stopped arm sets stopped.attempted = true (`manager.rs:5411`) and spawns
`lifecycle::change_with_manager`(.., Resume). That function begins with `provision_lock_or_busy`
(`crates/farhelm-helm/src/environment/lifecycle.rs:77-85`, 31-38), which uses `try_host_provision_lock` and returns the
typed HostBusy at once when anything else holds the host. The arm treats it like a failed start: stopped.failed = 'This
host is busy; ...' (`manager.rs:5431-5445`). attempted is cleared only by a Connected (5100) or Suspended (5344)
outcome, so later observations of Stopped never try again. HostBusy is documented as the one lifecycle refusal 'a client
may answer by waiting' (`lifecycle.rs:12-22`), and a launch retries on it; the automatic start does not.

Route: an update of a container host. The run takes the host's provisioning lock at confirmation
(`crates/farhelm-helm/src/provisioning/service.rs:2196-2206`) or through `host_provision_lock` (`service.rs:2882-2885`)
and holds it for the whole run, up to the attach step, which waits for the host to reconnect (`service.rs:4082-4175`)
and does not stop early on Stopped. If the container stops in that time (out-of-memory kill, podman stop, container host
reboot), the connection ends, the actor's next status check answers Stopped with the place connected, and the automatic
start is refused by the update's own lock. The update then fails and releases the lock, with nothing left to start the
container. Other holders of the same lock (a session Delete in the container, `sessions/sandbox.rs:218`) give the same
result.

Why it is wrong: R-3B3G0 (`CONTRACT/environments-containers.md`) says that whenever the helm finds a container Stopped
while connected to its container host it attempts one automatic start. R-JXX48 gives up after a failed start; here no
start was attempted.

How to verify: read the lines above; a manager test can hold `try_host_provision_lock`(host) while the scripted provider
answers Stopped, release it, advance a re-probe interval and see that the provider's start count stays 0.

Fix: when the task's error is HostBusy, clear attempted and failed so the next re-probe tries again, or take the lock
before marking the attempt spent.

Both `change_with_manager` and the `HostBusy` refusal come before any provider command. An external `podman stop` or an
out-of-memory kill during an update is enough; containers take updates (R-45WQF, R-CEJ97).

For the test, the `ScriptedEnvironments` fixture used by
`stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads` can hold the provisioning lock while the
first Stopped is observed. How often a container stops while its lock is held was not established.

Confidence: confirmed from source (not run).

Possible cover: none known. R-JXX48's 'Repeated observations do not retry the start' covers a start that failed, not one
refused before it began.
