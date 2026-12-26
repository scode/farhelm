# A question whose answer is still running looks frozen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user confirms Delete sandbox. The buttons turn grey and nothing else changes. Nothing says that the deletion is
running. Escape, Cancel and a click outside are ignored without a reason, and the rest of the app is behind the dialog.
This can last 20 seconds, and the user may think that Farhelm hangs.

## Details

While an answer's request is out, `Prompt::render` only marks every button busy
(`crates/gui/farhelm-gui/src/prompt.rs:1069-1130`). No label changes and no line is drawn. Every dismissal is held
during that time. The wait for a deletion can last `HOST_REPLY_BOUND`, 20 seconds
(`crates/farhelm-helm/src/sessions.rs:3961`), although the helm already lists the host as being deleted behind the
dialog.

The same shared question is used for importing a configuration and for other answers that wait for a reply, so one fix
in it serves them all.

Fix: let an answer carry a label for while it runs, such as "Deleting sandbox…", or draw one status line with a spinner.
For a deletion, close the question as soon as the host is listed as being deleted. The plan `host-commands-do-not-wait`
closes the question when the 20 seconds are over. It does not change what shows until then.

Bucket: `other`. The wait is bounded and nothing is lost.

Confidence: confirmed from source for what is drawn. How long these waits usually are was not measured. Main has changed
other parts of `prompt.rs` since then, not this one, as of `f3cacd97a`.

Possible cover: R-GYPW2 and R-YC8V2 specify that the question stays and its answers freeze. Neither accepts that the
wait goes unexplained. `slow-machine-deletion-reported-as-refused.md` is about the words after 20 seconds.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
