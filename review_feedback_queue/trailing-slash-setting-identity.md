# A model or effort pick can move to another setting that reuses the value ID

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

A model or effort choice can switch settings when identifiers or labels repeat or the menu closes.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### A model or effort pick can move to another setting that reuses the value ID

Reviewer `slash/l5`, log line 53, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:756`

TLDR: An option refresh can make Enter change a different setting from the one picked with the arrows or Tab.

Details: slash.rs:223-237,285-301 builds a choice with both option ID and value ID from the first matching category, yet
row_id at 752-757 drops the option ID. view.rs:1507-1512,1770-1774 retains only that key. If the first option is
replaced by another of that category carrying the same value ID, view.rs:1619-1635 considers it the same row and Enter
at 1233-1242 sends the new option ID (slash.rs:445-448).

At tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2078,2774-2807,2822-2832 accepts such updates and
view.rs:1893-1909 still compares that key.

R-51AQN direct_agent/INTERNALS.md:300-309 says “the agent changing its rows never moves it to another”.

R-P2EH0 covers the actual explicit choice only. This can persist across presented frames, independent of early-input
gaps. Include the full setting/value pair in selection identity and refuse stale pairs.

Check a replaced option with shared value ID and different label. No claim about frequency or a specific installed
agent.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: tip slash.rs:751-756 keys only by choice ID. An arrow or plain Tab captures
that key in view.rs:1781-1786,2084-2089. On metadata replacement (direct_agent/transcript.rs:497) the same category and
value in a different option satisfy the key. The new option and value pair goes through :1465-1469,1990-1992,2049 and
crates/farhelm-supervisor/src/direct_agent/acp.rs:2351-2365 checks only whether the outgoing pair is currently offered.
Requires an agent-supplied option change, no inference about any installed vendor. Distinct from l21's withdrawn ID,
l15's whitespace normalization, and clear l19's omitted current setting. Retain other.

### Closing the menu can change a completed choice’s ID

Reviewer `slash/l15`, log line 61, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:484-502`

TLDR: Completing a model or effort with Tab, dismissing the menu and pressing Enter can set a different value if the IDs
differ by outer spaces.

Details: At pinned tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2822-2832 and transcript.rs:85-90 accept value
IDs with outer spaces. crates/farhelm-proto/src/text.rs:86-112,134-149 preserves ordinary spaces. Reviewed slash.rs:465
writes the escaped value verbatim. view.rs:1770-1774 keeps its identity while open. Escape discards the selection at
slash.rs:643-649. Closed Enter at view.rs:1233-1239 strips whitespace at slash.rs:484-489 before exact_choice at 502.
Another ID equal to that trimmed spelling wins. Tip acp.rs:2351-2365 accepts it.

R-51AQN direct_agent/INTERNALS.md:301-306 says “the choice Tab completed is the one sent”. Retain exact completion
provenance through dismissal until an edit or rank the untrimmed token first.

Check distinct accepted IDs with outer spaces in both open and closed cases. Frequency unknown.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Agent-supplied distinct ID strings can be selected via arrow and Tab before
any filtering (slash.rs:273-300, view.rs:1781-1786,2060-2089). components/text_input.rs:422-450 transfers the completed
spelling to the composer. The user explicitly dismisses with Escape then presses Enter, as illustrated by
direct_agent/tests.rs:4813-4820. With the menu already closed and no update, slash.rs:484-502 normalizes those distinct
IDs before :343-359 ranks them. A typed fallback after dismissal is intentional under R-P8XKC
direct_agent/CONTRACT.md:177-182. The defect is the non-round-tripping completed value, not the act of falling back.

R-3K9DF components/CONTRACT.md:167-170 requires the advertised raw choice to be read back. No claim that one particular
provider uses padded IDs. Retain other.

### A withdrawn completion can silently select a different value by label

