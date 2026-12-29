# Should remote uninstall check which running supervisor actually holds the data folder's lock after a symlink moves?

- Outcome: tentative
- Reserved: yes, uninstall can stop an unchecked running supervisor service on a remote host
- Asked by: triage of moved-state-wrong-supervisor.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

On a remote Linux or Mac host whose Farhelm data folder sits behind a symlink, you can repoint that symlink to a new
folder while Farhelm's installed background service (supervisor) is still running on the old folder. If you then start a
second supervisor by hand from the installed program on the new folder, connect Farhelm to that hand-started supervisor,
and run **Hosts → host menu → Uninstall**, Farhelm checks sessions only on the hand-started supervisor it is connected
to.

To verify whether the installed system service is that same supervisor, Farhelm checks the data-folder path the system
service was started with and resolves that symlink as it points today. Because both paths now lead to the new folder,
Farhelm treats them as the same supervisor, stops the older installed service without checking its sessions, and deletes
the installed program files while the hand-started supervisor keeps running. Current sessions run in their own processes
outside the supervisor and survive, though older sessions that still ran inside the supervisor process could end, and
the hand-started supervisor can no longer launch or restart sessions without its installed program files.

The choices were to verify directly that the installed system service is the running supervisor holding the connected
data folder's lock and refuse uninstall otherwise; to keep today's behavior and document this symlink-repoint sequence
as outside uninstall's guarantee; or to make no change.

## As the user

To hit this, I would have to move Farhelm's data behind a symlink while the installed service is still running, leave
that old service running instead of restarting it, start a second copy by hand on the new folder, connect to the
hand-started copy, and then choose Uninstall. In an ordinary move to another disk I would stop or restart the service,
and then everything matches.

## Decision

Recommendation: keep uninstall as it is and record in Farhelm's written rules that repointing a live service's symlinked
data folder while starting a second supervisor by hand on the new target is outside uninstall's guarantee.

What the user would still run into:

- The older installed service stops without its sessions being checked. Any current sessions under it keep running
  unmanaged until Farhelm is reinstalled on the old folder, and any older sessions that still ran inside the service
  process can end.
- The hand-started supervisor loses its installed program files and cannot start or restart sessions.

Both limits are avoidable—checking which live process actually holds the connected data folder's lock would remove
them—and were considered small by the majority because a typical user would not plausibly construct this sequence.

Checking the live supervisor process directly was turned down because it adds fragile platform-specific inspection on
both Linux and Mac (or a versioned host communication change that misses older remote supervisors) and risks refusing
uninstall for ordinary users whenever the check cannot get an answer, all to guard a self-inflicted setup where current
sessions survive and the data folder is kept.

## Why

The plausible unmatched-supervisor problem—a hand-started supervisor running alongside an installed service on different
data folders—was already fixed in `#6389` (`R-Y1A56`) by comparing the installed service's resolved `--state-dir`
against the connected supervisor's. What remains requires changing the symlink target underneath a running service and
starting a second supervisor by hand without stopping the first.

Modern sessions run in their own process groups outside the service unit and survive stopping it, and uninstall never
deletes the data folder. Closing the gap requires inspecting which live process holds `supervisor.lock` on Linux
(`/proc/<pid>/fd`) and macOS (`lsof` or a protocol addition for PID/identity, which older remote supervisors would
lack), adding roughly 80 to 160 lines of platform-specific logic and refusal failure modes for an edge case outside
normal use.

## Where the members differed

In Round 1, A and C chose keeping uninstall as it is and documenting the limit (confident), while B chose verifying live
supervisor identity directly (confident). In Round 2, nobody switched options, though B dropped to unsure on the
cost-benefit tradeoff after A and C argued the combined sequence is much rarer than a normal storage migration and
modern sessions survive. A conceded that moving storage behind a symlink is reasonable on its own, while maintaining
that leaving the old service running and hand-starting a second one is not.

The best argument against the recommendation is B's: someone troubleshooting a broken storage migration could plausibly
start Farhelm by hand and then decide to uninstall, and re-resolving the startup path checks where a new service would
start rather than what the running service locked—repeating the failure pattern behind the 2026-12-24 ruling (`#6389`)
against acting on an unchecked service even without proven session loss.

## Members' answers

### A, first answer

#### As the user

I'd have to redirect Farhelm's data folder while its service was running, not restart the service, start a second copy
by hand, connect to that one, and then uninstall. I can't picture an ordinary reason for all of that. Someone moving
data to a bigger disk would restart the service or reboot, and then everything matches. If it did happen, I've asked to
remove Farhelm from this host, so its service stopping wouldn't surprise me.

#### Decision

Leave uninstall as it is. Write down that redirecting the data folder under a running service, then running a second
copy by hand, is outside what uninstall checks.

#### Why

You chose to fix uninstall stopping a service it hadn't checked, and that fix landed. It covers the plausible case, two
copies with different data folders. What's left needs the user to change the folder underneath a running service, which
is breaking their own setup.

