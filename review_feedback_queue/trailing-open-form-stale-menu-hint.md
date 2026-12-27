# Keyboard activation of Answer can leave menu key help on the first standalone strip under the open form

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

Opening a waiting question by keyboard can draw the command shortcuts under it even though the editor has given up the
keys.

## Details

The independent check confirmed that the guidance is transient, but found no rare timing requirement for showing it.

### Evidence at the reviewed revision

The independent check confirmed that the guidance is transient, but found no rare timing requirement for showing it.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/l15` at `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:662–675`.

Within crates/gui/farhelm-gui/src/direct_agent, CONTRACT.md:698–701 requires no hint under an open form. With no
settings or queue and a visible slash menu, Shift+Tab leaves it open (tests.rs:18010–18031, view.rs:10323–10331).
Without a permission request, Answer is a tab stop activated by Space (view/question_dock.rs:1147–1165,
../components/button.rs:29–32). Unlike a pointer press this does not dismiss the floating menu. Engagement at
view/question_dock.rs:720–737 removes the rendered editor (view.rs:8879), retaining its state for slash_shown
(:5150–5181). On this draw view/prompt_strip.rs:662–675 checks menu membership before the form and :507–514 draws its
hint. view.rs:10177–10199,10410–10411 draws that strip standalone. The missing tracker (:10265–10275) closes the menu
only after keyed state release (../layers.rs:596–610,1158–1165), too late for this draw. Tab completion already requires
editor focus (view.rs:5601–5609). Check the first frame before anchor cleanup. Gate the hint on !dock_open() while
preserving the minimized exception.

Suggested bucket: other, transient incorrect help.

Confidence: confirmed from source for frame construction, actual presentation before redraw unobserved.

Possible cover: R-P8XKC covers a drawn menu with a minimized form. R-QHC43 explicitly excludes hints under an open one.

Proposed drop: none
