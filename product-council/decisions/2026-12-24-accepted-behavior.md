# Is this behavior fine, so that Farhelm's written rules should just say so?

- Outcome: tentative
- Reserved: yes, one case weakens a security check compared with a browser download
- Asked by: triage of 18 findings about behavior that may be fine as it is, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

This is about 18 cases in which the written rules promise something else, or say nothing, and what Farhelm does is
defensible. Writing it down stops reviews from reporting it again. For example:

- You mark the open session unread as a reminder. After Farhelm restarts and reopens it, it counts as read again.
- You close Farhelm maximized on a big screen and reopen it on the laptop. It opens maximized; the rule says centered.
- You save a file from another machine on a Mac. macOS doesn't show its warning for downloaded files when you open it.
- You press Update for a host where nothing answers, and its address now leads to another machine. Farhelm installs
  itself there and says only at the end that it isn't the host it knew.
- In the Linux app, a localhost link from a remote session opens on your own computer without a warning. The Mac app
  warns.

Three come up in ordinary use: the unread mark, the maximized window and the saved file. The rest are rare or very rare.

The choices were to accept all 18 and write down why (A), to change the unread mark, the maximized window and the saved
file in the app and accept the rest (B), or to drop them without writing anything down (C).

## As the user

I mark a session unread so that I remember something, and a restart shouldn't erase that. A file from another machine
should be treated like any download. But if I closed Farhelm maximized on a big screen, reopening it maximized on my
laptop is what I want.

## Decision

The recommendation is close to B, without the maximized window: change two things in the app and accept the other 16. An
unread mark that you set survives a restart, and a file from another machine that you save on a Mac gets the normal
warning for downloads. The 16, including the maximized window, stay as they are, and Farhelm's written rules say why.

What you would still run into:

- A program you built yourself on another machine also gets the warning. This follows from the change.
- If you delete a sandbox recipe that you were editing, close Settings, and the deletion then fails, the recipe is still
  there but your unsaved edits are lost. This is avoidable for about 40 lines of code. It counts as small because you
  had just agreed to delete the recipe, but two council members have doubts about that.
- In the Linux app, a localhost link from a remote session opens on your own computer without a warning. This is
  avoidable, and it is accepted only for now: a warning is already planned before the Linux app is released.
- Update may install on a different machine that has taken over an address, and says so only at the end. This is
  avoidable with a warning. It is small, because SSH usually refuses a machine whose identity has changed.

## Why

The unread mark is something the user made. The warning for downloads is cheap protection for files from machines the
user may not trust. Together they are about 120 lines. The rest needs several unlikely steps, or is what people want
anyway, but has to be written down or every review reports it again.

## Where the members differed

All three wanted the two changes from the start, and none wanted the third one in B. The first answers differed on
several of the others. In the end two members chose exactly these two changes, and the third would also warn about
localhost links on Linux, which takes about 120 lines. The script reports no majority because all wrote their own list.
Two of the three are unsure. The best argument against the warning on Macs is that it was left out on purpose, for a
reason nobody wrote down. The option the maintainer saw was changed to these two after the council had answered.

## Members' answers

### A, first answer

#### As the user

- I mark a session unread so I'll come back to it. Farhelm restarts and my reminder is gone, without a word.
- I save a file an agent made on another machine and open it later from Finder. I'd expect the Mac to treat it like any
  download.
- I close Farhelm maximized and reopen it on the laptop. Maximized is what I want.

#### Decision

Change two things: an unread mark you set survives a restart, and files saved on a Mac carry the normal download mark.
Accept the other 16, including the maximized window, and write down why.

#### Why

The unread mark is something the user made, and Farhelm erases it silently. A restart is exactly when a reminder
matters. That costs about 80 lines.

The download mark costs about 40 lines and restores a protection people assume they have. An agent's output from another
machine deserves no more trust than a web download.

For the window, the written rule is what's wrong. Following it would make the app worse.

The rest need unlucky timing or unusual setups. For Update on an unknown machine, SSH's own check of the machine
normally stops it first, and the user is told.

#### What the user would still run into

- In the Linux app, a remote session's localhost link opens on your own computer without a warning. Avoidable, for about
  15 lines plus a decision. No Linux app is released, and this should be settled before one is.
