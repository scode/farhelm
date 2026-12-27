# An in-progress tab close can pick up Skip enabled by keyboard, but no independent preference change or second loss established

Reviewed commit: cecc980991be4f5e1a4c08fe4f002985bd02caf5

## TLDR

Unverified after investigation. If the user deliberately enables Skip with the keyboard while holding a tab's close
button, releasing it can use the new setting. I found no shipped way for another window to silently change that choice
or a demonstrated two-shell loss from this change.

## Details

R-3CSGD rules out the original second-window writer. The two-close timing still lacks a route, but the revised
single-window keyboard toggle demonstrates a real change between press and release. R-CR7XB leaves ambiguous which
render supplies consent for this intentional change. Keep the narrower issue for a ruling. See
`CONTRACT/helm-connection.md` (R-3CSGD: Why the seat is enforced today), `CONTRACT/destructive-consent.md` (R-CR7XB:
What Skip session confirmations skips).

### Evidence at the reviewed revision

R-3CSGD rules out the original second-window writer. The two-close timing still lacks a route, but the revised
single-window keyboard toggle demonstrates a real change between press and release. R-CR7XB leaves ambiguous which
render supplies consent for this intentional change. Keep the narrower issue for a ruling. See
`CONTRACT/helm-connection.md` (R-3CSGD: Why the seat is enforced today), `CONTRACT/destructive-consent.md` (R-CR7XB:
What Skip session confirmations skips).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/l14` at `crates/gui/farhelm-gui/src/terminal/set.rs:2073`.

Commit `cecc980991be4f5e1a4c08fe4f002985bd02caf5` (conditional double-click guard, single press behavior predates it).

Supersedes the prior confirmed rating. Agree with confirm-1/l22 on R-3CSGD, CONTRACT/helm-connection.md:307-311. Shared
pushes do not imply two UIs. No separate CLI or global key writer found. Under crates/gui/farhelm-gui/src,
settings.rs:1541-1564,1692-1711,1759 sends the Settings choice. Import also carries it
(crates/farhelm-helm/src/store/config_bundle.rs:425,3329). settings/editing.rs:1160-1180,1243,1398 and
settings/transfer.rs:315-317 hold dismissal during either operation. R-6XCCZ and R-E2H8W order pushes before replies. A
normal delayed reply therefore does not enable Skip after returning to the strip. A distinct single-window overlap is
possible by source. session_list.rs:530 and session_list/host_rail.rs:1044-1066 provide a keyboard-focusable gear.
components/mod.rs:510-521 activates it, settings/choices.rs:851 and components/checkbox.rs:360-374 allow Space after
presentation (focus.rs:376-385 uses the key count). root.rs:45-51 overlays Settings on the still drawn page. For the
same visible tab without a drag or mouse-up, vendor/gpui/src/elements/div.rs:2345-2350,3139-3144,3269-3297 retains the
down. After dismissal terminal/set.rs:1897,2073-2076,731-734 uses the new render. components/button.rs:1461-1472 checks
count only on down. This route requires an explicit change to Skip, and no evidence establishes that R-CR7XB forbids
applying that choice at release. The original two-close claim requires Skip on for the first release, off by the second
down within the double-click interval and back on by release. No ordinary shipped timing for those transitions
established. Evidence of a separate writer or a supported timing path, or a ruling that an intentional intervening
change cannot govern release, would settle it. For independent review consider rejecting changed Skip at release and
checking the original click count there.

Suggested bucket: other for the conditional inconsistency only. Highest only if an unintended process loss route is
established.

Confidence: confirmed listener behavior by source, unverified unintended consequence. No execution.

Possible cover: R-CR7XB, R-DT3YT, R-Z8SP5. R-3CSGD refutes my original writer premise.

Proposed drop: none
