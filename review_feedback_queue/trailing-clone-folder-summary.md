# Clone summary tells implementers to replace a picked folder on host change

Reviewed commit: a3eaaf4fdf311f01ccdec8c988f5dd66703f5a3b

## TLDR

Following the Clone summary would discard the folder a user typed or picked when switching hosts.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/f6` at `CONTRACT/checkouts.md:129`.

CONTRACT/checkouts.md:129-131 R-6F4CH says “an existing host gives its default folder when the host was changed” without
limiting that to untouched paths. Its detail explicitly preserves typed and picked folders, as does R-QNDMB. Trace an
edited Clone folder through managed checkout, host switch and Folder at
crates/gui/farhelm-gui/src/launcher/draft.rs:1214-1236,1376. The edit survives. State the untouched condition and
existing edit precedence in the summary.

Suggested bucket: other, spec mismatch only.

Confidence: confirmed from source.

Possible cover: R-QNDMB clarifies the intended result.

Proposed drop: none