- Closing Settings while a recipe is being deleted drops its unsaved edits, even if the deletion is then refused.
  Avoidable by asking first. You had just confirmed deleting that recipe.
- Update can install Farhelm on the wrong machine before saying so. Avoidable with a line in the confirmation. Very
  rare.

#### Doubts

The rules say leaving out the download mark is deliberate, but give no reason. Programs you built yourself on another
machine would also be challenged by macOS, as browser downloads are. Nobody tested the prompts.

I ran a command that would have shown the two decision records withheld from this copy. Its output was cut off before
them, and I didn't read them.

Option: other Confidence: unsure Limits: small

### A, final answer

#### As the user

I set an unread mark so that I'd remember something, and a restart shouldn't erase it. A file from another machine
should be treated like any download. Reopening maximized is what I want.

#### Decision

Keep unread marks across restarts, and give files saved on a Mac the normal download mark. Accept the other 16 in
writing. Record the Linux localhost warning as something the Linux app needs before its release.

#### Why

Change these two, about 120 lines:

- `manual-unread-erased-by-app-restart`
- `saved-files-lack-macos-quarantine`

Accept these 16:

- `clone-and-browse-folders-not-tied-to-machine`
- `close-during-recipe-delete-drops-edits`
- `fault-count-forgotten-while-link-down`
- `grok-clock-step-back-keeps-old-conversation`
- `hung-checkout-mount-blocks-host-startup`
- `late-tab-closed-by-open-delete-question`
- `open-url-lost-answer-says-retry-free`
- `restart-races-conversation-switch`
- `slow-microphone-refused-after-five-seconds`
- `tailscale-mode-skips-match-host-blocks`
- `trailing-linux-remote-loopback-link-unwarned`
- `trailing-restart-resends-custom-operands`
- `trailing-retracting-missing-before-clear`
- `unfitting-frame-reopens-maximized`
- `uninstall-stops-supervisor-before-noticing-app`
- `update-installs-on-unverified-silent-host`

The Linux warning belongs with the planned Linux work on these same links. Nobody has a released Linux app today.

#### What the user would still run into

- Close Settings while a recipe is being deleted, and its unsaved edits are lost if the deletion then fails. Avoidable,
  for about 40 lines. You had just agreed to delete it, but it is still something you made.
- On Linux, a remote localhost link opens on your own computer without a warning. Avoidable, for about 120 lines. It
  should be fixed before a release.
- Update may install on the wrong machine before telling you. Avoidable with a warning. SSH's own check usually stops
  it.

#### Doubts

The missing download mark is called deliberate, without a reason. Programs you built on another machine would be
challenged by macOS too. If that is why it was left out, accept it.

#### What changed

My choices didn't change. B's longer list mostly needs several unlikely steps, and in the `/clear` case Farhelm can't
tell which outcome is right. I now rate the lost recipe edits as more than small.

Option: other Confidence: unsure Limits: avoidable

### B, first answer

#### As the user

I marked a session unread before quitting so I’d remember it tomorrow. Reopening automatically shouldn’t dismiss my
reminder. I’d also expect a maximized window to stay maximized on my laptop.

When updating a machine or opening a downloaded file, I care much more about finding out beforehand that Farhelm
couldn’t verify where I’m acting or where the file came from.

#### Decision

Keep maximization and preserve manual unread marks through automatic reopening and reconnection. Mark remote downloads
for macOS, warn before updating an unidentified machine, and give Linux users the same warning about remote localhost
links.

Also protect unsaved recipe edits, recheck cloned and browsed folders after machine replacement, preserve SSH login
choices, and prevent misleading or repeated actions after Restart, `/clear` and lost link-opening replies.

#### Why

The options group together harmless preferences and meaningful failures. A logical host can survive replacement, but a
particular folder I inspected belonged to a particular machine. Update should remain available to repair a stopped
supervisor, with informed consent.

A refused deletion can leave the recipe intact and my edits gone. A message withdrawn just before clearing can return as
definitely unsent even though it ran. Both deserve the ordinary protections already used elsewhere. Restart should avoid
replaying prompt operands and report an uncertain conversation, including after a clock correction or concurrent switch.

