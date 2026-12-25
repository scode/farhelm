# Typing a checkout's name and pressing Enter is refused until the folder preview catches up

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens New, picks a repository, types a name for the checkout and presses Enter, as one does after the last
field. Farhelm answers "Not launched. Wait for the checkout folder path to load before launching". Nothing is wrong and
nothing needs correcting. A moment later the same key works. On a remote host the wait is long enough for ordinary
typing to run into it, and it is much longer while another host is slow to answer.

## Details

Enter in the Name field goes to `press` (`crates/gui/farhelm-gui/src/launcher/view.rs:950-973`). The preview's key
contains the name (`preview_key`, `launcher/view/checkout.rs:367-389`), so every letter makes the current preview stale.
Only one preview is out at a time (module docs, lines 20-24), so the last name can wait for two round trips to the host.
Until then `checkout_refusal` returns `WAIT_FOR_PREVIEW` (`launcher/request.rs:516`). Previews also share an ordered
queue with other requests, each of which may take up to 20 seconds (`crates/farhelm-helm/src/sessions.rs:3961`).

`submit_or_wait_for_preview` (`launcher/view/checkout.rs:417-455`) already holds a launch until the preview arrives and
drops it if anything else changes. It serves quick launches, the wake of a suspended host and the answer to the YOLO
question (`launcher/view.rs:434` and `3539`, `launcher/view/yolo_question.rs:316` and `550`). An ordinary press does not
use it.

To verify, set a name in `checkout_tests.rs`, press Enter before answering the preview and read the refusal. A fix holds
the ordinary press in the same way. The rule that Launch uses only a folder the user has seen has to be settled first:
one answer is to show the path and launch when it is the typed name in the expected folder, and to stop with an
explanation otherwise.

Confidence: confirmed from source. How often the wait is noticed was not measured. Suggested bucket: `other`, because a
second press works.

Possible cover: R-2FHV4 (`CONTRACT/checkouts.md`) says the composer shows the exact path before Launch is available,
which explains the wait but not why the press is thrown away. R-3AJV4 forbids launching by itself into another folder
after a lost race. The plan `launch-answers-tell-the-truth` changes failed previews and guarded launches, not this
press. `failed-checkout-preview-says-wait.md` is about a preview that failed.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
