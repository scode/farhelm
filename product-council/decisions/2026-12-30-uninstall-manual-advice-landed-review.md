# What should I check before removing Farhelm by hand?

- Outcome: tentative
- Reserved: yes, deleting the wrong app or user files
- Asked by: landed-plan review of uninstall-manual-advice
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should an old-version Mac installer refusal ask me to check the app again after reboot? Should uninstall also qualify
the advice to remove agent hooks by hand?

## As the user

The installer can’t update my copy and uninstall fails. I reboot. If I already tried reinstalling, the app at the same
location may now be the one I want to keep. I may also have backed up a configuration in the folder Farhelm tells me to
delete.

## Decision

Mac version refusal (confident). Change — The installer currently says to remove the old app by hand if uninstall fails.
For an old or unreadable version, tell users to check after reboot that it’s still the copy they mean to delete. Update
the matching installation guide, rule and test.

Agent hooks (tentative). Leave as landed — no follow-up. Uninstall leaves Grok and Antigravity hooks for manual
deletion. Check for your own backups before deleting the named file or folder. Extra warnings could help, but that use
is uncommon. Hooks set up under another Grok location may go unlisted.

## Why

The installer can’t see across a reboot. Reusing the reminder costs little. The hook paths are dedicated to Farhelm and
uninstall leaves them alone, so a warning on every uninstall seems excessive.

## Where the members differed

A joined B and C on checking the app after reboot. B alone wanted a warning for hook backups, which can share that
folder. No one moved on hooks in debate.

## Members' answers

### Q1: A, first answer

#### As the user

I run the Mac installer on an old copy. It says the copy is too old and tells me to uninstall first. If that fails, I
should reboot, then remove the app at the path it names. A few minutes later I delete that app, and it's still the same
one. For the missing reminder to matter, I'd have to put a different Farhelm.app there in between, while following steps
that say not to open Farhelm. I can't picture doing that by accident.

#### Decision

Leave it. The installer keeps naming the exact app to remove, after uninstall has been tried and the Mac rebooted.

#### Why

The two messages differ for a reason. When files can't be locked, the installer may stop before it has looked at the
app, so it can't say whose it is. In the too-old and unknown-version cases it has already looked inside and recognized
the app as Farhelm's before giving the advice.

The fix would be cheap, since the shared sentence exists. But this message is already about ten lines long, and one more
caution makes the important steps harder to find. The website's uninstall page already includes the check for when
uninstall can't run.

#### What the user would still run into

- Someone who swaps in another app before following the steps could delete it. Nothing fundamental requires this.
  Reusing the existing sentence would remove it. A typical user wouldn't hit it, because it takes a deliberate
  replacement within minutes.

#### Doubts

The maintainer chose to qualify similar advice, and might prefer one wording everywhere. That would be a reasonable,
trivial change.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I run the installer on an old Mac copy and it refuses. Uninstall doesn't work either, so I reboot and come back to these
steps, perhaps the next day. If I've since reinstalled or moved another copy into Applications, "remove this app by
hand" is wrong. One sentence telling me to check first would be welcome.

#### Decision

Add the same reminder the other Mac messages give: after rebooting, check that the named app is the one you meant to
remove, and otherwise leave it alone. Make the same change in the repository's install guide.

#### Why

The advice is acted on after a reboot, so what the installer saw earlier no longer settles what is there. The message
already asks me to check who owns the Terminal commands, but not the app itself.

The shared sentence exists, so this swaps one line and updates its rule and test. **Guide work is included**, but only
the older-release fallback paragraph in `docs/install_uninstall.md`, which still says to move the app to the Trash
without checking. The website already has the reminder.

#### What the user would still run into

- I still have to recognize the app myself. That is necessary, because an installer that has already exited can't know
  what will be there later.

#### Doubts

A replacement in that window is unlikely. The low cost justifies this, not the risk.

#### What changed

I had argued that this case differs because the installer recognizes the app before refusing. The triage record weakens
that. The maintainer chose to qualify the uninstall message even though uninstall had already checked the app for its
preview. The same reasoning applies here.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I’m updating a Mac I haven’t used in a while. The installer says my copy is too old, and uninstall won’t finish. I
reboot as instructed. By the time I get back to this, I might already have tried reinstalling or moved another copy into
Applications. I’d want to know whether the instruction to delete the app still applies.

#### Decision

Add the same reminder as for lock failures. After rebooting, delete the named app only if it is still the Farhelm copy
you meant to remove. Otherwise leave it alone.

#### Why

The reason for refusing the update makes no difference to what can change before I act. Farhelm already qualifies the
removal of the accompanying Terminal commands in this very message.

The later installer diagnostics change left the unconditional app instruction intact. The refusal covers older layouts,
versions below the supported minimum, and missing or unreadable version records. A readable but unrecognized version
alone doesn’t trigger it.

