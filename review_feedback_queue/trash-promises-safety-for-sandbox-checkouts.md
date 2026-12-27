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

## Additional evidence through a0074f6b

### Agent Delete promises eventual Trash even when the last shared sandbox checkout will be permanently deleted by a user Delete

Reviewed commit: 67257f4780be13678f2141b7fbfbdc99978b3629

When another session shares a sandbox checkout, the card correctly says it stays now but promises the folder goes to
Trash when the last session is deleted. That depends on who deletes it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l2` at `crates/gui/farhelm-gui/src/session_list/delete.rs:216`.

CONTRACT/agent-cli-environments.md:27-37 allows spawn in the same environment and deleting a neighbour.
CONTRACT/checkouts.md:32-33 and crates/farhelm-supervisor/src/service/core.rs:12443-12444 cover shared membership.
crates/farhelm-helm/src/agent_requests.rs:3093-3105 passes a boolean for either scope.
crates/gui/farhelm-gui/src/approvals/model.rs:630-639 uses session_list/delete.rs:216-217, whose second sentence is
unconditional about the future. If the user then deletes the remaining session, environment_ui.rs:1328-1332 and
CONTRACT/checkouts-trash.md:398-403 specify permanent deletion. Say “If this is the last session using it…” in the
shared text. Source only.

Suggested bucket: other, misleading future advice. A subsequent destructive action has its own correct warning, no
unconsented loss shown.

Confidence: confirmed.

Possible cover: R-WEFWM asks for the shared sentence, which can be corrected for both callers.

Proposed drop: none.