#### What the user would still run into

Accept and document the retry counter resetting offline, a stalled host on a hung filesystem, closing a late tab with
its session, the five-second microphone timeout, and a disclosed supervisor stop during uninstall. Better handling would
require retaining retry history, isolating filesystem checks, refreshing consent, extending startup waits or changing
uninstall coordination. These require unusual failures or overlapping operations. A genuinely unknown conversation may
still prevent Restart.

#### Doubts

The actual SSH and custom-command behavior needs verification. Quarantine reverses an explicit existing choice and
deserves the maintainer’s decision.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

I want a reminder I deliberately set to survive quitting Farhelm. I expect files from a remote agent to get the Mac’s
usual download protections. And if a remote agent gives me a localhost address, I want to know which computer I’m about
to open it on.

I’d be pleased if Farhelm remembered that I prefer a maximized window when switching monitors.

#### Decision

Preserve manual unread marks, mark remote downloads on macOS, and warn about remote localhost links on Linux. Accept and
document the other 15 behaviors.

#### Why

Change these three findings:

- `manual-unread-erased-by-app-restart`
- `saved-files-lack-macos-quarantine`
- `trailing-linux-remote-loopback-link-unwarned`

A manually set reminder should survive automatic reopening and reconnection until I deliberately return or new activity
arrives. Remote downloads deserve the normal platform protection, even when they come from my own development machine.

The destination warning should work wherever the desktop app runs. Linux doesn’t need tunnel support to explain where a
click goes.

#### What the user would still run into

Update can install on a replacement machine that SSH accepts. Cloned folders can follow an explicitly accepted
replacement. Both could gain additional identity checks, at the cost of making repair or replacement less
straightforward.

Closing Settings during a confirmed deletion can still lose unsaved edits if deletion fails. Asking about those edits
would prevent that. This is avoidable loss, even though the user just authorized deleting the entire recipe.

The accepted cases also leave unusual SSH configuration differences, repeated custom operands or browser opens,
uncertain conversation recovery, late tab closure, shorter microphone waits, retry resets, stalled storage and
interrupted uninstall. Addressing them would require separate checks or recovery paths.

#### Doubts

The download mark may inconvenience developers opening their own builds. The recipe case gives me the most pause.

#### What changed

A and C persuaded me that consent to replace a machine or delete a recipe matters more than I initially allowed. The
corrected message about uncertain delivery also addresses my principal concern about `/clear`. I retain C’s Linux
warning because the wrong-machine behavior is already established.

Option: other Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

Three of these would genuinely bite me. If I mark my open session unread so I remember to come back to it, restarting
Farhelm shouldn't quietly erase that reminder. If I save a file an agent created on a remote host or sandbox to my Mac's
Downloads folder, I want macOS's normal downloaded-file protection if I later open a script or app from Finder. And on
Linux, clicking a remote session's `localhost` link shouldn't silently open whatever happens to be on that port of my
own laptop. By contrast, if I closed Farhelm maximized on a big monitor and reopen it on my laptop, reopening maximized
is actually what I want. The other 14 cases are rare edge cases where current behavior is sensible.

#### Decision

Change the app for three cases: keep manual unread marks across restarts and reconnects, apply macOS's downloaded-file
warning attribute to files saved from other machines, and warn in the Linux app when clicking a remote session's
`localhost` link. Accept the other 15—including reopening maximized when an old window frame no longer fits—and write
the reasons into Farhelm's rules.

#### Why

Erasing a manual unread mark silently destroys user intent (~80 lines). Applying `com.apple.quarantine` on remote saves
(~40 lines) is cheap security hygiene that protects against untrusted sandbox files without interrupting plain text or
images. Removing the Mac-only early return for the wrong-machine localhost warning on Linux (~20 lines) prevents
silently hitting local ports without waiting on Linux tunnels. Conversely, Option B's change to unmaximize a window
whose old monitor vanished makes UX worse just to match accidental wording in `R-PQG7D`. The remaining 14—such as the
5-second microphone wait (far better than hanging 10 minutes), `Match host` under Tailscale's `-o HostName=`, and Update
repairing a silent host under SSH host-key verification—are defensible once documented.