The existing shared wording fits this case. Reusing it and updating the corresponding rule and test costs little. The
website’s uninstall guide already gives the safer advice.

#### What the user would still run into

I still have to identify the app myself. An installer that stopped before the reboot cannot know what occupies that
location when I return. If I’m unsure, leaving it alone is the right outcome.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I’m updating an old Mac installation. Uninstall fails, so I follow the instructions to reboot and remove Farhelm by
hand. Usually the app will still be the same one. But if I put this aside and try another way to reinstall before
returning to those instructions, I could delete my working replacement.

#### Decision

Tell me to check after rebooting that the named app is still the Farhelm copy I meant to remove. Include the same
reminder in the installation guide’s manual removal instructions.

#### Why

The installer has already recognized the app when it refuses the update. That makes a mistaken deletion less likely than
in the lock failure case. But its information is still from before the reboot.

The shared reminder can replace the unconditional deletion instruction. It adds a little reading to an already long
message, but only in the manual fallback. Update the corresponding test, R-99RQA and the paragraph in
`docs/install_uninstall.md` that still directs unconditional removal. The website already gives the safer advice.

#### What the user would still run into

I have to identify the app myself. An installer that stopped before the reboot cannot verify what occupies that location
when I return.

#### Doubts

None.

#### What changed

A makes a good case that someone following the instructions immediately is unlikely to encounter a replacement. I still
favor the reminder because it is cheap, and the consequence of following stale deletion advice is appreciably worse than
reading another sentence. C also identified the separate installation guide paragraph that needs correcting.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I have an older Mac copy of Farhelm—or one whose version file is missing or damaged—and I run the installer to update.
It refuses and tells me to run uninstall first, or if that fails, to reboot my Mac and remove
`~/Applications/Farhelm.app` by hand. If I later moved or replaced `Farhelm.app` before or during the reboot, or come
back to an old terminal window after reinstalling, I could delete the wrong app if I follow "remove it by hand"
literally. I would want the same quick reminder to check what is at that path after rebooting before deleting it.

#### Decision

Add the check-before-deleting reminder to the Mac installer's below-floor and unknown-version refusal, and align the
matching manual-removal paragraph in the install guide so every Mac manual-removal instruction gives the same advice.

#### Why

Users follow error instructions closely, and inconsistent deletion advice invites mistakes. Every other Mac
manual-removal refusal—and the website's uninstall guide—already tells users to verify after rebooting that the app at
the path is the Farhelm copy they meant to remove.

The fix is tiny and adds no complexity: `crates/farhelm-supervisor/src/installation/install.rs` already imports
`mac_manual_removal_app_step`, so `check_upgrade_floor` swaps one string for a call to that shared helper, plus a test,
`R-99RQA`, and one paragraph in `docs/install_uninstall.md`. One extra sentence on a rare refusal is negligible.

#### What the user would still run into

After rebooting, the user must still check `Farhelm.app` themselves before deleting it. That is necessary: once
automated uninstall cannot run and the Mac has rebooted, Farhelm cannot verify the path for them.

#### Doubts

Unlike lock refusals, the version refusal already verified `Farhelm.app` belonged to Farhelm before refusing, so the
path only changes if something replaces it before deletion. Leaving it alone is a reasonable lower-churn choice if you
want zero extra follow-up.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I run the Mac installer on an old copy of Farhelm—or one whose version file is missing or damaged. It refuses and tells
me to run uninstall, or if that fails, to reboot and remove `~/Applications/Farhelm.app` by hand. Even though the
installer recognized Farhelm before refusing, I still have to reboot before acting and may return to those instructions
later after trying another install or moving a replacement copy into place. Right below that line, the installer already
tells me to check ownership before deleting the Terminal commands. I would expect the same quick check before deleting
the app.

#### Decision

Add the same post-reboot check-before-deleting reminder to the Mac installer's below-floor and unknown-version refusal,
and align the matching manual-removal paragraph in the install guide. No website guide change is needed because the
website already includes it.

#### Why

Member A is right that recognition precedes the reboot, so replacing `Farhelm.app` before deleting it is unlikely. Even
so, the cost of fixing it is trivial and adds zero state or complexity: `install.rs` already imports
`mac_manual_removal_app_step`, so `check_upgrade_floor` swaps one line in place without adding another line to the
refusal, plus a test update, `R-99RQA`, and one sentence in `docs/install_uninstall.md` (required by `R-GD5AH`). That
makes all four Mac manual-removal refusals and both guides consistent
(`website/src/content/docs/docs/get-started/uninstall.md` already has the check).

#### What the user would still run into

After rebooting, the user must still check `Farhelm.app` themselves before deleting it. That is necessary because
Farhelm cannot verify the path across a reboot when manual removal is required.

