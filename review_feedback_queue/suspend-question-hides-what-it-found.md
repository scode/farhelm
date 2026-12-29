# The Suspend question does not say whether something is running or which session it is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Suspend names known sessions but still gives the same warning whether Farhelm saw work in progress or couldn't check. A
user with several sessions can't tell which one would freeze mid-task.

## Details

The host activity read supplies the rows for the question. Use the evidence in `HostActivity` to distinguish an
inconclusive check from known work and identify which sessions are working when possible.

Bucket: `other`. Suspending keeps the processes, so a wrong guess costs little.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-0QQ0X and R-D008V (`CONTRACT/tensorlake-hosts.md`) say when to ask and how the question is laid out,
not these words.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
