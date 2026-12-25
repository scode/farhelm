# A file reached through a symbolic link is saved under the link target's name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some tools keep files under long hash names and put readable links in front of them; caches of downloaded models are an
example. An agent prints the readable path `config.json` and the user clicks it. The file lands in Downloads under the
hash, with no extension, so nothing opens it and the user has to work out what it is. Cmd-click does not offer to open
it either.

Copying an image through such a link fails with "the file is not text or a supported image", although the user clicked a
`.png`. In a milder case, `latest.log` is saved under the name of whatever it points to.

## Details

`inspect` (`crates/farhelm-supervisor/src/service/downloads.rs:88`) resolves the path and replaces `info.path` with the
result (`:99-106`). The helm takes the saved file's name from that path (`basename`,
`crates/farhelm-helm/src/downloads.rs:255`) and decides from it whether the file may be opened (`:116`). The window's
copy also receives the resolved path (`crates/gui/farhelm-gui/src/terminal/files/copy.rs:201`), and `classify` (`:146`)
picks the image type by its extension.

Fix: keep showing the resolved location, but use the printed name for the saved file, and the printed extension for an
image when the resolved name has none, still checked against the image's signature. The check that decides whether a
file may be opened should keep using the resolved type, because otherwise a link could disguise a program as a document.

To verify, link `preview.png` to a PNG named by a hash, then download it and copy it.

Confidence: confirmed from source. That particular tools lay out their files this way is general knowledge and was not
checked. Suggested bucket: `other`; the contents are right and the preview shows the target's name first.

Possible cover: R-F53V8 (`CONTRACT/file-links.md`) has the preview show the resolved path, and R-M10FN says that files
are saved under a unique name. Neither says which name is used for a link.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
