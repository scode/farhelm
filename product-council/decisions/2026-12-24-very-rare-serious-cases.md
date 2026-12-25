# Can these very rare cases stay as they are, although the result would matter?

- Outcome: tentative
- Reserved: yes, some cases could end or lose a user's running programs
- Asked by: triage of 25 findings about very rare cases with serious results, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Each of these 25 could leave a program running, act on the wrong machine, or drop a warning. But each needs two unlikely
things at once, or a setup that Farhelm didn't create, or something nobody has seen happen. For example:

- You start your own container from an image saved from one of Farhelm's containers. Farhelm lists it among its
  leftovers and offers to delete it, showing its name.
- A host's Tailscale name moves to another of your machines while a setup is running, and the remaining steps happen
  there.
- On a Mac, a session fails to start. A program that the agent had already started, and that made itself hard to
  recognize as part of the session, keeps running.
- Two of your computers run Farhelm in versions too far apart to talk. The newer one updates a host that the other one
  manages, which locks the older one out of that host until you update it.
- You choose Retry in a sandbox's menu to try the connection again. In that instant the sandbox turns into one whose
  deletion had failed, and Farhelm finishes the deletion instead.
- After you press Send, macOS never finishes closing the microphone. Your words don't arrive and nothing tells you.

Very rare in all but two cases, which are rare (the two computers, and a port that stays open after a delete whose
answer was lost).

The choices were to fix all 25 (A), to fix the eight where Farhelm acts on a machine it didn't check or leaves programs
running unseen (B), or to leave them (C).

## As the user

I can picture my newer laptop updating a server that my desktop manages, and locking the desktop out. I can picture a
message that vanishes after I press Send. If a menu says that it tries the connection again, I don't want it to finish a
deletion. I can't picture the rest, and if a notice got lost after two failures in a row, I wouldn't know.

## Decision

The recommendation is to fix 13 of the 25. For each of them, at least two of the three council members agree:

- Setting up a host checks once which machine it is and stays with it. If a template chose a folder on one machine, and
  the host's address then changes to another machine, Farhelm doesn't launch in the folder of the same name there.
- A newer Farhelm doesn't automatically update a host that another computer manages, and Uninstall doesn't stop a
  background service it can't match to the host.
- Combined templates that end up switching approvals off say so. If an agent's request for permission could show you
  only part of what it asked for, because it was waiting during an update of Farhelm and the old version had not read
  all of it, you can't allow it any more. The agent asks again.
- A message lost when a session reopens is reported, Send doesn't wait forever for the microphone, and a deleted session
  doesn't leave one of its tunnels (a port on your computer that leads to the host) open with no way to close it.
- Trying the connection again never completes a deletion, unless the button said so.
- On a Mac, a launch or Restart that fails also stops what the agent had started.
- Uninstall refuses while Farhelm can't tell whether an agent on the host has ended. Today Farhelm forgets that doubt
  when it restarts there, and Uninstall goes ahead. It will keep refusing.

What you would still run into in the other twelve:

- Four notices can be lost, each only when several things go wrong at once. One of them says that containers were left
  over, another that a new credential didn't reach every host.
- After a Restart, a new request for help from the agent can be cleared.
- If something deletes a file that Farhelm uses to reach a shell tab, the tab is ended although its program is still
  running. Nothing that deletes it was found.
- If a crash and a failed save come together, a chat session can lose its connection to a running agent, and with it the
  end of the conversation.
- A small helper program can stay until the next start.
- A container of your own can be listed as a leftover. Its name is shown before you delete it.
- An edit to Claude's settings can be overwritten if it is made in the same moment.
- One odd spelling of localhost in a link opens your own computer instead of the host.
- Checkouts that were kept ready on a drive that isn't mounted are forgotten and stay on that drive.

All are avoidable, or partly so, for between 30 and 160 lines of code each. They count as small only because hardly
anybody would meet one: the shell tab and the chat session would hurt if they happened. The maintainer had decided
earlier to live with some of them.

## Why

These cases act on the wrong machine, weaken an approval, leave an agent running unseen, or take away the user's words
or a control. Rarity doesn't excuse that when the fix is modest. The thirteen are about 980 lines, the other twelve
about 700 for things nobody would notice.

## Where the members differed

The first answers fixed nine, 24 and 13 cases, with eight in common. The final ones fix 13, 15 and 10, and all three
members stayed unsure. The script reports no majority because all wrote a list of their own, so the chair counted each
case: ten are on every list, and three more on two. One member would also keep a container warning that is lost when
Delete fails twice, and the host of a chat session that is recovered after a crash. The best argument against the last
three is that no agent is known to do what they need.

## Members' answers

### A, first answer

#### As the user

