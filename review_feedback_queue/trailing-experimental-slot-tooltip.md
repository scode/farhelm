# A replacement search result can inherit the previous template’s Experimental tooltip

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

A replacement search result can keep the preceding template’s experimental tooltip while the pointer stays still. A
click can also select the replacement.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### A replacement search result can inherit the previous template’s Experimental tooltip

Reviewer `badge/badge22`, log line 68, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/search.rs:1073-1097,1131-1142`

TLDR: While the pointer rests on a template search result, a catalog change can leave the Experimental explanation over
a different, ordinary template, or leave the new experimental template with the old help. The badge and accessible name
update. Under crates/gui/farhelm-gui/src, launcher/search.rs:450-453 now gives experimental and ordinary template
results different hover text. templates/rows.rs:111-142 and launcher/search.rs:695-703 rebuild results in store order. A
push removing the first entry moves another template into its slot (launcher/search_view_tests.rs:1384-1411, with the
two different badge states exemplified at :2399-2416). launcher/view/search.rs:1073-1097,1131-1142 keys OptionRow by
index, so the changed identity retains the same ID. components/option_row.rs:179-185,208-215 and
components/mod.rs:386-401 pass that ID to layers/tooltip.rs:84-95. With the pointer still inside the same first slot,
vendor/gpui-pre/src/elements/div.rs:3228-3258 does not start a fresh hover. layers/tooltip.rs:568-599,659-686,906-948
preserves the waiting or shown hint until ownership changes.

R-KYSGE layers/CONTRACT.md:725-731 requires that “the re-render never makes the view, nor changes a tooltip already
waiting or showing” for a hovered control, so give a different choice a different owner. No reason is stated for
applying a withdrawn choice's help to its successor.

R-4J7VJ CONTRACT/desktop-chrome-and-ui.md:158-159,668-673 concerns the current control. Key the row's tooltip by stable
choice identity (retain the indexed test selector independently), check a template removal while the pointer remains
over slot zero. Source-only, no observed rendering. No confirmed launch or consent consequence. Same-control snapshots
are distinct (badge21). The indexed IDs predate this change, while the divergent experimental template hint is new. No
proposed drop. Verified at parent ffa9941388ef27eeee81a8ce00703c18ca126a1d launcher/search.rs:397 that both template
types previously had identical generic help. At the reviewed revision :450-453 and at tip, the warning is specific to
one. launcher/view/search/start.rs:182-211 keeps the same results region for an open wide query.
vendor/gpui-pre/src/window.rs:4797-4815 retains the tooltip entity on the same key and consecutive frames, :4029
hit-tests the next frame. No movement or new keystroke is required for a catalog push. This and badge23 share the search
slot identity fix.

**possible cover** — R-KYSGE snapshot semantics for the same owner. Picker p9 concerns quick-launch warnings in a
different control.

**proposed drop** — false

**bucket** — other

**confidence** — confirmed

**potentially highest** — false

**basis** — A replaced choice inherits an index-keyed help owner. No rule explicitly permits reusing that owner after
removing the control it described.

### A template removed during a press can pass the click to the next search result

Reviewer `badge/badge23`, log line 79, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/search.rs:1073,1100,1132-1142`

TLDR: If the template under the pointer disappears during a click in launcher search, releasing can apply its
replacement, including an experimental agent. It edits the draft only. Source at
crates/gui/farhelm-gui/src/launcher/search_view_tests.rs:1384-1411 illustrates that one template moves into another's
slot on a catalog push. view/search.rs:1073,1100,1132-1142 uses the slot for the option ID and builds the click handler
with the current render's choice. components/option_row.rs:179-185,206-216 retains the same ID for both enabled rows.
vendor/gpui-pre/src/elements/div.rs:2286-2301,3031-3063 stores the pending left press under that element's global ID.
After an intervening draw with the pointer still in that hitbox and no drag, :3178-3215 passes the press to the new
listener on release. launcher/view/search.rs:366-379 now revalidates the replacement, so :427-438,570-574 clears the
query and applies it.

R-WHFSN CONTRACT/launcher-composer.md:419-423 says a disappeared clicked choice keeps the query and applies nothing. Key
row interaction state by choice rather than slot, and preserve the pressed choice for stale refusal.

Check removal between press and release with two enabled templates, catalog ready. Same key reuse as badge22, different
effect. Pre-existing in c077ca07355ee7dc386d6da49e49b9c09bb02aa8 launcher/view/search.rs:1072,1089,1110-1120. No
regression claimed.

R-WRWWN CONTRACT/launcher-composer.md:389-394 and R-NX2GG CONTRACT/helm-connection.md:343-348 may cover early or
reversible updates. This case allows an intervening frame, and R-G9KB0 :310-315 discusses drops at release rather than a
click carried between different controls. No named exception for such handoff. Source only. No evidence of launch,
Delete or lasting work loss. Verified in vendor/gpui-pre/src/window.rs:4841-4854,4882-4896,4916-4932 that the active
state is reused by global ID and type. Mouse dispatch :6429-6463 hit-tests and selects listeners from the currently
rendered frame on each event. In New with an open tl: list, both agent-only templates can be enabled
(launcher/view/search.rs:493-505,546-552). The test at launcher/search_view_tests.rs:1141-1165 sends both halves before
any redraw and has no replacement at the same index, so its stale refusal does not cover this case. This finding and
badge22 can share a single choice-keyed component fix. Interface check for slash/l43 at pinned tip.
direct_agent/slash.rs:751-756,812-825 and launcher/view/search.rs:1073,1131-1142 both send identity into
components/option_row.rs:179-185,213-216. They have the same GPUI pending-press dependency but different ID mistakes:
the slash row keys by value ID alone, whereas typed search keys by position. Separate operations, no shared dispatch or
additional consequence.

**possible cover** — Pre-existing, same slot identity mechanism as badge22. R-WRWWN, R-NX2GG, R-G9KB0 potential
interpretations of click timing. Related GPUI mechanism with l43, separate key construction.

**proposed drop** — false

**bucket** — other

**confidence** — confirmed

**potentially highest** — false

**basis** — Source shows one press may straddle two templates. R-WHFSN names disappeared choices, with no accepted
transfer between them. No proposed drop.
