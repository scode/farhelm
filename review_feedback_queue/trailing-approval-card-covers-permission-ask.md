# An approval card can hide a permission request whose guard still runs out

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Farhelm's own approval cards float over the main area. If a tall one hides an agent's permission request, the request
still counts as on screen. After 0.4 seconds an Enter or 'y' in the empty prompt editor, or a click where the card just
disappeared, can approve a command the user has not been able to read.

## Details

Bucket: `highest`. The bucket rests on approving an agent's command without being able to read it. The overlap was
computed from layout constants and not seen in a drawn frame; if a drawn frame shows none, the bucket is `other`. The
landed plan `ask-bar-covered-guard.md` listed the other covers and did not mention these cards.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `questions-and-guards/l2` (findings log line 11); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3934`. Source and contract analysis only.

Commit: 7b73315e23e8141607a1162bd3d7c97de5ce06bb (#5961). The gap predates it; this commit defines what counts as
covered, in code and in R-N40W8, and leaves the approval cards out.

Details (source analysis, not executed): ask_uncovered (crates/gui/farhelm-gui/src/direct_agent/view.rs:3934-3939) tests
is_live, inert, layers::focus_layer_open and window activity. The approval region is not a layer: focus_layer_open asks
top_container, which walks stack.layers only (layers.rs:1937, 2020), while the region sits in stack.region
(layers.rs:2362). So a card over the bar neither stops nor restarts the guard, and record_options and presented check
only the options' own scroll viewport.

Keyboard: a card takes no focus when it arrives (R-GF2M4; approvals/region_tests.rs
an_arriving_request_takes_no_focus_and_enter_answers_nothing), so the prompt editor keeps it. Enter there runs
DirectAgentView::submit, which with an empty editor and ask_ready true calls answer_rendered with the picked option
(view.rs:3385-3405); y, a, n and digits go through ask_key, which has the same check. Neither knows about the card. A
user who presses Enter expecting it to act on the card in front of them sends the answer to the hidden request instead.
The cover does block the pointer (the region occludes), so a click reaches the bar only after the card goes, and then
nothing disarms the bar: the guard is already spent, while the 700 ms pause (R-6DGH0) protects only the cards.

Overlap: place() (approvals/region.rs:118-155) puts the region at most 660 px wide, centered in the pane, from t+12
below the pane top (t is the terminal area's offset under the tabs), with cap min(0.75*H, H-t-24). A card that fills the
cap ends max(12, 0.25*H-t-12) px above the pane bottom: under 180 px for the 760 px default window (bootstrap.rs:65) and
under 130 px at the 560 px minimum (bootstrap.rs:60), both before subtracting t. The ask bar is pinned above the editor
in the same pane and stacks up to 12 terminal lines of title and details (ASK_DETAIL_LINES), then the options, the key
hint, the editor and the status line, so a long action's title and first details are under the card. When the card's
fixed parts do not fit (R-AVDHZ, R-83KZX) the region takes the whole window height. Short cards do not reach the bar.

Spec: nothing promises that cards leave the ask bar visible. R-1Q5TH says only that approval cards 'stay usable' over
dialogs. R-GF2M4's summary says what the user did not start must 'never open over what the user is doing', but its
detail speaks of announcing and waiting, and cards do float. R-P3E9Z and R-AX2C9 set only the size and what shrinks.
R-AVDHZ says the region 'may then cover the session chrome'. R-WSGMQ says 'At ordinary sizes the rest of the app stays
usable while cards wait'. R-N40W8 requires the guard to be 'measured from an uncovered, visible presentation', but its
detail lists the covers as a reconnect card, an inert surface, or a focus-taking dialog, menu or popover. So the general
sentence is not met and the list is incomplete.

Verify: direct agent with a pending request whose action has many lines, push an approval with a long body, wait 400 ms,
press Enter in the empty editor. Fix: treat the bar as covered when the region's drawn bounds intersect it (or while any
card shows), disarm when that ends, and add approval cards to R-N40W8's list.

Suggested bucket: highest: it can approve an agent command without readable consent, and every step is in shipped code.
Confidence: likely; the geometry is arithmetic from the layout constants, and no drawn frame was observed. If a drawn
frame showed no overlap, the bucket would be other.

possible_cover: R-N40W8's list of covers, which omits this case but does not accept it. R-5NHH8 covers only a sub-second
window or a dialog behind another.

proposed_drop: none
