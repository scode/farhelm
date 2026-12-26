# What should dropping a file promise about the original and the copy?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `local-file-drop-gives-copy.md`, `delete-question-omits-attached-files.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

What should dropping a file promise about the original and the copy? Uploaded files intentionally live outside the
workspace and disappear with the session. Dec 24 guidance favored rare exceptions to Skip confirmations.

## As the user

A local file drop inserts a copy. An agent can edit it successfully and those edits can vanish when the session is
deleted.

## Decision

Use original paths for lasting local files. Label copies for remote, isolated and temporary files and clipboard images.
Keep explicit upload available. Offer Save for attachments even after exit. Warn on deletion or replacement once per
batch and honor Skip.

## Why

Local edits should reach the intended file. Changing the default can expose an original to edits, and skipped warnings
can still cost the only copy.

## Where the members differed

Two favored originals throughout. One preferred an explicit path action and initially wanted mandatory warnings. All
converged on offering Save and honoring Skip. The maintainer's options were expanded after debate to include Use local
originals and Local originals and Save.

## Members' answers

### A, first answer

#### As the user

My session runs on this Mac. I drag `config.yaml` from my project onto it and write "fix the port". Every other terminal
would type that file's path, so I expect my file to change. The agent says it's done, but nothing changed. I'd be
confused, then annoyed. On a remote machine I'd expect a copy.

Separately, I paste a screenshot that exists nowhere else, then press Delete or Replace. I read "no files are deleted",
and the screenshot is gone. I'd feel misled.

#### Decision

- **Session directly on this computer:** dropping or pasting a file gives the agent the original. Farhelm copies only
  what has no lasting file, such as a clipboard image.
- **Remote, sandbox or container session:** Farhelm still copies, and says "Copied to the session" when the path
  appears.
- **Delete and Replace:** if files were attached, the question says they'll be deleted too. It appears even when the
  agent has ended, unless confirmations are off. The checkout sentence promises only that files in the checkout are
  kept.

#### Why

A label on a local copy explains the surprise without removing it. The user wanted their file edited, and Farhelm
already knows when a session is on this computer. The current rule treats local and remote alike without giving a user
reason.

"No files are deleted" is untrue today when files are attached, so that wording must change. The session list doesn't
report attachments, so hosts must start sending that. The work is medium. I wouldn't override Skip session
confirmations, because attachments are common and the maintainer wants exceptions to be rare.

#### What the user would still run into

- With confirmations off, attached files go without a word. This is avoidable by keeping them in the trash for a while.
- Replace still deletes screenshots that a handoff note mentions, though it now says so. This is avoidable by passing
  them to the new session.
- Remote edits land in the copy. This is necessary, because the original is on another machine.
- An older host can't say whether files are attached, so the question says "any attached files". This is small.

#### Doubts

The agent may need permission to read an original outside its project, and macOS may ask too. I couldn't check either.
Temporary files, such as a dragged screenshot thumbnail, must still be copied.

Option: other Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

After `vim `, I drop a project file onto my local shell because I want to edit it. If I drop a document on an agent and
ask for a review, the original works just as well: the agent reads it and I get comments. If I ask for a fix, only the
original gives me what I asked for.

Yesterday's pasted screenshot may be the only one. Before deleting the session, I want to be told and be able to save
it.

#### Decision

- **Session directly on this computer:** dropping or pasting a file uses the original, for shells and agents alike.
  Clipboard images and files in temporary folders are copied. Paste via File Upload always copies, for when I want a
  separate copy.
- **Every copy:** Farhelm says "Copied to the session".
- **Saving:** a session with attached files offers "Save attached files" in its menu, also after it has ended. Delete
  and Replace offer it in their question.
- **Delete and Replace:** the question names the loss, asks even for ended sessions, and asks once per batch. The
  checkout sentence promises only to keep files in the checkout.
- **Skip session confirmations:** still honored.

#### Why

The original serves both purposes, while a copy serves only review. An agent might change a document I only wanted
reviewed, but that's true in any terminal, and I'd see the change in my own file. Edits lost in a hidden copy are harder
to notice.

One rule for shells and agents is easier to learn than two. The work is medium, because hosts must report attachments
and list them for saving.

#### What the user would still run into

- With confirmations off, the only copy of a screenshot can be deleted without a word. This is avoidable by keeping
  deleted attachments for a while, which needs storage and cleanup rules.
- Replace doesn't pass attachments on. This is avoidable by moving them across, but I'm warned and can save them.
- Moving or deleting an original breaks its path. This is necessary when using originals.
- Remote edits stay in the copy. This is necessary, because the original is on another machine.
- Older hosts can't report or list attachments until updated. This is small.

