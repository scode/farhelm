# Should adding, updating, removing and resuming a host work from the host's real state, and never leave you stuck?

- Outcome: confident
- Reserved: no
- Asked by: triage of 26 findings about adding, updating, removing and resuming hosts, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Setting up, updating, uninstalling or resuming a host goes wrong because Farhelm works from something outdated, gives up
too early, or leaves an entry that no button can fix. For example:

- The machine behind a container host is gone for good. Remove tells you to clean up its recipes (the saved descriptions
  of its containers) first, but that is refused because the machine can't be reached. The host, its sessions and the
  recipe stay in your lists forever.
- You sign in to a host with a security key, Farhelm downloads its files for a few minutes, and by then the sign-in has
  expired. Setup fails and you start over.
- The first setup of a sandbox fails and you reopen the app. The menu no longer offers to run setup again, although the
  error tells you to.
- Tailscale wants you to confirm in a browser. Farhelm shows only that it is connecting, then buries the link in an
  error.
- A host runs a newer Farhelm and is stopped. Update installs your older version over it, which can't open the newer
  data.

There are 26 such cases. Six come up in ordinary use, if you use that kind of host (containers, Tailscale and so on).
The rest are rare or very rare.

The choices were to fix all 26 (A), to fix the 18 that aren't very rare (B), to fix the six that ordinary use runs into
(C), or to leave them (D).

## As the user

I return a rented server, and Farhelm never lets me remove it. Just as ordinary: I added a server by its IP address, it
restarts and gets a new one. My containers there are fine, but Farhelm won't let me change the address because they
exist. If all it offers is “Forget this host”, I'd press it and lose my sessions from the list for nothing.

## Decision

Fix all 26, and also let the user change the address of a host that runs containers. Farhelm accepts the new address
once it has confirmed that it is the same machine and account.

A machine that is gone gets a clearly worded “Forget this host”. It names what Farhelm stops tracking, says that nothing
there is deleted, and points to changing the address in case the machine only moved. In the other examples: Farhelm
downloads its files before you sign in, a failed sandbox setup can be run again after reopening the app, the browser
link from Tailscale is shown, and Update doesn't put an older version over a newer one.

What you would still run into:

- If a forgotten machine comes back, its containers are still there. This is necessary, because nobody can delete them
  while it is gone.
- A machine that was reinstalled isn't accepted as the old one. This is necessary, because its containers are gone.
- A sandbox that is still going to sleep refuses Resume, so you click again a moment later. This is avoidable but small.

## Why

Several of these leave the user with something the app can't repair. Rented servers and new IP addresses are both
ordinary. Farhelm refuses the address change today to keep a way to reach the containers for cleanup, and a confirmed
new address serves that purpose better. Somebody who uses an SSH alias can already do the same in their SSH settings.
The 26 fixes are about 1,870 lines. The cost of the address change wasn't worked out; if it is large, the others
shouldn't wait for it.

## Where the members differed

All three chose all 26 at first, and one of them added the address change. The chair asked the others about it, and both
agreed. The script reports no majority because all three then wrote “other”, but they mean the same decision. Two would
check the new address before saving it. One would save it and refuse container actions until it proves to be the same
machine. The option the maintainer saw was extended with the address change after the council had answered.

## Members' answers

### A, first answer

#### As the user

I return a rented server. Farhelm won't remove it until I clean up a recipe, and won't clean up the recipe because the
server is gone. It sits in my list forever. That's ordinary, and it would annoy me daily.

Setup failing because I signed in before a slow download, or an error telling me to press a button that no longer
exists, would make me doubt the product on day one.

#### Decision

Fix all 26, and add one thing: if a container host only changed its address, I can edit the address. Farhelm accepts the
new one once it confirms that it's the same machine and account.

"Forget this host" appears only when the machine can't be reached or is no longer the same one. It names the sessions,
containers and images Farhelm will stop tracking, and says they aren't deleted.

#### Why

Without the address edit, someone whose server got a new IP would find "Forget" as the only visible way out, and lose
their sessions from the list for no reason. Farhelm already records which machine it was, so it can check. This adds to
the largest fix, but it's the same dead end.

The eight very rare cases add about 300 lines of mostly simple checks. One comes free with downloading before sign-in,
and another stops the app refusing to open.

#### What the user would still run into

- **A forgotten host that comes back still has its containers:** this is necessary, because nobody can delete them while
  it's gone. Adding the host again should let me find them.
- **A stopped host with a newer Farhelm refuses my older Update:** this is necessary, because the older version can't
  read its data. The message should tell me to update this app.

#### Doubts

How Tailscale's browser check behaves wasn't tested. Neither was what macOS does after a manual reinstall.

