# A file download shows only "Downloading…", with no name, size, progress or Cancel

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a slow connection the user clicks a 90 MB file printed by an agent on a remote host. The top of the terminal says
"Downloading…" for minutes and nothing else. They cannot see which file it is, how large it is, how much has arrived or
whether it is still moving. If they clicked the wrong file, there is nothing to stop it with. With several downloads
running there is still only the one word.

## Details

`FileLinks::download` (`crates/gui/farhelm-gui/src/terminal/files/download.rs:110-140`) shows the fixed sentence and
never uses the path it was given. A contents copy shows "Copying…" the same way (`files/copy.rs:201`). `status_line`
(`:247-254`) takes no pointer, so it has no control. A refused click on another link clears the line although the
download goes on (`clear_status`, `:205`).

The helm's native save sends one answer after the last byte (`crates/farhelm-helm/src/downloads.rs:159-225`, `:376`), so
the window has no progress to draw. The size is known before the click, because the preview shows it.

There is also no limit on a read that hangs while the connection stays up: the supervisor's `stream`
(`crates/farhelm-supervisor/src/service/downloads.rs`) awaits the file read without a deadline, for example on a stalled
network mount. "Downloading…" then stays for good. A dead SSH connection does end the transfer.

Today, leaving the session cancels a download as a side effect. `plans/queue/files-arrive-whole.md`, PR 10, makes
downloads finish after a switch, and lists "progress in the notices, a cancel button" as not built. Once it lands, only
Quit or a connection reset stops a download the user did not want.

Fix, cheapest first: name the file and its size in the line; add Cancel, which can drop the task as closing a terminal
does today, because the helm already removes the partial file; then report the bytes received, which needs a streamed
answer from the helm. To verify, hold a download's answer and read the line.

Confidence: confirmed from source. Suggested bucket: `other`: it needs a large file and a slow link, and the file does
arrive. Two reviewers suggested `high`.

Possible cover: R-9XT34 and R-GJ3JZ specify the single status line and accept no missing name, progress or Cancel. The
failure line that names no file (`download-failure-names-no-file.md`) and the result that fades
(`download-result-fades-unseen.md`) are separate.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