#### Doubts

Existing users may rely on local copies, so the release notes must announce the change. The maintainer could reasonably
prefer B's separate action for originals.

#### What changed

B and C convinced me that showing the attachments folder isn't enough, so I added a way to save the files.

B's best argument is that the gesture doesn't reveal what the user meant. That favors the original, which works for both
meanings. A separate action for originals would help only people who already know about the problem.

I agree with B that losing the only screenshot isn't small, so I still call that limit avoidable. But asking despite
Skip would interrupt routine work, which the maintainer warned against.

Option: other Confidence: unsure Limits: avoidable

### B, first answer

#### As the user

I drop a project file into a local shell after typing `vim `, make my edits and save. I expect to have changed the
project file. Finding it unchanged is confusing. Discovering that I deleted my edits when I cleared the finished session
is much worse.

I also paste screenshots straight from the clipboard. When I replace an agent to start a fresh conversation in the same
folder, I want a chance to save those screenshots first.

#### Decision

Keep making session copies everywhere. Say when inserting one that edits affect the copy, and let me find and save
attachments later, even after the session ends.

Delete and Replace should explicitly warn about permanently losing attachments, even with confirmations skipped. Qualify
the promise about keeping checkout files.

#### Why

Making the same gesture expose the original to edits only on a local machine would be a surprising change.

A warning is useful only if I can act on it. Today, finding a download link can depend on a path still being visible in
terminal output. Give the warning a way to reach the attachments.

Ask once per batch, covering only sessions being deleted or replaced. Restart keeps attachments. The distinction matters
particularly when Farhelm chooses which marked sessions to replace.

#### What the user would still run into

People who routinely attach reference files and skip confirmations would get an extra question. Honoring the setting
would remove that interruption but leave the only copy of some work exposed to accidental deletion.

#### Doubts

I don't know how often attachment-heavy users would encounter that exception. The maintainer's December guidance makes
me hesitant to assume it would be infrequent.

Option: other Confidence: unsure Limits: avoidable

### B, final answer

#### As the user

After typing `vim ` in a local shell, I expect dropping a file to open the original. When I give an agent a document to
review, I may deliberately want it working on a copy. I want to know which I'm doing before the agent gets the file.

A clipboard screenshot may be my only copy. If I come back tomorrow to replace the session, I want to find and save it
without searching yesterday's terminal output.

#### Decision

Keep copies as the default. Offer an explicit **Insert Original Path** action for lasting files on this computer. Always
copy transient files and clipboard images, and label session copies when inserted.

Provide a session attachment list with a Save action, available after the agent exits. Warn before Delete and Replace
destroy attachments, including ended sessions and batches. Qualify the checkout promise. Honor Skip session
confirmations and explain attachment loss beside that setting.

#### Why

Farhelm cannot reliably infer intent from the program receiving a drop. Changing the default also changes which files
existing users invite agents to edit.

A folder path alone is insufficient for someone using a remote host. Saving should work inside Farhelm.

#### What the user would still run into

With confirmations skipped, someone could permanently lose their only screenshot. Preventing that requires overriding
the setting or retaining recoverable copies after deletion.

Local shell users need an explicit gesture to insert an original path. Making that the default would impose the opposite
surprise on people sharing copies.

#### Doubts

I remain concerned about attachment loss with confirmations skipped.

#### What changed

A and C persuaded me that routine attachments could make an exception to Skip too intrusive. I disagree that losing user
work consequently counts as a small limitation. Their local-shell example justifies an original-path action, but doesn't
establish everyone's intent.

Option: other Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

