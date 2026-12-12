# Narrow search can make different experimental templates and past models look identical

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

Long experimental template names and model IDs can look identical in narrow search results, even on hover.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `badge/badge10`, log line 38, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/search.rs:1117-1128,1233-1240`

TLDR: In a narrow launcher, two long template names or past model IDs that differ at the end can show the same text and
tooltip. A user can pick the wrong draft settings.

Details under crates/gui/farhelm-gui/src: launcher/search.rs:349-361 puts the full name or model ID before the agent and
:450-456 gives all experimental choices of each kind the same help. launcher/view/search.rs:1117-1128,1233-1240 now
reserve a nonshrinking badge and apply truncate() to the entire remaining title. Previously the narrow title had no such
wrapper (parent ffa9941388ef27eeee81a8ce00703c18ca126a1d view/search.rs:1100-1107).
vendor/gpui-pre/src/styled.rs:137-141 disables wrapping and ellipsizes the tail. The popover matches field width
(launcher/view/field_list.rs:114-122) in a 720px minimum window (bootstrap.rs:58). Template names may use 128 bytes and
model IDs 256 (crates/farhelm-proto/src/launcher.rs:519,661-671 and crates/farhelm-helm/src/launches.rs:17,1342-1358),
enough for distinct endings to be lost and the agent name after a model to vanish.

R-X7A0R covers choice identification (CONTRACT/direct-agents.md:53-59), R-W091R covers both sizes. This is a usability
gap, no specific ellipsis policy claimed. Keep a separate agent line, allow wrapping or show full escaped identity in
paragraph help.

Check suffix-distinct names at minimum width. launcher/search_view_tests.rs:2366-2394 only checks short model examples
for warning text and help. Accessible names still differ and these results fill only
(launcher/view/search.rs:556-574,599-621).

Bucket other.

Confidence confirmed by source for end truncation, no runtime rendering observed.

possible_cover none, proposed_drop false, basis no explicit acceptance of indistinguishable rows. Synthesis: actual
display identity loss for overflowing shared prefixes follows from source. vendor/gpui-pre/src/styled.rs:89-90,137-141
sets nowrap and TextOverflow::Truncate, elements/text.rs:721-745,782-815 then keeps the fitting prefix and loses the
suffix. The wide typed title chooses middle truncation (launcher/view/search/start.rs:705). On narrowing,
view/search.rs:693-704 preserves the explicit choice but changes the title to end truncation.

At tip search_view_tests.rs:1351-1377 covers identity across widths and :2366-2394 checks the short model badge, neither
checks long endings. A suffix lost from the visual title also has no recovery in fixed hover text. Keyboard identity and
full accessible names remain distinct.

R-SXMET (CONTRACT/desktop-chrome-and-ui.md:108-109,494-497) is for quick-switcher result counts only. No rule requires
complete visible spellings here. This is a source-based usability finding, independent of performance. No actual
rendering or wrong choice observed.

**bucket** — other

**confidence** — confirmed

**possible cover** — null

**proposed drop** — false

**basis** — Source-confirmed end truncation of overflowing rows plus fixed hover help. No separate product rule against
truncation.
