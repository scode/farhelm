# Every table in an agent's history is a stop on the way to the prompt

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a long session in which an agent drew twenty tables, a keyboard user tabs from the controls above the session
toward the prompt. Focus goes to the oldest table's Copy table button, then to the next, for twenty presses or more, and
the transcript jumps to each table in turn. They lose their place at the newest output. Going backwards past the
transcript passes the same stops.

## Details

Suggested bucket: `other`. It needs a session with many tables, and choosing a session puts focus in the prompt
directly. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

Each complete table gets a button that can take focus (`direct_agent/view.rs:7622-7700`), and each table wider than the
pane gets a second stop for scrolling it sideways. The toolkit adds a drawn element to the tab order without asking
whether it is scrolled out of view (`vendor/gpui/src/elements/div.rs:2673`), and focus on the button scrolls the
transcript to it. Main has since stopped drawing rows far from the view, but it still always draws every table's tools
and scrollbar, so nothing changes here.

On a Mac with default settings plain Tab skips buttons (R-HHRNV), so only the wide tables are stops there. On Linux, or
with the Mac's Keyboard navigation setting on, both are.

Possible cover: R-7Q1B1 (`direct_agent/INTERNALS.md`) puts "a Copy table button for each complete table" in the tab
order. It names no limit and does not accept a long walk. For folds the same rule rejects "hundreds of stops between the
editor and the rest of the window".

Verify by counting the tab stops of a transcript with many tables. Fix: make only the tables in view stops, or reach a
table's controls by keys inside the transcript's one stop. The rule needs the same change.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
