# Destination Save uses the live field, so a pending edit can change which address gets checked

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

A Save press can start checking a different spelling from the address visible when the user pressed it.

## Details

R-G9KB0 expressly incorporates R-5NHH8’s early input exception, but it is unclear that acting as delivered permits
choosing a different SSH target from live text under R-DT3YT. Keep for judgment. Wrong-machine checks preclude the
subsecond filter. See `CONTRACT/helm-connection.md` (R-G9KB0: Input acts on the frame shown),
`CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early input).

### Evidence at the reviewed revision

R-G9KB0 expressly incorporates R-5NHH8’s early input exception, but it is unclear that acting as delivered permits
choosing a different SSH target from live text under R-DT3YT. Keep for judgment. Wrong-machine checks preclude the
subsecond filter. See `CONTRACT/helm-connection.md` (R-G9KB0: Input acts on the frame shown),
`CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early input).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l2` at `crates/gui/farhelm-gui/src/hosts/settings.rs:1972–1974`.

Source only. In crates/gui/farhelm-gui/src/hosts/settings.rs:1950–1974 Save captures only the field enum and weak
dialog. Lines 1056–1099 read the current draft through drafts.rs:189 and 371–375. An edit delivered before presentation
changes the destination (drafts.rs:347–354) and hence the SSH target. This live read predates the patch but now
initiates the container address check at crates/farhelm-helm/src/hosts.rs:1146–1156. The replay guard only starts
after 202. Compare R-DT3YT and the checkout ActionFrame. Bind Save to the presented value and edit revision and ignore a
superseded press.

Suggested bucket: other. Confirmed live read, narrow timing, no established loss.

Confidence: confirmed by source.

Possible cover: R-5NHH8 in CONTRACT/helm-connection.md says “An action taken in the sub-second window before the screen
updates, or in a dialog hidden behind another, may be carried out as delivered (accepted).” Detail says “Accepted:
confirmed by the maintainer on 2026-10-10.” Review brief explicitly requests flagging live handlers. R-DT3YT
distinguishes dispatch from selecting the target.

Proposed drop: none
