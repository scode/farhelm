# Malformed-tag test claims both versions but exercises several invalid fields only on version 1

Reviewed commit: 909ed533fc9f5cf34922c42899b84fec7b505de0

## TLDR

A future change that accepts invalid fields only in the newer numbered-tab format could pass the test that claims to
catch it.

## Details

Review terminal-6/f1 at 909ed533fc9f5cf34922c42899b84fec7b505de0

Source only. crates/farhelm-supervisor/src/hosts/tag.rs:477-481 specifies either version. At :488-496 the loop over both
versions covers truncation and trailing bytes only. At :497-514 the role, scope, length and UTF-8 changes all use a
version 1 tab. The current v2 decoder shares the v1 reader (:239-249), so this is a test coverage gap, not a current
decoder defect. Verify by inspecting the version bytes of the test inputs. Apply the field checks to one tab per
version, using the scope byte before the number in v2.

Suggested bucket: other, regression coverage only. Confidence: confirmed.

Possible coverage: none.