#### Doubts

Because the app was already verified before refusal, leaving it alone (Option A) is a reasonable low-churn alternative
if the extra words on an already long message feel heavier than the small risk.

#### What changed

Nothing changed my choice. Member A's strongest point—that recognition precedes the reboot and the refusal is already
long—explains why the risk is low, not why the fourth Mac manual-removal message and `docs/install_uninstall.md` should
stay inconsistent when reusing the already-imported helper replaces one line in place. Clarified guide scope as
requested: update `docs/install_uninstall.md` only, since the website guide is already updated.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I'm removing Farhelm and uninstall refuses. On Linux I now see which file is the program and which nearby files I should
check before deleting. On a Mac that can't lock files, I'm told to make sure the app is the one I meant. If Farhelm left
an Antigravity plugin folder behind, it names it only when a real folder is there. That's what I need to finish without
deleting something of mine.

#### Decision

No other work. The advice now separates what is Farhelm's from what might be mine.

#### Why

All three problems the maintainer chose to fix are fixed, and the messages have automated tests. The landing review
found two similar places. One is Q1, which I'd leave. The other was the website's uninstall page, and it now tells
people to check the app after rebooting, so that follow-up is done.

Later installer changes reworded update failures and results. They didn't undo this advice.

#### What the user would still run into

- A real Antigravity plugin folder could also hold files I added, and Farhelm names the whole folder. Farhelm could list
  or compare the contents, so this isn't fundamental. A typical user wouldn't keep personal files in a folder named for
  Farhelm's plugin, and the maintainer chose the simpler folder check.
- The too-old message lacks the extra reminder, as covered in Q1.

#### Doubts

The Mac messages were tested with simulated failures on Linux. Only wording depends on that.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I've uninstalled, and the closing message says Farhelm's Antigravity hooks remain in a folder, which I can delete. The
folder is called `farhelm` and sits among Antigravity's plugins. I'd assume it holds only Farhelm's files, and it almost
certainly does. I can't think of an ordinary reason to have put something of mine there.

#### Decision

No other work beyond Q1. Keep the short hook instruction as it is.

#### Why

The message names one specific file or folder that carries Farhelm's name. For someone to lose work, they'd have to
store their own files inside it, ignore its name and delete it without looking.

A qualification would be cheap to write, but everyone with these hooks would see it after an ordinary uninstall. It
would make a simple cleanup sound risky. Checking who owns the contents would cost more and still couldn't tell which
edits matter to the user.

The maintainer considered this message on 2026-12-28 and chose to check that the path is a real folder. Nothing new has
come up since.

#### What the user would still run into

- Someone who customized the hooks or kept a backup in that folder could delete it by following the message. A warning
  or contents check would reduce that. It's unlikely for a typical user, and Farhelm itself deletes nothing.
- Hooks in a custom Grok location may go unmentioned. Remembering old locations would fix that, but few people change
  it.

#### Doubts

If the maintainer wants every deletion instruction qualified, B's sentence is a reasonable way to do it.

#### What changed

Nothing. B is right that the folder check doesn't prove who wrote the contents. But Q1 concerns a path that may hold a
different app after a reboot. This is a folder dedicated to Farhelm.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I’m cleaning up after uninstalling, including the hooks Farhelm added for my agents. The message names an Antigravity
folder and tells me to delete it. If I’ve kept a backup of a configuration file there, I’d expect a warning before
throwing away the whole folder.

#### Decision

In addition to Q1, qualify the hook cleanup instructions locally and on remote hosts. Tell me to check that the named
file or folder contains only Farhelm hooks before deleting it, and to keep anything else I need.

#### Why

The Linux advice now distinguishes the program from neighboring files correctly. The Mac lock messages agree, and the
website has caught up.

The hook check answers a narrower question. Antigravity’s path must be a real directory, but setup writes two files
there without requiring the directory to be otherwise empty. Grok’s check establishes only that an entry exists. The
shared message still positively attributes what it found to Farhelm and recommends deletion.

A short qualification in that shared message addresses both cases without inspecting private configuration, tracking
ownership, or changing what uninstall removes. The cost is some extra wording and updated expectations for the messages.

#### What the user would still run into

Someone with a customized hook setup may need to separate their files from Farhelm’s. Automating that reliably would
require knowing which contents they want to keep. A Grok hook installed under a different configuration location can
also go unmentioned. Tracking past locations would add state for a case requiring a custom location and a subsequent
change.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I’m removing Farhelm and cleaning up the hooks it added to Antigravity. The message tells me to delete a particular
folder. I might have saved a copy of the configuration there while troubleshooting. I’d appreciate being reminded to
check what else is inside before deleting everything.

#### Decision

