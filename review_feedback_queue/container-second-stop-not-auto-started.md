# A container is not started automatically after a second stop unless Farhelm fully connected in between

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm starts a stopped container by itself, but only the first time if the container came back in a state Farhelm
could reach and not use, such as running an incompatible Farhelm version. When the container's machine reboots again,
the container stays stopped, with no reason shown, until the user presses Resume.

## Details

Bucket: `other`. Resume still works and nothing is lost; it needs two stops in one helm run without a full connection
between them.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-manager-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The code comment at `manager.rs:4235-4237` records a narrower intent (only a full
connection or a suspend resets the attempt); no spec rule states or accepts it.

Location: `crates/farhelm-helm/src/manager.rs:5100`

StoppedEpisode.attempted (`manager.rs:4239-4246`) is set when the automatic start is launched (5411) and cleared only on
`AttemptOutcome::Connected` (5100) and Suspended (5344). The comment at 4237 says only those prove the resource ran
again. That is not so: a VersionSkew (5147-5183), an ownership refusal, an identity mismatch or a duplicate each mean
the container's own supervisor answered a hello, and a Running status answer calls `record_running` (5965-5968). None of
those arms resets the episode.

Route: the desktop app is updated to a build with a new protocol while automatic updates of remote hosts are off, so a
container reads as version-skewed. Its container host reboots: the helm finds the container Stopped, starts it
(attempted = true, the task returns Ok, so failed = None), and the next dial answers with version skew again. The
container host reboots a second time in the same helm run: the container is Stopped, attempted is still true, so
5406-5410 skips the start. The published state is Stopped { `start_failed`: None }, so there is no reason to show.

Why it is wrong: R-3B3G0 (`CONTRACT/environments-containers.md`) says 'Whenever the helm finds a container Stopped while
connected to its container host, it attempts one automatic start' and names a host reboot as the main case. The second
reboot is a new stop, not a repeated observation of the first (R-JXX48).

How to verify: read the arms above. A manager test can answer Stopped, let the start succeed, answer Running with a
scripted peer of another protocol version, then answer Stopped again and count starts.

Fix: also reset the episode when a dial shows the container's supervisor answered (skew, ownership refusal, mismatch,
unverified, duplicate). Resetting on a bare Running answer would turn a container that dies right after starting into a
start loop, so a supervisor's answer is the safer evidence.

Confidence: confirmed from source (not run).

Possible cover: the code comment at `manager.rs:4235-4237` records the narrower intent; no spec rule states it.
