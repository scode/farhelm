# The Suspend question does not say whether something is running or which session it is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user chooses Suspend on a sandbox with several sessions. The question says "A session on dev is still active, or
Farhelm couldn't check its status." They cannot tell whether an agent is really working, or which one, without
cancelling and going through the list. For an unreachable sandbox without any sessions, the same sentence suggests that
one is active.

## Details

`SUSPEND_ASKS` (`crates/gui/farhelm-gui/src/hosts/lifecycle.rs:66-67`) is one fixed sentence, and `ask` (176-230) gets
no more than the host. The check before it already separates the two cases: `uncertain` in
`crates/gui/farhelm-gui/src/session_list/environment.rs:572-580` exists to tell inconclusive evidence from known work,
and it holds the session rows.

Fix: pass that result to the question. Name the working sessions in one case, and say in the other that their state
could not be checked.

Bucket: `other`. Suspending keeps the processes, so a wrong guess costs little.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-0QQ0X and R-D008V (`CONTRACT/tensorlake-hosts.md`) say when to ask and how the question is laid out,
not these words.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
