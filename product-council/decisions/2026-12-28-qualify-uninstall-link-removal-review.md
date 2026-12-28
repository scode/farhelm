# Which app should manual removal instructions name?

- Outcome: confident
- Reserved: yes, manual removal risks deleting the wrong app
- Asked by: landed-plan review of qualify-uninstall-link-removal
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

If automatic removal cannot safely proceed, should the instructions assume the usual location? Should they explain how
to identify the Terminal command?

## As the user

I moved Farhelm on my Mac and may have a second copy. The manual steps can point me at the wrong one.

## Decision

**App location (confident)** Name the selected app’s actual path when removal cannot lock the folder. Leave deletion
manual. The lock failure still prevents safe automatic removal.

**Command ownership (confident)** Keep the conditional advice to remove only your own installation’s command. A custom
location or older standalone program can still require investigation. This rare inconvenience is avoidable.

## Why

The wrong path could cost someone their other copy. Uninstall already previews ownership, and the installer can
encounter both links and older programs.

## Where the members differed

Everyone wanted the path fixed. B favored explaining how to check a link, then withdrew that suggestion because it can
mislead people with older installs.

## Members' answers

### Q4: A, first answer

#### As the user

I moved Farhelm to the Mac's main Applications folder, and my home folder is on a network drive. I run uninstall from
that app. It lists the app I chose, I confirm, and it says files can't be locked, so I should delete the app in my home
Applications folder by hand.

Usually nothing is there, and I'm confused. If another copy is there, I might delete the wrong one. I want it to name
the app I just confirmed.

#### Decision

Fix it now. The manual steps should name the exact app being uninstalled, wherever it is.

#### Why

- **The intended behavior is clear.** Uninstall acts on the app it was run from. The similar message for a version that
  can't be locked already names that app.
- **The two conditions go together.** Someone with a network home folder has a reason to keep the app elsewhere.
- **It's very cheap.** Uninstall already knows the app's location when it writes this message. The fix passes that
  location in, replaces the fixed path, and updates one test to use a moved app. It needs no new checks and doesn't
  change what gets deleted. The installer's own message stays as it is, because it only installs in the home
  Applications folder.

This is rare, but the fix is simple enough to be worth it. The earlier plan kept app paths only to limit its scope.

#### What the user would still run into

They still have to remove Farhelm by hand. That's necessary, because without locks Farhelm can't tell what is still
using the app.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I moved Farhelm to a different folder and later installed another copy in Applications. I run uninstall from the moved
copy and confirm the path it shows. Farhelm then says it can't finish and tells me to delete the copy in Applications by
hand.

I might follow those instructions after restarting, when the original confirmation is no longer in front of me. I'd
remove the wrong app and still have the one I meant to remove.

#### Decision

The manual uninstall instructions should name the exact app I selected, wherever it lives. Keep the restart instructions
and the separate warning about removing the Terminal command.

#### Why

The location of the folder Farhelm needs to lock is independent of which app I selected. The user has already made that
choice.

The uninstall plan already contains the selected app's path before Farhelm tries the installation lock. Pass that path
into the refusal and display it using the same escaping as the later refusal for an individual version. Keep the failing
folder in the explanation of what went wrong.

This is a small change to the message and its callers, with a focused regression test for a moved app. It requires no
additional inspection of the disk or change to automatic removal.

The original plan deliberately preserved paths, but that constraint served a separate wording correction. The intended
uninstall target is already settled.

#### What the user would still run into

A volume without locking support still requires manual removal. Farhelm cannot safely establish that nothing is using
the installation there. The user should check that the named app is still the intended copy after restarting, since its
location could have changed.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I moved Farhelm out of my home Applications folder (for instance, to `/Applications`) and maybe later installed a fresh
copy in `~/Applications`. Now I run uninstall on the moved copy. Uninstall previews removing
`/Applications/Farhelm.app`, and I confirm. Because my home Applications folder is on a volume that can't lock files,
uninstall stops and prints manual removal steps—except those steps tell me to delete `~/Applications/Farhelm.app`
instead. If I follow Farhelm's own instructions, I delete the wrong copy of the app.

