# A slow upload shows no progress, cannot be cancelled, and holds up every later paste

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a slow connection the user drops a 300 MB recording on a remote session, perhaps instead of the screenshot next to
it. The corner of the terminal says "Attaching recording.mov…" for many minutes. It shows no amount, no percentage and
no button, and looks the same whether the upload moves or hangs. The user pastes the right screenshot. The line becomes
"Attaching 2 files…" and the screenshot waits until the large file is done.

The only ways out are to leave the session, close the tab or quit. Nothing says so, and each of them throws away the
waiting screenshot too. When the wrong file does finish, its path is typed into the prompt.

## Details

In `crates/gui/farhelm-gui/src/terminal/attachments.rs`, `next` (`:950`) returns while an upload runs. `busy` (`:1144`)
says the running file's name, or only a count once others wait. `strip` (`:317`) has no listener on purpose, so a
control needs an element of its own. An upload is dropped before its end only by `hand_over` (`:1073`), when the view
goes away. Dictated prompts share the queue and wait as well.

The layers below already support a cancel: dropping the client's transfer aborts the upload on the helm and the host
(`UploadGuard` in `crates/farhelm-helm/src/client.rs`, `AbortUpload`). The amount sent is known too: the client counts
what it reads from the file, and the host acknowledges every chunk. A transfer that stalls fails after about 60 seconds,
so only a slow one that keeps moving is unlimited.

The queue also hides failures. `attach` (`:846`) clears earlier failure lines on the next paste, even while the batch
they belong to is still uploading.

Fix: a Cancel for the running upload that lets the queue go on, and the amount sent out of the total once an upload has
lasted a second or two. Letting a small upload pass a large one would remove the waiting. To verify, hold one upload's
answer, paste an image, and read the strip.

Confidence: confirmed from source. Suggested bucket: `high`: a mistaken drop on a slow link blocks attaching with no
stated way out. Five reviewers suggested `other`, because typical attachments are small and finish quickly.

Possible cover: R-254X4 and R-80P3Q (`CONTRACT/attachments.md`) say that giant uploads are not an expected use. They do
not accept missing progress or a missing Cancel, and a wrong file or a slow link is ordinary. R-FSQB0 promises only that
typing is not blocked. `plans/queue/files-arrive-whole.md` does not touch this.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.

The chat view of a directly integrated agent draws the same text strip above its editor, so the amount and the control
must show there too. The control should also drop a file that is still waiting its turn, not only the one under way. In
a chat, a finished attachment already has a remove control; only an upload under way has none.