Qualify the hook cleanup advice on both local and remote installations. Tell users to delete the named file or folder
only after checking that it contains nothing else they want to keep.

#### Why

A dedicated plugin folder is an unlikely place for unrelated documents, but a plausible place for configuration backups.
Farhelm’s setup writes two files there and can coexist with other contents.

The current check establishes that the folder really is a directory. It cannot establish that everything inside is
disposable. Grok’s check establishes even less about the named file.

A short qualification in the shared cleanup message, with corresponding test and documentation updates, protects both
cases. I would leave detection and retention unchanged. Inspecting contents or maintaining ownership records would cost
considerably more.

#### What the user would still run into

Someone with customized hooks would have to decide what to keep. Farhelm cannot know which modifications matter to them.
Hooks set up under a different Grok configuration location can still go unmentioned. Tracking previous locations would
require additional state for an uncommon configuration change.

#### Doubts

None.

#### What changed

A and C persuaded me that stronger ownership detection would be disproportionate. Their argument doesn’t address the
much cheaper wording change. The maintainer chose to check the folder type, and nothing in that decision requires
telling users to delete its entire contents unconditionally.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

On Linux, when uninstall refuses, it tells me to delete the Farhelm program I ran and to check nearby files before
removing them. On a Mac, when files can't be locked, uninstall and the installer tell me to check the app after
rebooting before deleting it. Uninstall also stops telling me to delete a regular file or symlink at Antigravity's
plugin folder path. Aside from the version-refusal message in Q1, nothing here surprises me or gets in my way.

#### Decision

Do no other work on this change beyond Q1.

#### Why

All three fixes match the maintainer's 2026-12-28 decision and landed cleanly with focused tests. The other gap the
landing monitor noted—the website's uninstall page lacking the post-reboot check—was already updated in a subsequent
docs refresh (`#7276` and `#7480`). Nothing else in the landed code, specs, or documentation is broken or inconsistent.

#### What the user would still run into

- A real directory at Antigravity's plugin folder path could still hold unrelated files if a user created it by hand.
  Removing this would require adding an ownership marker or inspecting contents, which the maintainer already declined;
  it is small because typical users will not create an unrelated folder at that plugin path, and uninstall does not
  delete it automatically.
- A Grok hook installed under a different `GROK_HOME` than the current shell's is not listed. This is necessary because
  uninstall cannot know another process's environment.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

On Linux, uninstall refusals separate the program I ran from nearby files I should check first. On a Mac that can't lock
files, manual removal tells me to verify the app after rebooting. For Antigravity hooks, uninstall only names the plugin
folder when a real directory exists. When it names `~/.grok/hooks/farhelm.json` or `~/.gemini/config/plugins/farhelm`,
those paths are named specifically for Farhelm, and uninstall leaves them alone for me to delete by hand. I wouldn't
expect a boilerplate warning telling me to inspect Farhelm's own plugin folder for personal files.

#### Decision

Do no other work beyond Q1. Keep the hook cleanup wording as landed without adding ownership checks or extra caveats.

#### Why

Checking ownership or file contents would require new markers or content inspection—complexity the maintainer already
declined on 2026-12-28 when choosing a simple folder-type check.

Adding a qualification to `kept_hooks_note` in `crates/farhelm-proto/src/lib.rs` is lighter than ownership tracking, but
still not worth the clutter. Unlike `.farhelm.old` in `~/.local/bin`, these paths are dedicated Farhelm hook names
(`farhelm.json` and `plugins/farhelm`), so the chance a user stashes unrelated personal files inside them is very
small—and uninstall never deletes them automatically. Qualifying `kept_hooks_note` adds boilerplate to every normal
local preview, completion report, and remote host uninstall confirmation dialog (plus GUI screenshot goldens) to revisit
a finding the maintainer already settled.

#### What the user would still run into

- A real directory at `~/.gemini/config/plugins/farhelm` (or a file at `~/.grok/hooks/farhelm.json`) could hold
  user-added contents, while the message tells the user to delete that folder or file. Adding a caveat or content check
  would avoid this, but a typical user will not store unrelated personal files under a Farhelm-named hook path (small).
- A Grok hook installed under a different `GROK_HOME` than the current shell's is not listed. That is necessary because
  uninstall cannot know another process's environment.

#### Doubts

None.

#### What changed

Nothing changed my choice. Member B's best argument is that a wording qualification in `kept_hooks_note` avoids
ownership machinery while covering custom files in that folder. That didn't persuade me because those paths are
explicitly named for Farhelm hooks, uninstall never deletes them, the maintainer already settled that finding with the
folder-type check, and qualifying `kept_hooks_note` adds noise across normal local and remote uninstall dialogs for a
rare edge case.

Option: A Confidence: confident Limits: small
