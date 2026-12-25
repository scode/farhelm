# Dialogs give no sign that more text lies below the visible part

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a dialog holds more than fits, nothing says so. In Settings at the default window size, options below the visible
part can go unnoticed. In a small window the list of sessions a bulk Delete will affect, the details of a configuration
import or the risks of a tunnel can be cut between two lines and look complete. The user answers the question having
read only part of it.

## Details

The dialog frame (`crates/gui/farhelm-gui/src/components/dialog.rs`) scrolls its body (line 519), its pinned notices,
which are capped at 24 percent of the window's content height (lines 71 and 644), and in a very short window the whole
card (line 702). All three use the toolkit's plain scrolling, which paints no bar. The shared scrollbar
(`crates/gui/farhelm-gui/src/components/scrollbar.rs`) is used only by the terminal and the direct agent's transcript.
Settings asks for a height of 780 (`crates/gui/farhelm-gui/src/settings.rs:202`), while the default window is 760 high,
so its sections overflow in ordinary use.

Questions whose bodies are lists or long warnings include the bulk actions
(`crates/gui/farhelm-gui/src/session_list/bulk.rs:1612`), the configuration import
(`crates/gui/farhelm-gui/src/settings/transfer.rs:899`) and the tunnel risks
(`crates/gui/farhelm-gui/src/terminal/tunnels.rs:1078`). An ordinary bulk Delete names the number of sessions in its
title. The most destructive one does not: when it also deletes whole sandboxes or containers, the title is "Delete
marked sessions and whole environments?" (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1549-1553`), and which ones
go is only in the rows that can be cut. When an action is refused, the reason can also be the part out of view.

The shared scrolling box (`crates/gui/farhelm-gui/src/components/scroll_box.rs:150`) has the same gap in three other
places: the list of hosts that use a recipe in the recipe editor
(`crates/gui/farhelm-gui/src/settings/recipes/editor/users.rs:235`), longer voice messages
(`crates/gui/farhelm-gui/src/voice/overlay.rs:243`) and the messages under the launcher's command field
(`crates/gui/farhelm-gui/src/launcher/view/search.rs:890`). Nothing is consented to there, so on their own they would be
`other`.

Fix: draw the shared scrollbar, or a fade at the edge, on any dialog region with content out of view, and in the shared
scrolling box. Main gained a related mark after the reviewed commit:
`crates/gui/farhelm-gui/src/components/more_mark.rs` says how many lines an approval card still hides. Its documentation
describes the same problem.

Suggested bucket: `highest`, uncertain. The text that can be cut without a sign is what the user consents to: which
sessions and whole environments a bulk Delete destroys, what a configuration import replaces, what a tunnel exposes. A
cut list that looks complete can hide part of a permanent loss from the person confirming it. If triage holds that text
which can be reached by scrolling counts as shown, this is `high`, since nothing happens without the user's own answer.
Confidence: confirmed from source that no sign is drawn. How often each question overflows was not measured.

Possible cover: the filter "Dialog explanations out of view but reachable by scrolling"
(`review_feedback_queue/FILTER.md`) covers text out of view in an unusually small window or with unusually large
content. This finding is about the missing sign, which also affects Settings at the default size. R-GN61V
(`crates/gui/farhelm-gui/src/components/CONTRACT.md`) says the body scrolls. `approval-refusal-reason-below-fold.md`
records one refusal out of view. A centered question's refusal is now shown above its buttons (plan
`config-transfer-is-safe`).

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
