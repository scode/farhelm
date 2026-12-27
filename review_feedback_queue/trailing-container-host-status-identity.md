# Containers refresh still identifies host readiness statuses by position

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

When a container host disappears, a different host can inherit its accessible readiness status identity.

## Details

The reviewer traced this behavior to an earlier change, 3eb65b03a03215b6c19e3749b318f5e50d30ea00. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 3eb65b03a03215b6c19e3749b318f5e50d30ea00. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l13` at `crates/gui/farhelm-gui/src/settings/containers.rs:439`.

Commit `3eb65b03a03215b6c19e3749b318f5e50d30ea00`, pre-existing at 9a98887502508cbb1a4c667bc2ea7626d8cdcbc4, which
corrected the other rows on this page.

Source only. Attribution confirmed by blame. containers.rs:576-581 enumerates the live list.
crates/gui/farhelm-gui/src/settings/containers.rs:439-444 derives status and message IDs from index and 468-471 assigns
that ID to the Status node. Compare a list before and after removing the first host. Use host.id for both elements.
R-SAMRN in crates/gui/farhelm-gui/INTERNALS.md:179-184 prohibits index IDs.

Suggested bucket: other, identity contract only. No action retargeting established.

Confidence: confirmed by source.

Possible cover: host-2/f6 is a separate view.

Proposed drop: none
