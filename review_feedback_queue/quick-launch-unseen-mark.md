# Enter can quick-launch the newly drawn mark before the user sees it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Enter on Quick launch can start a different template, or start a session while the row still offers to mark a template.

## Details

### Source from `templates/l5`

Change under review: ee84ca942deeefc356ee417e9ffa13c039938111

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1056`

In crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1056-1065 each render replaces quick_name.
vendor/gpui/src/window.rs:7249-7255 redraws a dirty window before dispatching a key, without presenting it (R-TS3VJ). A
pushed mark change followed by Enter on the highlighted row thus gives :571,753-767,797-801 the unshown name.
templates/rows.rs:201-211 then sees the new mark agree and dispatches it. The added test at
session_list/quick_switcher/tests.rs:2125 exercises a click with no redraw. Check Enter after a dirty draw before
presentation and admit only the last shown target or refuse until presented, including the no-name case.

Suggested bucket: high, unintended real session launch. Confidence: confirmed by source, no execution.

Possible cover: CONTRACT/helm-connection.md R-5NHH8 and R-XRNS6 allow early input generally, but R-YT23K preserves
explicit guards and R-DMFYA specifically binds the target to the row. prompt/CONTRACT.md R-DT3YT and R-TS3VJ distinguish
presentation from rendering.

Proposed drop: none

Synthesis revision: store.rs:51-54 notifies on pushed changes. quick_switcher.rs:1056-1066 overwrites the same field
both pointer and keyboard handlers consult. templates/rows_tests.rs:323-379 supply the previous name directly, and
quick_switcher/tests.rs:2125-2164 deliberately prevents the intervening draw. They catch a live mark lookup but cannot
catch a dirty draw replacing the saved name. R-TD05W (templates/CONTRACT.md:238-245) and R-DMFYA require preserving the
row's named choice. The relevant distinction is between two different names, not changed contents of the same named
template.

## Further evidence through 6551db14

A press intended to open Templates can start a session when the quick-launch mark changes during the click.

Reviewers differed on priority. This entry keeps the higher assessment (high). The narrower assessment below applies if
the additional consequence cannot occur.

Review launch-2/f1 at ee84ca942deeefc356ee417e9ffa13c039938111 (introduced target latch, adjacent to #6575, correcting
attribution after blame)

In crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1256-1267 the row uses the same identity across mark
updates, overwrites quick_name every draw and reads that mutable field at :948-952 when the click completes.
templates/rows.rs:201-220 can preserve a cleared or moved mark only if given the old name. A redraw during the press
hands it the new one. Trace a preferences push while a click is held on this row. Pin the shown target through the press
or ignore the changed row until a fresh press. R-DMFYA and R-DT3YT.

Suggested bucket: other, rare unintended launch. Confidence: confirmed from source. The constant QUICK_ROW_ID at
quick_switcher.rs:1767 keys components/option_row.rs:184-187. vendor/gpui/src/elements/div.rs:3130-3156,3274-3309
retains the pending press by element identity and runs the current listener on release over the row.
quick_switcher/tests.rs:2745-2755 deliberately excludes intervening redraws.

Possible coverage: R-5NHH8 covers early input but this press can span a full presentation.

### Related report from launch-7/l7

A user pressing to choose a template can start a session instead if an agent’s approved shortcut change arrives before
release.

Review launch-7/l7 at 36ac7e90419afc3054bd0db869b7481c10935b63 (stable row introduced here, last-drawn name added by
ee84ca942deeefc356ee417e9ffa13c039938111, pre-existing in the path reviewed by 7d6ed7ca4bf02ed90e86aeeb1fb46dc051a7786d,
shared with launch-2)

Distinct from l3. Only one UI is required. A previously approved shortcut edit commits asynchronously at
crates/farhelm-helm/src/agent_requests.rs:3946-3990. A delayed preference push can arrive while the press is held.
crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1256-1267,1766-1774 reuses QUICK_ROW_ID while replacing
quick_name. components/option_row.rs:183-185,219-222 uses that ID for GPUI state.
vendor/gpui/src/elements/div.rs:2349-2359,3130-3156,3272-3308 preserves mouse-down across redraws and calls the current
listener on release over the same hitbox. quick_switcher.rs:948-952 reads the updated name, templates/rows.rs:201-205
dispatches the mark. Attribution corrected by blame. The test at quick_switcher/tests.rs:2745-2755 intentionally
prevents redraw and cannot catch this. Compare a held press across push_mark with
a_click_on_the_quick_launch_row_starts_the_template_it_shows. Key the press by the offered target or cancel a changed
press.

Suggested bucket: high, unintended command launch. Confidence: confirmed from source. No execution.

Possible coverage: launch-2 f1. R-5NHH8 does not require accepting a held click spanning a fully presented update.
R-DMFYA and R-TD05W bind the row to its offer.

### Related report from terminal-7/l7

A user can press to open Templates, hold while a template is marked and the row redraws, then release in the same place
and start that template.

Review terminal-7/l7 at ee84ca942deeefc356ee417e9ffa13c039938111 (rendered-name logic, predates assigned change and
range)

crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1256-1267,1766-1771 redraw the same QUICK_ROW_ID while
replacing quick_name. components/option_row.rs:184-222 preserves a stateful div with that ID.
vendor/gpui/src/elements/div.rs:3130-3154,3273-3310 retains the mouse down and fires the current listener on release
over the row. quick_switcher.rs:948-952 passes the redrawn name to templates/rows.rs:201-220, dispatching the mark.
Enter before redraw at :911 instead uses the old None. The test quick_switcher/tests.rs:2726-2758 explicitly omits an
intervening draw. Check a held pointer with a redraw and a complete marked template. Invalidate the press on a name
change or bind it to the initial offer.

Suggested bucket: high for an unsolicited session launch, no established loss. Confidence: confirmed by static source.

Possible coverage: Launch-2 f1. R-TD05W distinguishes the original offer. Check early input exceptions separately.

Synthesis clarification: CONTRACT/helm-connection.md:331-338,354-357 (R-G9KB0, R-5NHH8) permits sub-second early input.
The press can begin on a fully presented row well before a change and end well after its redraw. Neither event must be
early. crates/gui/farhelm-gui/src/templates/CONTRACT.md:263-265 says a row that offered "Mark a template" opens
Templates. This corroborates the neighboring concern separately from early Enter and is pre-range.

### Additional case from launch-7/l1

Pressing Enter on a selected quick-launch row can run the newly marked template’s command while the user still sees the
previous name.

Review launch-7/l1 at ee84ca942deeefc356ee417e9ffa13c039938111 (last-drawn name, pre-existing in the selection path
reviewed by 7d6ed7ca4bf02ed90e86aeeb1fb46dc051a7786d).

The prior revision withdrew both cases together. The independent verdict disputes extending the first-result exception
to replacement of an already displayed target. Keep the first-arriving result withdrawn. For the keyboard case, an
approved shortcut edit can commit asynchronously at crates/farhelm-helm/src/agent_requests.rs:3946-3990. Compare the
dirty redraw before key delivery described in crates/gui/farhelm-gui/src/prompt/CONTRACT.md:200-225 with
crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1256-1267. Drawing the updated row replaces quick_name before
presentation. Enter at :891-911 selects the quick-launch action and :948-952 reads the replacement name for dispatch via
crates/gui/farhelm-gui/src/templates/rows.rs:201-205. This requires a redraw between the preference push and Enter with
presentation still pending. It differs from l7’s held pointer press. Verify by tracing that ordering against the
displayed name. Preserve the presented target or refuse Enter until the replacement is shown.

Suggested bucket: high, because an unintended session command can start. No loss of work established. Confidence:
confirmed by static source and the documented redraw ordering. No execution.

Possible coverage: R-5NHH8 and R-XRNS6 allow early input on arriving updates. The previous candidate relied on that
allowance for a first result. The independent verdict retains the existing marked offer under R-DMFYA and R-TD05W.
Resolving a template afresh by name does not preserve the offer when the name itself changes.
