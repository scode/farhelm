# A file dropped after the agent ended isn't mentioned in the refusal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent has exited. You drop a screenshot on the session. An amber line appears that reads "The agent exited. You can
still read the transcript above.", which is exactly what the grey line below it already says. Nothing mentions your
file, that it wasn't uploaded, or that the agent has to be restarted first. It looks like a message shown twice.

## Details

`offer` refuses with `AttachmentRefusal::Closed` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5779-5782`), and
`prompt_warnings` draws that refusal as the closed line's own text (9217-9222; the texts are at 499-511). The refusal
for too many files beside it does name the files and the reason. The test
`a_closed_surface_shows_both_the_dropped_prompt_and_the_file_refusal` in `direct_agent/tests.rs` expects both lines to
be the same.

A fix is to say that the file wasn't attached and then why: "The file wasn't attached. The agent is no longer running."

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing is lost and a refusal is visible.

Possible cover: `R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` specifies refusing "with the closed
line's words" and gives no reason for leaving the file unmentioned. A fix changes that sentence. `R-0GZCQ` in
`CONTRACT/global.md` asks for a concrete, actionable error.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
