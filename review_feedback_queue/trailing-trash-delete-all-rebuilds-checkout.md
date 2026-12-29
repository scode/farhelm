# Trash Delete all rebuilds the checkout set at the press and can ask about different checkouts than the displayed list

Reviewed commit: fe1be37e1f558f295888ee342bfacc456aa895e2

## TLDR

If Trash refreshes before Delete all opens its question, different checkouts could be deleted under identical totals.
The timing of that substitution remains unverified.

## Details

Reviewers differed on priority. This entry keeps the higher assessment (highest). The narrower assessment below applies
if the additional consequence cannot occur.

The independent check rejected lowering this to other. Two different groups of checkouts can have identical totals on
the same host. The question freezes the later set. The remaining uncertainty is whether an indistinguishable replacement
reaches the control during the press. If that cannot happen, only selection drift before an accurate question remains.

Review hosts-13/l4 at fe1be37e1f558f295888ee342bfacc456aa895e2 (original bulk handler, reviewed through
d75575fd56a99d2582945fa6dca4a3e14b77e7e4).

crates/gui/farhelm-gui/src/trash/dialog.rs:777,898,546-553 pass only None or a host number. Lines 213-229 reread
TrashButton::snapshot (trash.rs:459 onward) and choose batches, conflicting with prompt/CONTRACT.md R-DT3YT. The answer
at dialog.rs:275-292 does freeze that later selection. Compare displayed batches including host incarnation and checkout
IDs before asking, refuse a changed press and keep the R-ADFJ2 exclusion for removals. Check by tracing a refresh that
replaces a row before dispatch.

Suggested bucket: other, selection drift before a separate confirmation. No established loss beyond the displayed bulk
confirmation. Confidence: confirmed by source.

Possible coverage: R-ADFJ2 specifies eligibility at opening but does not explicitly accept changing targets across
dispatch. Synthesis correction from blame and dispatch trace. R-2TZ5M (prompt/CONTRACT.md:243-251) explicitly limits
live reads. This drift is at question opening only. trash.rs:650-695,828-839 rechecks the connection and sends the
frozen IDs. crates/farhelm-helm/src/sessions.rs:521-544 checks incarnation before forwarding them.
crates/farhelm-supervisor/src/service/core.rs:6569-6599 filters that list before cleanup. No post-confirmation expansion
found. R-HYK37 and R-3Q9K1 hold.

### Related report from hosts-2/l9

A refresh can substitute a different folder after the user reviews Trash. The confirmation can look identical, and
accepting it can permanently delete work in the substituted folder.

Review hosts-2/l9 at fe1be37e1f558f295888ee342bfacc456aa895e2 (pre-existing, refactored in
5e79128d8ba00e41acbca9c422d261e51e204e1c)

This revision restores the higher priority following independent review. My earlier downgrade relied on the accuracy of
the aggregate and the frozen batch. Those checks prevent expansion after confirmation but cannot distinguish two
different selections with identical wording. Under crates/gui/farhelm-gui/src/, trash.rs:248-301,372-415 refreshes
listings. trash/dialog.rs:545-554,776-777,898-899 captures only host scope. Lines 213-229 select live batches at
dispatch. Compare two settled listings differing by one eligible same-host checkout of equal displayed size and the same
verification status. trash/listing.rs:250-312 can produce identical host names, counts, sizes and warnings.
trash/dialog.rs:1050-1072 freezes the substituted IDs and :282-295 passes those to trash.rs:655-694,826-840. Verify by
tracing those two selections through question construction and dispatch. Bind the bulk controls to the presented batches
and decline a changed selection or incarnation before asking again.

Suggested bucket: highest, because uncommitted or unpushed work in a different checkout can be permanently lost.
Confidence: likely. Static source confirms the live selection and indistinguishable wording. The unverified premise is a
replacement listing with equal displayed totals becoming eligible after presentation and before dispatch, with the user
confirming without seeing the substitution. No runtime observation.

Possible coverage: hosts-13/l4. R-DT3YT and R-2TZ5M govern the opening control. R-ADFJ2 specifies the aggregate and
excludes ongoing removals. R-CYFE7 and R-3Q9K1 preserve the later frozen selection.

### Related report from hosts-4/l2

A refresh between seeing Delete all and pressing it can change which folders the question covers.

Review hosts-4/l2 at fe1be37e1f558f295888ee342bfacc456aa895e2