#### What the user would still run into

Pressing Update on a silent host whose address now reaches another SSH-accepted machine still installs Farhelm there
before reporting the identity mismatch (avoidable with an extra confirmation note, but very rare and guarded by SSH host
keys). Tailscale mode still skips `Match host` SSH blocks (`Host` and `Match originalhost` work; working around
OpenSSH's `-o HostName=` is brittle). The other accepted races and edge cases remain but are rare and minor.

#### Doubts

The current spec says skipping macOS quarantine was deliberate; if the maintainer intentionally avoided Gatekeeper
prompts for developers downloading scripts from their own servers, they may want to accept that one too.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

If I mark my open session unread as a reminder, restarting Farhelm shouldn't silently erase it. If I save a file an
agent wrote on another machine to my Mac's Downloads folder, macOS should give it the same download protection as a
browser download. If I closed Farhelm maximized on a big monitor and reopen it on my laptop, reopening maximized is what
I want. On Linux, there is no released app yet, and remote localhost links are already slated to get the full Mac tunnel
flow before Linux ships.

#### Decision

Change two things in the app: preserve manual unread marks across restarts and reconnects, and mark files saved from
other machines on a Mac as downloaded. Accept the other 16 behaviors—including reopening maximized when an old window
size no longer fits, and leaving Linux remote localhost warnings for the planned Linux tunnel work—and document why in
Farhelm's rules.

#### Why

Silently erasing an explicit unread mark loses user state (~80 lines). Adding `com.apple.quarantine` on remote saves
(~40 lines) is cheap security hygiene for files from remote hosts and untrusted sandboxes without interrupting plain
text or images. Reopening maximized over a safe fallback frame is better UX than Option B's change. Checking
`tunnels.rs` and `TODO.md` showed that warning on Linux now takes ~120 lines of throwaway plumbing for an unreleased app
that `TODO.md` ("Tunnels from remote sessions on Linux") already plans to replace. B's other nine changes fail
cost/benefit: `close-during-recipe-delete-drops-edits` is intentional after confirmed delete;
`trailing-retracting-missing-before-clear` is indistinguishable from the valid restore case;
`grok-clock-step-back-keeps-old-conversation` was skipped in October; and `update-installs-on-unverified-silent-host` is
already gated by SSH host keys.

Change in app (2): `manual-unread-erased-by-app-restart`, `saved-files-lack-macos-quarantine`. Accept in rules (16):
`clone-and-browse-folders-not-tied-to-machine`, `close-during-recipe-delete-drops-edits`,
`fault-count-forgotten-while-link-down`, `grok-clock-step-back-keeps-old-conversation`,
`hung-checkout-mount-blocks-host-startup`, `late-tab-closed-by-open-delete-question`,
`open-url-lost-answer-says-retry-free`, `restart-races-conversation-switch`,
`slow-microphone-refused-after-five-seconds`, `tailscale-mode-skips-match-host-blocks`,
`trailing-linux-remote-loopback-link-unwarned`, `trailing-restart-resends-custom-operands`,
`trailing-retracting-missing-before-clear`, `unfitting-frame-reopens-maximized`,
`uninstall-stops-supervisor-before-noticing-app`, `update-installs-on-unverified-silent-host`.

#### What the user would still run into

Until Linux tunnels land, a Linux build opens remote localhost links locally without warning (avoidable; small while
Linux is unreleased, and tracked in `TODO.md`). Programs you built yourself on another machine will get macOS's normal
downloaded-file prompt when opened from Finder (necessary tradeoff of quarantine). The other accepted edge cases remain
rare and minor.

#### Doubts

The existing spec calls omitting macOS quarantine deliberate without stating why; the maintainer may still prefer
avoiding Gatekeeper prompts on self-built remote files.

#### What changed

Dropped `trailing-linux-remote-loopback-link-unwarned` from the app changes (now matching A's exact 2-fix / 16-accept
split) after verifying it requires ~120 lines of temporary Linux-only plumbing rather than ~20, and is already covered
by `TODO.md`'s Linux tunnels work before Linux ships.

Option: other Confidence: confident Limits: small
