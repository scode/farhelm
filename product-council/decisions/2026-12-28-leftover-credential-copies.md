# Should Farhelm close three gaps where a copy of a credential outlives what the user asked for?

- Outcome: confident
- Reserved: yes, it concerns credentials
- Asked by: triage of three findings about leftover credentials
- Commit: 18aa078e2f2dc8613d75801b7d21501c6e4a89ee
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

The user stores a credential in Farhelm, such as a GitHub token or an agent's login. In three cases a copy stays where
the user wouldn't expect it. Wherever the copy is, only the user's own account there can read it.

1. While Farhelm sends a credential to a sandbox or container, it keeps a temporary file on the user's computer. If the
   user quits on a Mac in those seconds, or Farhelm crashes, the file stays. Clearing the credential later doesn't
   remove it.
2. The user exports settings with credentials and renames the destination folder during the write. The export says that
   it failed, but a hidden file with the credentials stays in the renamed folder.
3. The user sets a recipe's credential to None. Farhelm first looks for leftover copies on the sandbox or container and
   only then removes the credential. If the look runs into its time limit, Farhelm warns and doesn't remove the
   credential until it connects there again. New sessions keep getting it until then.

The choices were to close all three, to leave out the export, to handle only an ordinary Quit in the first case, or to
close none.

## As the user

I remove a token because I don't want agents to use it any more, and I expect that to work at once. If I quit during a
delivery, I'd never learn that a readable copy stayed on my computer.

## Decision

Close all three. Farhelm sends the credential without a temporary file on the user's computer. A removed credential goes
first. Then Farhelm looks for leftovers and removes the credential once more, in case an old delivery put it back
meanwhile. An export that fails because the folder moved empties its hidden file.

What the user could still run into: that empty file, or the full one if they quit or Farhelm crashes in the same moment.
Those were considered small. If a sandbox can't be reached, the credential stays there until Farhelm can connect again,
which is necessary. Handling only an ordinary Quit was turned down, because a crash would still leave the file.

## Why

These gaps are silent, or keep a withdrawn credential in use, and the maintainer chose on 2026-12-24 to close such gaps
with the smallest fix. Farhelm already has the credential in memory when it sends it, so it doesn't need the file.
Removing the credential twice also catches an old upload that arrives during the look.

## Where the members differed

All three agreed on cases 1 and 3 from the start. C first left out the export, because the folder has to be renamed at
the moment of writing and following it costs about 100 lines. A found a cheaper way: keep the file open and empty it
when the export fails. C then changed its mind, also because a slow external drive makes the moment longer.

B wants to follow the folder and delete the file there. It sees a risk that emptying the file on Quit could hit an
export that has just succeeded. That is the best argument against A's way. A and C avoid it by emptying the file only
after a failed export. Nobody showed that the look for leftovers can really be slow while a plain removal works.

## Members' answers

### A, first answer

#### As the user

I give Farhelm a token and trust it to know where the copies are. If I quit during a delivery, I'd never learn that a
readable copy stayed on my computer, and clearing the token wouldn't remove it. If I set a recipe's credential to None,
I expect new sessions to stop using it, even if some tidying is slow.

Renaming a folder in the instant an export is written is hard to picture. If it happened, I wouldn't want my credentials
in a hidden file.

#### Decision

Close all three. Delivery never leaves a copy on my computer, a removed credential goes first with the tidying after it,
and a failed export leaves no credentials behind even if I moved the folder.

#### Why

These fail silently or keep a withdrawn secret in use, and the maintainer said to close such gaps with the smallest fix.

- **Case 1:** send the bytes from memory or an unnamed file. This also covers crashes, so it beats C's clean-up on Quit.
- **Case 3:** remove the credential, look for leftovers, then remove it again, ideally in one remote command. The second
  removal catches a late upload.
- **Case 2:** there is a cheaper way than A describes. Keep the export file open and, on failure, empty it through that
  open handle, which works wherever the folder went. That is a few lines and makes B's saving small.

#### What the user would still run into

- An empty hidden file can remain after case 2. Following the folder would remove it. Few would notice.
- Quitting in the same instant as the folder rename can still leave the partial file. The quit clean-up would need the
  open handle too. Almost nobody would meet this.
- A host that can't be reached can't confirm a removal. This is necessary.

#### Doubts