I can picture one of these clearly. My laptop and desktop both run Farhelm, and one is newer. Without asking, it updates
a server the other one manages, and the other is locked out. I'd be baffled.

I can also imagine a sent prompt vanishing, a missing warning that approvals are off, or a port left open with no Close
button. I can't picture most of the rest.

#### Decision

Fix nine and leave 16. The nine are:

- updating a host another Farhelm manages
- Tailscale setup moving to another machine
- a template's folder opening on another machine
- Uninstall stopping a service it didn't check
- the missing warning with stacked templates
- approvals with outdated details after an update
- the prompt lost after a failed Delete or Restart
- the dictation that never arrives
- the tunnel port left open

#### Why

These act on the wrong machine, weaken an approval, or silently lose my words or control. That is roughly 725 lines.

I'd drop four fixes from B. Three need several failures at once, or an agent that hides itself and ignores being told to
stop, which nobody has seen. The fourth concerns Uninstall while a session can't be read, and no route to a running
agent was found.

The tunnel fix should be one rule shared with Q2's uninstall case: when a session leaves the list, its ports close.

#### What the user would still run into

- **A leftover process on a Mac after a failed start:** avoidable for about 160 lines, but it needs unseen agent
  behavior.
- **A lost notice, such as an agent's request for help right after Restart:** avoidable for 35 to 80 lines each. The
  timing is very narrow.
- **An edit to Claude's settings overwritten within seconds:** the maintainer accepted this risk. It can't be fully
  removed, because other programs ignore Claude's lock.
- **My own container listed as a leftover:** the maintainer already ruled on this, and the question shows its name.

#### Doubts

The line between the nine and the 16 is a judgment call. Hosts on older versions can't say who manages them, so Farhelm
should skip updating those automatically unless it knows they are its own.

Option: other Confidence: unsure Limits: small

### A, final answer

#### As the user

I can picture my newer laptop updating a server my desktop manages, and locking the desktop out. I can picture a sent
prompt vanishing, or a port with no Close button.

If a menu says "try the connection again", I don't want it to finish a deletion. If Farhelm told me it can't tell
whether an agent still runs, I don't want Uninstall to go ahead just because something restarted.

#### Decision

Fix these 13:

- `tailscale-setup-reresolves-peer-each-step`
- `template-folder-follows-host-to-new-machine`
- `older-protocol-host-hides-other-owner`
- `uninstall-stops-unmatched-supervisor`
- `stacked-templates-raise-permission-unwarned`
- `trailing-reopened-runtime-lost-prompt-unwarned`
- `voice-send-waits-forever-for-microphone`
- `tunnel-port-survives-lost-session-delete`
- `trailing-upgraded-checkpoint-keeps-misread-approval-details`
- `failed-direct-create-skips-pinning-agent`
- `failed-terminal-restart-sweeps-without-root`
- `trailing-refused-host-exited-after-supervisor-restart`
- `host-retry-can-send-deletion`

Leave the other 12.

#### Why

These act on the wrong machine, weaken an approval, leave an agent running unseen, or lose my words or control. That is
roughly 980 lines.

The approval case is cheap, and the next stable update is when it would matter.

I'd leave `trailing-delete-skips-live-direct-host-without-record`. It needs one of Farhelm's own files to go missing,
the agent is stopped anyway, and the idle helper goes away at the next start.

#### What the user would still run into

- **A lost notice after two failures or in a very narrow moment:** avoidable for 35 to 80 lines each. Few people would
  ever see one.
- **An idle helper process:** avoidable for about 40 lines, but harmless.
- **An edit to Claude's settings overwritten within seconds:** an accepted trade-off that can't be fully removed.
- **My own container listed as a leftover:** already ruled on, and the question shows its name.
- **A direct agent's session history or status after a crash plus a failed save:** avoidable for about 160 lines, but it
  takes two failures at once.

#### Doubts

Nobody has seen an agent survive the two failed-start cases. If the list must shrink, drop those first.

#### What changed

I added four.

- **The two failed starts:** in November the maintainer chose to fix a close relative, where a program on a Mac survived
  Delete after a failed reconnect. One change covers both, and the chat view's Restart already works this way.
- **The Uninstall case:** I had dismissed it because no running agent was found. But the maintainer decided that
  Uninstall should refuse such a session, and a restart quietly undoes that.
- **Retry:** C is right that it must do what the menu said. The maintainer discarded it twice as harmless, but the later
  ruling on stray input covers it.

B's best argument is that the small fixes extend existing protections. For the 12 I leave, I don't think a user would
notice.

Option: other Confidence: unsure Limits: small

### B, first answer

#### As the user

I press Retry to reconnect to a sandbox. I would be alarmed to learn that the button finished deleting it instead, even
if I'd previously asked for that deletion.

