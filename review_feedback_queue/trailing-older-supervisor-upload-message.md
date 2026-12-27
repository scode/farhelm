# Mixed builds of protocol 117 can disagree on upload failure

Reviewed commit: a86a766350eea83bf3cf61f20b9619a2eaf1061e

## TLDR

Two builds using protocol 117 can disagree about whether a failed upload stored a file. Current protocol 125 excludes
that pairing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l14` at `crates/farhelm-proto/src/lib.rs:311`.

Commit `a86a766350eea83bf3cf61f20b9619a2eaf1061e` (incomplete fix for mixed builds).

Source only. Both parent and head use protocol 117 at crates/farhelm-proto/src/lib.rs:311. Parent
crates/farhelm-supervisor/src/service/uploads.rs:1232 returns “nothing was stored” via Internal alone, without the new
:1313-38 abort. The current helm accepts that peer. crates/farhelm-helm/src/client.rs:4830-38 and src/uploads.rs:177-84
leave that 500 unmarked. crates/gui/farhelm-gui/src/terminal/attachments.rs:282,1448-75 shows the reason followed by the
unknown ending. Compare the parent commit error with the RefuseCommit case in the new matrix. Either require the new
semantic guarantee through protocol versioning or explicitly distinguish an unconfirmed host report in the UI. Never
infer outcome from prose.

Suggested bucket: other, diagnostics.

Confidence: confirmed for these source revisions, release distribution not checked.

Possible cover: R-BHMV9, R-JS9B1, R-69QAJ, R-632BV.

Proposed drop: none.

Synthesis: Protocol 117 starts at 4a567706f. No local tag containing it and merged into 045389938 was found. This
confirms a source-build combination only, without evidence of a released pairing. R-JS9B1 still says builds sharing the
version interoperate. R-69QAJ:442-444 explicitly calls the signal relied-on behavior. This is a missing guarantee on the
older peer, not a false positive proof on a newer one.
