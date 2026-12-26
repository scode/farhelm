# One machine going offline lists each of its containers as a separate problem

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has five container sessions on one build machine, three of them suspended, and shuts the machine down. The
sidebar announces "6 hosts need attention". Five of the rows are containers on that machine, and nothing ties them to
the one cause. A real problem on another host can sit below the visible part of the list.

## Details

Connecting to a container starts by asking its machine for the container's state. When that goes unanswered, the attempt
is refused (`crates/farhelm-helm/src/manager.rs:4448-4453`), and the host is published as unreachable whatever it was
before (`crates/farhelm-helm/src/manager.rs:5304-5316`). `phase_problem` gives every unreachable host a row
(`crates/gui/farhelm-gui/src/session_list/attention.rs:334-337`) without looking at the machine it runs on, although the
view carries that machine's name.

Fix: while a container's machine is itself unreachable, fold its containers into that machine's row, for example
"Unreachable, retrying · 5 containers", or leave them out.

Bucket: `other`. Nothing is lost, but one ordinary event produces many alarms.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-6KH77 (one row per host) and R-45WQF (containers appear in the attention area) specify the rows.
Neither considers a shared cause.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