Reviewer `slash/l21`, log line 60, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1233-1239`

TLDR: After Tab completes a model, the agent can withdraw it and leave no highlight. Enter can still set another model
whose display name matches the completed ID.

Details: Reviewed view.rs:1761-1774 records the pick and 1625-1630 yields no highlight if withdrawn. At 1233-1239 Enter
then calls typed, which resolves the old ID as fresh input. slash.rs:334-371,502-508 accepts another ID whose label
matches, or an ID differing in case.

At tip view.rs:1471-1494 only protects clear, and crates/farhelm-supervisor/src/direct_agent/acp.rs:2351-2365 will
accept the substitute. The test a_choice_completed_by_tab_stays_the_pick_when_the_agent_withdraws_it covers a longer
prefix only, not an alternate exact match.

R-QH32R CONTRACT/helm-connection.md:95-96,357-359 says “a highlighted choice no longer offered is still refused as
stale”. Refuse until reselected if typed resolution would send another pair.

Check replacing an ID with the same label on another ID.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: R-51AQN at reviewed direct_agent/INTERNALS.md:214-220 says “Enter reads the typed text as with the menu
closed” but also “the choice Tab completed is the one sent”. It gives no reason to accept selecting another value.
proposed_drop: false. Basis: cited source and contract above. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: The
shipped path is ordinary Down and Tab (direct_agent/tests.rs:5492-5526 illustrates selection). The agent supplies a
changed choice list via supervisor acp.rs:2074-2079,1186-1193,2774-2807,2822-2832, not a user's typed replacement. In
direct_agent/view.rs:1899-1904 a withdrawn ID gets no highlight. A different ID with the old value as its label can
still match slash.rs:282-301,343-359,502-508. This uses the explicit typed fallback in R-51AQN
direct_agent/INTERNALS.md:304-311.

R-QH32R is stated in the scrolling context, so the conflict is clearest when the picked row was also scrolled out of
view. Confirmed substitution, not a claim that every fallback violates a rule. Tests cover a prefix with no exact
fallback only. Retain other.

### A press on a model or effort can finish as a click on a different setting

Reviewer `slash/l43`, log line 101, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:752-757`

TLDR: If the agent replaces a setting while the mouse button is down, releasing it can change the replacement setting
when the two share a value ID.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/slash.rs:233-238,273-301,752-757 keys a choice by value alone.

At tip :682-688,703-708,737-756,812-826 the same menu redraws after metadata changes and registers a closure for the new
entry. components/option_row.rs:179-185,213-216 uses that key for GPUI click state.
vendor/gpui-pre/src/window.rs:4841-4853,7845-7852 and elements/div.rs:2286-2301,3031-3063,3178-3215 reuse the pending
down at that element path, then invoke the current listener if the pointer remains over its hitbox. A ready agent can
replace its first model option with a different option ID, same choice ID, different label and unchanged row position
via crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2079,2774-2807 and direct_agent/transcript.rs:497. No drag or
layer close needed. The newly drawn closure sends the new pair via slash.rs:445-448, view.rs:1941-1952,1990-1992,2049.
The supervisor accepts the currently offered pair (acp.rs:2351-2365).

R-SAMRN crates/gui/farhelm-gui/INTERNALS.md:180-185 requires the domain ID, R-DT3YT src/prompt/CONTRACT.md:154-160 binds
direct actions to the presented control. Include option ID and value in the row identity with unambiguous boundaries and
check a press spanning replacement. Requires agent-supplied ID reuse across options, no claim of vendor frequency or an
irreversible outcome. Unlike l41 the press spans a redraw, and l5 addresses Enter. No confirmation dialog under R-CYFE7.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: l5 shares the incomplete key and likely fix. badge23 uses another surface.
CONTRACT/helm-connection.md:81-96,310-316,343-346 R-5NHH8 and R-NX2GG may affect transient or reversible input. This can
span a fully presented replacement and a long hold, and the sent pair is accepted. Neither addresses R-SAMRN..
proposed_drop: false. Basis: cited source and contract above.

### The menu can ignore an exact model or effort name when two labels share an ID

