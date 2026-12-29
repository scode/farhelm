# The keyboard menu puts focus on disabled permission choices instead of the named explanation

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

The keyboard menu puts focus on disabled permission choices instead of the named explanation

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/l11 at `crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:1053–1076`.

crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:1053–1076 R-A06TZ (CONTRACT/keyboard-focus.md:1066–1070)
requires a named scroll stop when no row is enabled. Busy Codex supplies an unavailable reason
(crates/farhelm-supervisor/src/direct_agent/codex.rs:1180–1194). The catalog retains rows
(direct_agent/slash.rs:458–481,1078–1082,1459–1462). The focused panel builds a stop per disabled row
(settings_menu.rs:542–548,744–768,804–811), with no visible highlight, and only supplies the named region for an empty
list. Compare tests/slash_menu.rs:156–187 with tests/strip.rs:2320. Preserve readable rows but use the named scrolling
region and focus it when every row is unavailable. Verify the initial focus role, name and scrolling for a busy agent.
Revision: The Codex offer keeps all three choices or a single current choice even with an unavailable reason at
crates/farhelm-supervisor/src/direct_agent/codex/policy.rs:417–427,448–463. This establishes a nonempty disabled menu in
production.

Reviewer priority — other, keyboard and accessibility mismatch, page scrolling still available Confidence: confirmed by
source inspection only.
