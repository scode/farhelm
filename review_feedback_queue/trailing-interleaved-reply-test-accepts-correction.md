# The interleaved-reply test accepts a correction that creates a third reply after adoption

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

The interleaved-reply test accepts a correction that creates a third reply after adoption

## Details

Review codex-6/f1 at 76da71620d6d10ad17972f6d9147e07764059ebd

crates/farhelm-supervisor/src/direct_agent/codex/projection/tests.rs:22–55 promises to check preservation of both reply
keys across adoption (R-AE47K). Line 41 only checks that the second key differs from the first. Line 53 repeats that
inequality after restoring the driver. A fresh key for the correction would pass and leave the original reply visible
alongside it. Bind the second ID and revision at line 41 and require that ID with a higher revision at line 53.

Suggested bucket: other, a gap in the regression test Confidence: confirmed by source

Possible coverage: none
