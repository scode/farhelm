# The transcript rules leave gesture safeguards out of their summaries

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

The link rules omit gesture safeguards and the terminal setting that gives clicks to the program.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### The transcript rules leave gesture safeguards out of their summaries

Reviewer `link/l10`, log line 23, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:47-48,252-264`

TLDR: A future change following the transcript summaries could treat a drag as a click or silently ignore a blocked
click.

Details: crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-NFHM0:47-48 describes recognition, layout and file
routing only. Lines 252-254 add the any-window jitter and inert cancellation obligations in detail alone. Lines 256-264
lead with an unconditional as-printed open, then re-specify the particular helper calls, parameters and stacking already
in links.rs:255-256,364-373,703-717,768-774 and view.rs:2742-2759. Similarly direct_agent/CONTRACT.md:40-43 R-99F5K
conditions opening on visibility but leaves the explicit refusal explanation solely at 140-141.
.agents/spec-compliance-review.md:220-230 requires conservative summaries and puts implementation mechanisms in code
documentation. Put the cancellation and refusal requirements in the summaries or point directly to their details,
qualify the opening sentence and retain the invariant instead of helper inventory. Other, confirmed by source
comparison. No immediate runtime impact claimed.

possible_cover: details spell out the exceptions, but summaries don't point to them. proposed_drop: false.

### The revised plain-click rule omits the terminal’s program-only setting

Reviewer `link/l17`, log line 39, reviewed `15dfec7d3947ce15fb3031627d42efb60defb2b5`.

Location — `CONTRACT/open-url-and-tunnels.md:49-56,226-238`

Reviewed commit: 15dfec7d3947ce15fb3031627d42efb60defb2b5 (also R-EAST9 at dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f)

TLDR: The rules say plain clicks open in the desktop app and remote terminal links offer a tunnel even when the user has
told Farhelm to leave web clicks to the terminal program.

Details: R-6D18Q:49-50,226-229 and R-EAST9:54-56,236-238 do not qualify the terminal case.
CONTRACT/terminal-links.md:48-53 R-VSRPH, R-MMYJW and R-8W33D explicitly support pass-through only.
crates/gui/farhelm-gui/src/terminal/attached.rs:2639-2641 returns before opening, and 2848-2852 with
terminal/tunnels.rs:377-379 suppresses the offer. direct_agent/links.rs:255-256 deliberately passes false. Qualify the
statements as describing web clicks Farhelm handles and reference R-VSRPH and R-99F5K.

Check both summary and detail for consistency with that setting. Other, confirmed contract conflict, not a runtime
regression.

possible_cover: opening URL scope at lines 8-11 refers terminal clicks to terminal-links, so file links are outside this
rule and the intention is likely to describe opener ownership only. proposed_drop: false for unqualified web clicks
because standalone summaries must be conservative.
