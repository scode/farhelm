# Take over from a host's menu cuts off the other Farhelm on one click, while Add host asks first

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has Farhelm on a desktop and a laptop, and both list the same server. On the laptop the server reads "Managed by
another Farhelm". The user opens its menu and chooses Take over, described as "Manage this host and its sessions from
this Farhelm". It happens at once. On the desktop, possibly in use by someone else at that moment, every session on that
server loses its terminal. Nothing said so. Adding the same server through Add host shows a question that explains this
and starts on Cancel, and the website says that the row's Take over is confirmed too.

## Details

Suggested bucket: `other`. The harm is an unannounced interruption. Sessions keep running and the other Farhelm can take
the host back.

The menu item (`crates/gui/farhelm-gui/src/hosts/menu.rs:403-431`) calls `remedies::take_over`, which sends the request
directly (`crates/gui/farhelm-gui/src/hosts/remedies.rs:206-220`). The remedy sentence at
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:717-719` has no warning either. Add host's `ask_takeover`
(`crates/gui/farhelm-gui/src/hosts/add.rs:602-662`) says whether the other Farhelm is connected now and warns: "The
other Farhelm will lose access to the host and its sessions unless it takes it back."
`website/src/content/docs/docs/using/manage-hosts.mdx:129` says to "Confirm Take over in Add host or from the host's row
in Hosts".

Fix: ask the same question from the menu, using the owner that the menu was opened with. The module docs of
`crates/gui/farhelm-gui/src/hosts/remedies.rs` give a reason for asking nothing that covers Retry and Adopt and does not
mention Take over. To verify, compare the two click handlers.

Confidence: confirmed from source.

Possible cover: R-T95MM calls Take over "an explicit user action" and R-QPEP8 specifies it. Neither accepts skipping the
question. R-KJ5VF asks that controls performing the same operation behave identically.
`add-host-hides-take-over-remedy.md` is about Add host only.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
