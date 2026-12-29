# Failed cancellation can restore discarded speech after restart while the warning says quitting loses the recording

Reviewed commit: e03dbe8571260e28887528caa27e4c544ac8dd8d

## TLDR

If removing a continuation from disk fails, restarting can bring back the part the user cancelled, with no warning that
it survived.

## Details

Review voice-2/l3 at e03dbe8571260e28887528caa27e4c544ac8dd8d

Static analysis under crates/gui/farhelm-gui/src/voice/. After appended speech has reached disk, revert restores memory
(recordings.rs:590-612). Failure opening or truncating the samples (files.rs:321-325) leaves the longer file.
recordings.rs:974,999-1005 reserves NotDeleted for Delete. Revert gets only NotSaved, or no message after a previous
error. Lines 886-891 and 923-927 therefore never give the removal warning. On restart files.rs:412-428 reads all speech
and at most warns of missing audio. R-37E83 requires a notice for a failed deletion and R-2P4J5 treats cancellation as
removal. Distinguish failed shortening from failed metadata restoration and explicitly warn that cancelled audio may
return outside Quit. Check both error paths independently of prior save failures. Synthesis clarification:
voice/overlay.rs:552-555 gives the opposite warning for the restored recording. R-DCCV6 (CONTRACT/global.md:266-290)
accepts the I/O failure itself. The finding concerns diagnosis only. R-37E83 explicitly requires a notice for deletion
and says Quit finishes cancellation like deletion. Whether a partial removal inherits that notice is implicit. Even if
it does not, the existing warning incorrectly describes what can return. The failed-append test shortens a shorter file
only if needed and does not force truncation failure.

Suggested bucket: other. Misleading recovery guidance on a rare local I/O failure. No automatic delivery or loss of the
original shown. Confidence: confirmed by source.

Possible coverage: R-DCCV6 allows filesystem failures, but R-37E83 specifically requires reporting failed deletion.
R-3J7J9 exempts Quit.
