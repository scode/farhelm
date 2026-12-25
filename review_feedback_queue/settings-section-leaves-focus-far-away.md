# Choosing a Settings section leaves the keyboard far from its page

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A keyboard user opens Settings, moves to Appearance and presses Enter. The page appears. They press Tab to get to the
theme choice and land on Terminal, then Voice, and so on through every section below, the pages for places and every
agent, before the first control of the page. That is 22 presses from Appearance, and more with custom agents. Every
section they visit costs the same walk.

## Details

Suggested bucket: `other`. It is tiring on every visit, but nothing is out of reach, and searching for a setting by name
helps those who know its words. Confirmed from source. On a Mac with default settings plain Tab skips buttons (R-HHRNV).
That case was not worked out.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The section button shows the page and does nothing else (`settings/frame.rs:417-421`). `show` (`settings.rs:1084-1110`)
moves no focus. The list holds 13 pages, 10 agents and Add custom agent, each a tab stop of its own, with no arrow keys
between them. A test pins that focus stays on the button.

The old app moved focus to the page's heading for this reason. A note in `settings.rs:60-64` records that this was
dropped because focus inside a dialog can only go to a control.

Possible cover: R-EV4ZQ says that the section buttons "follow the platform's normal Tab rules". It specifies this
without mentioning the length of the walk.

Verify by counting the presses. Fix: make the list one tab stop in which the arrow keys move, so that the next Tab
enters the page. The alternative is to move focus to the page's first control when a section is chosen by keyboard.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
