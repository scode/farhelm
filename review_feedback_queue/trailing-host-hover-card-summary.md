# The hover-card rule’s summary still permits the old card that omits running-step text

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Following just the card rule's summary can leave users without the progress message while the card correctly lists every
step and status.

## Details

Review report hosts-2/f2 on 6ad4c0a7a6b150a2baaeb06da0880538345cff68

Synthesis adds a concrete case outside the release transfer rule. crates/farhelm-helm/src/tensorlake/build.rs:687-694
sends “Building snapshot” with step counts through crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1644. The
summary “with every step and its status (contents in detail)” allows showing just the Running status for that step. The
detail “shows the running step's progress text” requires the build stage and counts too. CONTRACT/hosts-ui.md:125-126
says every step and status, with contents in detail. Lines 687-693 newly require the running step's progress text. The
previous Card arm in crates/gui/farhelm-gui/src/hosts/progress.rs:751-759 satisfied that summary by showing Running with
the step name but suppressed its message. R-CTVMY separately covers upload and download but R-CM77P covers every running
message. Include the running message explicitly in the summary to rule out the prior behavior under the summary-only
check. The implementation now displays it.

Suggested bucket: other, specification consistency only. Confidence: confirmed by source.

Possible cover: R-CTVMY separately requires upload and download messages.

Proposed drop: none
