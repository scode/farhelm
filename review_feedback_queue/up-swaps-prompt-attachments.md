# Up brings back a prompt without its files and sends the draft's instead

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You sent "what is wrong in this screenshot?" with a picture and want to ask again. Up brings back the words alone,
nothing says that the picture is missing, and Enter sends the question without it. With a voice prompt, Up brings back
only Farhelm's instruction to listen to the recording, and Enter sends that with no recording. The other way round, if
you have a file attached and press Up to send an older prompt first, your file goes out with the older prompt, and your
draft later comes back without it.

## Details

`history_entries` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4826-4858`) keeps each prompt's text and command
name, although the conversation knows its attachments. `browse` (4899-4950) replaces the text and leaves the attached
files where they are, and `send_prompt` (4094-4212) sends whatever is attached at that moment.

Tests in `direct_agent/tests.rs` pin both halves: about line 9157, a recalled prompt goes out with the draft's file, and
`a_cut_off_recording_survives_handback_and_remount` (about 10613), Up recovers the text alone and Enter sends the voice
instruction without its recording.

The app does warn in a neighboring case: a prompt handed back beside a draft says how many files to attach again. A fix
could set the draft's files aside with its text during a history walk, and show with a recalled prompt that it had
files, or attach them again, since they are still on the host.

Confidence: confirmed from source.

Suggested bucket: `high`. The agent acts on an incomplete prompt or gets a file meant for something else, with no
notice. The draft's files do stay drawn above the text, which gives some sign in the second case.

Possible cover: `R-F8PMQ` says that a set-aside draft goes to the history without its files, and `R-04EA0` that files
stay in place during a walk so that a prompt sent from it carries them. Neither gives a reason or calls it accepted.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
