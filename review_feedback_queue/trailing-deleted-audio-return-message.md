# Failed metadata cleanup promises a recording will return after its audio was removed

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

Farhelm can say deleted speech will return at startup even though the audio is already gone.

## Details

An unsuccessful second removal can leave persistent metadata behind after the audio is gone. The independent check could
not classify this as a transient diagnostic alone.

### Evidence at the reviewed revision

An unsuccessful second removal can leave persistent metadata behind after the audio is gone. The independent check could
not classify this as a transient diagnostic alone.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/f2` at `crates/gui/farhelm-gui/src/voice/recordings.rs:37`.

In crates/gui/farhelm-gui/src/voice/files.rs:281-284 PCM removal can succeed before metadata removal fails.
recordings.rs:769-772 posts the same definite promise for either failure. files.rs:367-375 requires readable samples, so
startup cannot fulfill it. tests.rs:403-425 even asserts this wording with a directory replacing the audio. Revise
R-37E83 and the notice together to distinguish residual metadata from undeleted speech or warn only of possible
reappearance. Check both deletion stages against the startup reader.

Suggested bucket: other, inaccurate diagnostic

Confidence: confirmed from source only

Possible cover: R-37E83 mandates the notice but contradicts its own startup condition. R-DCCV6 tolerates disk failures,
not a false recovery promise.

Proposed drop: none
