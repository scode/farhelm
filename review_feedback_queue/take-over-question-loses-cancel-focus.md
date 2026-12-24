# Clicking empty space in the Take over host question moves focus off Cancel, so Enter takes over

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Add host finds that another Farhelm owns the machine, it asks whether to take it over and puts the keyboard on
Cancel. Clicking the question's own text or empty space moves the keyboard off Cancel to the dialog as a whole, and
Enter then means Take over, which moves the host and its sessions here and cuts off the other Farhelm. The other host
questions keep the keyboard on the control in use after such a click. The question about discarding unsaved host
settings has the same omission.

## Details

Bucket: `high`. An Enter the user expects to press Cancel can take a host and its sessions away from another Farhelm.
The reviewer said other, because it takes a click inside the question and then Enter, with the text in view, and the
other Farhelm can take the host back. Taking over this machine's local host also removes the credential files the other
Farhelm delivered (R-QXX9C), so the higher bucket is used.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-prompt-operations-1/f8`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-K8WN2's known-gaps list names Rename, tab close, the interrupted card's Replace question
and the host update confirmation, not these two. R-JM7S7 accepts Enter on a dialog container as its main action, so the
defect is the missing flag.

Location: `crates/gui/farhelm-gui/src/hosts/add.rs:653`

ask_takeover (crates/gui/farhelm-gui/src/hosts/add.rs:602-664) builds its question with .starts_on_cancel() at 653 and
without .keeps_focus_on_empty_click(). ask_discard in crates/gui/farhelm-gui/src/hosts/settings.rs:1211 does the same.
Per crates/gui/farhelm-gui/src/layers.rs:815-822, a click on empty space in a dialog without that flag focuses the
dialog container, and Enter then presses its main action, which for a question is its confirming answer. The setup,
uninstall, remove and lifecycle suspend host questions all set the flag, with a comment citing R-K8WN2 for 'the dialogs
that share the host and Settings installer'; the Add host dialog (hosts/add.rs:368) and the host settings dialog
(hosts/settings.rs, the Dialog it opens) set it too. R-K8WN2's detail (CONTRACT/keyboard-focus.md:479-491) names as
known gaps only Rename, tab close, the interrupted card's Replace question and the host update confirmation, so these
two are not recorded exceptions. R-T95MM makes Take over an explicit user action. R-JM7S7 accepts Enter on a dialog
container as its main action, so the defect is the missing flag and not the Enter rule. How to verify: by source,
compare the two builders with their siblings; by test, extend hosts/add/tests.rs
a_discovered_owner_requires_takeover_confirmation to click the summary text after the question is shown, assert focus is
still prompt-cancel, press Enter and assert no take-over command. Fix: add .keeps_focus_on_empty_click() to both.

Reviewer's bucket suggestion: other. Two deliberate inputs (a click inside the question, then Enter) are needed while
the question's text is in view, and a user pressing Enter there is usually answering it. The consequence of Take over is
on the other Farhelm's access and can be reversed by taking the host back; the discard question loses unsaved settings
drafts only.

Confidence: likely. Unverified premise: that these two questions count as 'dialogs that share the host and Settings
installer' under R-K8WN2, as the code comments on every sibling assume. The focus behavior is read from source and was
not run.

Possible cover: R-K8WN2's known-gaps list covers other dialogs, not these.
