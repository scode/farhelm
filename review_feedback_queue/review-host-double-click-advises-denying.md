# A double click on Review host… advises closing the request's own dialog, which denies the request

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent asks to add a host and the user double-clicks Review host…. The Add host dialog opens, and the card says that
another dialog is open, to close it first and then try again. That dialog belongs to this very request, and closing it
answers Deny: the request ends and the user's edits are lost. With two agents' host requests, the same advice makes the
user deny the first one.

## Details

Bucket: `other`. It follows a second press, no host is added wrongly, and the agent can ask again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-G4PW5 and R-XKQCM accept refusing instead of queueing. Neither speaks of the request's
own dialog or of the wording.

Location: `crates/gui/farhelm-gui/src/approvals/region.rs:369`

Region::answer (crates/gui/farhelm-gui/src/approvals/region.rs:364-378) sends every HostAdd Allow press to
hosts::add::open_for_agent, which first returns NotOpened::AnotherDialog for any open focus-taking layer
(crates/gui/farhelm-gui/src/hosts/add.rs:264-266) without looking at whose dialog it is. NotOpened::reason gives the
fixed words at hosts/add.rs:235-237. An agent's dialog closes through its dismiss hook, which answers Deny (hosts/add.rs
module docs, "Cancel, the header's close and Escape answer Deny"; R-DJJX6 in CONTRACT/agent-cli-launch.md says the
same). Region::card (region.rs:287-342) disables the answers only during the pause or while an answer is in flight, so
the button stays live while the dialog is open, and the region draws over dialogs by design (R-P1Y6J). R-G4PW5 asks for
a refusal with a reason that keeps the open dialog, its draft and the request; the refusal does keep them, but the
reason tells the user to do the one thing that ends a request. The tests cover only an ordinary Add host dialog as the
other dialog (host_add_tests.rs another_dialog_or_the_pause_keeps_the_dialog_from_opening) and only the start of the
sentence (each_refused_open_says_why_in_its_own_words). How to verify: by reading; or in a region test, press Review
host… on an armed host-add card twice and read the refusal line, then press Escape and see a Deny sent. Fix: when the
open dialog belongs to this request, leave the button unavailable or say the dialog is already open; when it belongs to
another agent's request, say to finish that one, since closing it denies it.

Reviewer's bucket suggestion: other. The card is followed only by a user who presses the button twice or has two host
requests, and the agent can ask again; no host is added wrongly. Confidence: confirmed from source, not run. Possible
cover: R-G4PW5 and R-XKQCM accept refusing instead of queueing, but neither speaks of the request's own dialog or of the
words.

A plain double click reaches this too, so the route is not only a deliberate second press. The shared button runs its
handler for every mouse click without looking at the click count (components/mod.rs:457-469). Opening the dialog changes
neither the waiting list nor the expanded request, so the 700 ms pause does not start again (answers.rs
`Arming::observe`), and the card stays where it was over the dialog. Read from source, not run.
