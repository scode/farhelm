# The stale-builder retry test also has a stale ARM verifier, masking removal of builder hash checks

Reviewed commit: 46c3a05b56ef8972914c9964aca6638ea86b20ef

## TLDR

The retry test can pass when the release gate no longer checks that rebuilt files match the builder’s result.

## Details

Review release-2/f4 at 46c3a05b56ef8972914c9964aca6638ea86b20ef

At releasing/test-candidate.py:166-171 the new assembly changes ARM bytes while both ARM outputs still refer to the
first build. The helper accepts any KeyError or ValueError at lines 153-155. Without the builder comparison at
releasing/candidate.py:168-170 the independent verifier comparison at line 171 still rejects old-builder without
emitting output. The old-verifier case then checks that same comparison again. Set the verifier to the current digest
while testing the stale builder, then restore its stale digest for the separate verifier case, or assert the specific
builder diagnostic. Current production comparison is present. Source inspection only.

Suggested bucket: other, regression coverage for release tooling. Confidence: confirmed.

Possible coverage: none.
