# A refused host setting stays in Hosts as a red line that does not say what was refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user tries to give a host a name that is taken. Host settings says so, and they give up and close it. Later they
open Hosts. That host's row is unfolded, with a red line saying only that a name is taken. It reads like a present fault
of the host, and nothing removes it. The same red is used for notes that report no failure, such as "Uninstall plan is
ready."

## Details

The row draws the last refusal recorded for the host as the helm's words alone
(`crates/gui/farhelm-gui/src/hosts.rs:1058-1068`), and `disclosed` opens the row for it
(`crates/gui/farhelm-gui/src/hosts.rs:477-490`). Every host setting is saved under that same key
(`crates/gui/farhelm-gui/src/hosts/settings.rs:1050-1064`, 1086-1088), and the settings dialog shows the refusal beside
the field without dropping the record. It stays until other work starts on that host. Retry, Suspend, Remove and
Uninstall do drop theirs once a dialog has shown it.

`Operations::note` records every line in the danger tone (`crates/gui/farhelm-gui/src/operations.rs:1171-1179`). So
"Session check finished in the background. Choose Suspend again to confirm."
(`crates/gui/farhelm-gui/src/hosts/lifecycle.rs:71-72`) and "Uninstall plan is ready."
(`crates/gui/farhelm-gui/src/hosts/uninstall.rs:89-90`) look like failures.

Fix: drop the record once the settings dialog has shown it. Name the action in the lines that remain, draw notes in an
ordinary color, and give the line a control that dismisses it. Keep a refusal that the user has not seen.

Bucket: `other`. The line is misleading and stays, but no work is lost.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: none found.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