The harm is limited too. Current sessions run outside the service, and uninstall keeps the data folder. No loss of a
modern session has been shown.

A check of the running process could be short on Linux, but the Mac needs a separate one, and both need tests. That
isn't worth it here.

#### What the user would still run into

- The old service stops unchecked, and any sessions under it keep running with nothing managing them until Farhelm is
  reinstalled on the old folder.
- The hand-started copy can't start new sessions, because its program files are gone.

Neither limit is fundamental. Checking which process holds the data folder would remove both. A typical user wouldn't
reach this.

#### Doubts

Your earlier ruling favored fixing this kind of mistake even without proven loss. You could reasonably want it closed
completely.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

The best story I've heard is B's: I move Farhelm's data to a bigger disk and leave a link at the old path. The natural
next step is to restart the service or reboot, and then everything matches. To hit this problem I'd have to leave the
old service running, start a second copy by hand, connect to that one, and then uninstall.

Even then, the service being stopped is the leftover one, still attached to the data I moved away from. Having asked to
uninstall Farhelm from this host, I'd expect it to go.

#### Decision

Leave uninstall as it is. Write down that redirecting the data folder under a running service, then running a second
copy by hand, is outside what uninstall checks.

#### Why

The earlier fix covers the plausible case, two copies using different data folders. What remains needs the folder
changed underneath a running service and a second copy started without dealing with the first.

The harm is limited. Current sessions run outside the service and survive, and uninstall keeps the data folder. Closing
the gap needs separate live checks on Linux and Mac, or a change to how the two sides talk. Uninstall would also have to
refuse whenever a check couldn't get an answer, so ordinary users could be blocked for the sake of this case.

#### What the user would still run into

- The old service stops unchecked, and any sessions under it keep running unmanaged until Farhelm is reinstalled on that
  folder. An old-style session still inside the service could end.
- The hand-started copy can't start new sessions, because its program files are gone.

Neither limit is fundamental. Checking which process holds the data folder would remove both. A typical user wouldn't
reach this.

#### Doubts

Your 24 December ruling favored fixing this kind of mistake without proven loss. You may want it closed completely.

#### What changed

My answer didn't change. B is right that moving data behind a link is reasonable, and I was too quick to call the whole
setup self-inflicted. But the move alone doesn't cause the problem. It also takes a second copy started by hand while
the first still runs. B is also right that this is the same kind of mistake you ruled on, but that ruling weighed a much
easier way to reach it.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I’ve moved my remote machine’s data to another disk and started Farhelm by hand while sorting out the move. Now I want
to uninstall it. If Farhelm checks that nothing is running before proceeding, I expect that check to cover the service
it’s about to stop.

Finding that the other service disappeared while the one I was using kept running without its installed program files
would be alarming.

#### Decision

Verify that the installed service is the supervisor whose sessions Farhelm checked. Refuse uninstall when they differ or
Farhelm cannot establish the match, explaining that Remove remains available to disconnect the host.

#### Why

Moving storage through a symbolic link is a reasonable administrative operation. It requires no editing of Farhelm’s
private records or service definition.

The service holds a lock on the directory it opened originally. Resolving its startup argument again establishes where a
new service would start today. It cannot establish which directory the running service locked. Repeating that comparison
at confirmation doesn’t help.

The maintainer’s earlier decision explicitly turned on acting against an unchecked service, even without demonstrated
session loss. This is the same failure. I’d pay for a reliable identity check on both platforms.

#### What the user would still run into

Someone running two supervisors may have to straighten out the installation before uninstalling. Automatically sorting
that out would require deciding which installation and running work they intended to remove. The request supplies
insufficient information for that choice.

#### Doubts

None. I would avoid promising that this prevents every change of service between inspection and removal.

Option: A Confidence: confident Limits: necessary

### B, final answer

#### As the user

I’ve moved Farhelm’s data to another disk. The host isn’t working as expected, so I start Farhelm by hand, get
connected, and eventually decide to uninstall and start over. I’d expect Farhelm to check the service it’s about to
stop, especially when my setup is already confused.

#### Decision

Verify that the installed service is the supervisor whose sessions Farhelm checked. Refuse uninstall if that cannot be
established, and explain how to disconnect the host instead.

#### Why

The sequence is unusual, but troubleshooting a failed storage migration gives someone a reason to perform those steps
together. It requires no alteration of Farhelm’s service definition or private records.

The earlier ruling explicitly identified acting on an unchecked service as sufficient reason to fix uninstall. Comparing
startup paths was a means of identifying that service. A moved symlink defeats that identification indefinitely,
including when uninstall repeats its checks.

Cross-platform process verification costs more than comparing paths. I’d still favor it because uninstall is destructive
and the check establishes something fundamental to the operation.

#### What the user would still run into

