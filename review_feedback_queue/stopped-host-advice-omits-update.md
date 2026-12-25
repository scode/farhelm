# A host whose Farhelm is stopped or missing is never told that Update brings it back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm does not start by itself on a remote Mac after a reboot. The fix is to choose Update in the host's menu, which
the app says once during setup. When the reboot happens, the host reads "Unreachable, retrying", which will never
succeed, and the details tell the user to log in there and run a long command. That command occupies the terminal and
stops when the terminal is closed, so the host drops again, and while it runs Uninstall is refused. The Update item
reads "Install the newer Farhelm version", which looks irrelevant when the versions match. A Linux host whose service
stopped gets the same advice. A host whose Farhelm files were deleted gets a path and no advice at all, although Update
puts the files back.

## Details

Suggested bucket: `high`. It follows every reboot of a remote Mac, the host stays down until the user finds the right
action, and the advice shown leads to a worse state.

`ssh_failure_detail` in `crates/farhelm-helm/src/manager.rs`, about 7660-7680, maps exit status 75 to "no supervisor is
running there; start it there with ..." using `remote_supervisor_remedy` (7589-7611), and 126 and 127 to "could not be
executed" and "could not be found" with no next step. In the app, `remedy` returns nothing for an unreachable remote
host (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:702`), and the session card uses the same function.

Update works in this state. It is offered on an unreachable, idle SSH host
(`crates/gui/farhelm-gui/src/hosts/offers.rs:563-627`), its probe reports a stopped or missing program as absent
(`crates/farhelm-helm/src/provisioning/backend.rs:1886-1906` and 3132-3136), planning accepts that
(`crates/farhelm-helm/src/provisioning/service.rs:2077` and 3507-3526), and the plan installs and starts the service.
The menu text is at `crates/gui/farhelm-gui/src/hosts/offers.rs:506-532`. The right advice exists only at
`crates/farhelm-helm/src/provisioning/plan.rs:395` and in
`website/src/content/docs/docs/get-started/add-a-remote-host.mdx:71`. The refusal of Uninstall for a hand-run supervisor
is at `crates/farhelm-helm/src/provisioning/service.rs:2675-2680`.

Fix: for these three exits say "Farhelm isn't running on this host. Choose Update from its menu to start it", use status
words that do not promise a retry will help, and word the Update item so that it covers starting Farhelm. Keep the
command for hosts Farhelm cannot set up, such as a program registered by bare name or a Mac that has the desktop app.
The test `crates/farhelm/tests/e2e/host_connection.rs`, about 499-505, pins the current text.

Confidence: confirmed from source for the texts and for Update's plan. The state after a Mac reboot is taken from
R-6CS4N. That closing the terminal ends the command was not observed.

Possible cover: R-NH767 and R-V5KSH specify the start command and give no reason for preferring it. R-6CS4N and R-N565P
say that the user chooses Update after a reboot, and R-HNJRC makes hand-run supervisors best effort, so the rules
disagree in what the user sees and the spec needs a matching change.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.

On the session card this failure falls back to the general sentence that the host isn't responding and that Farhelm will
reconnect automatically (`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:305-310`), so the user waits for
something that cannot happen. R-08DR0 asks the card for the helm's remedy. The failure needs a reason of its own, so
that the card can say "Farhelm isn't running on build-mac. Choose Update in its menu in Hosts to start it.", ideally
with an Update button.

`unavailable-card-claims-session-running.md` and PR 8 of `plans/queue/host-settings-keep-edits.md` soften the promise to
"Farhelm keeps trying to reconnect", which still hides the remedy. The bucket would be `other` if the service came back
when someone logs in at the Mac's screen, which R-6CS4N notes as unverified.
