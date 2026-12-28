# Wrapped close refusals can consume the entire terminal pane

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After several failed closes, the errors can push the terminal or recovery controls out of sight. There is no way to
scroll through or dismiss the lines.

## Details

### Source from `tabs/l1`

Change under review: 37c018049c58e06fd326b359c70b3bcf9f253146

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:3304`

At head crates/gui/farhelm-gui/src/terminal/set.rs:3282-3313 renders every listed tab failure as a nonshrinking wrapped
block. Lines 3342-3355 and 3362-3389 give the card or terminal only the space left, down to zero. Close failures keep
tabs listed, e.g. crates/farhelm-supervisor/src/service/core/host_tabs.rs:1069-1088,1145-1163. The 3.5s timeout at
set.rs:3259-3263 forgets only the banner candidate. Check a narrow pane with several such messages whose wrapped heights
sum past the pane height. Wrapping makes this possible with fewer errors than before. The single-message test checks
width and growth only. Cap the combined region and make it keyboard-scrollable as for banners.

Suggested bucket: other, needs several failures or unusually long text.

Confidence: confirmed by source layout, no runtime observations.

Possible cover: none

Proposed drop: none

### Related evidence from `recovery/l7`

Change under review: 9ae7b6bd3e649070c589c71fe3ae22c6359b3c8b

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:3342`

In a short window, try closing several listed but unavailable tabs (e.g. after a supervisor restart could not read their
hosts). host_tabs.rs:1068–1088 keeps each tab with a multi-clause refusal. terminal/set.rs:3284–3313 allocates a
wrapping flex_none block per failed tab with no cap or dismissal. The timer at 3258–3265 only retires the fallback
notice. The new beside_card layout at 3342–3356 puts all blocks before a flex_1 min_h_0 card, with no scroll parent in
session_pane.rs:1310–1341. Enough lines leave zero space for the recovery controls, and the same messages precede the
surviving shell at set.rs:3382–3388. The ordinary strip already had this issue, newly applied to recovery. Bound and
make the errors scrollable or move excess to notices. Check total minimum heights against R-A373P and R-S4T8H.

Suggested bucket: other — requires several persistent refusals or long messages. Confidence: confirmed by source.
Synthesis establishes the route independently of exact font metrics. set.rs:39,161 limits attachments only, :3519,3618
permits closing from All tabs, :3169–3235 retains failures per id, and :699,3304–3306 adds 8px nonshrinking vertical
padding per failure even before text. No aggregate bound. Exact number at a particular pane size depends on GPUI line
measurements, unobserved.

Possible cover: tabs/l1, same defect. Keep one finding including the new recovery route.

Proposed drop: duplicate only if merged into tabs/l1. tabs/l1 explicitly covers both surfaces, “Lines 3342-3355 and
3362-3389 give the card or terminal only the space left, down to zero.” Same refusal blocks and remedy.