I'm in a session on my own computer and drag a project file from Finder after `vim ` or "fix the port in this file".
Like any terminal, I expect the real path—not a hidden copy whose edits vanish when I delete the session. Separately, I
paste clipboard screenshots that exist nowhere else. When I press Replace, or Delete an ended session (even reading "no
files are deleted" for a managed checkout), those screenshots vanish permanently without warning.

#### Decision

For sessions running directly on this computer, dropping or pasting a local file inserts its original path instead of
copying it (and dropping a folder into a local terminal inserts its path). Remote hosts, containers, sandboxes,
clipboard images, and Paste via File Upload still upload a session copy, clearly labeled as a session copy on insertion.
When a session has uploaded attachments, Delete and Replace name their permanent loss, the checkout line says "no files
in it are deleted", and deleting an ended session asks while confirmations are on.

#### Why

Merely labeling copies (Options A and B) leaves local drag-and-drop broken for shells and agents. Copying local files
was a browser-UI leftover; `HostView::is_local()` already distinguishes this computer from containers and remote hosts,
and `shell_safe_path` quotes local paths safely (narrowing `R-6KW0W` while keeping `R-3N6VC`). For attachments, Option B
adds noise to every session and still deletes ended sessions unasked from the row menu and bulk bar. An additive
attachment-presence flag on `SessionInfo` lets Delete, Replace, bulk Delete, and agent cards warn truthfully only when
files exist, while "Skip session confirmations" stays unprompted per Dec 24 guidance.

#### What the user would still run into

- Replace still deletes attachments after warning instead of carrying them over (avoidable, complicates per-session
  cleanup ownership; small once warned).
- With confirmations skipped, attachments are still removed unasked (avoidable, would annoy routine users; small).
- Local drops use originals while container and remote drops copy, and deleting a dropped local file yourself breaks its
  path (necessary; copy labels make the difference clear).
- Older hosts won't report attachment presence until updated (avoidable by updating; small).

#### Doubts

The maintainer may prefer Option A if they deliberately want uniform isolated copies on every drop, even locally.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

In a session on my own computer, I drag `config.yaml` after `vim ` or into an agent prompt to fix it. Like any local
terminal or editor, I expect the real file—not a hidden copy whose edits vanish when I delete the session. If I instead
want a disposable copy, I'd expect an explicit upload action. Separately, I paste clipboard screenshots that exist
nowhere else. Before Delete or Replace destroys them, I want to know and have a way to save them—even on a remote host
or after scrollback has moved on.

#### Decision

- **Local sessions (directly on this computer):** dropping or pasting a lasting local file inserts its original path
  (and dropping a folder into a local terminal inserts its path). Files from system temporary folders, clipboard images,
  and Paste via File Upload still upload a session copy—so anyone who wants an isolated local copy can use Paste via
  File Upload.
- **Remote, container, and sandbox sessions:** keep uploading a session copy. Every copy says "Copied to the session" on
  insertion.
- **Delete, Replace, and retrieval:** when a session has uploaded attachments, Delete and Replace name their permanent
  loss (including on ended sessions, and once per batch for sessions being deleted or replaced, not restarted), qualify
  the checkout line to "no files in it are deleted", and offer a way to save or download those files (and reveal the
  folder locally), also accessible after reopening an ended session.
- **Skip session confirmations:** still honored, with its help text noting that it skips attachment warnings.

#### Why

Keeping copies as the local default (B) leaves ordinary `vim <drop>` and local-agent drops broken until users discover a
hidden modifier; local copying was a browser-UI leftover (`R-6KW0W`), and `attachments/` sits outside the workspace
anyway so original project files need no extra agent permissions. Using Paste via File Upload (`R-E2PP7`) gives an
explicit copy path for review-only workflows without new gestures. Merely printing the remote folder path (A) still
leaves users on SSH, container, or sandbox hosts unable to rescue screenshots easily; listing
`attachments/<session-id>/` and reusing `download_file` makes the warning actionable everywhere. Honoring "Skip session
confirmations" matches Dec 24 guidance against interrupting routine screenshot use.

#### What the user would still run into

- With confirmations skipped, unique pasted screenshots can still be deleted unasked (avoidable by overriding the
  setting or trashing attachments temporarily; not small because unique user-supplied files can be lost).
- Replace still deletes attachments after warning rather than carrying them over (avoidable, complicates per-session
  cleanup paths; small once you can save them first).
- Local drops use originals while remote, container, sandbox, and temp-folder drops copy, and deleting a local file
  yourself breaks its path (necessary; copy labels clarify which happened).
- Older hosts won't report attachment presence until updated (existing questions can say "any attached files"; small).

#### Doubts

The maintainer may prefer keeping uniform copies by default (B) or overriding Skip confirmations (or trashing
attachments briefly) so unique screenshots cannot vanish unasked.

#### What changed

Kept `other`, adopting A's point that Paste via File Upload covers anyone who wants an explicit local copy and keeping
actionable download/save retrieval over A's folder-path-only approach so remote/sandbox users aren't stranded. Shifted
to `unsure` and `Limits: avoidable` after weighing B's objection against the council rule that losing unique
user-supplied files is never small: honoring Skip confirmations is the better fit with Dec 24 guidance, yet a sensible
maintainer could easily prefer prompting or trashing deleted attachments instead.

Option: other Confidence: unsure Limits: avoidable

## Maintainer review

> This is a completely inconsistent user experience and will easily lead to people accidentally modifying files they
> didn't mean to modify.

The maintainer chose to keep temporary copies and document why prompt inputs are transient. Leave out original paths by
default, new labels, special deletion warnings and Save.
