# On a Mac, only files already saved on disk can be dropped on a session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user drags a photo from Photos, a PDF from a mail message or a picture from a web page onto a session. The item
slides back and nothing is said. The user guide says that dropping files or images works, so the user cannot tell
whether the session, the file or Farhelm is at fault. Saving the item to disk first and dragging that works, and so does
copying a picture and pasting it.

## Details

The window registers one drag type, `NSFilenamesPboardType` (`vendor/gpui_platform_macos/src/window.rs:1138`), and
decodes only that one (`:4138-4163`). Image data, plain text and files that the source program hands over only at the
drop (file promises) use other types. No support for file promises was found in the vendored Mac platform code.

The terminal's `dropped` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1698`) takes only external paths. The guide's
sentence is in `website/src/content/docs/docs/using/work-in-a-session.mdx:68`, which names only folders as unsupported.

Fix: also register for image data, file promises and text, and send them down the path that a paste uses. The vendored
code may only be changed together with its patch file (`vendor/README.md`). A smaller step is to have the guide say that
a file must be on disk first. To verify on a Mac, drag a photo out of Photos, then the same photo from Finder.

Confidence: confirmed from source that only file names are accepted. Not verified: which programs offer a drag without a
file name. That Photos, Mail and browsers do so is general platform knowledge. Linux was not traced. Suggested bucket:
`other`, as there is an easy way round.

Possible cover: R-ZT4FW (`CONTRACT/attachments.md`) says that a paste or drop is taken as files, then images, then text,
which reads as a promise that image and text drops work.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