#### Decision

Fix this now so the manual removal instructions name the actual app bundle being uninstalled instead of always printing
`~/Applications/Farhelm.app`.

#### Why

Following Farhelm's own refusal advice should never point someone at the wrong app bundle—especially right after the
uninstall preview showed them the moved app's real path. Even though a moved Mac app combined with a lockless
`~/Applications` volume is rare, the fix is tiny and the intended behavior is already settled: `cannot_lock` in
`crates/farhelm/src/uninstall.rs` already prints `path_text(&app.root)`, and `lock_and_recheck` already holds
`OwnershipPlan::App(app)` at the call site.

The correction is roughly 10 lines plus updating one unit test: pass `&app.root` into
`locks::InstallationLocks::acquire` / `acquire_waiting` / `unsupported_refusal` and format `path_text(app_root)` in
place of `~/Applications/Farhelm.app`. `install.rs::unsupported_refusal` only targets `~/Applications/Farhelm.app`, so
no other site needs changing.

#### What the user would still run into

- On a volume where files cannot be locked, uninstall still cannot remove the app automatically and falls back to manual
  instructions (necessary: OS file locking is unavailable).
- If the user installed the Terminal command to a custom directory instead of `~/.local/bin/farhelm`, the command line
  in the manual steps still names `~/.local/bin/farhelm` (avoidable by formatting the recorded link path, but small
  because custom Mac install directories are rare and the ownership qualification stops anyone from deleting an
  unrelated file).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I'm removing Farhelm by hand because my disk can't lock files. I'm told to delete the Terminal command only if it
belongs to this installation. If I set up my own wrapper, I'll recognize it. If I didn't, I'll assume the command is
Farhelm's and delete it. If I'm unsure and leave it, I have a dead command and nothing worse.

#### Decision

Nothing else needs doing beyond the app path fix in Q4.

#### Why

- **How to tell whose command it is.** The message doesn't say. Current installs use a link into the app, but old ones
  could be a plain program file. A short hint would be incomplete, and a full one would lengthen an already long
  message. The wording also follows the settled request, and hesitating does little harm.
