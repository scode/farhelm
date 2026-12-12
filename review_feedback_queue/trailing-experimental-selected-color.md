# Selected experimental badges lose the required warning color

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

A selected experimental agent loses its warning color.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `badge/badge2`, log line 6, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/components/warn_badge.rs:14-25`

Reviewed commit 6332794c6ee38d27ce286970b8961bb945124be5 (helper introduced at
ffa9941388ef27eeee81a8ce00703c18ca126a1d). TLDR: The warning turns white on a selected agent or highlighted result in
either theme.

Details: crates/gui/farhelm-gui/src/components/radio_group.rs:1098-1102 passes the chosen state and
crates/gui/farhelm-gui/src/launcher/view/search.rs:1219-1242 passes the highlighted state to warn_badge. That branch
takes white on_fill with translucent white border and wash (crates/gui/farhelm-gui/src/theme.rs:64-66,286,382),
bypassing warn and warn_badge_bg. CONTRACT/launcher-composer.md:41-42 R-QXVGM requires “experimental-agent badges and
callouts use yellow” and CONTRACT/direct-agents.md:18-21 R-X7A0R says “an amber Experimental badge”. Neither detail
accepts a selected-color exception. Use an opaque warning background with contrasting ink on selected rows and chips, or
explicitly agree and document an inverse exception.

Check both themes at rest and selected. Intentional contrast accommodation in code lines 14-16, no claim of unreadable
text.

Bucket other, only color is lost.

Confidence confirmed by source, no runtime check.

possible_cover none. proposed_drop false, basis no exception in either rule.

**bucket** — other

**confidence** — confirmed

**possible cover** — null

**proposed drop** — false