Option: other Confidence: confident Limits: necessary

### A, final answer

#### As the user

I return a rented server, and Farhelm will never let me remove it. That's ordinary and would annoy me every day.

Just as ordinary: I added a server by its IP address, it restarts, and it gets a new one. My containers are fine.
Farhelm won't let me change the address because those containers exist, and offers only "Forget this host". I'd press it
and lose my sessions from the list for nothing.

#### Decision

Fix all 26, and let me change a container host's address. Farhelm connects to the new address first and accepts it only
if it's the same machine and account. Otherwise nothing changes, and it says why.

"Forget this host" names what Farhelm stops tracking, says nothing there is deleted, and points to changing the address
if the machine merely moved.

#### Why

Yes, this belongs in the decision. New addresses are common for cloud servers and home machines added by IP address. The
other fixes would also make it worse, because "Forget" would turn a stuck entry into a tempting wrong button.

The current rule exists to keep a way to reach the containers for cleanup. Accepting a verified new address serves that
purpose better than refusing it. Farhelm already makes this check before every container command, so the new part is
checking before saving.

The cost hasn't been worked out. If it turns out to be large, the 26 fixes shouldn't wait. Until then, the refusal and
the "Forget" question should explain the workaround: an entry in my SSH settings that sends the old address to the new
one.

#### What the user would still run into

- **A forgotten machine that comes back still has its containers:** this is necessary, because nobody can delete them
  while it's gone.
- **A reinstalled machine at the same address isn't accepted as the old one:** this is necessary, because its containers
  are gone. "Forget" is the right way out there.
- **A stopped host with a newer Farhelm refuses my older Update:** this is necessary, because the older version can't
  read its data.

#### Doubts

How Tailscale's browser check behaves, and what a manual Mac reinstall does, weren't tested. I also didn't check whether
the SSH workaround works in Tailscale mode.

#### What changed

My decision is the same. B and C want the same 26 fixes and raised nothing against the address change. I added that it
shouldn't hold up the rest, and the workaround to show until it's built.

Option: other Confidence: confident Limits: necessary

### B, first answer

#### As the user

A machine I've returned still appears in Hosts. Remove tells me to clean up its recipes. Cleaning them up requires the
machine I've just returned. I can spend all afternoon following Farhelm's instructions without getting anywhere.

I'd expect to be able to forget that machine without disturbing the same recipes on my other hosts.

#### Decision

Fix all twenty-six. Give me an explicit Forget this host action that names what Farhelm will stop tracking and warns
that nothing on the machine will be cleaned up. Check the actual target and its installed version before changing it,
and verify the result afterward.

#### Why

The existing removal restriction protects the route needed for cleanup. Once the machine is permanently gone, that
restriction defeats its own purpose.

Several supposedly very rare cases also matter. Installing on a different machine, downgrading an installation or
starting another paid build deserves prevention. Downloading the release before the final sign-in and host checks
addresses two problems together.

Recovery should survive closing the app. Automatic updates should respect an unfinished uninstall, and a briefly busy
host shouldn't consume its only automatic start attempt.

#### What the user would still run into

Forgetting an unreachable machine can't remove its files or stop its containers. If it comes back, those may require
separate cleanup.

Resume during suspension would still require another click once suspension finishes. Automatically queuing it could
remove that inconvenience but might undo an intentional suspension. The window is short and the reason visible.

#### Doubts

The precise Tailscale browser sign-in behavior and the Mac reinstall failure weren't demonstrated. The proposed
direction still makes sense.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

My server gets a new IP address after a network change. My containers, sessions and development environments are all
still there. I want to change one address and get back to work.

Being told to forget everything and start over would be particularly frustrating when someone using an SSH alias can
accomplish the same thing by editing their SSH settings.

#### Decision

Fix all twenty-six and allow a container host's address to change once Farhelm confirms that the new address reaches the
same machine and account. Keep Forget this host as a separate, explicitly warned choice for a machine that is gone.

#### Why

A changing address is ordinary enough for someone running their own servers, particularly after moving networks or
changing how they connect remotely. It doesn't have to happen frequently to justify avoiding the loss of an entire
session list.

The existing refusal protects the route needed for cleanup. A verified address change restores that route. Farhelm
already records the machine and account associated with the container storage and checks them before issuing commands.

Keep the old registration and all its resources intact until the new address passes verification. A failed attempt
should explain why and allow another address.

#### What the user would still run into

Farhelm cannot safely transfer the existing registration to a different machine or account. If the machine is genuinely
gone, forgetting it cannot clean up its contents.

A sandbox still suspending requires another Resume click once suspension finishes. Queuing that action would remove the
inconvenience but could reverse an intentional suspension. The opportunity for this conflict is brief.

