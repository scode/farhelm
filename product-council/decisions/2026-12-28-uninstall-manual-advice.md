# When uninstall tells you to delete files by hand, should Farhelm check or qualify what it names?

- Outcome: confident
- Reserved: yes, following printed manual-removal advice can delete user-owned files
- Asked by: triage of linux-manual-neighbor-removal.md, dedicated-hook-receipt-check.md,
  trailing-manual-uninstall-says-delete-preview.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When Farhelm cannot remove everything itself during uninstall, it prints paths for you to delete by hand. In three
situations that advice names something without checking whether it really belongs to Farhelm:

1. On Linux, when you uninstall from a shared command folder whose install record is missing or out of sync, Farhelm
   refuses automatic deletion and lists whichever neighboring install files exist beside the program—its install record,
   install lock, and previous backup copy—without warning you to make sure they belong to this Farhelm install or that
   no install is running.
2. On a Mac whose Applications folder sits on a volume without file locks, uninstall refuses after you confirm and tells
   you to reboot and then delete the app path shown in the earlier preview, without reminding you to check that the
   folder at that path is still the intended Farhelm app (even though the next sentence adds that check for the Terminal
   command link).
3. Locally or on a remote host, if a plain file or symlink—not a folder—sits where Farhelm puts its Antigravity hook
   plugin, uninstall still tells you that Farhelm set up hooks there and to delete that folder, even though Farhelm's
   own hook setup refuses to touch a plain file or symlink at that location.

Farhelm deletes nothing automatically in these cases, but following the printed instructions without checking could
delete a user's own backup, an active install lock, a different folder moved into the old Mac app path, or a user's own
file or symlink.

The choices were to fix all three; to fix only the Mac wording and the Antigravity folder check while leaving the Linux
advice unchanged; or to leave all three unchanged.

## As the user

Farhelm just told me it cannot uninstall safely, so I read its manual instructions closely and assume it recognized
every path it listed as its own. If I delete a backup I put beside the program, another folder that replaced the old Mac
app, or a file of my own where the Antigravity plugin would live, it is gone for good. I expect Farhelm to tell me when
I need to verify ownership myself and never to claim a file of mine is a folder it created.

## Decision

Fix all three. Qualify the Linux refusal so it tells you to delete the neighboring install files only if they belong to
this Farhelm install and no install is running (identifying the backup copy so you can recognize it). Qualify the Mac
lock refusal so it tells you to verify after rebooting that the path is still the intended Farhelm app. Check that the
Antigravity hook location is actually a real folder before printing the hook-removal note, locally and remotely.

What the user would still run into:

- You still have to check by hand that the named Linux leftovers and the Mac app path belong to Farhelm before deleting
  them. This is necessary: without a valid install record or working volume locks, Farhelm cannot verify ownership, and
  it cannot see what occupies the Mac app path after a reboot.
- If you created your own real folder at the Antigravity hook plugin location, uninstall still prints the hook-removal
  note. This is avoidable by inspecting the folder's contents or softening the wording, and was considered small because
  few users create an unrelated folder at that exact plugin path.

Fixing only the Mac wording and the Antigravity check while leaving Linux alone was turned down. Dropping the Linux
wording change saves almost nothing while keeping risky deletion advice.

## Why

People follow refusal and recovery instructions closely, and the maintainer's earlier rulings (2026-12-24 and
2026-12-26) require messages to tell the truth and avoid steering users into losing files.

All three gaps are confirmed in the code and cheap to close (~80 to 120 lines total with tests):

- In `ownership.rs`, `remove_by_hand` lists `.farhelm-installation`, `.farhelm-install.lock`, and `.farhelm.old` on
  existence alone, unlike the lock refusal in `locks.rs` which already warns not to delete while an install is running.
- In `locks.rs`, `unsupported_refusal` runs before `uninstall.rs` rechecks `app.root`, yet tells the user to delete that
  preview path unconditionally while qualifying `~/.local/bin/farhelm` in the next sentence.
- In `antigravity.rs`, hook setup refuses non-directories at `~/.gemini/config/plugins/farhelm`, whereas
  `persistent_hooks.rs` and remote uninstall check existence only before printing `kept_hooks_note`.

## Where the members differed

All three chose fixing all three in the first round, so there was no debate. A also suggested explaining in the Linux
message that `.farhelm.old` is the previous copy of the program and keeping the install/uninstall docs aligned; C noted
the remaining edge case of a user-created real folder at the Antigravity plugin path. The best argument against is that
each scenario is rare and Farhelm itself deletes nothing automatically.

## Members' answers

### A, first answer

#### As the user

