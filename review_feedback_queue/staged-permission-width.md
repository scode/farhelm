# A narrow pane can hide Next turn for staged Codex permissions despite conflicting layout rules

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

A staged permission can look current in a narrow pane. The rules disagree on whether the visible timing cue must
survive.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/l10 at `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:881–901`.

Revision after independent drop review. Retain this disputed contract interpretation.
crates/farhelm-supervisor/src/direct_agent/codex/policy.rs:428–432,448–454,468–477 supplies an undispatched Next turn
choice. In crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:1384–1398 the staged value takes precedence.
Lines 778–794 sum all qualifier widths, 881–901 compute a single show_timing flag against the minimum widths including
the agent, and 1123 suppresses every qualifier when that combined budget fails. Lines 207–218 retain spoken timing.
CONTRACT/direct-agents.md:1310–1317 requires the staged permission with “Next turn” and says “Where it fits” only for
Model and Effort. CONTRACT/harness-codex.md:291–294 says “A staged permission shows Next turn even when idle” (R-072SE).
INTERNALS.md:127–132 gives the product precedence in a conflict. Verify by following a staged permission through the
compact fit branch with simultaneous model timing and comparing the rendered and spoken labels. GUI
direct_agent/tests/slash_menu.rs:121–135 checks timing metadata and tests/strip.rs:737–755 covers compact omission for
an unconfirmed model. Neither establishes visible permission timing. Clarify the product rule and reserve permission
timing independently if mandatory, with a narrow-strip assertion.

Reviewer priority — other, visual ambiguity under width pressure. Confidence: confirmed by source for the shared
omission branch and differing contract wording. Whether omission violates the intended product requirement is disputed.
No runtime observation or measured threshold.

Possible overlap — approval-ui/l2 and my earlier reading apply R-F20D9,
crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:979–985, “If the qualifier still won't fit, omit it. Keep all labels
whole, Permissions and the queued count in place.” I still consider that a plausible narrow layout exception under
R-765KA (CONTRACT/global.md:20–21,128–133). It does not expressly identify permission timing, so it cannot conclusively
settle the product-specific wording. Explicit product guidance on compact permission timing would resolve this.
