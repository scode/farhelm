# Reusing a checkout name says that the directory exists when only an old session holds the name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user frees disk space by deleting a checkout's folder in a terminal and leaves the ended session in the list. Later
they pick the same repository and type the same name. The launcher says "a directory with that checkout name already
exists; choose another title". They look on the host and find no such directory. The old session in the list is what
holds the name, and deleting it would free the name, but nothing says so. The same happens after a launch that failed
before its folder was made.

## Details

`github_checkout_preview` (crates/farhelm-supervisor/src/service/core.rs:6127) counts a name as taken if it is on disk
or if a checkout record claims it (`registry_claimed_basenames`, line 2830). Both cases lead to the same words at lines
6191-6203. A record is retired when its last session is deleted, not when the folder disappears. The documentation of
`registry_claimed_basenames` describes this situation, so holding the name is deliberate. Only the statement is wrong.
The create repeats the check with a similar sentence.

Automatic names skip to the next number, so only a name that the user typed meets this.

A fix keeps the refusal and tells the two causes apart. If only a record holds the name, it says: "The session 'fix
login' still uses this checkout name. Delete that session to free the name, or choose another one." The launcher
recognizes a taken name by its text (`OCCUPIED`, crates/gui/farhelm-gui/src/launcher/view/checkout.rs:91) and needs to
know the new one. The general wording of this message is in `checkout-refusals-omit-path-and-setting.md`. The failed
launch that holds a name without a folder is in `unwritable-checkout-folder-previewed-as-ready.md`.

R-GMNHA says that existing files, directories and symlinks occupy a checkout name and does not mention records. R-NCW8M
says that changing checkout paths behind Farhelm's back is unsupported and not detected. Its examples are snapshot
restores, kernel-level overrides and unusual filesystems. It could be read to include a deleted folder, but it does not
explain a false message, and the failed launch does not involve such a change at all.

Confidence: confirmed from source; not run. Suggested bucket: other, because another name works at once.

This entry came from the whole-product user-experience review.
