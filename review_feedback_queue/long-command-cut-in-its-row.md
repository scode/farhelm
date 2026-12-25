# A command longer than about 1 KB can never be read in full

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a mode without approvals the agent runs a 3 KB inline script. Something changed that you didn't expect, so you open
the command's row to read it. The text stops about a third of the way in with a note that bytes were cut, and there is
no way to see the rest.

## Details

The host keeps at most 1,024 bytes of a step's title (`MAX_KEPT_LABEL`,
`crates/farhelm-supervisor/src/direct_agent/transcript.rs:80-83`), applied when the step starts (`start_tool`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs:4690-4712`) and when it changes (`drawer_update`, about 6310),
although one event may hold 128 KiB. For a command the title is the command. Where the user is asked, the approval shows
the whole command, so the loss concerns commands nobody was asked about.

Verify with a command title of 3 KB. Fix: give a step's title a bound like its output's.

Suggested bucket: `other`. A gap in what can be checked later, with nothing lost on disk. Confidence: the cut is
confirmed. Not verified: that Antigravity puts the whole command into the title and doesn't repeat it in the output.

Possible cover: R-2G0T3 says the transcript's copy of a call may be cut, to explain why an approval carries its own. It
doesn't accept that a command nobody approved can't be read. The wrong number in the note is
`bytes-cut-marker-reports-whole-size.md`.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