Upgraded from candidate per the explicit instruction to flag live targeting. The original #3671 already passed only the
host or None and took a fresh snapshot. git merge-base confirms it predates the excluded base. At HEAD
crates/gui/farhelm-gui/src/trash/dialog.rs:777,898,546-553,213-230 still do so. R-DT3YT applies before the question. The
frozen answer at 278 does not fix this. Compare equal counts with changed IDs before opening. Bind both triggers to
presented batches and refuse changed targets. Neither #6681 nor #6897 introduced this selection.

Suggested bucket: highest, indistinguishable substitutions can permanently delete another checkout. Confidence:
confirmed from source.

Possible coverage: hosts-13 l4, same issue. Attribute once as pre-range.

Synthesis correction: the answer freezes the wrong selection if the initial handler already substituted it. In
crates/gui/farhelm-gui/src/trash/listing.rs:250-312,558-583,632-650 the question shows counts, rounded size and host
names, never IDs. A replacement checkout on the same host with the same displayed size leaves the wording unchanged.
dialog.rs:1050-1072 freezes the new IDs and trash.rs:650-694 sends them on confirmation. The user can permanently lose
different work. #6985 changed the unchecked-entry wording and help, not the live selection. #6674 changed eligibility,
not where selection happens. Treat as one pre-range issue alongside hosts-13 l4.

### Related report from launch-6/l5

A Trash refresh can change which folders Delete all asks about. The question shows totals, so it need not reveal a
substitution.

Review launch-6/l5 at 85921e6a2b4f6178b8973289d98435749c061342

At range end under crates/gui/farhelm-gui/src/trash, dialog.rs:776-777,898,546-552 carries only an optional host ID. At
:213-229 it recomputes batches from live state. listing.rs:558-585 supplies IDs, incarnations and totals for the new
listing. A refresh that finishes before redraw can substitute a different set of folders. The changed confirmation at
dialog.rs:1050-1072 and listing.rs:250-311 freezes that second set, naming hosts and aggregate counts and sizes only.
R-DT3YT applies at the asking control. Capture presented batches there and refuse if current eligibility, membership or
connection changed. Compare ask_entry at :233-258. The live lookup predates this change and feeds the revised question.

Suggested bucket: other, established mismatch at question opening. An additional presented confirmation is required and
the final action sends its frozen IDs. No demonstrated deletion beyond the confirmed scope. Reassess if a shipped
refresh can replace indistinguishable targets without any visible intervening change. Confidence: confirmed by source
for live selection, not observed at runtime.

Possible coverage: Synthesis update from coordinator identifies hosts-13 l4 as the same target-selection defect.
Consolidate with that record. R-ADFJ2 requires excluding already removing items when opening, compatible with refusing a
changed selection. R-3Q9K1 covers post-opening changes only.

### Related report from misc-5/l7

The checkout list can change under Delete all before its question opens. The question can show the same host, count and
size for a different set of folders, and confirming permanently removes the new set.

Review misc-5/l7 at fe1be37e1f558f295888ee342bfacc456aa895e2 (pre-existing bulk selection, touched by
5e79128d8ba00e41acbca9c422d261e51e204e1c and 85921e6a2b4f6178b8973289d98435749c061342, cross-group check for hosts-13 l4
and launch-6 l5)

Static. In crates/gui/farhelm-gui/src/trash/dialog.rs:545-552,777,898 only the host ID or None survives from the drawn
control. Lines 213-229 choose live batches. A fresh listing can replace an eligible checkout before presentation.
Compare with the row control at 556-565. Lines 1050-1068 freeze that new selection with its own description, and 278-291
and trash.rs:655-692 send only the frozen IDs after checking connection. This is a violation at the opening control
(prompt/CONTRACT.md:200-204 R-DT3YT), not an answer retargeting (R-CYFE7). Check equal totals across different IDs
before opening, as distinct from changes after opening covered by trash/dialog/tests.rs:1649. Bind both openers to
presented batches and refuse changes until presented again. Synthesis verification: trash/listing.rs:250-267 aggregates
by count, bytes, verification and host, so a substitution of ordinary verified folders with the same total need not
alter any confirmation words. The live lookup already appears in fe1be37e1's TrashDialog::ask. No evidence in this group
of a change to targets after the question opens.