I also expect an agent that asks for help immediately after restarting to get my attention. That's exactly when I'm
likely to switch away and leave it working.

#### Decision

Fix the twenty-four cases other than listing containers that inherit Farhelm's reserved ownership labels. Keep the
existing explicit confirmation naming such a container before deleting it.

#### Why

B leaves out several consequences as serious as the ones it addresses. They include missing approval details after an
update, templates silently raising permissions, losing a prompt during recovery and failing to warn about a container
left running.

The smaller fixes also make sense where they extend existing protections. Check that a shell really ended, preserve
warnings across failures, and give microphone shutdown a deadline while retaining the recording for recovery.

The maintainer explicitly accepted inherited ownership labels for cloned containers. The image case is close enough to
follow that precedent. Deletion still requires confirmation of the container's own name and the loss of its contents.

#### What the user would still run into

Someone starting their own container from a Farhelm image could see it in the cleanup list. Checking the generated name
as well as the labels would avoid that. Few users should encounter it because it requires deliberately reusing those
images outside Farhelm.

An independent program editing Claude's settings without coordinating can still race Farhelm's final save. Additional
checks narrow that window but cannot eliminate it.

#### Doubts

An ordinary container name may make inherited ownership particularly surprising. I could justify requiring both the name
and labels.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

I expect Retry to do what its menu says, and I expect an update to preserve the accuracy of an approval already on
screen. If Delete fails twice, I still need to hear about any container it couldn't stop.

#### Decision

Fix fifteen cases covering wrong targets, misleading approvals, lost work, unconfirmed cleanup and stranded operations.
Leave the other ten.

#### Why

My full list is:

- `failed-delete-drops-podman-warning`
- `failed-direct-create-skips-pinning-agent`
- `failed-terminal-restart-sweeps-without-root`
- `host-retry-can-send-deletion`
- `older-protocol-host-hides-other-owner`
- `stacked-templates-raise-permission-unwarned`
- `tailscale-setup-reresolves-peer-each-step`
- `template-folder-follows-host-to-new-machine`
- `trailing-adopted-unconfirmed-direct-agent-loses-host`
- `trailing-mapped-loopback-link-opens-mac-server` **excluded**
- `trailing-refused-host-exited-after-supervisor-restart`
- `trailing-reopened-runtime-lost-prompt-unwarned`
- `trailing-upgraded-checkpoint-keeps-misread-approval-details`
- `tunnel-port-survives-lost-session-delete`
- `uninstall-stops-unmatched-supervisor`
- `voice-send-waits-forever-for-microphone`

The existing cleanup protections can cover both failed launches. Losing access to a recovered conversation is lasting
harm. A failed container cleanup warning cannot be reconstructed on retry. Both deserve fixes.

#### What the user would still run into

Narrow races can hide notices or clear an early request for help. Preserving those reports would require separate
changes to their delivery and lifetime. An absent drive can strand a spare checkout, avoidable by remembering the
drive's identity.

An unusual localhost spelling can still open the wrong server. A manually removed internal file can disrupt cleanup.
Inherited container labels can still put a named container in the cleanup list.

Claude's unlocked settings writes can still collide. Additional checks would narrow that accepted risk, but eliminating
it requires cooperation from other writers.

#### Doubts

The failed-launch protections have the weakest evidence of a real-world trigger.

#### What changed

A and C persuaded me to drop the recoverable races and previously accepted cases. I retain the two failures involving
lasting loss of history or cleanup evidence. The latest approval ruling also outweighs the short upgrade window.

Option: other Confidence: unsure Limits: small

### C, first answer

#### As the user

I would not expect Farhelm to install or launch on the wrong machine, let one computer's automatic update lock out
another Farhelm that owns a host, leave agent programs running unseen after a failed start or delete, silently turn off
approvals when I stack two templates, or turn a "reconnect" click into a deletion. At the same time, I wouldn't expect
Farhelm to guard against someone manually deleting its own internal socket files, or to pile on complexity for
double-failure glitches where nothing is lost and the UI already shows the problem.

#### Decision

Fix 13 of the 25: the 8 wrong-machine and left-running cases from Option B, plus 5 more—stacked templates skipping the
red YOLO warning, Retry sending a deletion when the menu said reconnect, a lost delete reply leaving an unclosable local
tunnel port, a prompt vanishing without warning after a failed Delete or Restart, and voice Send hanging forever with no
timeout when closing the microphone. Drop the remaining 12.

#### Why

