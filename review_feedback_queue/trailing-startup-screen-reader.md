# Screen readers miss the startup header and the reason the editor disappeared

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Screen readers miss the startup status and why the prompt editor disappeared.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r28`, log line 89, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:2567-2604,3477-3486`

TLDR Screen reader users can miss that the agent is starting, failed setup, or lost its connection, including why they
can no longer enter a prompt.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:2567-2604 renders the phase and progress as strings in
unlabelled divs. :3477-3486 renders closed.line() the same way. The IDs and debug selectors are insufficient.
Cargo.toml:262,294 uses vendor/gpui-pre, whose src/element.rs:445-450 requires both an ID and role.
src/elements/div.rs:1956-1962 uses only the explicitly set role, and src/elements/text.rs:306-336 turns String into an
ID-less SharedString while a static str stays a bare string.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI view.rs:2689-2705,2714-2744,3622-3630 remains the same.
CONTRACT/keyboard-focus.md R-R6TZG:161-165 requires “All consent, warning and status text shown in the desktop app is
exposed to assistive technology”.

R-0STE1 CONTRACT/direct-agents.md:118-133 and R-F20D9 GUI CONTRACT.md:248-263 at tip identify the new status. Add
accessible roles and names to these elements and check the actual accessibility nodes across startup, failure, loss and
exit. The separate ready row uses HostSentence (tip :3195-3205 and src/host_text.rs:899-902,947-956), so it can still be
available. No claim that all diagnostics disappear. Distinct from slash/l36 in a different control.

Bucket high for loss of routine status and failure guidance for users relying on assistive tech. Confirmed by source
only, no screen reader run.

possible_cover none. proposed_drop false. vendor/gpui-pre/src/elements/text.rs:256-262 confirms that the static closed
line has no ID either. The same contract applies even with the right words visible on screen. At review GUI
direct_agent/tests.rs:4877-4899 asserts painted header strings and the model gutter tone, not an accessible role and
name. Contrast CONTRACT/keyboard-focus.md:167-169 naming the existing status announcement test. A node assertion can
cover the missing state without relying on timing.
