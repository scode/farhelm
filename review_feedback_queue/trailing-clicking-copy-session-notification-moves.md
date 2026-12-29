# Clicking Copy in a session notification moves keyboard focus to the entries instead of preserving it

Reviewed commit: a413346909b9bef841fe882015840315bfcf6ad8

## TLDR

Clicking a conversation or container ID copy button can move the keyboard user's place in the bell list. The next Tab
starts from the entries instead of the previous control.

## Details

Review focus-1/l5 at a413346909b9bef841fe882015840315bfcf6ad8 (interaction with the scroll stop introduced by
3b9f04f40633781f263fc7032ad20b96bc634b8e).

Under crates/gui/farhelm-gui/src, notices_bell.rs:389–399 starts focus on the panel. Tab to a Copy button and click a
different Copy button. At :695–711 Copy uses keeps_focus_on_press. components/button.rs:1563–1577 and focus.rs:1637–1655
leave focus alone on the button but do not stop the press bubbling. vendor/gpui/src/elements/div.rs:162–171 and
vendor/gpui/src/window.rs:4135–4137,7198–7207 still run the parent's custom handler. notices_bell.rs:585–592,823–839 and
components/mod.rs:846–890 give the enclosing entries OnPress::Focus. focus.rs:2479–2508 returns false when the focused
sibling was not under the press, so :1650–1655 moves focus to the entries. Also occurs from initial panel focus. R-NEB0H
and R-1E79V in CONTRACT/notifications-notices.md require retention. notices_bell/tests.rs:248–301 only activates by
Enter. Check a pointer click with focus on a different Copy and assert its handle stays focused. Stop the button's press
from reaching the enclosing focus handler while preserving click activation.

Suggested bucket: other, a lost keyboard position. Confidence: confirmed by source, no runtime observation.

Possible coverage: notify the reviewer of #6843 of this cross-commit interaction.
