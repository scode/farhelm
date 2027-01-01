# The preflight Copy test cannot distinguish raw host text from escaped display text

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test claims to check escaped controls but would pass if Copy put the original unescaped preflight message on the
clipboard.

## Details

Review report provision-1/f2 on 6bbe909d6de31ecb7eeea06566d267032165a80d

The only control in the test input is a preserved newline. Both the display assertion and clipboard assertion expect the
unmodified input. Compare the separate failed-step test at 1315, which does supply a character requiring escaping. Use a
similar character on the run-only path and require the visible escape in both outputs under R-NBDPZ.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