- **The website's restart step.** The report says the Uninstall page lacks it. That is out of date: the page now tells
  people to reboot with window reopening turned off before removing the app by hand. It was refreshed after this change
  landed (#7050).
- **Linter warnings.** They have nothing to do with this change and don't affect users.

#### What the user would still run into

They must decide for themselves whether the command belongs to this installation. Nothing fundamental requires that.
Uninstall checks the link before it reaches this refusal, so removing the limit means passing that result into the
message, plus separate wording for the installer. A typical user wouldn't see this message, and would rarely be stuck if
they did.

#### Doubts

If this message is being edited for Q4 anyway, a short hint about checking the link would be reasonable. I don't think
it needs its own task.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I'm removing Farhelm by hand because my disk can't lock files. If I came from uninstall, the list I just confirmed said
whether the Terminal command is a link to this app. If I came from the installer, I only have the sentence telling me to
remove the command if it belongs to this installation. If I'm unsure, I leave it. At worst I keep an old command I
didn't want.

#### Decision

No separate guidance. Correct the app path under Q4 and leave the sentence about the command as it is.

#### Why

- **The two cases mostly arrive by different routes.** This uninstall message appears only for current app
  installations, and uninstall has already checked the link and reported the result. The older standalone program
  matters for the installer's message, which can appear before Farhelm has looked at what's installed.
- **The hint helps least where it's needed most.** Describing a current link repeats what uninstall just said. In the
  installer's message, it doesn't help someone with an older program tell it from their own wrapper.
- **Full guidance already exists.** The manual removal guide tells people to remove the installation's link or old
  installed program, and to keep their own wrappers. Repeating that would lengthen a message whose most important step
  is restarting the Mac first.
- **A wrong guess does little harm.** Keeping the command leaves clutter. Deleting another copy's link loses a shortcut,
  not the app or any data.

#### What the user would still run into

Someone who gets the installer's message must work out for themselves whose command it is. This isn't fundamental.
Removing it takes installer wording that covers both links and older programs. A typical user wouldn't see it, because
it needs a disk that can't lock files.

#### Doubts

The restart can clear uninstall's list from the screen. Running `farhelm uninstall --dry-run` from the same app shows it
again, as long as that app hasn't been deleted. B's shorter hint would be accurate and harmless, so this is a close call
about usefulness.

#### What changed

My decision didn't change. B's new version fixes my main objection, because it describes a current link without telling
people to keep everything else. What remains is whether the extra words help, and for uninstall they repeat what the
user has just been shown. C's check of the installer confirms that its message can reach people with an older program,
whom the hint doesn't help.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

The instructions tell me to remove `~/.local/bin/farhelm` only if it belongs to this installation. I have two copies of
Farhelm, and I don't remember which one the Terminal command opens. I want a simple way to tell before I move anything
to the Trash.

#### Decision

Tell me to check whether the command is a symbolic link pointing to `Contents/MacOS/farhelm` inside the particular app
I'm removing. If it's a wrapper, points elsewhere or I'm unsure, leave it alone.

#### Why

“Belongs to this installation” gives the right rule but leaves the decisive observation to guesswork. A short
instruction to inspect the link with `readlink ~/.local/bin/farhelm` before moving the app would make the rule
actionable.

Use the same guidance in all three lock refusals and the manual-removal guide. Keep the older-installation fallback
separate because it can involve an installed binary. This costs a small wording and test update, without introducing an
ownership check whose result could go stale during the reboot.

The report's website concern has since been addressed. The current Uninstall page includes rebooting with window
reopening disabled and leaving Farhelm closed. The unrelated linter warnings need no action under this decision.

#### What the user would still run into

A link can use an unfamiliar spelling of the same path. Someone unsure may keep a broken link and need to remove it
later. Automatically resolving and explaining every equivalent path would cost more than this warrants. It requires both
manual removal and an ambiguous link, and keeping the link preserves the user's files.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I confirm uninstall after reading which files Farhelm will remove. It then tells me my disk doesn't support locking and
gives me manual instructions. I've already seen whether the Terminal command points to this app.

If I'm running the installer instead, I haven't seen that preview. I might be unsure whether the command belongs to an
older installation or something I put there myself. I'd leave it alone until I could tell.

#### Decision

Correct the moved-app path under Q4 and keep the existing conditional advice about removing the Terminal command. Don't
add separate instructions for identifying current links and older programs to the lock refusals.

#### Why

The uninstall preview already distinguishes a link to the selected app from a command that should be retained.

The installer can encounter the locking failure before identifying the existing installation. Its advice therefore needs
to accommodate both current links and older standalone programs. A link-only instruction would give some users the wrong
answer. Explaining both cases accurately would lengthen the refusal without establishing whether an unfamiliar
standalone program belongs to Farhelm.

The manual removal guide is a better place for that distinction, and it already covers both cases.

#### What the user would still run into

Someone using the installer, or returning after reboot without the uninstall preview, may need to investigate an
unfamiliar command. They might leave a broken link or an older executable in place. More detailed identification
instructions could reduce that inconvenience. It requires both an unsupported volume and uncertainty about the command's
origin, so typical users are unlikely to encounter it.

#### Doubts

None.

#### What changed

I overlooked that the installer can encounter this refusal before determining whether the installation is old. I also
gave insufficient weight to the uninstall preview. Together those facts make my proposed shared link guidance less
useful and potentially misleading.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

When Mac uninstall or install hits a volume that can't lock files, the manual instructions now separate deleting the app
from removing `~/.local/bin/farhelm` and warn me to remove that command only if it belongs to this installation, keeping
other links and wrappers. It doesn't spell out how to check whether the command belongs to this installation, though
"other links and wrappers" already hints that it should link into the app.

#### Decision

Leave everything else from this change as it stands (beyond fixing the moved-app path in Q4).

#### Why

Checking current `main` resolves one of the report's three leftovers outright:
`website/src/content/docs/docs/get-started/uninstall.md` was already updated in `#7050` (`935f6d5d6`) and now includes
both the reboot-without-reopening-windows step and the conditional link removal ("delete `~/.local/bin/farhelm` if it is
Farhelm's link"). Only the curator note in `releasing/changelog.d/mac-manual-removal-restart.md` still says the website
lags, and changelog fragments are rewritten at release time.

The remaining items don't warrant follow-up work here:

- Saying "only if it belongs to this installation" instead of "only if it links into this app" is clear enough for the
  rare lockless-volume fallback and matches the settled rule (`R-99RQA`); re-churning the shared constant, docs,
  contract, and tests across two crates for that tweak isn't worthwhile on its own.
- The three pre-existing Clippy warnings (`large_enum_variant`, `cloned_ref_to_slice_refs`, `err_expect`) and manifest
  notices come from unrelated commits, have no user-visible impact, and belong to general lint maintenance rather than
  this change.

#### What the user would still run into

- The lock-refusal advice doesn't explicitly explain how to check that `~/.local/bin/farhelm` links into the app, and
  names `~/.local/bin/farhelm` even if a custom install directory was used. Both are avoidable with minor wording and
  plumbing changes, but neither is likely to bother a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I run uninstall on a moved Mac app, and before I confirm, Farhelm prints its plan—explicitly telling me whether
`~/.local/bin/farhelm` links to this app or belongs to something else. When my disk can't lock files, the refusal tells
me to delete the app by hand and remove `~/.local/bin/farhelm` only if it belongs to this installation, leaving other
links and wrappers alone. The answer is already on screen just above (or via a dry run before I delete the app), and if
I'm unsure and leave it alone, I only keep a harmless dead command.

#### Decision

No—leave the command wording as it stands and keep Q4 limited to fixing the moved app's path.

#### Why

Adding separate guidance for current links versus older standalone programs isn't worth its cost:

- **Q4 doesn't touch the installer or shared constant.** Fixing Q4 only passes `&app.root` from
  `crates/farhelm/src/uninstall.rs` into `uninstall/locks.rs` (~10 lines). Expanding it to explain current
  `Contents/MacOS/farhelm` links versus older standalone binaries widens the change into
  `farhelm-supervisor/src/installation/mod.rs`, `install.rs`, `docs/install_uninstall.md`, `CONTRACT/install-local.md`,
  and tests across both crates.
- **Uninstall already answers the question.** Both uninstall lock refusals run after `ownership::inspect` prints whether
  `~/.local/bin/farhelm` links to this app or will be retained, directly addressing Member B's two-copies scenario
  without making users inspect links manually.
- **The installer's lock refusal cannot tell which layout is installed.** Because `install.rs::unsupported_refusal` runs
  before inspecting `~/Applications`, explaining only current links leaves older standalone binaries ambiguous, while
  explaining both lengthens an already dense five-sentence refusal for a rare lockless-volume edge case where caution
  causes no harm.

The website's Uninstall page already has the restart step (`#7050`), and the unrelated Clippy warnings need no action
here.

#### What the user would still run into

- The installer's lock refusal has no preview and doesn't explain how to distinguish a current app link from an older
  standalone program or custom wrapper, and all three lock refusals still name `~/.local/bin/farhelm` even when a custom
  install directory was used. Both are avoidable with separate installer/uninstaller wording and link plumbing, but a
  typical user won't hit lockless Mac volumes and leaving an uncertain command causes no harm.

#### Doubts

None.

#### What changed

Nothing changed. Member B's narrowed proposal still widens Q4's tiny path fix across both crates and still leaves older
standalone binaries unexplained in `install.rs::unsupported_refusal`, while uninstall's own preview already tells
two-copy users whether the link belongs to the app being removed.

Option: A Confidence: confident Limits: small