Suggested bucket: highest, permanent loss of work beyond the opening control's displayed targets is possible with
indistinguishable aggregate confirmation. Confidence: confirmed for source selection, timing dependent.

Possible coverage: CONTRACT/checkouts-trash.md:264-270 R-ADFJ2 specifies exclusions at opening but does not expressly
allow replacement before presentation. Merge with neighbouring reports.

### Related report from environment-1/l3

A checkout shown as already being removed can enter Delete all if removal fails just before the press. The question
gives totals, without identifying the newly included checkout.

Review environment-1/l3 at 7fc0171f0aa974122cb71708e88b90ac22cca532 changed which IDs the live filter selects. The live
lookup itself predates this change (fe1be37e1f558f295888ee342bfacc456aa895e2).

Source only. crates/gui/farhelm-gui/src/trash/dialog.rs:776-777,898 pass just None or host ID through :546-552. At
:213-229 the handler rereads the snapshot. trash/listing.rs:125-130,558-582 now includes failed removals but excludes
ongoing ones. A refresh between presentation and activation can therefore add a retry, or swap in a different set with
identical totals. The confirmation text (:250-303) names hosts and totals. The answer correctly freezes that later
selection (dialog.rs:278-291). As for single rows (:557-564), bind batches to the presented control, compare with
current batches and wait for a fresh press on change. Updated the batch line reference against the final checkout. This
closes the lead based on the differing handlers. Synthesis: Same opening issue reported as hosts-13 l4 and launch-6 l5.
At trash.rs:650-693 live state can veto the answer for busy or changed connections. It never adds IDs. :829-838
serializes the frozen IDs. This satisfies R-CYFE7, R-3Q9K1 and the opening-time exclusion in R-ADFJ2. The earlier press
still fails R-DT3YT. R-NX2GG gives no explicit acceptance for changing a bulk target before asking. The tests named by
R-ADFJ2 check settled selection and post-opening changes, leaving the pre-opening gap.

Suggested bucket: other, a changed question target under R-DT3YT. Confidence: confirmed by source. No deletion outside
the later confirmed bulk scope established. A route past that confirmation would raise the bucket.

Possible coverage: R-ADFJ2 freezes when the question opens, but prompt/CONTRACT.md R-DT3YT also covers its trigger.
R-NX2GG may cover opening a cancellable question.

### Related report from navigation-6/l3

A removal that fails between the displayed list and Delete all can join the batch without being identified separately in
the question.

Review navigation-6/l3 at fe1be37e1f558f295888ee342bfacc456aa895e2 introduced live batch selection.
7fc0171f0aa974122cb71708e88b90ac22cca532 changed the filter. 5e79128d8ba00e41acbca9c422d261e51e204e1c retained the
behavior.

Synthesis reclassifies the candidate because the brief specifically calls for flagging live openers. Blame confirms
crates/gui/farhelm-gui/src/trash/dialog.rs:545-553,217-228 predate this patch. At :777,898 the buttons pass only host or
None. The read at :213 changed borrowing only. trash/listing.rs:125-129,558-582 includes failures while excluding active
removals. Compare the rendered IDs with the selection after a refresh. Capture batches at presentation, refuse on change
per prompt/CONTRACT.md R-DT3YT and R-2TZ5M. The later answer sends only the frozen set (trash/dialog.rs:278-291,
trash.rs:666-694).

Suggested bucket: other. A separate confirmation covers all eligible items. No demonstrated deletion beyond the
confirmed batch, superseding the earlier speculative highest concern. Confidence: confirmed by source.

Possible coverage: Same defect as hosts-13 l4 and environment-1 l3. Consolidate as one. R-ADFJ2 does not authorize
substituting IDs before asking.

### Additional evidence from agent-6/l4

Set aside for this group. The handlers at trash/dialog.rs:546-553,777,898 capture only host scope, and 213-229 reads
live batches (R-DT3YT concern for Trash reviewers). The later answer uses the frozen selection at 278-292, so it does
not retarget an already confirmed batch. CONTRACT/checkouts-trash.md:264-270 R-ADFJ2 explicitly describes eligibility
when the question opens. Neither assigned patch changes batch selection. Permanent deletion could be highest if an
unconfirmed batch were dispatched, not established here. Synthesis: the pre-question selection issue is recorded by
environment-1 l3 and hosts-13 l4. Consolidate there. This candidate only rules out a separate post-confirmation
retargeting defect.
