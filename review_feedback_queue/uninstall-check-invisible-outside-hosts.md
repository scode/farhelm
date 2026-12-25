# Uninstall or Re-run chosen from the sidebar shows no sign while Farhelm checks the host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user picks Uninstall from a host's icon while looking at their sessions. Farhelm checks the host over SSH, which can
take up to 20 seconds, and shows nothing meanwhile. The user thinks the click missed and goes back to typing. Because
they pressed something, the question never opens. The only trace is a red line in the Hosts panel, which is closed.
Trying again starts the wait over and can end the same way.

## Details

`live` in `crates/gui/farhelm-gui/src/hosts/status.rs` deliberately returns `None` for the uninstall's requests and for
a setup probe (`crates/gui/farhelm-gui/src/hosts/status.rs:165-200`), so neither the ring on the icon nor the attention
list shows the check. An Update does show there. The wait is bounded by `HOST_REPLY_BOUND`, 20 seconds
(`crates/farhelm-helm/src/sessions.rs:3961`).

When the plan arrives after the user moved on, `offer` records "Uninstall plan is ready. Choose Uninstall again to
review what will be removed." (`crates/gui/farhelm-gui/src/hosts/uninstall.rs:89`, 248-250). That line is drawn only
under the host's row in Hosts, in the error color. The plan itself is not kept for the user: `start`
(`crates/gui/farhelm-gui/src/hosts/uninstall.rs:171`) asks for a new one on every press.

Fix: show the check on the icon and in the attention list, for example "Checking host", and draw the line about the late
plan in an ordinary color.

Partly planned: PR 7 of `plans/queue/host-setup-questions-hold.md` posts a notice, "A command on build-box needs another
look. Open Hosts to check it.", when an uninstall plan or a Re-run's plan is ready after the user moved on. The late
result is then no longer hidden. The plan adds no sign of the check while it runs, so the user still thinks that the
click missed, and that is what this item is about.

Bucket: `high`. Going on with other work during a wait nobody sees is ordinary, and the action then does nothing
visible. Nothing is lost, and once the planned notice exists the user learns of the result, so `other` is defensible.

Confidence: confirmed from source. Main has only added an entry for another kind of work to that list in `status.rs`
since then, as of `f3cacd97a`.

Possible cover: R-V4P1S lets a result the user moved on from wait where it belongs or as a clickable notice. R-ZCG2R
puts planning progress in the host's row. Neither accepts that nothing shows while Hosts is closed.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
