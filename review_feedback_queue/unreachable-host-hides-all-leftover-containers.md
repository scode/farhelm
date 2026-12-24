# One unreachable container host makes the leftover containers list fail for every host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If one container host is switched off or gone for good while Farhelm still has a container entry on it, Settings ->
Containers cannot list leftover containers on any other host. The user sees only an error that does not say which host
failed, and has no way in Farhelm to clear it while that host stays unreachable.

## Details

Bucket: `other`. The list fails with no host named, but nothing is lost and a leftover can still be removed with podman
on its own machine.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-3/c1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-TV9YX covers a host that takes longer than 20 seconds, and R-DNXMR promises 'retryable
failure', which does not help while the host stays down.

Location: `crates/farhelm-helm/src/environment/podman.rs:1074`.

leftovers() adds the place host of every environment row and of every recipe record needing cleanup, reachable or not
(`podman.rs:1062-1073`), then `try_join_all` returns the first error and drops every other host's answer (1074-1080).
listing() answers 502 with 'could not list this helm's container leftovers: ' plus the provider's reason, and no host
name is added on the way: when the verified command gets no proof the reason is 'Farhelm could not reach this container
host (...)' (`podman_probe.rs:80-84`). On a fresh opening the GUI has no earlier rows, so it draws only that reason
(`crates/gui/farhelm-gui/src/settings/containers.rs`, the (None, Some(_)) arm). The state can be permanent: the
container entry cannot be deleted, because forgetting it needs a verified absence from that machine (R-KWVGX), and the
host cannot be removed while an environment row refers to it (R-S6JK2). Leftovers on the healthy hosts then have no
Delete in Farhelm. The code's reason for failing whole ('a partial list would claim that the hosts it could not ask have
no leftovers', 1048-1050) argues for naming the hosts that did not answer, not for hiding the ones that did; the same
function already skips an unchecked host silently. To verify: read those lines. Fix: return the rows from hosts that
answered together with a named failure per host, and show both.

Route: register two container hosts, launch a container session on one, leave a leftover on the other, make the first
unreachable, open Settings -> Containers.

Confidence: confirmed by source reading; not observed in execution.

Possible cover: R-TV9YX covers a host that takes longer than 20 seconds, and R-DNXMR promises 'retryable failure', which
does not help while the host stays down.
