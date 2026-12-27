# Why Wayland paste can add a space

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The clipboard rule now describes the extra space on a paste from another Wayland app, but leaves readers to infer why
Farhelm keeps that exception.

## Details

Later fix on main. The R-5W6NH summary now specifies both trailing line ending removal and the external Wayland
exception. No accepted omission at the reviewed tip. The requested rationale for the trailing-space exception is still
implicit. Only ordering has an explicit responsiveness explanation. See `CONTRACT/terminal-links.md` (Summary, Selection
and the clipboard, R-5W6NH), `CONTRACT/terminal-links.md` (R-5W6NH: Wayland paste ordering).

### Evidence at the reviewed revision

Later fix on main. The R-5W6NH summary now specifies both trailing line ending removal and the external Wayland
exception. No accepted omission at the reviewed tip. The requested rationale for the trailing-space exception is still
implicit. Only ordering has an explicit responsiveness explanation. See `CONTRACT/terminal-links.md` (Summary, Selection
and the clipboard, R-5W6NH), `CONTRACT/terminal-links.md` (R-5W6NH: Wayland paste ordering).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/f2` at `CONTRACT/terminal-links.md:189`.

Corrected end-of-range lines. CONTRACT/terminal-links.md:34-36 R-5W6NH ends “only one lands, and it may be the earlier
(accepted).” Added detail at lines 189-190 says “A one-line text field leaves out the line end a value was copied with.
Accepted gap: on Wayland, text copied in another program still arrives with a space in its place, which can make a
pasted password or address wrong.” Consider a single paste on macOS with no intervening edits. The summary specifies no
trimming and does not point to that detail. Include the single-line rule and Wayland exception in the summary or give
them a separate rule. This is a spec consistency issue found through the vendor manifest, not an observed paste failure.

Suggested bucket: other, spec omission.

Confidence: confirmed from text.

Possible cover: R-5W6NH describes the behavior, not the summary omission.

Proposed drop: none

### gpui-1/l1 — Same omission as core-2 f2 in the one-line paste rule summary

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

Someone following only the paste summary can break one-line password and address paste without realizing it.

Synthesis confirms core-2 f2 and l1 are one issue, with identical rule, commit, scope and remedy.
CONTRACT/terminal-links.md:34-36 only covers ordering while :189-190 requires leaving out a copied line end and names an
external Wayland exception. Removing crates/gui/farhelm-gui/src/components/text_input.rs:1418-1437,1657-1662 would
satisfy the summary even though gpui-base 1.1.0 src/input/base/state.rs:3799-3811 would substitute spaces. Include both
points in the summary or a new rule and explain why Wayland differs (gpui-component/src/input/input.rs:1033-1041
bypasses the synchronous hook). Keep one consolidated issue.

Suggested bucket: other, spec consistency.

Confidence: confirmed by source.

Possible cover: core-2 f2 duplicates this finding. R-5W6NH describes the behavior only.

Proposed drop: none

### linux-1/l10 — One-line paste rule adds a requirement and Wayland exception that the summary omits

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

A reviewer following the paste summary could approve an extra trailing space in a copied value even when Farhelm itself
owns the clipboard.

CONTRACT/terminal-links.md:34-36 covers ordering alone. New detail :189-190 requires leaving off a copied line ending
and exempts external Wayland pastes. Compare crates/gui/farhelm-gui/src/components/text_input.rs:1409-1437 and
components/tests/text_input.rs:724-780 with vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:693-715. A
self-owned clipboard supports the synchronous hook, while another owner's text takes Kit's async path (gpui-base 1.1.0
state.rs:3736-3764,3807). Add the requirement and the external Wayland exception to the summary, and explain the async
reason in detail. The defect is in summary coverage, not a new Linux backend conversion.

Suggested bucket: other, spec inconsistency.

Confidence: confirmed from source.

Possible cover: R-5W6NH detail itself.

Proposed drop: none

### wgpu-1/f3 — Wayland paste summary omits the new one-line field rule and trailing-space exception

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

Someone implementing from the summary could retain a copied line ending or overlook the extra space in a pasted address.

The vendor manifest newly pins R-5W6NH. CONTRACT/terminal-links.md:34-36 summarizes ordering and dropped reads only. The
same commit adds at :189-190 ‘A one-line text field leaves out the line end a value was copied with’ plus the
outside-program Wayland exception. A reader preserving the final newline on Mac would meet the summary but violate the
detail. Add the requirement and exception to the summary. This is a spec consistency finding surfaced by the shared
vendor routing, outside GPU code.

Suggested bucket: other, incomplete summary.

Confidence: confirmed source comparison

Possible cover: Linux or clipboard reviewers may have the same item

Proposed drop: none

### drawing-1/f1 — Wayland paste rule adds a single-line trimming requirement only in detail, leaving the summary silent

`CONTRACT/terminal-links.md:34-36,189-190`

Commit `4807269dc35b24926d0978906709890a7981b099`

A developer following the paste summary can leave a trailing space in a pasted address even on platforms where the rule
requires removing the copied line ending.

R-5W6NH at CONTRACT/terminal-links.md:34-36 covers only ordering and cancellation. Lines 189-190 add “A one-line text
field leaves out the line end a value was copied with.” The exception applies to external text on Wayland. A macOS field
converting the final newline to a space would satisfy every summary condition but break that requirement. Compare both
sections under the spec review’s summary check. Include the trimming obligation and narrow exception in the summary or
give them their own rule. This is a routed spec issue, independent of drawing behavior.

Suggested bucket: other, specification coverage only.

Confidence: confirmed by text comparison.

Possible cover: R-5W6NH accepts the external Wayland case only.

Proposed drop: none.

### drawing-2/l7 — Paste summary omits the new one-line field requirement and its Wayland exception

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

A change that adds an invisible trailing space to a pasted password on macOS could satisfy the summary while breaking
the actual requirement.

R-5W6NH at CONTRACT/terminal-links.md:34–36 says “On Wayland, keys typed during a paste fetch—Enter to submit
included—may arrive before the pasted text, and a text-field paste is dropped if the field is edited, its cursor moved,
submitted into read-only or closed state, or left first; of two text-field pastes still on their way only one lands, and
it may be the earlier (accepted).” Lines 189–190 add “A one-line text field leaves out the line end a value was copied
with. Accepted gap: on Wayland, text copied in another program still arrives with a space in its place, which can make a
pasted password or address wrong.” The summary only addresses ordering. Reverting to Kit’s ordinary handling on macOS
would obey that summary but violate the detail, as crates/gui/farhelm-gui/src/components/text_input.rs:20–26,1409–1413
and components/tests/text_input.rs:724–731 illustrate. History at spec-lore/HISTORY.md:1295–1307 concerns ordering.
Include the trimming requirement and external Wayland exception in the summary or give both their own rule.

Suggested bucket: other, spec defect only.

Confidence: confirmed from source.

Possible cover: shared vendor manifest rule, likely also reviewed by the spec or input group.

Proposed drop: none.

### drawing-3/l6 — The vendor-pinned paste summary omits the new single-line field rule and Wayland exception

`CONTRACT/terminal-links.md:34-36`

Commit `4807269dc35b24926d0978906709890a7981b099`

A developer following the summary could leave an extra space at the end of a pasted address even on macOS.

R-5W6NH at CONTRACT/terminal-links.md:34-36 covers only Wayland ordering. Lines 189-190 add an obligation for one-line
fields on all platforms and a narrow exception for other programs on Wayland. A synchronous macOS paste replacing the
final newline with a space satisfies the entire summary but violates the detail and the intended behavior in
crates/gui/farhelm-gui/src/components/text_input.rs:24. The decision history at spec-lore/HISTORY.md:1295-1307 concerns
ordering only. Include the line-ending rule and scoped exception in the summary and state the reason for the exception
in detail. Further source check supplies the missing rationale.
crates/gui/farhelm-gui/src/components/text_input.rs:29-30 says the asynchronous read bypasses the hook and Linux desktop
support is deferred. The rule itself only labels the gap accepted. See .agents/spec-compliance-review.md, Checks beyond
the verdicts.

Suggested bucket: other, specification gap only.

Confidence: confirmed by source comparison. No runtime regression claimed.

Possible cover: shared rule with clipboard reviewers, outside the drawing implementation but newly pinned by
vendor/CONTRACT.md:4.

Proposed drop: none

### examples-1/l7 — R-5W6NH summary omits the new single-line paste requirement and Wayland exception

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

Someone implementing paste from the summary could turn a copied line ending into an extra space in a password even on
Mac.

CONTRACT/terminal-links.md:34–36 covers only Wayland ordering. Lines 189–190 add a separate requirement to omit the
final line ending, with a gap specifically for external Wayland pastes. Substituting a space in every one-line field on
macOS satisfies the summary but violates the detail. Compare spec-lore/HISTORY.md:1295–1306 on ordering. Add the
line-ending requirement and scope of its exception to the summary, or give both a separate rule. This is a shared vendor
contract review observation, not a claim about a running field or an example dependency.

Suggested bucket: other, spec consistency only.

Confidence: confirmed by source.

Possible cover: R-5W6NH names the Wayland limitation, not the missing summary. May overlap the group owning the contract
edit.

Proposed drop: none

### window-1/l5 — R-5W6NH adds a single-line paste requirement invisible in its Wayland-only summary

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

A future clipboard change could follow the summary and still append a space to a copied password on macOS.

Synthesis confirms a contract issue in the vendor module’s pinned rule. CONTRACT/terminal-links.md:34-36 addresses only
Wayland timing. Lines 189-190 newly require removing the copied line ending in one-line fields except external Wayland
text. Delegating a password ending in LF to Kit on macOS meets the entire summary but violates this requirement, as
crates/gui/farhelm-gui/src/components/text_input.rs:1409-1413 explains and components/tests/text_input.rs:724-731
specifies. Add the obligation and exception to the summary or split them into their own rule. The present helper guards
this case. No observed runtime failure.

Suggested bucket: other, contract routing and review issue.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none

### patches-1/l2 — The paste rule’s summary omits the single-line field requirement and Wayland exception

`CONTRACT/terminal-links.md:34`

Commit `4807269dc35b24926d0978906709890a7981b099`

A maintainer following the paste summary can leave an invisible space at the end of a pasted password or address even on
a Mac.

R-5W6NH at CONTRACT/terminal-links.md:34–36 describes Wayland timing only. The new detail at :189–190 requires
single-line fields to omit a copied line ending and makes a specific exception for foreign Wayland text. Letting Kit
handle every paste would satisfy the summary but violate this requirement on macOS, as
crates/gui/farhelm-gui/src/components/text_input.rs:20–30,1409–1413 explains. The exception also omits the reason given
there (asynchronous reads bypass the hook and Linux desktop support is pending). Put both the obligation and exception
in the summary or a separate indexed rule and include the rationale in detail. This revises the lead after checking the
concrete downstream field behavior under the spec review’s summary requirement.

Suggested bucket: other, contract routing and correctness. The Mac hook already handles this case.

Confidence: confirmed by source and contract.

Possible cover: other reviewers of the same text-input port may identify the same rule.

Proposed drop: none

### patches-2/l4 — The paste rule summary hides the new trailing line ending requirement and Wayland exception

`CONTRACT/terminal-links.md:34-36,189-190`

Commit `4807269dc35b24926d0978906709890a7981b099`

A reviewer relying on the rule summary can approve a one-line paste that adds a space to a password or address even
where the app must strip the copied line ending.

vendor/CONTRACT.md:4 pins R-5W6NH during this upgrade. Its summary covers only timing. The added detail requires
stripping a trailing line ending except for another program’s Wayland text. A synchronous Mac paste of a value ending in
LF can meet every ordering condition and still insert a space, contrary to the detail and
crates/gui/farhelm-gui/src/components/tests/text_input.rs:724-731. Add the obligation and exception to the summary, and
explain the reason for the exception in the detail. This is a shared spec issue, not evidence of a Mac runtime defect.

Suggested bucket: other, spec coverage.

Confidence: confirmed from source.

Possible cover: adjoining clipboard group may also report.

Proposed drop: none.
