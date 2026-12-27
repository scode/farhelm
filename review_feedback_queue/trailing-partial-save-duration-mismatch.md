# Recovered duration can differ from the audio sent

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

A recording marked incomplete after restart can still send minutes of speech when the displayed length is only seconds.
Continue uses the shorter local copy.

## Details

Later fix flags incomplete recovery after write failures. It does not bind the host copy's actual sample count to the
recovered local prefix. The mismatch can affect which speech gets sent beyond R-DCCV6's local storage allowance. See
`crates/gui/farhelm-gui/src/voice/recordings.rs` (write_recordings), `CONTRACT/voice-dictation.md` (R-3J7J9: Keeping a
recording).

### Evidence at the reviewed revision

Later fix flags incomplete recovery after write failures. It does not bind the host copy's actual sample count to the
recovered local prefix. The mismatch can affect which speech gets sent beyond R-DCCV6's local storage allowance. See
`crates/gui/farhelm-gui/src/voice/recordings.rs` (write_recordings), `CONTRACT/voice-dictation.md` (R-3J7J9: Keeping a
recording).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l10` at `crates/gui/farhelm-gui/src/voice/recordings.rs:754-760`.

In crates/gui/farhelm-gui/src/voice/recordings.rs:749-776 a temporary write failure after a nonempty prefix stops every
later append but allows later descriptions. After disk recovery Send uploads all memory samples (:390). Switch away, so
success leaves a host path (:685-692, :659-672). Restart reads the partial PCM alongside that path
(voice/files.rs:365-382), marks it saved (recordings.rs:789-795), and displays the prefix duration (:585,611). Send
reuses the full file based only on session (:115-117,387), giving chat the prefix duration (:318,
direct_agent/view.rs:5770-5800,9228). Continue instead invalidates that path on new audio (:716-724). This breaks the
exact-audio invariant in voice/files.rs:211 and R-3J7J9's length promise even allowing lost local speech. Persist the
uploaded sample count and distinguish an incomplete local copy on recovery. Show the actual host duration and prevent
silently continuing from a prefix, or restore complete PCM before marking the pair saved.

Suggested bucket: high, user cannot tell how much recorded speech a Send will deliver.

Confidence: confirmed by source for transient failure followed by successful metadata writes and restart, no execution.

Possible cover: R-3J7J9 allows loss on disk failure but does not authorize mismatched duration and content.

Proposed drop: none

Discovery: Confirmed the path association and reuse both originate in 882d219372. Use the persisted sample count and
explicit incomplete-copy handling. Withdraw the alternative of restoring PCM via a write retry because
voice/CONTRACT.md:116-117 requires append to stop after failure.
