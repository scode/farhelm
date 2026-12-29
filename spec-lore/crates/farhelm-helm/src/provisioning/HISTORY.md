# History: crates/farhelm-helm/src/provisioning

Read before changing or removing a cited rule; nothing here is a current rule.

## Automatic remote-host updates

- undated (R-4VKET, R-V7QP7): helm schema 68 added `preferences.auto_update_remote_hosts` with an original policy that
  required a saved true; schema 91 cleared earlier false choices to enroll upgraded installations in automatic updates;
  source: I0481.3.

## Setup sign-in

- 2026-12-26 (R-SWJ9D): The maintainer chose to give the supervisor 30 seconds from successful SSH sign-in. An answer
  can leave SSH authenticating for longer than that. A failed setup or Update can now take until SSH's own deadline.
  Source is Q2 of the product council's review of `ssh-sign-in-completes`.

- 2026-12-24 (R-X5NMP, R-V13MW, R-RF83A): the setup sign-in was made to serve a container host's new address too
  (R-S6JK2). Neither existing kind of attempt fitted: one tied to a host failed because its address was not the stored
  one, and an Add draft's outlived the host's removal. The maintainer approved R-X5NMP's wording; source: the
  `containers-leave-nothing-behind` plan.

## Payload sources

- undated (R-XK3WH, R-T4J80, R-GJFFP, R-0RBHE, R-TNAMC, R-6RJWV): payload embedding was reversed. The earlier posture
  was "provisioning must work with no third-party downloads", with every target's binaries embedded in the helm's
  distribution. Bundling every target's binaries inside every platform's own artifact cost tens of MB per download and
  coupled a payload's presence to whichever platform happened to embed it; a download keeps the size cost where it
  belongs, paid once by the host actually being provisioned; source: I0797.2.
- undated (R-XK3WH, R-16YFG, R-0RBHE): the old spec tagged these rules with the archived plans' decision labels: D2 for
  payloads no longer embedded and this build's own release as the only download source, D13 for the release-shaped build
  (`FARHELM_RELEASE_BUILD`) and a developer build's default of no payloads. The release mirror setting
  (`--release-base-url` / `FARHELM_RELEASE_BASE_URL`) was removed; source: I0797.1, I0704.5, I0797.5.

- 2026-12-28 (R-JSRGA): the maintainer decided that sending a credential to a sandbox or container never puts it in a
  named file on the user's computer. Until then the uploader read it from a private temporary file, which a crash, or
  Quit on macOS, left behind. An unlinked temporary file was ruled out because macOS creates it with a name first, and a
  start-up sweep needs its own approval (R-7NVTN). Source: triage outcome `trailing-interrupted-recipe-upload-copy.md`,
  plan `credential-copy-cleanup`.

## Protocol skew

- 2026-09-01 (R-36WYV, R-DMXPN, R-Z1TY7): the wrong-protocol hello outcome was originally misclassified as a transport
  failure, which is how update-on-skew shipped broken until the first real cross-protocol update attempt on that date;
  source: I0788.4.
- 2026-12-24 (R-DMXPN): the maintainer kept the user's Update on a host that speaks another protocol version, also when
  another Farhelm manages it, and left Add as it was. Only automatic updates now look at the owner and the identity such
  a host reports. The old reason, that a skewed peer can never transmit an identity, was wrong: its hello carries one,
  which proves nothing (R-0AYHN). Source: the triage outcome of `older-protocol-host-hides-other-owner.md`, plan
  `hosts-reconnect-with-reasons` and its planning question on updating a host that another Farhelm manages.
- 2026-12-24 (R-0AYHN): the maintainer accepted that Update of a host where nothing answers acts on whatever machine the
  entry's address reaches, within the bounds the rule already had for a wrong-protocol hello. Asked about an entry with
  no identity recorded, where the run does not fail and the other machine gets the credentials, tunnels and permissions
  chosen for the host, the maintainer accepted that too; source: triage outcome
  `update-installs-on-unverified-silent-host.md`, plan `rules-hosts-and-app` and its planning question.

## The Linux supervisor unit

- undated (R-689M8, R-JDFW5, R-K9ZR5): before the explicit 90-second bounds, Update's restart had only the 30-second
  command bound, and uninstall's whole stop step had 70 seconds shared with stopping the terminal hosts, so a supervisor
  still inside systemd's grace could fail either step at the helm (Update past about 30 seconds of stopping, uninstall
  past roughly 65); source: I0795.4.
- undated (R-88BF2, R-TR2ZQ): while `farhelm helm setup` existed, the reach check refused a host whose
  `farhelm-supervisor.service` began with setup's managed-by marker, and the unit write and removal repeated that test
  in their own shell commands; all of that went with the command; source: I0779.2.
- 2026-12-17 (R-VBZGK): the known gap that a supervisor unit an earlier release wrote kept setting `FARHELM_TMUX` until
  its next Update, ignored by the supervisor, was retired with the supervisor's own handling of that variable when the
  upgrade floor reached v0.39.0; the host-launch history records that such a unit's value now reaches sessions unread;
  source: the maintainer's planning answers for the `remove-remaining-tmux-remnants` plan.