Uninstall may refuse when the service cannot be identified. Someone with two supervisors may need to resolve that
situation themselves. Farhelm cannot infer which running installation they intended to remove.

#### Doubts

The additional implementation and compatibility burden is harder to justify given that modern sessions survive.

#### What changed

A and C persuaded me that this is considerably less likely than an ordinary storage migration. I still think
troubleshooting explains the combination, and the earlier ruling applies directly. I’m less confident about the
cost-benefit judgment.

Option: A Confidence: unsure Limits: necessary

### C, first answer

#### As the user

To hit this, my remote Farhelm data folder would have to sit behind a symlink, I would have to repoint that symlink to
another folder while the installed Farhelm service is still running without restarting it, manually start a second
Farhelm service from the installed binary on the new folder, connect Farhelm to that hand-started one, and then choose
Uninstall. I cannot picture doing that in ordinary use; moving a service's data folder means stopping or restarting the
service, not running two supervisors across a repointed symlink.

#### Decision

Keep uninstall's current check and document in Farhelm's rules that repointing a running service's symlinked data folder
while starting a second supervisor on the new target is outside uninstall's guarantee.

#### Why

This requires a contrived, self-inflicted setup, and modern sessions run outside the supervisor in their own process
groups and survive stopping it. The realistic unmatched-supervisor problem (such as a hand-started supervisor alongside
an installed service on different folders) was already fixed in `#6389` (`R-Y1A56`) by comparing the running service's
`--state-dir` with the connected supervisor's. Closing this leftover (Option A, ~80–160 lines) requires verifying live
lock or process ownership remotely across Linux (`/proc/<pid>/fd`) and macOS (`lsof` or a protocol extension that still
misses older remote supervisors), adding fragile platform-specific shell logic for a scenario no reasonable user
constructs.

#### What the user would still run into

If someone repoints a live service's data-folder symlink and starts a second supervisor by hand on the new target before
clicking Uninstall, Farhelm stops the old service without checking its sessions and removes the installed binaries under
the hand-started one (modern sessions still survive). This is avoidable with Option A's remote process/lock
verification, but small because a typical user would not plausibly construct this sequence.

#### Doubts

On 2026-12-24 the maintainer chose to fix uninstall acting on an unchecked service even without a demonstrated
session-loss route, though that was before `#6389` added the state-directory check.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

To hit this, my remote Farhelm data folder would have to sit behind a symlink, I would have to repoint that symlink to
another folder while the installed Farhelm service is still running without restarting it, manually start a second
Farhelm service from the installed binary on the new folder, connect Farhelm to that hand-started one, and then choose
Uninstall. Moving storage via a symlink is reasonable when I stop or restart the service, not while leaving the old
service live and running a second copy by hand alongside it.

#### Decision

Keep uninstall's current check and document in Farhelm's rules that repointing a running service's symlinked data folder
while starting a second supervisor on the new target is outside uninstall's guarantee.

#### Why

The realistic unmatched-supervisor case—such as a hand-started supervisor alongside an installed service on different
folders—was already closed in `#6389` (`R-Y1A56`) by comparing the running service's `--state-dir` against the connected
supervisor's. What remains requires hot-swapping a symlink underneath a live service and manually launching a second
supervisor before uninstalling, while modern sessions survive in their own process groups and the data folder is kept.
Closing this leftover (Option A, ~80–160 lines) requires remote live lock or process verification across Linux
(`/proc/<pid>/fd`) and macOS (`lsof` or a protocol addition that still misses older remote supervisors), adding fragile
platform-specific inspection for a self-inflicted setup.

#### What the user would still run into

If someone repoints a live service's symlinked data folder and hand-starts a second supervisor on the new target before
uninstalling, Farhelm stops the old service unchecked and deletes the binaries under the hand-started one (modern
sessions still survive). Avoidable via Option A, but small because a typical user would not plausibly construct this
sequence.

#### Doubts

The 2026-12-24 ruling (`#6389`) favored fixing uninstall acting on an unchecked service even without proven session
loss, so the maintainer could still prefer closing this completely.

#### What changed

Held Option B. Member B's strongest point—that re-resolving `--state-dir` checks where a new service would start rather
than what the running service locked, matching `#6389`'s concern—is technically accurate, and symlink-based storage
moves are ordinary when the service is stopped or restarted. It does not outweigh that `#6389` already fixed the
realistic case, the leftover requires running two conflicting supervisors across a hot-swapped symlink before
uninstalling, modern sessions survive, and macOS live lock/process inspection adds disproportionate fragility.

Option: B Confidence: confident Limits: small

## Maintainer review

The maintainer agreed: "In addition to the motivation given, I would add that this is, once again, like weird setups
where users do crazy things, and we don't want to add a bunch of complexity or spend a bunch of effort fixing it."

In triage they chose "Accept this symlink-repoint edge case in the specification". No council suggestion beyond the
chosen option was left out.
