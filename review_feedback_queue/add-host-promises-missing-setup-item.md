# Farhelm sends the user to a "set it up again" menu item that is not there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls a machine, deletes Farhelm's folder there, or quits the app during a first setup. The host now reads
'reached the host, but Farhelm could not be found at ...' and gives no next step. They try Add host with the same
address and read 'This host is already in your list as "build-box". To set it up again, open its menu in Hosts.' The
menu offers Retry, Update, Settings, Uninstall and Remove. What works is Update, described as 'Install the newer Farhelm
version'. The likely alternative is to remove the host, which loses its name, icon, permissions and pins.

## Details

The sentence is in `refused_before_contact` (`crates/gui/farhelm-gui/src/hosts/add.rs:473-479`); the helm's version is
`AlreadyAdded` (`crates/farhelm-helm/src/store.rs`, 'set it up again from that host's own row'). The menu's Re-run comes
only from a failed run that the helm still remembers (`crates/gui/farhelm-gui/src/hosts/offers.rs:293` and 590), and
runs live in memory. A host that was set up long ago and wiped since has none.

The missing-Farhelm text (`crates/farhelm-helm/src/manager.rs:7672-7675`) names no remedy, while the text for a stopped
supervisor right after it does. Update plans a full install when nothing answers
(`crates/farhelm-helm/src/provisioning/service.rs`, `ProbeObservation::Absent` in `plan_update_owned`). Quitting the app
during a setup gives no warning that one is running, which is one way into this state.

Verify: read the sentence and the menu's rules. Fix: name Update in both sentences and in the missing-Farhelm text, or
offer 'Set up again' on an SSH host where Farhelm is missing.

Suggested bucket: `other`, because Update and Remove are both in the menu, so the user has a way out once they guess it.

Confidence: Confirmed from source.

Possible cover: `failed-sandbox-setup-stranded-by-restart.md` covers the sandbox case and mentions this sentence for an
SSH host after a restart. Its plan, `plans/queue/sandbox-setup-recovers.md`, says 'Add host's sentence for an SSH host
stays as it is', and the wiped machine and the missing next step in the connection error are not in either. R-0JSSM says
an existing entry 'is set up again from its own row', which the row does not offer.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