Reviewer `slash/l61`, log line 143, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:279-301`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
When the agent lists a setting under two names, typing the exact second name can leave a different setting highlighted.
Enter can then select a different value than it would with the menu closed.

Details: In crates/gui/farhelm-gui/src/direct_agent/slash.rs:279-301 the menu retains only the first matching label for
each choice ID. At :311-330 it ranks exact matches from those survivors, then prefers the active value. If the first
label contains the filter and the second is the exact name, the exact name disappears. A different active value matching
only by substring now wins. With no explicit pick or change in metadata, closed Enter instead ranks all labels at
:343-372,496-507 and sends the exact match's ID. At reviewed view.rs:1229-1243,1625-1645 and tip :1463-1471,1893-1920
these are distinct shipped paths.

R-51AQN direct_agent/INTERNALS.md:214-217 (tip :301-304) requires “A choice the typed filter names exactly is
highlighted ahead of the active one, by the precedence Enter with the menu closed also uses”. Agent-supplied metadata is
admitted at tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2807,2810-2833 which flattens groups without a
uniqueness check, crates/farhelm-proto/src/direct_agent.rs:637-647 validates IDs and lengths, and GUI
direct_agent/transcript.rs:497 keeps the list. Both IDs pass the offered-choice check in acp.rs:2351-2365. Rank the
complete list once, then map the best ID back to its unique menu row and display the matching label.

Check open and closed exact-name selection alongside direct_agent/tests.rs:5049-5078 at tip.

Bucket: other.

Confidence: confirmed by source for admitted agent metadata. Caveats: no claim of a specific agent supplying aliases or
any execution. Enter follows the visible highlight, so no unseen retarget or loss claimed.

possible_cover: l15 requires padded IDs and completion. l5 concerns replacement of the option itself. Neither occurs
here. proposed_drop: false. Basis: quoted R-51AQN and source above. Verification at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: crates/farhelm-supervisor/src/direct_agent/acp.rs:902-912 and :2074-2079
publish the choices at open or update. Supervisor direct_agent/transcript.rs:51-59,75-90 admits short ordinary names and
IDs, no oversized lists needed. With distinct IDs unrelated to the filter, the earlier label being a strict substring
match and the later alias an exact match, :343-359 in slash.rs awards rank 2 only to the latter. The active ID's
unrelated label also containing the filter is not an exact match. The open path therefore defaults to the active ID
while the closed path resolves the exact alias. Tip direct_agent/tests.rs:5056-5082 covers distinct IDs without aliases.
No bucket or confidence change.

### The supervisor can accept a model choice for a setting that changed category in transit

Reviewer `slash/l66`, log line 158, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:445-448`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
A model selection can reach the agent as a change to a different kind of setting, even one the desktop cannot change
back. This requires the agent to reuse both IDs when it changes what the setting controls.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/slash.rs:136-142,233-238,294-300,445-448,502-506 selects by
category then drops that category for both clicks and typed settings. Reviewed view.rs:1710-1712,1733 and tip
:1990-1992,2049 send only option ID and value. crates/farhelm-proto/src/direct_agent.rs:439-456,711-714 separates
category in output but has no category on this input. Reviewed
crates/farhelm-supervisor/src/direct_agent/acp.rs:1896-1902,2159-2173 and tip :2219-2232,2074-2081,1186-1193 accept a
same-session config_option_update replacing the full list while Ready. An update after the user acts but before the
input is processed can retain the two IDs on an option now categorized Other with a different purpose, removing the
original model. Tip :2774-2807 allows this, :2351-2365 matches any category, and :1140-1156 sends
session/set_config_option for the replacement. The menu offers only Model and Effort so cannot undo an Other change. No
second viewer, UI redraw race, /clear or duplicate ID within one list needed.

R-QHC43 CONTRACT/direct-agents.md:249-251 and R-DT3YT crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-160 identify
what the user chose.

R-QH32R CONTRACT/helm-connection.md:95-96 requires stale highlighted choices be refused. Carry the intended category in
the route for slash setting changes and require the current pair still belongs to that category before forwarding.

Check a changed category with unchanged IDs and a control where both IDs and category remain valid.

Bucket: other.

Confidence: confirmed by source for the outgoing request under accepted metadata replacement, no runtime observation.
Caveats: no assertion a particular agent reuses IDs, accepts the change or treats it as a permission mode. l67 covers
the separate mode RPC.

possible_cover: l5 and l43 change the option ID within one category before dispatch. Here the two IDs remain identical
and the category changes at the host after dispatch.

R-5NHH8 and R-NX2GG at CONTRACT/helm-connection.md:81-96,310-315,343-346 concern early input and refused or trivially
undone stale actions. The user can act on fully current metadata and the host still forwards the request for an option
absent from the chooser. proposed_drop: false. Basis: cited dispatch and contracts.

Verification at tip: crates/farhelm-helm-client/src/terminal.rs:275-299 posts this input asynchronously with the
attachment only. Supervisor direct_agent/runtime.rs:1791-1804,797-816 handles it under with_core while :2350-2363
independently processes agent output under with_core. The same attachment may see that output processed first, even if
the desktop issued the request first. crates/farhelm-proto/src/direct_agent.rs:637-647 validates each list individually.
No cross-update category constraint.

R-QH32R is specifically about scrolling and stale highlights. The broader issue is that the category shown by the direct
action is absent at dispatch. No generic precondition protocol is recommended (R-DRQ71
crates/gui/farhelm-gui/src/prompt/CONTRACT.md:147-151). The agent-side effect is not established beyond the request
being issued.
