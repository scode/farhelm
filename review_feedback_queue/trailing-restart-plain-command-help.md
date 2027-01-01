# Restart help no longer explains that the command was launched without an agent type

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Someone who ran a known agent as a command sees that Restart is unavailable but no longer learns which launch choice
caused it.

## Details

Review report commands-2/f3 on ae010c88b28ad3f4e8b17ffe2cf39a664f9f1cb9

Corrected the card call site and confirmed the actual field name at
crates/gui/farhelm-gui/src/launcher/view.rs:3757,3796 and “None” at :3705-3707. CONTRACT/session-view.md:136-138,637-642
(R-46TP5) requires a specific reason and explicitly distinguishes an absent declaration from omitted Resume.
crates/gui/farhelm-gui/src/session_list/restart.rs:276-278 now says “Farhelm can't resume this plain command, so Replace
starts it over”. “Plain command” is not the name of the launch setting and the sentence repeats the outcome. Compare the
former explanation and the Command tab's wording at launcher/view.rs:3833. The adjacent Restart with item only mentions
the missing resume command (launcher/entry.rs:512-518). Trace the shared clause to
session_pane/header.rs:301-309,1587-1591 and session_pane/card.rs:353-357. Explain “This command was started without an
agent type, so Farhelm can't resume it. Replace starts it over.” That satisfies R-6PA0Z without calling the program an
agent or mentioning a conversation. Update the literal check at session_list/restart.rs:1043-1052 and adjust
session_pane/card_tests.rs:207-226 to reject misclassification rather than every occurrence of “agent”.

Suggested bucket: other, lost diagnostic specificity only. Confidence: likely, depends on whether the undefined term
“plain command” alone counts as identifying the missing declaration.

Possible cover: R-6PA0Z limits wording but does not prohibit naming the missing field

Proposed drop: none
