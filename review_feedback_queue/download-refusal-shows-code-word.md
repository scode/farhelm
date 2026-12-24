# A refused file download shows an internal code word such as 'NotRegular'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a linked file is deleted, becomes unreadable, is replaced by a folder or grows past 100 MB after the hover check,
clicking it shows a failure that ends in a run-together internal word such as NotFound or TooLarge. It does not say what
happened or what the limit is.

## Details

Bucket: `other`. Unclear wording of a refusal that is itself correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-connection-2/l1`. Source and contract analysis only, unless the text says
otherwise.

start() formats DownloadFileStatus with {:?} into the InvalidRequest reply (downloads.rs:220-228). The helm's
begin_download passes the supervisor error through (crates/farhelm-helm/src/client/downloads.rs:91-102), http_error
returns it as the body verbatim ('The UI shows this body verbatim', crates/farhelm-helm/src/lib.rs:1885-1900), and the
terminal status line prints 'Download failed: ' plus it (crates/gui/farhelm-gui/src/terminal/files/download.rs:171-175).
Nothing downstream rewrites it (grep for 'not downloadable' finds only this line). Growth during the transfer, by
contrast, gives a readable 'too large to download (100 MB limit)' (downloads.rs:275-278).

Route: hover a path for a build output or log, let the file be removed or grow, click. R-0GZCQ wants a concrete,
actionable error.

How to verify: unit test start() on a removed path and read the Error message.

Fix: map each status to a sentence in an exhaustive match, reusing the 100 MB wording.

Confidence: confirmed by source, not observed running.

Possible cover: none known.