#### Doubts

The additional engineering cost hasn't been estimated. The existing identity checks make the product decision
sufficiently clear.

#### What changed

A identified a recoverable situation that my original recommendation left stranded. Forgetting a host whose address
merely changed would unnecessarily discard useful information. The existing SSH alias behavior makes the inconsistency
especially hard to defend.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

If a remote server I ran containers on dies permanently, I cannot have it stuck in my lists forever because Farhelm
refuses to remove it without talking to the dead machine first. Nor should a slow release download expire my SSH
security-key sign-in, reopening the app remove the "re-run setup" action that the error tells me to use, Tailscale's
browser login link stay buried in a timeout error, Update downgrade a stopped host onto a database it cannot open, an
automatic update undo my failed uninstall, or Resume on a suspending sandbox hang for two minutes. I want host setup,
updates, removal, and resume to reflect reality and always leave a clear way forward.

#### Decision

Fix all 26, including a clearly worded "Forget this host" action for a permanently gone container host that warns you
any containers or images still on that machine will no longer be tracked or cleaned up by Farhelm.

#### Why

Option C leaves serious traps untouched: downgrading a stopped host breaks access to its newer database, automatic
updates silently reverse a user-confirmed uninstall (violating 2026-11-24 "The user's action wins"), importing settings
before Take over leaves the local machine unusable, Resume on a suspending sandbox stalls for two minutes (violating the
agreed 2026-12-23 council decision), and following the manual Mac reinstall instructions leaves the new app attached to
the old supervisor. Between B and A, the eight very-rare items add only ~240 real lines because downloading releases
before sign-in settles `last-host-checks-precede-release-download` for free, and the remaining seven are 20–50 line
localized fixes preventing an extra billed snapshot build, a post-update startup lockout, and Linux skipping the host
recheck Mac already runs.

#### What the user would still run into

- Using "Forget this host" on a machine that was merely offline instead of permanently gone leaves its containers and
  images on that machine unmanaged until you clean them up there (necessary: Farhelm cannot clean up an unreachable
  machine, and the confirmation warns you).
- Locally staged development builds without version metadata still cannot be version-compared after an update
  (necessary: no version is embedded to check).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, final answer

#### As the user

If a rented server running my containers dies permanently, I need a clear "Forget this host" so it doesn't sit in my
lists forever. But if that server didn't die and only got a new IP address or hostname—common on cloud VMs and home
servers—I shouldn't be forced to forget it and lose all my container sessions and recipes just because I typed an IP
instead of an SSH config alias. I also shouldn't hit expired SSH sign-ins after slow downloads, missing setup buttons
after reopening the app, hidden Tailscale browser links, accidental downgrades of stopped hosts, or two-minute hangs
resuming a suspending sandbox.

#### Decision

Fix all 26, and also allow editing a container host's address while containers or recipes reference it, keeping its
recorded machine identity and account pinned so Farhelm accepts container operations on the new address only after
confirming it reaches the same machine and account. "Forget this host" remains for machines that are actually gone or
replaced, warning that containers and images there are not deleted.

#### Why

Typical users enter `user@ip` or a hostname directly and do hit IP changes. Without address editing, "Forget this host"
becomes their only way out and needlessly drops live sessions and recipes—while users with an `~/.ssh/config` alias
already get this seamlessly. Checking `crates/farhelm-helm/src/store.rs` (`change_ssh_destination`) shows the fix is
small: today it blocks referenced places (`refuse_referenced_place`) and clears `podman_place_claims` assuming the host
is unused. Letting a referenced host edit its destination while keeping `podman_place_claims` intact reuses the exact
machine-and-account verification that SSH aliases already rely on, without needing a complex new interactive SSH-sign-in
probe inside the Save button; if the user mistypes the new address, Farhelm refuses container actions as a wrong machine
and they can edit it again.

#### What the user would still run into

- Using "Forget this host" on a machine that is merely offline leaves its containers and images unmanaged until cleaned
  up there (necessary: Farhelm cannot clean up an unreachable machine).
- A stopped host running a newer Farhelm refuses an older Update (necessary: the older version cannot open the newer
  database).
- Locally staged dev builds without version metadata cannot be version-checked after an update (necessary: no version is
  embedded).

#### Doubts

None.

#### What changed

Member A convinced me to move from Option A to `other` by spotting a real avoidable dead end: when a container host
simply changes IP or hostname, Option A leaves "Forget this host" as the only exit, dropping live sessions
unnecessarily. Checking `store.rs` confirmed that keeping the recorded machine/account claim pinned during retarget
makes this cheap and consistent with how SSH aliases already work.

Option: other Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to fix all 26 and let a container host's address change.
