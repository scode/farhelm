# A prompt handed back beside a draft loses its files

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While the agent waits for an approval you queue "review these" with three pasted screenshots. You press Escape to change
it and start typing. The prompt comes back beside your new text as a note that says to press Up to recall it and then
attach its 3 files again. It doesn't say which files. They are still on the host, and the app had their names a moment
ago. A screenshot pasted from the clipboard may no longer exist anywhere you can find it.

## Details

`put_back` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5411-5455`) restores a prompt with its files only into an
editor with no text, files, uploads or history walk. Otherwise it keeps the text in the prompt history and a count of
the files. `hand_back_all` (3318-3330) does the same to every prompt after the first when several come back at once,
whatever the editor holds. In both places the names and host paths are in the value being dropped.

Tests pin it, among them `a_retraction_with_files_meeting_a_draft_says_to_attach_them_again` and
`several_refused_prompts_with_files_say_which_files_to_attach_again` in `direct_agent/tests.rs`.

A fix could let such a history entry carry its files, so that Up into an empty editor brings back both. At the least the
note should name the files.

Confidence: confirmed from source.

Suggested bucket: `other`. The files can usually be attached again, and the note says that some are missing. It would be
`high` if queueing prompts with files behind a request turns out to be common.

Possible cover: `R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` says that "its text goes to the
prompt history, and the note says how many files to attach again". It gives a reason for keeping the files out of an
occupied editor, and none for forgetting which they were. `plans/queue/keep-typed-messages.md` (held) goes on counting
files without naming them.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
