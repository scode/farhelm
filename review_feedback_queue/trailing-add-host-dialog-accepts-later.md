# The Add host dialog still accepts later double-clicks as answers to an agent approval

Reviewed commit: dd42987b59cdbbd764e67cf094c6053f35a59336

## TLDR

The second click of a double-click can still answer a waiting agent request through Add host. The card and the dialog
use different click rules.

## Details

Review agent-1/l5 at dd42987b59cdbbd764e67cf094c6053f35a59336

Static review of the incomplete fix. Under crates/gui/farhelm-gui/src, approvals/card.rs:1085 opts into
first-click-only. hosts/add.rs:1684-1713 and :1771-1787 make Add, Cancel and close without that option
(components/button.rs:487,1530-1542). After the shared pause Add invokes Allow (:1033-1053), dismissal invokes Deny
(:936-943), and approvals/host_add.rs:117-147 sends the same approval. See approvals/host_add_tests.rs:485-504 for the
armed dialog. Check later-click handling at these controls with a pending request and apply the same button and
dialog-close opt-ins. The existing operation key prevents duplicate sends but cannot filter a second click whose first
press did not send.

Suggested bucket: other. Established difference in click handling. No demonstrated layout transition causing unintended
approval or loss. Confidence: confirmed from source for button behavior. R-6V6DF says later clicks answer no approval
card, and R-3YG60 makes these dialog actions answers to that request. Synthesis clarification:
CONTRACT/agent-cli-launch.md:649-653 explicitly makes Add, Cancel and header close answers.
CONTRACT/agent-cli-approvals.md:108-110 says answer buttons “always ignore the second and later clicks of a
double-click”, but :577-581 and CONTRACT/keyboard-focus.md:37-40 describe cards specifically. The dialog is a separate
surface, so the gap in handling is confirmed, while extension of the card rule to this dialog is an interpretation.
components/dialog.rs:208-209 makes close filtering opt-in. The card test at approvals/region_tests.rs:525 onward is
armed and exercises only the card.

Possible coverage: R-6DGH0, R-3YG60
