# Links, files and text in a terminal can be used only with a mouse

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on a remote host prints "Wrote /home/me/out/report.pdf" or the address of a pull request. With a mouse the user
points at it and clicks. From the keyboard no key moves to it, opens it or downloads it, and none selects a piece of
text. On a Mac they can select and copy the whole history at once. On Linux not even that. When Farhelm does not
recognise a path, such as one with a space in it, pointing does nothing either, and there is no command that takes a
path, so everyone has to leave Farhelm to fetch the file.

## Details

Suggested bucket: `other`. A capability is missing, and there are ways around it outside Farhelm. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

Links and files in a terminal react to the pointer's hover and press only (`terminal/attached.rs:4203`,
`terminal/files.rs`). The table of keys that the terminal keeps for the app has paging, select all and copy on a Mac,
and pasting (`actions.rs:1298-1500`). It has nothing for links, files or a partial selection. The app's list of commands
(`actions.rs:346-470`) has none that downloads, opens or copies a file or link, and a terminal has no context menu.

Possible cover: none accepts it. R-0X2W3 allows a pointer-only control only where its owner offers the action by
keyboard, which is not so here. R-W4PPP is about scrolling and only notes that the file hover is for the pointer.

Which paths Farhelm recognises is a separate question. This item is the missing fallback that turns each unrecognised
path into a dead end.

Verify by reading the key table and the list of commands. Fix: a command that marks the links and files on screen with
letters to open, download or copy them, and a command that takes a typed path in the current session's folder and
downloads or opens it.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
