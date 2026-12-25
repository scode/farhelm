# Hosts' Update all also reinstalls current hosts and tries machines that are switched off

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Two of five hosts are behind, one is current, two laptops are switched off. The user presses Update all, described as
'Update every remote host with an available update'. The current host goes through an upload, an install and a restart
for nothing and its sessions disconnect for a moment. Each laptop gets a red error line and a failure mark. The button
can be pressed even when no host is behind.

## Details

`start_all` (`crates/gui/farhelm-gui/src/hosts/update.rs`, about 158 to 208) sends to every host for which `offers()`
makes Update available. That test (`crates/gui/farhelm-gui/src/hosts/offers.rs:563-635`) looks at neither an older build
nor a connection. The narrower test behind the update badge (`urgency` in the same file) is not used. The help text is
at `crates/gui/farhelm-gui/src/hosts.rs:640`. The helm refuses a newer build and does not refuse an equal one.

An ordinary SSH host that is off fails in the sign-in step, which gives a red line under its row and a warning
(`update.rs:213-217`). A refusal by the helm itself, such as a changed identity, opens a dialog, and several can stack;
`two_refusals_from_update_all_show_one_after_the_other` (`crates/gui/farhelm-gui/src/hosts/update/tests.rs:634`) pins
that. The Update all in the session list sends only the hosts it shows.

Verify: read `start_all` and `offers()`. Fix: send only to hosts known to be behind, disable the button when there are
none, and give the refusals of one press as lines under their rows.

Suggested bucket: `other`, because nothing is lost, but the button does more than it says for anyone with sleeping
machines.

Confidence: Confirmed from source.

Possible cover: R-67TBP and R-X1ZRS specify that every host whose own Update is available is included. Neither gives a
reason for including current or unreachable hosts. `host-commands-do-not-wait.md` limits how many wait at once and keeps
the set.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
