# Pointer movement does not move the slash menu’s Enter target

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Enter can act on a different command from the one under the pointer.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l20`, log line 64, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:813-827`

TLDR: Moving the pointer over a different command changes its hover color, but Enter still runs the prior keyboard
selection, initially clear.

Details: CONTRACT/keyboard-focus.md:109-115,134-138,525-529 R-9GM3R and R-ZQNZD specify “one highlight, set by whichever
moved last (pointer or keys), and Enter acts on it”. The slash menu uses non-focusing listbox rows
(slash.rs:704-709,813-827). components/option_row.rs:30-33,197-216 changes paint only and calls back only on click.
view.rs:1509-1513,1619-1634,1233-1242 instead uses arrows or default index zero (slash.rs:250-257,311-330,439). With no
arrow, the accent remains on clear even as a different row gets hover paint. Tip view.rs:2019-2053 can discard queued
work.

Bucket high because loss in this path would require misunderstanding a still-visible accent. Offscreen dispatch is
separately l9. Reconcile whether this explicit command menu is to follow the menu rule, and if so route real pointer
motion into the same selection with shown-highlight protection.

Check pointer then Enter without clicking.

Bucket: high.

Confidence: likely, depends on classifying this nonfocus listbox as the command menu R-QHC43 calls it. Source analysis
only, no execution.

possible_cover: R-W4PPP CONTRACT/keyboard-focus.md:571-579 distinguishes suggestion lists and menus for scrolling.

R-51AQN names a menu of option rows and provides no explicit pointer exception. proposed_drop: false. Basis: cited
source and contract above. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: R-QHC43
CONTRACT/direct-agents.md:48-51 calls it a “non-focusing command menu”.

R-X9JFN layers/CONTRACT.md:352-357 distinguishes the launcher's floating lists from this menu.

R-1A6DV components/CONTRACT.md:238-242 specifies keyboard reach through the field, without a pointer exception. The
control behavior is established at option_row.rs:162-175,197-216 but classification under R-9GM3R still has the listbox
caveat.

R-2J825 CONTRACT/keyboard-focus.md:517-521 covers near-simultaneous movements only. The mismatch survives a pause. Keep
likely high. A mistaken interpretation of visible accent is still required for loss here, unlike l9.