Nobody has shown that the look for leftovers can be slow while a plain removal works. The new order costs little either
way.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I remove a token and expect new sessions to stop using it, even if tidying is slow. If I quit during a delivery, I'd
never learn that a readable copy stayed on my computer.

Moving a folder in the moment an export is written is hard to picture. If it happened, I'd be told only that the export
failed. I might then share a folder holding a hidden file with all my credentials.

#### Decision

Close all three. Delivery leaves no copy on my computer, a removed credential goes first with tidying after it, and a
failed export leaves no credentials behind even if the folder moved.

#### Why

- **Case 1:** send the bytes from memory. This covers crashes as well as Quit.
- **Case 3:** remove the credential, look for leftovers, then remove it again in case a late upload arrived.
- **Case 2:** use the open-file approach. If the partial file can't be found by its path, empty it through the handle
  Farhelm already has. That is a few lines, with no tracking of folders.

The maintainer said to close such gaps with the smallest fix, and this one is tiny.

#### What the user would still run into

- An empty hidden file can remain after case 2. Following the folder would remove it. Few would notice.
- Quitting or crashing during the write, with the folder also moved, can leave the partial file. For Quit, that is
  avoidable by giving the quit clean-up the same handle. Almost nobody would meet it.
- A host that can't be reached can't confirm a removal. This is necessary.

#### Doubts

The emptying must happen only after a failed export, and never touch a file that was put in place successfully.

#### What changed

Nothing in the outcome. The strongest argument against case 2 is that the window is tiny and following the folder costs
about 100 lines. I agree that isn't worth 100 lines, but it is worth a few. The new fact that the leftover can be
complete, and that slow drives widen the window, supports that.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I remove a GitHub token from a recipe because I don't want new agents using it. I'd be worried to discover they're still
getting it while Farhelm is busy looking for stray copies.

I also wouldn't expect quitting during delivery to leave a permanent copy on my Mac. If an export fails, I might
subsequently share the destination folder without realizing it contains a hidden file with my credentials.

#### Decision

Close all three. Avoid creating a named local delivery copy, clean up failed exports even when the folder moves, and
remove the credential that new sessions use before searching for leftovers.

#### Why

Delivery already streams the contents to the destination. Supplying those bytes directly avoids having to find and
delete another copy on Quit or after a crash.

The export case needs particularly unlucky timing, but a folder is something people move, back up and share. Keeping a
reference to the original directory for cleanup is a bounded precaution. A failed export should leave the previous
destination intact.

For removal, keep the protection against a late upload by removing the active file again after cleanup. The current
deadline is shared with other work, so the search needn't take a full 30 seconds to exhaust the remaining time. Continue
warning and retrying if cleanup fails.

#### What the user would still run into

An unreachable host cannot confirm removal. Agents that already received a token can retain it until it's revoked with
the provider.

A crash during an export can still leave a private partial file. Covering that would require a different export
mechanism or recovery on startup. The brief writing window and the user's deliberate choice to export credentials make
that additional machinery hard to justify.

#### Doubts

I couldn't establish how often a stalled search would leave enough time for removal. Giving removal priority still makes
sense.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I remove a token because I want agents to stop receiving it. I'd be concerned if Farhelm spent its opportunity to remove
it looking for stray copies instead.

If I export settings to an external drive, rename the folder and receive a failure message, I might subsequently share
that folder believing the export never landed. A hidden, complete copy of my credentials would be a serious surprise.

#### Decision

Close all three. Deliver credentials without a named local temporary file, remove failed exports even when their folder
moves, and remove the active credential both before and after looking for leftovers.

#### Why

Delivery already has the credential in memory. Using those bytes directly covers ordinary Quit and crashes without
adding cleanup work.

For exports, keep access to the original directory so failure and Quit can remove the temporary file wherever that
directory has moved. This also preserves the previous export if publication fails.

For withdrawal, the first removal protects new sessions promptly. The second catches an abandoned upload that finished
during cleanup. Keep warning and retrying when removal cannot be confirmed.

#### What the user would still run into

An unreachable host cannot confirm removal. Agents that already received credentials may retain them until revoked with
the provider.

A crash during export can still leave a private temporary file. Addressing that would require a different publication
mechanism or later recovery. The short writing window makes that additional machinery difficult to justify.

#### Doubts

The duration of an export on a slow destination is unmeasured.

#### What changed

