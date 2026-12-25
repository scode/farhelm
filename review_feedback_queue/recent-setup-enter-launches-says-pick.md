# Enter on a highlighted recent setup starts a session although the launcher says it only picks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In New, a user presses Down to a recent setup, meaning to change its folder or add a prompt. The list says "↑ ↓ to move,
⏎ to pick". They press Enter, the launcher closes, and an agent starts at once in the old folder with the old permission
mode. Enter on a template in the same list only fills the form, and so does clicking the same recent setup.

## Details

`take_start_row` (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:138-168) fills the form and, when the pick
came from the keyboard, calls `press_at` (line 160). Templates go to `take_search_row`, which only applies them. One
hint covers both kinds of row (`navigation_hint`, crates/gui/farhelm-gui/src/launcher/view/search/start.rs:451-466,
accessible name "Up and Down to move, Enter to pick"). The highlighted recent row and the highlighted template row carry
the same bare return symbol (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:335 and 817). The typed results
already word it: there the mark reads "⏎ Fill" (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:613).

The command box keeps its "⏎ launches" chip while a row is highlighted
(crates/gui/farhelm-gui/src/launcher/view/search.rs:772-778). That is right for a recent setup, wrong for a template,
and contradicts "to pick" next to it. A form filled from a recent setup says "Change anything below before launching.",
which someone using the keyboard never gets to do.

`a_click_fills_and_enter_launches` in recents_view_tests.rs pins the behavior. A host that asks before YOLO still asks.

A fix would mark the highlighted recent setup "⏎ Launch" and a template "⏎ Fill", and make the hint and the chip follow
the highlighted row. Alternatively Enter could only fill in both cases, which would change R-Q6GC6.

Confidence: confirmed from source and the existing test. Bucket: `high`; a common keyboard path starts an unwanted
session because of the words on screen. R-Q6GC6 and R-X617Z specify that Enter launches a recent setup and applies a
template. Neither mentions or accepts the "to pick" wording. This finding came from the whole-product user-experience
review and was read from source, not run.
