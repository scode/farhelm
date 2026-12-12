# Changing Control mid-click can join two mouse gestures into a tunnel open

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

Changing Control mid-click on a Mac can combine two separate gestures into one unintended tunnel open.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l28`, log line 86, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:608-629,659-683,743-771`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f at pin f677bd92fbe8e8a2e05117c293808c31e9ce5f61

TLDR: A Mac user can end one press and start a secondary click on the same link, yet Farhelm can combine the two into a
tunnel open using the first click’s disclosure.

Details: vendor/gpui-pre-macos/src/events.rs:104-115,157-204 reads button number and modifiers independently on down and
up. src/window.rs:2908-2926,2942-2961 maps button 0 plus Control independently on each event to Right. With no pointer
travel, a primary press on a disclosed link followed by a release while holding Control leaves the pending press and
dragging flag intact. direct_agent/view.rs:2006-2025,2785-2801 at the reviewed commit (2589-2609,3551-3567 at tip)
handles only Left up. The popover has closed on the first press, and links.rs:345-373 retains it as current because the
press is pending. A subsequent Control-left down counts as Right, so capture_press at 608-629 resets the scratch
visibility but not self.press, and pressed at 659-683 does not replace it. Releasing that button with Control up and
only Cmd held delivers a Left up. Lines 743-771 take the old press’s visibility and the new release’s modifiers and
dispatch immediately under existing consent (terminal/tunnels.rs:407-409). No tab switch or cover needed.

R-NFHM0 (direct_agent/INTERNALS.md:445-452 at tip) requires visibility at the press and R-99F5K
(direct_agent/CONTRACT.md:205-217) requires Cmd-click, not separate halves of unrelated gestures. Cancel a pending
action on an intervening button event and end the drag on mismatched release.

Check the translated native button pairs, not just synthetic modifier values.

Bucket highest for unintended remote open under Mac localhost trust.

Confidence confirmed from independent edge mapping in shipped source, conditional on button 0 events with the stated
changing flags. No execution or downstream harm claimed.

possible_cover: related to l3 but distinct native event path, works while the transcript remains continuously rendered.
proposed_drop: false. No exception for combining gestures.
