# Dropping a project file on a session on the same computer gives the agent a copy to edit

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The session runs on the user's own Mac. They drag `config.yaml` from their project onto it and write "fix the port in
this file". An ordinary terminal would type the path of that file. Farhelm copies the file into a private folder and
types the path of the copy. The agent edits the copy and reports success. The project's file is unchanged and version
control shows nothing.

The only clue is a long unfamiliar path in the prompt. When the session is deleted, the copy and the agent's edits in it
are deleted too.

## Details

`dropped` and the paste route (`crates/gui/farhelm-gui/src/terminal/attached.rs:1698`, `:1707`) offer every file to
`Attachments::attach` (`crates/gui/farhelm-gui/src/terminal/attachments.rs:842`), and `next` (`:950`) always uploads.
Neither asks whether the session's host is this computer. The typed path is the one the host stored under
`attachments/<session id>/` (`crates/farhelm-supervisor/src/attachments.rs`, `session_dir`). The strip says "Attaching
config.yaml…", which does not mention a copy. Deleting the session removes the folder (R-A24HN).

The guide (`website/src/content/docs/docs/using/work-in-a-session.mdx:68`) says that the file is uploaded to a private
folder, but not that edits go to the copy. In the same local session a dropped folder is refused, although its own path
would work as it is.

No agent is needed for the loss. In a shell of a local session the user types `vim ` and drops the project file, so the
editor opens the copy. What they write and save exists only in the attachments folder, and deleting the session removes
it. The Delete question speaks of the program and the session and never mentions attached files
(`crates/gui/farhelm-gui/src/session_list/delete.rs:97-134`).

Fix: for a session directly on this computer, type the original path of a dropped or pasted file, and of a folder, and
upload only images and text that have no file. A container on this computer still needs the upload. A smaller step is to
say "Copied to the session" when the path is inserted.

To verify, drop a file after `vim ` in a local shell, save a change, and compare the original with the copy; then do the
same by asking an agent for the change.

Confidence: confirmed from source for the path that is typed; likely for the agent's edit, which was not observed.
Suggested bucket: `highest`, uncertain. By the shell route the user's own edits exist only in the copy, and Delete
removes them without having said so. It is uncertain whether triage counts that as losing the user's work, because the
typed path is visible, the guide says that attachments go with the session, and the original is never harmed. If it does
not, this is `high`, for wrong work out of an ordinary gesture.

Possible cover: R-6KW0W (`CONTRACT/attachments.md`) takes over pastes and drops "for remote and local sessions alike",
and its detail gives no reason for local files. R-3N6VC explains why uploads stay out of the workspace, which does not
require copying a file that is already there. `opening-local-file-opens-copy.md` is the same confusion in the other
direction.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