I'm removing Farhelm, it refuses, and it hands me a list of things to delete. I assume it knows they're its own, so I
paste the paths into `rm`. If one is a backup I made, or a folder I put where the app used to be, it's gone for good.
I'd want each item to say what it is and when to leave it alone.

#### Decision

Fix all three. The Linux and Mac instructions say to delete each leftover only if it belongs to this Farhelm, and on
Linux only when no install is running. Uninstall stops claiming that a plain file or link at the Antigravity location is
a hook folder Farhelm set up.

#### Why

You already chose the smallest correction for messages that mislead, and safer advice wherever following it could lose
work. Each case is unlikely, but the fix is mostly wording, and the reader has been told to delete.

I confirmed all three in the code:

- **Linux:** the list includes whatever carries those names, even when no install record exists. Another Linux message
  already says to wait for a running install, so this one is inconsistent.
- **Mac:** the message uses the path from the preview, and the user acts on it only after a reboot. The next sentence
  already has an "only if it belongs" condition for the Terminal command.
- **Antigravity:** Farhelm's setup refuses a file or link there, so it can't be Farhelm's folder.

The Linux text should say `.farhelm.old` is the previous copy of the program, so people can recognize it. The install
and uninstall document should match.

#### What the user would still run into

They must check the leftovers themselves. This is necessary: no record proves who made them, and Farhelm can't see what
is at the Mac path after a reboot.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I’ve tried to uninstall Farhelm, and it says it can’t do that safely. I’m particularly likely to follow its instructions
closely now. If it lists a backup I saved beside the executable, I’ll assume it recognized the backup as something its
installer created. I’d want it to tell me when I need to check that myself.

#### Decision

Correct all three instructions. On Linux, require checking ownership and that no installation is running. On Mac, remind
me to verify the app after rebooting. Only recommend deleting the Antigravity plugin folder when there really is a
folder there, locally and remotely.

#### Why

These are instructions to perform a destructive operation. The distinction between finding a familiar name and
recognizing something safe to delete matters just as much when Farhelm hands the operation to me.

The Linux advice currently lists neighboring files based on existence alone. The Mac refusal happens before the
installation is rechecked. Antigravity setup already excludes files and symbolic links, so uninstall can use the same
distinction.

These are inexpensive corrections consistent with the maintainer’s earlier decisions about misleading refusal advice.

#### What the user would still run into

Manual removal still requires judgment. Farhelm cannot establish who put an ambiguous backup there from its name, or
know what will occupy the Mac app’s path when I eventually delete it. If uncertain, I should leave the item alone.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

When Farhelm refuses to uninstall automatically and tells me what to delete by hand, I trust its instructions and follow
them. On Linux, if my install record is missing or out of sync in a shared bin folder, Farhelm lists several files to
delete without warning me to make sure no install is running or that they belong to this install. On a Mac whose
Applications volume does not support file locks, Farhelm tells me to reboot and delete the app path it showed earlier
without reminding me to verify that the folder is still Farhelm. And if I have a plain file or symlink where Farhelm
would put its Antigravity hook plugin, uninstall falsely tells me Farhelm set up hooks there and to delete that folder.

#### Decision

Fix all three: qualify the Linux and Mac manual-removal instructions so Farhelm tells you to verify ownership (and on
Linux, that no install is running) before deleting, and check that the Antigravity hook path is actually a real folder
before printing the hook-removal note.

#### Why

Users follow error and refusal advice closely, and past rulings require messages to tell the truth and avoid steering
people into deleting the wrong files. In `ownership.rs`, `remove_by_hand` prints unqualified deletion advice for
`.farhelm-installation`, `.farhelm-install.lock`, and `.farhelm.old`. In `locks.rs`, `unsupported_refusal` fires before
the post-confirmation recheck yet instructs deleting the preview app path unconditionally while qualifying
`~/.local/bin/farhelm` in the next sentence. And `antigravity.rs` refuses non-directories while `persistent_hooks.rs`
and remote uninstall check only existence, making `kept_hooks_note` false for files or symlinks. Fixing all three is
~80–120 lines with tests; dropping the Linux wording (Option B) saves almost nothing while keeping risky advice.

#### What the user would still run into

- You still have to verify by hand that the named Linux files or Mac app path belong to Farhelm before deleting them.
  This is necessary because Farhelm cannot verify ownership without a valid install record or working volume locks.
- If you created your own real folder at `~/.gemini/config/plugins/farhelm`, uninstall would still print the Antigravity
  hook note. This is avoidable by inspecting its contents or softening the wording, but small since few users create an
  unrelated folder at that exact plugin path.

#### Doubts

None.

Option: A Confidence: confident Limits: small
