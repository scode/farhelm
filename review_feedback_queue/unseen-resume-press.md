# A press begun before the unavailable card shows Resume can start the host on release

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A click begun on empty space can resume a suspended host without an intentional press on Resume.

## Details

### Source from `host-status/l7`

Change under review: 9d10aa893ed53a312162ec4014edeb2922a392d6 (pre-existing gesture handling retained in the changed
Resume button)

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:637`

In crates/gui/farhelm-gui/src/session_pane/unavailable.rs:604-650, consider a suspended-host push that draws Resume
before the frame is presented. vendor/gpui/src/elements/div.rs:3119-3145,3262-3299 stores the down, refreshes and calls
the handler on release over the same button. components/mod.rs:493-497 forwards that click. After presentation
prompt.rs:1265-1275,1291-1305 admits shown() even though the press began earlier. The selected session and available
offer still match (session_list/availability.rs:342-372), so Resume goes through. Unlike c1 this is about the start of a
gesture, not the identity selected by the handler. Use shown_before_press(cx) and cover a down before presentation and
up after it alongside session_pane/environment_tests.rs:405-407.

Suggested bucket: other, narrow unintended host start with no established work loss. Confidence: confirmed by source
only.

Possible cover: hosts/l9 concerns separate settings buttons. R-DT3YT and R-TS3VJ in prompt/CONTRACT.md:185-205 require
presentation.

Proposed drop: none
