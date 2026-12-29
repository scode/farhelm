# An agent change and reversal within a sequence can reuse a pending checkout answer

Reviewed commit: 66632dd4d90aba855af2d4ea382b78056fabf49b

## TLDR

A stale taken-name reply can skip a free checkout name.

## Details

Review launch-2/l5 at 66632dd4d90aba855af2d4ea382b78056fabf49b (environment-8 l3, pre-existing gap in #6826 coverage)

Under crates/gui/farhelm-gui/src, trace templates/apply.rs:244-256,615-631 changing a command's declared built-in agent
and restoring it with Resume off. launcher/draft.rs:1317-1320 restores the same fields.
launcher/view.rs:1594-1599,1623-1630 advances launch revision once but follows preview only after replay.
launcher/view/checkout.rs:395-417 excludes that revision. view/latest.rs:65-75 preserves identical requests and
checkout.rs:790-799 advances numbering. R-SAH4H and R-ZN25R include agent changes. Increment preview generation on
actual agent transitions and test within one batch. This leaves c1's host conclusion intact.

Suggested bucket: other, rare stale name selection. Confidence: confirmed by source.

Possible coverage: environment-8 l3, same defect.

### Related report from launch-12/l6

A late checkout response can still advance the proposed folder number after a sequence changed agents and came back.

Review launch-12/l6 at b7ad1b7fee7d8934169f617554c80e50b019eb19 (#7102, environment-8 attribution for incomplete preview
invalidation), pre-existing in c294cdc62850f7cf46bbde58be011d5025fa454f.

Static analysis under crates/gui/farhelm-gui/src/. R-SAH4H and R-ZN25R require invalidation. In an open launcher with a
checkout, ordinary Codex and Claude with no other choices and matching empty remembered prefixes can round-trip between
Guarded defaults in one sequence. templates/apply.rs:244–265,623–629 replays both before launcher/view.rs:1581–1600 sees
the result. launcher/draft.rs:998–1031,1191–1223 leaves no switch generation, unlike 1680–1687. view/checkout.rs:395–441
compares the final choices and unchanged generation, not launch_revision, so the old answer qualifies at 790–805,
including an occupied reply that advances a numbered title. Verify by comparing both keys. Advance preview generation on
actual switches during replay. Direct unseen sequences start without an earlier preview and do not create this overlap.

Suggested bucket: other, stale preview or numbering, no evidence of lost work. Confidence: confirmed by source.

Possible coverage: environment-8 l3, deduplicate there.

Revision gives the full hash for the neighboring preview fix. No attribution to the new warning itself.

### Additional evidence from environment-3/c7

Refuted attribution to #6795. The end tree supports environment-8 l3. A sequence switching harness and restoring
identical agent choices sets switched_agent, used for escalation at launcher/view.rs:1593. launcher/draft.rs:998-1034
does not advance preview_generation. launcher/view/checkout.rs:395-417 compares the final agent tuple and checkout
generation, not launch_revision. R-SAH4H names agent edits. The assigned template edits only change displayed summaries
and their inputs, not batch replay. No highest impact established.

### Related report from environment-8/l3

Switching the declared agent away and back in one template sequence can leave an old checkout error in place or skip a
now-free name.

Review environment-8/l3 at 66632dd4d90aba855af2d4ea382b78056fabf49b introduced the preview key comparing only final
agent choices. History check corrects attribution. Reviewed b7ad1b7fee7d8934169f617554c80e50b019eb19 (incomplete
coverage of R-SAH4H, pre-existing adjacent gap, not a new regression).

In crates/gui/farhelm-gui/src, templates/armed.rs:450 dispatches sequences. templates/apply.rs:244-256,395-431,615-631
replays command templates in order. Start with a command declaring a built-in agent and Resume off, then two command
templates changing only the declared agent and restoring it. launcher/draft.rs:1317-1320 restores identical command
state, without changing preview_generation as host and placement do at 1390,1807. launcher/view.rs:1581-1599 increments
launch_revision, absent from launcher/view/checkout.rs:395-417. launcher/view.rs:1623-1630 calls changed only after
replay, and launcher/view/latest.rs:65-75 skips unchanged keys. The old answer still matches at 791-799,850-852,
including a taken-name reply. R-ZN25R and R-SAH4H require invalidation on agent changes too. Check intermediate agent
changes in replay and advance preview generation on actual changes without restarting the name search. Extend the
destination round-trip test to declared-agent changes. Synthesis verified the sequence entry route in
templates/dispatch.rs:117-127,480-494,614-618. crates/farhelm-proto/src/launcher.rs:503-505,1147-1194 allows declarable
built-ins without setting command text or YOLO. launcher/view.rs:3541-3559,3569-3576 and
launcher/custom_registration.rs:18-26 restore the same Loading state without a registration ID. Discovery adds the
guarded continuation. With a built-in declaration already on the dormant Command tab, a guarded Agent launch waiting at
launcher/view/yolo_question.rs:367-381 can receive a sequence switching to Command, changing and restoring that
declaration and returning to Agent via a kind-only template (launcher/draft.rs:904-907).
templates/apply.rs:244-256,615-631 replays without modifying the Agent choices. Final equality at
launcher/draft.rs:592-596 and launcher/view/checkout.rs:670-679 leaves the wait armed. A successful same-path reply can
therefore submit at 593-623 and launcher/view.rs:2367-2447 despite the intervening choices (R-QHP63). This is the same
request and directory originally approved, not a different target.

Suggested bucket: other, rare stale preview with same final destination. Confidence: confirmed by source only.

Possible coverage: launch-2/l5 and launch-12/l6 duplicate the preview issue.