- 2026-12-24 (R-FF6BP, R-AHQVJ): the maintainer decided that a sweep passes over the supervisor running it, and that on
  Linux stopping a session's scope still ends a supervisor started inside it. Until then the sweep had no protected
  process at all, and a supervisor the desktop app started from inside a session could be stopped or frozen by that
  session's Stop or Delete; source: planning answer `service-spares-itself`, plan `app-starts-and-explains`.

retired: R-VBZGK

## The bundled tmux

- undated (R-01CAY, R-3MZ0B, R-5E7BP, R-J9J9M, R-TP5QY, R-XSPRK): earlier releases' Linux provisioning required a host
  tmux at or above a version floor (3.7c at the end) and, on most hosts, installed a private static build as
  `~/.local/lib/farhelm/tmux` to meet it. That directory holds the host's `farhelm` too, so it comes first on the unit's
  `PATH` and on the `PATH` a session starts with (`LaunchSpec.farhelm_bin_dir`), and a `tmux` typed in a session ran
  that copy rather than the host's own; source: I0793.1.
- 2026-12-17 (R-XSPRK, R-TP5QY, R-J9J9M, R-3MZ0B): the `remove-bundled-tmux` step, its C-locale `stat` lookup, the known
  gap that a personal tmux server started from the copy kept running from the deleted file, and snapshot preparation's
  skip of the step were all removed with the step itself when the upgrade floor reached v0.39.0; the part-level
  retirement of R-01CAY in `spec-lore/HISTORY.md` records the copy a failed removal may have left; source: the
  maintainer's planning answers for the `remove-remaining-tmux-remnants` plan.

retired: R-XSPRK

retired: R-TP5QY

retired: R-J9J9M

retired: R-3MZ0B

## launchd observations

- undated (R-6CS4N, R-GGEHB, R-KXYW8, R-PRQAD): on the tested SSH-only Mac, the job was absent at the first post-reboot
  SSH observation and throughout a further 30-second observation window; explicit setup recovery started it again;
  source: I0771.3.
- undated (R-5Z512, R-AVG5J, R-NX6ZY, R-W7X1E): `launchctl bootout` returns as soon as it has sent SIGTERM, and launchd
  keeps listing the job for a while after. Measured over SSH on macOS 26 and 27 with a throwaway job, it was still
  listed right after every successful bootout, even when the process exited at once, and gone 0.2 to 2.6 seconds later;
  launchd killed a process that ignored SIGTERM about five seconds after bootout, which is launchd's default
  `ExitTimeOut`. A single check right after bootout failed an uninstall's first attempt; source: I0772.4.
- undated (R-WV8T7, R-2XVNQ, R-37XPM, R-EM0JJ, R-JYVAC, R-W7X1E): launchd records any `ExitTimeOut` larger than 60 as 60
  (observed on macOS 26 and 27); source: I0773.7.

## Agent hosts

- 2026-12-08 (R-D5CQS, R-9JSRZ, R-W9YGA, R-KZKK4, R-WV2G8): the Linux and macOS uninstall stop scripts began running
  `stop-terminal-hosts` when either `hosts` or `agents` exists, and cleaning up each. Before that, a state directory
  holding only agent hosts would have skipped the stop and lost the lib directory with the hosts still running; source:
  plan directly-integrated-harnesses-acp, PR 1.
- 2026-12-08 (R-69HF6): Linux uninstall's stop step, in its place in the order, ends the agent hosts beside the terminal
  hosts, through the same `stop-terminal-hosts` run; source: plan directly-integrated-harnesses-acp, PR 1.
- 2026-12-09 (R-D5CQS): the summary now says the step is skipped only when both `hosts` and `agents` are positively
  missing, and that any other lookup failure fails it, an obligation only the detail had stated; a reader of the summary
  alone could have read a denied lookup as absent and skipped the stop; source: third review of PR 1 of plan
  directly-integrated-harnesses-acp.

## Uninstall of a remote host

- 2026-12-24 (R-KKKEH): the maintainer accepted the risk of deleting files on a volume mounted inside Farhelm's lib
  directory when its name makes the mount listing ambiguous. See triage outcome
  `mac-uninstall-deletes-oddly-named-mount.md`.

- 2026-12-24 (R-Y1A56): uninstall used to require only that the service was active and loaded from the planned file, so
  on an account with a second, hand-started supervisor it could check one supervisor's sessions and stop the other. The
  maintainer chose to have it compare the state directory of the service's process with the connected supervisor's and
  refuse on a mismatch, and approved the stricter wording. No sequence that ended live sessions was found; the fix was
  chosen because uninstall would act on a service it had not checked. Source: triage outcome
  `uninstall-stops-unmatched-supervisor.md`, planning of `host-uninstall-is-complete`.

- 2026-12-28 (R-Y1A56): The maintainer accepted the symlink case in `moved-state-wrong-supervisor.md`. On 2026-12-29 the
  maintainer confirmed the correction to the survival assumption. Linux stops the whole control group after
  daemon-reload. Only the macOS hosts survive.

## Testing

- undated (R-NK9MM, R-SVF5R, R-V1DGV): provisioning used to be gated to `ID=ubuntu`; the retired gate existed to forbid
  exactly the case, a helm installing onto a different distribution, that the CentOS test now covers; source: I0813.5.
