# Opening a file from a session on the same computer opens a copy in Downloads

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on the user's own Mac writes `docs/plan.md` and asks for comments. The preview shows the file's real folder and
says "⌘-click to open". The user opens it, edits it, saves, and tells the agent to read it again. The agent sees none of
the changes, because the editor has a copy in Downloads.

The only sign was a line saying where the file was saved, which fades after five seconds behind the editor. Each later
click opens a newer copy, "plan (1).md", then "plan (2).md", and Downloads fills with old versions.

## Details

`download_file` (`crates/farhelm-helm/src/downloads.rs:159`) always streams the file through `save_download` (`:376`)
and gives the saved path to the system's opener. Neither it nor the window's click code
(`crates/gui/farhelm-gui/src/terminal/files/download.rs:110`) treats a session on this computer differently. The
preview's hint (`crates/gui/farhelm-gui/src/terminal/files.rs:500`) says "open" beside the original's folder. The types
opened by default include `md`, `txt` and `json` (`crates/farhelm-proto/src/open_extensions.rs`), which people edit.
Chats use the same code.

The guide says "Save the file and open it", without mentioning sessions on the same computer.

Fix: for a session directly on this computer, open the original, or offer to show it in Finder. Keep the check on the
resolved file type. A container on this computer still needs the copy. At the least, say "open a copy" in the preview,
which would also be accurate for remote files. To verify, open a Markdown file from a local session, edit it, and
compare it with the project's file.

Confidence: confirmed from source. Suggested bucket: `high`: local sessions and Markdown files are ordinary use, and the
user's edits seem to be ignored. It is not `highest`, because the edits still exist in Downloads.

Possible cover: R-0XTTT (`CONTRACT/file-links.md`) says that files can be downloaded from any host, "including the local
host", and R-EDXZZ and R-TYWK4 say that the completed save is what opens. None gives a reason for local sessions or
accepts edits going to a copy. `TRIAGE_OUTCOMES_ARCHIVE.md` records the same confusion in the other direction (dropping
a local file gives a copy).

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
