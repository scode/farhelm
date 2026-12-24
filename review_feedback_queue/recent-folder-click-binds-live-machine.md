# Clicking a recent folder ties it to the machine the host names at the click, not the one that offered it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Recent folders are meant to stay tied to the machine they came from, so Launch can refuse when the host entry later
points elsewhere. If the entry changes to another machine just before a click on a recent folder is handled, the old
machine's folder is recorded as belonging to the new one. A Launch at any later time then starts the agent in the
same-named path on the wrong machine.

## Details

Bucket: `high`. The recorded installation is wrong for good, so a later Launch can start an agent on another machine
without the refusal. Reviewers split between other (window under one frame) and high; rarity does not lower a bucket. It
would be highest only if damage to work there counted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-2/f5`, `gui-launcher-form-4/f4`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-5NHH8 ('An action taken in the sub-second window before the screen updates ... may be
carried out as delivered (accepted)') accepts the early pick. It does not say the pick may be recorded against another
installation, which outlasts the window, and R-CK99T asks for the frame's installation. The sub-second race filter
excludes acting on the wrong machine.

Location: `crates/gui/farhelm-gui/src/launcher/view/folder_list.rs:261`,
`crates/gui/farhelm-gui/src/launcher/view/history.rs:389`

draw_folder_rows gives each row's click handler only the FolderChoice, a bare path. choose_folder (folder_list.rs:261)
passes it to Launcher::take_history_folder (view/history.rs:389-395), which binds it to
Install::of(self.chosen_host(cx)), the live row, without checking that the path is still offered. The other two surfaces
refuse in the same moment: a search folder row is stale unless the live launch_history still holds the path
(view/search.rs:499), and a recent setup is stale unless recent_offered (view/recents.rs, recent_refusal). Both work
because launch_history compares the answer's key with the live row (view/history.rs:404-411) and so returns nothing as
soon as the row changes. R-CK99T (launcher/recents/CONTRACT.md) says 'The recorded installation comes from the frame or
keypress that offered the pick', and R-GTHSB extends the binding to this dropdown.

Reach: the host push must be handled after the frame the user clicked was drawn and before the next draw, a very short
window. As read, the keyboard path is not affected, because the draw before the key drops the highlight.

Test gap: folder_default_tests.rs::a_recent_folder_from_the_folder_list_refuses_launch_on_a_retargeted_host retargets
only after the pick, so it cannot fail for this;
search_view_tests.rs::enter_refuses_a_folder_from_the_previous_installation covers the search box only.

How to verify: follow the click handler to history.rs:390.

Fix: carry the drawn installation in FolderChoice::Recent and bind to that, or refuse a path launch_history no longer
offers, as the siblings do.

Confidence: confirmed by source for the binding; the timing was not run.

Possible cover: R-5NHH8 accepts that an action in the sub-second window before the screen updates 'may be carried out as
delivered', and R-WRWWN applies that to search results. They accept the early pick. Neither says the pick may be
recorded against another installation, which outlasts the window, and R-CK99T is the more specific rule. A triager could
still read R-5NHH8 as covering this.

folder_moved then compares the new installation with itself and passes (draft.rs:1202-1211). One reviewer rated this
likely rather than confirmed; the unverified premise is that GPUI can deliver a click to a row drawn before the host
push without redrawing first.

A drop was considered on R-5NHH8, which the maintainer confirmed on 2026-10-10. Against it: what outlasts the window is
a wrong record of where the folder came from, which disables a refusal on a Launch pressed later on a fully updated
screen.
