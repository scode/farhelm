# Trash says deleted sessions' checkouts move there, but those in sandboxes are erased

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user hovers over the empty Trash button and reads: "When you delete the last session using a managed checkout, its
folder moves here instead of being deleted." They later delete a session that runs in a sandbox or container, expecting
to fetch its unpushed work from Trash. Nothing arrives, because there the checkout is erased. The Trash dialog repeats
the promise and even lists the sandbox as a host.

## Details

The button's texts are in `help` (`crates/gui/farhelm-gui/src/trash/listing.rs:609-619`) and the dialog's introduction
is at `trash/dialog.rs:607-611`. Neither names an exception. A user's Delete in a sandbox or container discards the
checkout or destroys the whole environment (`crates/farhelm-supervisor/src/service/teardown.rs:107-124`; `R-NZZMZ`,
`R-0KDNY`, `R-TCVAF`). The website limits the promise to "your Mac or a remote host"
(`docs/using/session-list.mdx:157`).

A fix adds to both texts: "Checkouts in sandboxes and containers are deleted with their session."

Confidence: confirmed from source.

Suggested bucket: `high`. The promise is false about where unpushed work goes. It could be `highest`, since someone who
relies on it loses work, but the Delete question itself says that files are permanently deleted.

Possible cover: `plans/queue/warnings-name-the-loss.md` makes the Delete question name the loss and does not change
these two texts. The rules above specify the erasing, not what Trash says.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