A's suggestion of emptying the open file is attractive, but Quit could race with a continuing write or a successful
rename. Removing the temporary name through the original directory avoids both problems. C's timing argument also
assumes a fast destination. The possibility of leaving a complete credential bundle strengthens my preference for fixing
this.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

When I send a GitHub token or agent login to a sandbox or container, I expect it to live in Farhelm and on that
target—not linger forever in a temporary file on my computer because I pressed Quit during the seconds of delivery, or
because Farhelm crashed. And when I set a recipe's credential to None, I want new sessions on that sandbox or container
to stop getting the old credential right away, rather than keep receiving it because a cleanup scan for leftover
temporary copies timed out first. By contrast, I can't picture renaming the destination folder in the single millisecond
while Farhelm writes an exported settings file to disk.

#### Decision

Close cases 1 and 3: deliver credentials directly from memory without creating a local temporary file, and remove the
active credential on the sandbox or container before scanning for leftover temporary copies (removing it again afterward
if needed). Drop case 2 and document the renamed-folder exception.

#### Why

Case 1 happens during a multi-second upload on an ordinary Mac Quit and leaves a plaintext credential on disk
permanently even after clearing it. Streaming the bytes already in memory straight to the upload pipe or local file
eliminates the local temporary file entirely—closing both Quit and crashes with less disk I/O and no quit-path registry,
which beats Option C. Case 3 stops new sessions from receiving a removed credential immediately instead of gating
removal behind a 30-second leftover scan.

Case 2 requires renaming the folder in the millisecond after the export has finished downloading, leaving a private 0600
file in the folder the user chose for credentials—the same file a crash already leaves. Tracking parent directories by
file descriptor (`openat`/`unlinkat`) adds ~100 lines for negligible gain.

#### What the user would still run into

- Renaming the destination folder in the exact millisecond an export writes to disk leaves a hidden 0600 partial file in
  the renamed folder after reporting failure. Tracking the parent directory by descriptor (Option A) would clean it up,
  but typical users won't hit this window (avoidable, small).
- A crash or force-quit during export can leave the same partial file, and an unreachable target cannot have its
  credential removed until it reconnects (necessary).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

When I send a GitHub token or agent login to a sandbox or container, I expect it to live in Farhelm and on that
target—not linger forever in a temporary file on my computer because I quit during the seconds of delivery, or because
Farhelm crashed. When I set a recipe's credential back to None, I want new sessions there to stop getting the old
credential right away instead of keeping it because a cleanup scan timed out first. And if I export settings with
credentials to a slow external or network drive and rename the folder before the write finishes, I don't want a hidden
file holding my credentials left behind in a folder I might later back up or share.

#### Decision

Close all three. Deliver credentials to sandboxes and containers directly from memory without a local temporary file,
remove the active credential on the target before scanning for leftovers (and remove it again afterward if needed), and
clear any failed export's temporary file through its open handle if removing it by path fails.

#### Why

Streaming delivery bytes directly from memory eliminates the local temporary file altogether, covering both Mac Quit and
crashes with less disk I/O and no quit-path registry, beating Option C. Removing the active credential before the
30-second leftover scan—then removing again after—stops new sessions from using a withdrawn secret right away while
still catching late abandoned uploads.

For case 2, keeping the export file open across the rename and truncating it to zero bytes on failure when `remove_file`
fails takes only a few lines of safe code, avoids ~100 lines of directory-descriptor tracking, and ensures no
credentials remain even on a slow external or network drive.

#### What the user would still run into

- After a renamed-folder export failure, an empty hidden file remains in the renamed folder. Following the folder by
  descriptor would remove it, but it holds no credentials and few would notice (avoidable, small).
- Quitting in the same moment as a folder rename can still leave the partial file, because synchronizing quit cleanup
  with the rename to avoid truncating a just-finished export adds lock complexity for a double coincidence (avoidable,
  small).
- A crash or force-quit during export can leave the same partial file, and an unreachable target cannot have its
  credential removed until it reconnects (necessary).

#### Doubts

None.

#### What changed

Changed from Option B to Option A. Member A's idea—keeping the export file open and truncating it through that handle on
failure—removes the ~100 lines of directory-descriptor machinery that made me drop case 2, and Member B's point about
slow external or network drives and later sharing the folder showed why leaving a complete hidden credential file behind
matters when preventing it costs only a few lines.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason. In triage they chose "Close all three", with a failed export emptying the file
it can no longer find by name, as A suggested. That left out B's suggestion to follow the folder and remove the file
there.