Option A (~1690 lines) contradicts three maintainer rulings: containers built from Farhelm images inherit Farhelm's
reserved labels (2026-11-18), Claude's settings file race is an accepted tradeoff (2026-10-16), and IPv4-mapped IPv6
loopback links were left alone in an approved plan report. It also guards against external deletion of Farhelm's socket
files and fixes seven double-fault diagnostic glitches, sub-second races (2026-11-24 "Discard them all"), and
unmounted-drive spare-clone leaks that lose no work (~700 lines saved by dropping these 12). Meanwhile, Option B misses
five low-cost fixes (~365 lines total) that violate settled principles: stacked templates skip a safety warning without
any race, Retry-as-Delete violates acting on what was on screen (2026-12-24), leaked tunnel ports match Q2's tunnel fix
and are rare rather than very rare, unwarned lost prompts match Q2's prompt durability, and a ~50-line mic-close timeout
avoids keeping a billed sandbox awake.

#### What the user would still run into

- The 12 dropped cases remain—for example, a double failure during Settings close-save hides the summary while the host
  still turns amber, an unmounted checkout drive leaks a spare clone, or a user container built from a Farhelm image
  appears in leftovers under its own name. None is required by anything fundamental, but removing them adds ~700 lines
  for scenarios a typical user won't plausibly hit and that lose no user work (or are already accepted).

#### Doubts

Drawing the exact line across 25 very-rare cases is a judgment call: a sensible person could stick strictly to Option
B's 8, or drop the unproven macOS microphone hang and the failed-Delete prompt warning.

Option: other Confidence: unsure Limits: small

### C, final answer

#### As the user

I expect Farhelm never to install, update, or launch on the wrong machine, never to let one computer's automatic update
lock out another Farhelm that owns a host, never to skip a red warning when stacked templates turn off approvals, never
to offer Allow on misread approval details after an update, and never to turn a "reconnect" menu click into a deletion.
I also expect a sent prompt not to vanish without warning, voice Send not to hang forever, and a closed session not to
leave an unclosable local tunnel port open. I don't expect Farhelm to defend against someone deleting its own internal
files or against unseen agent behavior on double failures.

#### Decision

Fix 10 of the 25 and drop the remaining 15. The 10 to fix are:

- `tailscale-setup-reresolves-peer-each-step`
- `template-folder-follows-host-to-new-machine`
- `older-protocol-host-hides-other-owner`
- `uninstall-stops-unmatched-supervisor`
- `stacked-templates-raise-permission-unwarned`
- `trailing-upgraded-checkpoint-keeps-misread-approval-details`
- `trailing-reopened-runtime-lost-prompt-unwarned`
- `voice-send-waits-forever-for-microphone`
- `tunnel-port-survives-lost-session-delete`
- `host-retry-can-send-deletion`

#### Why

These 10 (~770 lines) cover wrong-machine actions, approval integrity, acting on what was drawn, lost prompts/control,
and a rare leaked tunnel port. `trailing-upgraded-checkpoint-keeps-misread-approval-details` (~40 lines) hits the very
next stable update and guards an approval boundary, matching the 2026-12-23/24 rulings. `host-retry-can-send-deletion`
(~45 lines) was discarded twice in November before the 2026-12-24 stray-input ruling; that later ruling explicitly
favors fixing cheap cases, and two sibling commands in the same menu already carry an `ActionFrame`.

The 15 dropped cases are not worth fixing: four require unseen macOS agent behavior (detaching, hiding markers, and
surviving SIGKILL/SIGHUP), deleting Farhelm's own `.host` file (where the agent is already stopped), or an unestablished
route behind a durably recorded exit; three contradict maintainer rulings (reserved container labels, Claude's settings
lock tradeoff, IPv4-mapped IPv6 loopback); and the rest are double-fault diagnostics, sub-second races, or spare-clone
leaks losing no work.

#### What the user would still run into

- The 15 dropped cases remain (roughly ~920 lines to remove). None loses user work, and a typical user won't plausibly
  hit them.

#### Doubts

A sensible person could trim this to Member A's 9 by leaving `host-retry-can-send-deletion` under the November rulings,
or drop `voice-send-waits-forever-for-microphone` because the macOS hang is unproven.

#### What changed

Member A's arguments and the chair's facts convinced me to drop four items from my Round 1 list
(`failed-direct-create-skips-pinning-agent`, `failed-terminal-restart-sweeps-without-root`,
`trailing-delete-skips-live-direct-host-without-record`, `trailing-refused-host-exited-after-supervisor-restart`)
because they rest on unseen macOS agent behavior, missing internal files with the agent already stopped, or no route to
a running agent; and to add `trailing-upgraded-checkpoint-keeps-misread-approval-details` because the next stable
release hits that window and it guards an approval boundary for ~40 lines. I kept `host-retry-can-send-deletion` despite
the November discards because the 2026-12-24 ruling came later and the fix is ~45 lines matching its two menu siblings.
Member B's case for the remaining 10 didn't persuade me because they ignore prior rulings and Principle 8/10.

Option: other Confidence: unsure Limits: small
