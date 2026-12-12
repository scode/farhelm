# The tunnel rules omit the setting that gives web clicks to the terminal program

Reviewed commit: 15dfec7d3947ce15fb3031627d42efb60defb2b5

## TLDR

The rules say Farhelm opens web links and offers tunnels even when the user chose to pass clicks only to the terminal
program. That setting applies to terminals. Directly integrated agents’ transcripts handle their own clicks.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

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
