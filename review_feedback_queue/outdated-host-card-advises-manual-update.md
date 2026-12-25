# A session on an outdated host tells the user to replace a program by hand, not to choose Update

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a Farhelm update, a user opens a session on a remote host that still has the older version. The card over the
session says "update the farhelm binary on build-box (or this helm) so the two speak the same protocol version". It
reads as a job to do by hand over SSH. Farhelm has a one-click Update for that host, and by default it updates such
hosts by itself. The card mentions neither, even while that update is running.

## Details

Bucket: `other`. Automatic updates usually clear the state, and the sidebar offers Update when they do not.

`skew_remediation` (`crates/farhelm-helm/src/manager.rs`, lines 7891-7913) builds the sentence. `phase::remedy`
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, lines 710-712) passes it on unchanged, and the card in
`crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (`notice`, line 218) shows it as its explanation. The advice
"or this helm" can't work for a host that is older. For a host that is newer, the text doesn't say that "this helm" is
the Farhelm app, while the sidebar already has plain words: "Host is on a newer version — update Farhelm"
(`crates/gui/farhelm-gui/src/session_list/attention.rs`, about line 341).

The card takes its words from the connection state only and never looks at the host's update run. Automatic updates are
on unless turned off (`crates/farhelm-helm/src/provisioning/automatic.rs:187`; R-TJ142, R-1JVBZ) and go one host at a
time (R-R4XDT), so the card can show this advice while Farhelm is doing the work.

R-7H7DZ asks for a clear, actionable error, and R-AXJCJ says that standard operation never needs SSH or a command line.
The plan `plans/queue/ssh-sign-in-completes.md` (PR 7) changes only which name of the host the sentence uses.

A fix: "Farhelm on build-box is older than this app. Choose Update for it in Hosts.", with an Update button if
practical; "Farhelm is updating build-box. This session comes back when it finishes." during a run; and "Update Farhelm
on this computer" for a newer host. The same sentence also appears on the host's own row, so change it at the source.
Confidence: confirmed from source.

This came from the whole-product user-experience review. It was read from source and not reproduced.

The same state has three different wordings for a newer host: this sentence, the hover text of the host's row and the
attention list. For the user's own computer the sentence is just as opaque. R-SRMYE also asks for a clear error. Several
manager tests pin parts of the text.

The address shown in place of the host's nickname, with names such as "podman:..." for containers, belongs to
`ssh-destination-shown-behind-alias.md`. The plan `hosts-reconnect-with-reasons` only adds the other Farhelm's tag to
the sentence.
